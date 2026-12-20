//! The window and the event loop (SPECS.md sections 5.3 and 5.4): the part
//! of `game` that needs a screen. It turns the window's events into calls
//! on the [`Core`], runs the core's frame when one is due, draws the world
//! and then the interface over it, and carries out what only the window or
//! the operating system can do: the display mode, the clipboard, the file
//! manager.
//!
//! Nothing here decides anything about the game: what a key means, when
//! the display mode changes and what is written where are the core's, and
//! are tested there without a window.

use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use camera::ScreenPoint;
use egui_wgpu::wgpu;
use egui_winit::egui;
use settings::DisplayMode;
use ui::frame::VideoMode;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::monitor::MonitorHandle;
use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use winit::window::{Fullscreen, Window, WindowId};

use crate::cannot_start::{Failure, Notice, logged_error};
use crate::clock::{Clock, FramePacer};
use crate::core::{Core, Effect, WindowInfo};
use crate::display::{DisplayPlan, MonitorInfo, SMALLEST_WINDOW};
use crate::feedback::{Launch, launch_command};
use crate::input::{KeyPress, KeyRoute};
use crate::keys::{ctrl_and_alt, drop_typed_text, key_name};
use crate::tools::{Phase, PhaseWatch};

/// The window's title, also the caption of the message box when the game
/// cannot start (section 13.1).
pub const TITLE: &str = "Mech Game Dev";

/// How often the list of monitors is read again, in microseconds. The
/// window library has no event for a monitor that was plugged in or taken
/// away, so "read again when monitors change" (section 10.9) is a look
/// every two seconds, and one whenever the window moves or changes size.
const MONITOR_CHECK_US: u64 = 2_000_000;

/// The wait before the next frame after one that could not be drawn (a
/// minimised or hidden window), in microseconds: the game goes on, at 60
/// frames a second, without spinning.
const UNDRAWN_FRAME_US: u64 = 16_667;

/// Runs the game in its window until it is closed. `clock` is the
/// program's clock, started when the program started. `notice` is what the
/// player is shown should the window or the graphics not open (section
/// 13.1, Q296).
pub fn run(core: Core, clock: Clock, notice: &Notice) -> ExitCode {
    let event_loop = match EventLoop::new() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            tracing::error!(error = %logged_error(&error), "the window system cannot be reached");
            return failed(Failure::WindowSystem, notice);
        }
    };
    let mut shell = Shell {
        core,
        clock,
        pacer: FramePacer::default(),
        view: None,
        monitors: Vec::new(),
        modifiers: ModifiersState::empty(),
        clipboard: None,
        opened: Vec::new(),
        monitors_checked_us: 0,
        not_before_us: 0,
        failure: None,
        exit_status: None,
    };
    if let Err(error) = event_loop.run_app(&mut shell) {
        tracing::error!(error = %logged_error(&error), "the event loop stopped with an error");
        shell.failure.get_or_insert(Failure::EventLoop);
    }
    if let Some(failure) = shell.failure {
        // The window is gone by now: the box stands alone.
        drop(shell);
        failed(failure, notice)
    } else if let Some(status) = shell.exit_status {
        ExitCode::from(status)
    } else {
        ExitCode::SUCCESS
    }
}

/// The game stops with a failure: the message box first, where section 13.1
/// shows one, which the player closes; then the program's status.
fn failed(failure: Failure, notice: &Notice) -> ExitCode {
    if notice.shows_box(failure) {
        crate::cannot_start::show(notice.text());
    }
    ExitCode::FAILURE
}

/// The game with its window.
struct Shell {
    core: Core,
    clock: Clock,
    pacer: FramePacer,
    /// The window and what draws into it, once the window system is ready.
    view: Option<View>,
    /// The monitors, in the order the core was given them.
    monitors: Vec<MonitorHandle>,
    modifiers: ModifiersState,
    /// The system clipboard, opened at its first use.
    clipboard: Option<arboard::Clipboard>,
    /// The file managers that were started, until they have ended.
    opened: Vec<Child>,
    monitors_checked_us: u64,
    /// No frame starts before this time: set after a frame that could not
    /// be drawn.
    not_before_us: u64,
    /// Why the game stops because it cannot draw, if it does.
    failure: Option<Failure>,
    /// The exit status the bench scene asked for (section 9.3).
    exit_status: Option<u8>,
}

/// The window and what draws into it.
struct View {
    window: Arc<Window>,
    renderer: render::Renderer,
    world: render::WorldPainter,
    ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_painter: egui_wgpu::Renderer,
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        self.read_monitors(event_loop);
        let plan = self.core.start_display();
        match View::open(event_loop, plan, self.core.settings().display.vsync) {
            Ok(view) => {
                // A saved monitor is where the window starts; with none
                // saved the system places a windowed window.
                let centre = !self.core.settings().display.monitor.is_empty();
                apply_display(&view.window, &self.monitors, plan, centre);
                view.window.request_redraw();
                // Section 13.10: the feedback file names the graphics
                // interface the device was made on.
                self.core
                    .set_graphics_backend(crate::feedback::graphics_backend_of(
                        &view.renderer.adapter_summary(),
                    ));
                self.view = Some(view);
            }
            Err(Unopened::Window(error)) => {
                tracing::error!(error = %logged_error(&error), "the window cannot be opened");
                self.fail(event_loop, Failure::Window);
            }
            Err(Unopened::Renderer(error)) => {
                tracing::error!(%error, "the game cannot draw");
                self.fail(event_loop, Failure::Graphics);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(view) = self.view.as_mut() else {
            return;
        };
        // Section 5.4, step 1: a key goes to the core first, which says
        // whether the interface is to see it, and whether with the
        // character it types. Everything else the interface sees as it is.
        let mut types_text = true;
        let for_interface = match &event {
            WindowEvent::KeyboardInput {
                event: key,
                is_synthetic,
                ..
            } => match (key_name(key.physical_key), key.state) {
                // A key the window library cannot name is no binding's key.
                (None, _) => true,
                // The window system makes up presses for the keys that are
                // down when the window gets the focus: nobody pressed them.
                (Some(_), ElementState::Pressed) if *is_synthetic => false,
                (Some(name), ElementState::Pressed) => {
                    let (ctrl, alt) = ctrl_and_alt(self.modifiers);
                    let press = KeyPress {
                        key: name,
                        ctrl,
                        alt,
                        repeat: key.repeat,
                    };
                    let route = self.core.key_pressed(&press);
                    types_text = route.types_text();
                    matches!(route, KeyRoute::Interface(_))
                }
                (Some(name), ElementState::Released) => self.core.key_released(&name),
            },
            _ => true,
        };
        if for_interface {
            // The answer says whether the interface used the event. The
            // core does not go by it: it knows from the interface's last
            // frame whether a text field or a menu has the input.
            let events_before = view.egui_state.egui_input().events.len();
            let _ = view.egui_state.on_window_event(&view.window, &event);
            if !types_text {
                let events = &mut view.egui_state.egui_input_mut().events;
                drop_typed_text(events, events_before);
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                // Section 13.1: the window's close button is a clean close.
                self.core.close_cleanly();
                event_loop.exit();
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::CursorMoved { position, .. } => {
                let scale = view.window.scale_factor();
                let point = position.to_logical::<f32>(scale);
                self.core.cursor_moved(Some(ScreenPoint {
                    x: point.x,
                    y: point.y,
                }));
            }
            WindowEvent::CursorLeft { .. } => self.core.cursor_moved(None),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Middle,
                ..
            } => {
                let over_interface = view.pointer_over_interface();
                self.core
                    .middle_button(state == ElementState::Pressed, over_interface);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } => {
                let over_interface = view.pointer_over_interface();
                self.core
                    .right_button(state == ElementState::Pressed, over_interface);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, lines) => lines,
                    // A touchpad scrolls in pixels: section 10.12 counts
                    // them in logical pixels.
                    MouseScrollDelta::PixelDelta(pixels) => {
                        let logical = pixels.to_logical::<f32>(view.window.scale_factor());
                        camera::notches_from_scroll_pixels(logical.y)
                    }
                };
                let over_interface = view.pointer_over_interface();
                self.core.wheel(notches, over_interface);
            }
            WindowEvent::Focused(false) => {
                self.modifiers = ModifiersState::empty();
                self.core.focus_lost();
            }
            WindowEvent::Resized(size) => {
                view.renderer.resize(surface_size(size));
                self.monitors_checked_us = 0;
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                view.renderer.resize(surface_size(view.window.inner_size()));
                self.monitors_checked_us = 0;
            }
            WindowEvent::Moved(_) => self.monitors_checked_us = 0,
            WindowEvent::RedrawRequested => self.frame(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(view) = self.view.as_ref() else {
            return;
        };
        // Section 12.11, Frame-rate cap: the next frame starts on the cap's
        // beat. With the cap off it starts at once, and vertical sync, if
        // on, is what holds it back.
        let now_us = self.clock.now_us();
        let frame_cap = self.core.settings().display.frame_cap;
        let due_us = self.pacer.due_us(frame_cap, now_us).max(self.not_before_us);
        if due_us <= now_us {
            event_loop.set_control_flow(ControlFlow::Poll);
            view.window.request_redraw();
        } else {
            let wait = Duration::from_micros(due_us - now_us);
            event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + wait));
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.core.closing();
        // The window goes before the event loop does.
        self.view = None;
    }
}

impl Shell {
    /// One frame of section 5.4: the core's steps 1 to 4 and the layout of
    /// the interface, then the drawing of step 5: the world, and the
    /// interface's picture over it.
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let now_us = self.clock.now_us();
        if now_us.saturating_sub(self.monitors_checked_us) >= MONITOR_CHECK_US
            || self.monitors_checked_us == 0
        {
            self.monitors_checked_us = now_us.max(1);
            self.read_monitors(event_loop);
            self.opened
                .retain_mut(|child| matches!(child.try_wait(), Ok(None)));
        }
        let Some(view) = self.view.as_mut() else {
            return;
        };
        self.pacer
            .frame_started(self.core.settings().display.frame_cap, now_us);

        // Section 9.3: a frame's time is measured from the start of its
        // input step to the end of presenting it.
        let input_started_us = self.clock.now_us();
        self.core.bench_frame_started();
        let raw = view.egui_state.take_egui_input(&view.window);
        let picture = self.core.frame(now_us, &view.ctx, raw, view.window_info());
        let egui::FullOutput {
            platform_output,
            textures_delta,
            shapes,
            pixels_per_point,
            viewport_output: _,
        } = picture;
        view.egui_state
            .handle_platform_output(&view.window, platform_output);

        view.renderer.set_vsync(self.core.settings().display.vsync);
        // The bench scene's stopwatch of the frame's phases goes on through
        // the drawing (section 9.3).
        self.core.bench_mark(Phase::Interface);
        let mut watch = self.core.take_bench_watch();
        let drawn = view.draw(
            &self.core,
            textures_delta,
            shapes,
            pixels_per_point,
            watch.as_mut(),
        );
        let presented_us = self.clock.now_us();
        let size = view.window.inner_size();
        self.core.bench_frame_presented(
            u32::try_from(presented_us.saturating_sub(input_started_us)).unwrap_or(u32::MAX),
            (size.width, size.height),
            watch,
        );

        let effects = self.core.take_effects();
        for effect in effects {
            self.carry_out(event_loop, effect);
        }

        match drawn {
            Ok(true) => self.not_before_us = 0,
            Ok(false) => self.not_before_us = self.clock.now_us() + UNDRAWN_FRAME_US,
            Err(error) => {
                tracing::error!(%error, "the game can no longer draw");
                self.fail(event_loop, Failure::Drawing);
            }
        }
    }

    /// Carries out what the core's frame left for the window and the
    /// operating system.
    fn carry_out(&mut self, event_loop: &ActiveEventLoop, effect: Effect) {
        match effect {
            Effect::Quit => {
                // Section 13.1: Quit is a clean close.
                self.core.close_cleanly();
                event_loop.exit();
            }
            Effect::BenchFinished { report, status } => {
                print!("{report}");
                // Section 13.1: standard output does not show on Windows
                // unless it was sent to a file or a pipe, so the result is
                // also one line of the diagnostics file. It is written at
                // warn, so the default diagnostics level (warn) keeps it.
                let adapter = self
                    .view
                    .as_ref()
                    .map(|view| view.renderer.adapter_summary())
                    .unwrap_or_default();
                tracing::warn!(
                    "{}",
                    crate::tools::Bench::diagnostics_line(&report, &adapter)
                );
                self.exit_status = Some(status);
                event_loop.exit();
            }
            Effect::CopyToClipboard(text) => {
                // The text is a ticket or a file name: it is never logged.
                let copied = self.clipboard().map(|clipboard| clipboard.set_text(text));
                if !matches!(copied, Some(Ok(()))) {
                    tracing::warn!("the clipboard could not be written");
                }
            }
            Effect::ReadClipboard => {
                // What the clipboard holds is outside input (R5.5): the
                // core cuts it to length, the session checks what it is.
                let text = self
                    .clipboard()
                    .and_then(|clipboard| clipboard.get_text().ok());
                self.core.clipboard_read(text);
            }
            Effect::OpenFolder(folder) => {
                if let Some(child) = launch(&Launch::Folder(folder)) {
                    self.opened.push(child);
                }
            }
            Effect::OpenBrowser(address) => {
                // Section 10.14: "If the browser cannot be started, the
                // message line reads 'Could not open the browser.' and a
                // diagnostics line is written."
                match launch(&Launch::Browser(address)) {
                    Some(child) => self.opened.push(child),
                    None => self.core.browser_failed(),
                }
            }
            Effect::ShowFile(path) => {
                // As for "Open data folder": a failure is a diagnostics
                // line and nothing else.
                if let Some(child) = launch(&Launch::ShowFile(path)) {
                    self.opened.push(child);
                }
            }
            Effect::SetDisplay { plan, centre } => {
                if let Some(view) = self.view.as_ref() {
                    apply_display(&view.window, &self.monitors, plan, centre);
                }
            }
        }
    }

    /// The system clipboard, or `None` where there is none to open.
    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }

    /// Reads the monitors and their modes and hands the core the list, if
    /// it is not the one the core has.
    fn read_monitors(&mut self, event_loop: &ActiveEventLoop) {
        let primary = event_loop.primary_monitor();
        let handles: Vec<MonitorHandle> = event_loop.available_monitors().collect();
        if handles == self.monitors && !handles.is_empty() {
            return;
        }
        let listed = handles
            .iter()
            .enumerate()
            .map(|(index, handle)| monitor_info(index, handle, primary.as_ref()))
            .collect();
        // Section 10.9: exclusive fullscreen is "a system without it" on
        // Wayland, where no program may switch a monitor's mode.
        let exclusive_available = event_loop
            .display_handle()
            .map(|display| !matches!(display.as_raw(), RawDisplayHandle::Wayland(_)))
            .unwrap_or(true);
        self.monitors = handles;
        self.core.set_monitors(listed, exclusive_available);
    }

    /// The game cannot draw: it closes, and the program's status says so.
    /// The first failure is the one that counts.
    fn fail(&mut self, event_loop: &ActiveEventLoop, failure: Failure) {
        self.failure.get_or_insert(failure);
        event_loop.exit();
    }
}

/// Why there is no window to play in.
enum Unopened {
    Window(winit::error::OsError),
    Renderer(render::RendererError),
}

impl View {
    /// Opens the window and makes the graphics device for it (section 5.4:
    /// "Waiting for the graphics device at start").
    fn open(
        event_loop: &ActiveEventLoop,
        plan: DisplayPlan,
        vsync: bool,
    ) -> Result<View, Unopened> {
        let (smallest_width, smallest_height) = SMALLEST_WINDOW;
        let (width, height) = plan.window;
        let attributes = Window::default_attributes()
            .with_title(TITLE)
            .with_min_inner_size(LogicalSize::new(smallest_width, smallest_height))
            .with_inner_size(LogicalSize::new(
                width.max(smallest_width),
                height.max(smallest_height),
            ));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(Unopened::Window)?,
        );
        let renderer = pollster::block_on(render::Renderer::new(
            Arc::clone(&window),
            surface_size(window.inner_size()),
            vsync,
        ))
        .map_err(Unopened::Renderer)?;
        let world = render::WorldPainter::new(&renderer);

        let ctx = egui::Context::default();
        let largest_texture =
            usize::try_from(renderer.device().limits().max_texture_dimension_2d).ok();
        let egui_state = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            // A scale factor is a small number: nothing is lost.
            Some(window.scale_factor() as f32),
            None,
            largest_texture,
        );
        let egui_painter = egui_wgpu::Renderer::new(
            renderer.device(),
            renderer.surface_format(),
            egui_wgpu::RendererOptions::default(),
        );
        Ok(View {
            window,
            renderer,
            world,
            ctx,
            egui_state,
            egui_painter,
        })
    }

    /// The window as the core's frame needs to know it.
    fn window_info(&self) -> WindowInfo {
        let scale = self.window.scale_factor();
        let size = self.window.inner_size().to_logical::<f32>(scale);
        WindowInfo {
            width: size.width,
            height: size.height,
            scale_factor: scale as f32,
            fullscreen: self.window.fullscreen().is_some(),
        }
    }

    /// Whether something of the interface that floats over the arena (a
    /// card, a dialog, the chat) is under the cursor: the wheel and the
    /// middle and right buttons are the interface's there, not the
    /// camera's (section 10.12; A123).
    fn pointer_over_interface(&self) -> bool {
        self.ctx
            .pointer_latest_pos()
            .and_then(|position| self.ctx.layer_id_at(position))
            .is_some_and(|layer| layer.order != egui::Order::Background)
    }

    /// Section 5.4, step 5: the world, then the interface on top, then the
    /// frame is presented. `Ok(false)` when there was nothing to draw to
    /// (a minimised window, a surface that was lost and made again).
    fn draw(
        &mut self,
        core: &Core,
        mut textures: egui::TexturesDelta,
        shapes: Vec<egui::epaint::ClippedShape>,
        pixels_per_point: f32,
        mut watch: Option<&mut PhaseWatch>,
    ) -> Result<bool, render::RendererError> {
        let mut mark = |phase: Phase| {
            if let Some(watch) = watch.as_mut() {
                watch.mark(phase);
            }
        };
        // The interface's textures are taken in every frame, drawn or not:
        // the interface hands each change over once, and the library does
        // not let one be dropped unseen.
        for (id, deltas) in std::mem::take(&mut textures.set) {
            for delta in &deltas {
                self.egui_painter.update_texture(
                    self.renderer.device(),
                    self.renderer.queue(),
                    id,
                    delta,
                );
            }
        }
        let freed = std::mem::take(&mut textures.free);
        // The window's size as it is now: under a window manager it can
        // be ahead of the last resize event, and the surface follows it
        // here so that this frame is already drawn at the new size.
        self.renderer.resize(surface_size(self.window.inner_size()));
        let drawn = match self.renderer.begin_frame()? {
            Some(mut frame) => {
                core.with_world(|input| self.world.draw(&self.renderer, &mut frame, input));
                mark(Phase::World);

                let screen = interface_screen(frame.size(), pixels_per_point);
                let triangles = self.ctx.tessellate(shapes, pixels_per_point);
                let extra = self.egui_painter.update_buffers(
                    self.renderer.device(),
                    self.renderer.queue(),
                    &mut frame.encoder,
                    &triangles,
                    &screen,
                );
                if !extra.is_empty() {
                    self.renderer.queue().submit(extra);
                }
                {
                    let mut pass = frame
                        .encoder
                        .begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("interface"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &frame.target,
                                depth_slice: None,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    // Over the world, which is drawn.
                                    load: wgpu::LoadOp::Load,
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            ..Default::default()
                        })
                        .forget_lifetime();
                    self.egui_painter.render(&mut pass, &triangles, &screen);
                }
                mark(Phase::InterfaceDraw);
                self.window.pre_present_notify();
                self.renderer.present(frame);
                mark(Phase::Present);
                true
            }
            None => false,
        };
        for id in &freed {
            self.egui_painter.free_texture(id);
        }
        Ok(drawn)
    }
}

/// The screen the interface's picture is drawn on: the frame's own size
/// (`Frame::size`), never the window's. Under a window manager the window
/// has its new size before the event that resizes the surface arrives, so
/// a frame drawn in between (Borderless applied, section 10.9) still has
/// the old size, and a clip rectangle of the window's size would reach
/// outside it.
fn interface_screen(frame: [u32; 2], pixels_per_point: f32) -> egui_wgpu::ScreenDescriptor {
    egui_wgpu::ScreenDescriptor {
        size_in_pixels: frame,
        pixels_per_point,
    }
}

/// The drawable area for the renderer.
fn surface_size(size: PhysicalSize<u32>) -> render::SurfaceSize {
    render::SurfaceSize {
        width: size.width,
        height: size.height,
    }
}

/// A monitor as the display settings know it. One the system gives no name
/// is "Monitor" and its place in the system's list, from 1.
fn monitor_info(
    index: usize,
    handle: &MonitorHandle,
    primary: Option<&MonitorHandle>,
) -> MonitorInfo {
    let size = handle.size();
    let mut modes: Vec<VideoMode> = handle
        .video_modes()
        .map(|mode| VideoMode {
            width: mode.size().width,
            height: mode.size().height,
            refresh_mhz: mode.refresh_rate_millihertz(),
        })
        .collect();
    // The system lists a mode once for each colour depth.
    modes.sort_by_key(|mode| {
        (
            std::cmp::Reverse(mode.width),
            std::cmp::Reverse(mode.height),
            std::cmp::Reverse(mode.refresh_mhz),
        )
    });
    modes.dedup();
    MonitorInfo {
        name: handle
            .name()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("Monitor {}", index + 1)),
        primary: primary == Some(handle),
        width: size.width,
        height: size.height,
        refresh_mhz: handle.refresh_rate_millihertz(),
        modes,
    }
}

/// Puts the window into a display mode (section 10.9, ST2), without
/// restarting anything.
fn apply_display(window: &Window, monitors: &[MonitorHandle], plan: DisplayPlan, centre: bool) {
    let monitor = plan.monitor.and_then(|index| monitors.get(index));
    match plan.mode {
        DisplayMode::Windowed => {
            window.set_fullscreen(None);
            let (width, height) = plan.window;
            let size = LogicalSize::new(width, height);
            // The answer is the new size where the system gives it at once;
            // otherwise a resize event follows.
            let _ = window.request_inner_size(size);
            if let (true, Some(monitor)) = (centre, monitor) {
                let on_monitor: PhysicalSize<u32> = size.to_physical(monitor.scale_factor());
                window.set_outer_position(centred(monitor, on_monitor));
            }
        }
        DisplayMode::Borderless => {
            window.set_fullscreen(Some(Fullscreen::Borderless(monitor.cloned())));
        }
        DisplayMode::Exclusive => {
            let wanted = plan.video_mode;
            let mode = monitor.and_then(|monitor| {
                monitor
                    .video_modes()
                    .filter(|mode| {
                        wanted.is_some_and(|wanted| {
                            mode.size().width == wanted.width
                                && mode.size().height == wanted.height
                                && mode.refresh_rate_millihertz() == wanted.refresh_mhz
                        })
                    })
                    .max_by_key(|mode| mode.bit_depth())
            });
            // A mode that is gone since the list was read: borderless, as
            // for a monitor that reports no mode.
            window.set_fullscreen(Some(match mode {
                Some(mode) => Fullscreen::Exclusive(mode),
                None => Fullscreen::Borderless(monitor.cloned()),
            }));
        }
    }
}

/// Where a window of `size` sits centred on `monitor`.
fn centred(monitor: &MonitorHandle, size: PhysicalSize<u32>) -> PhysicalPosition<i32> {
    let origin = monitor.position();
    let area = monitor.size();
    let offset = |area: u32, size: u32| i32::try_from(area.saturating_sub(size) / 2).unwrap_or(0);
    PhysicalPosition::new(
        origin.x.saturating_add(offset(area.width, size.width)),
        origin.y.saturating_add(offset(area.height, size.height)),
    )
}

/// Starts the system's browser or file manager: for the feedback form
/// (section 13.10) and for "Open data folder" (section 13.1). The address
/// and the path are never logged: the path holds the user's name, so a
/// failure is logged without it (section 13.2).
fn launch(launch: &Launch) -> Option<Child> {
    let (program, arguments) = launch_command(launch, cfg!(windows));
    let started = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match started {
        Ok(child) => Some(child),
        Err(error) => {
            let what = match launch {
                Launch::Browser(_) => "the browser",
                Launch::ShowFile(_) | Launch::Folder(_) => "the file manager",
            };
            tracing::warn!(kind = ?error.kind(), "{what} could not be started");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Borderless applied under a window manager: the window is 1920 by
    /// 1080 already and the frame's texture still 1280 by 720. The
    /// interface is drawn on the frame's size, so no clip rectangle
    /// reaches outside the texture.
    #[test]
    fn the_interface_is_drawn_at_the_frames_size_not_the_windows() {
        let screen = interface_screen([1280, 720], 1.5);
        assert_eq!(screen.size_in_pixels, [1280, 720]);
        assert_eq!(screen.pixels_per_point, 1.5);
    }
}
