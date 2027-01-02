//! The frame loop without a window (SPECS.md section 5.4): everything a
//! frame does between the window's events and the drawing. The event loop
//! hands it key names, pointer positions, the time and the interface
//! library's input, and carries out the few things only a window or the
//! operating system can do, which come back as [`Effect`]s. A test drives
//! the same code with a fake clock, fake input and a seeded random source.

use std::hint::black_box;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use camera::{Camera, CameraFrame, CameraInput, ScreenPoint, ViewRect};
use egui_winit::egui;
use gamelog::feedback::{FeedbackRequest, Offer, OfferScope};
use protocol::event::{DisplayModeName, DisplayOutcome};
use protocol::feedback::GraphicsBackend;
use protocol::{EventKind, MatchId};
use session::view::{PhaseView, Place, View};
use session::{
    Command, FLOW_CONSTANTS, Output, PresentationEvent, RandomSource, Session, SessionConfig,
};
use settings::{Action, Bindings, DisplayMode, Settings};
use sim::BattleEvent;
use ui::debug::DebugViewChoices;
use ui::frame::{
    AppRequest, AppStatus, DebugTimings, FeedbackAnswers, Monitor, ReplayPlace, ReplaysMessage,
    UiInput, UiOutput, WorldOverlay,
};

use crate::clock::{FrameTimes, TickTimes, micros_since};
use crate::display::{
    Confirmation, DisplayChoice, DisplayPlan, MonitorInfo, apply_staged, file_settings, resolve,
    toggled_mode, ui_monitors,
};
use crate::feedback::{self, Form, Save};
use crate::input::{Gate, InputLayer, KeyPress, KeyRoute};
use crate::logsink::{LogSink, hand_to_log, levels_of};
use crate::replays;
use crate::scene;
use crate::share::Sharing;
use crate::startup::{app_event, save_settings, this_os};
use crate::tools::{Phase, PhaseWatch, ToolEvent, Tools, current_view};
use crate::transport::{Online, TransportFactory, has_network_session};
use crate::tutorial::{self, TUTORIAL_MATCH_ID};
use crate::upload::Service;
use crate::worker::{Sending, Worker};

#[cfg(test)]
mod tests;

/// The longest display name, in characters (section 12.11).
const NAME_LIMIT: usize = FLOW_CONSTANTS.display_name_max_chars as usize;

/// The most clipboard text that is kept, in characters. The clipboard is
/// outside input (R5.5) and may hold anything; the one field that takes it
/// holds 512 characters (section 10.2).
const CLIPBOARD_LIMIT: usize = 4_096;

/// What `game` is told when it starts.
#[derive(Clone, Debug)]
pub struct CoreConfig {
    /// The game's version, as Cargo knows it.
    pub game_version: String,
    /// Whether the debug tools are on (section 13.7).
    pub debug_tools: bool,
    /// `--debug-corrupt TICK` (section 13.7).
    pub corrupt_tick: Option<u32>,
    /// The settings in effect at start.
    pub settings: Settings,
    /// The key bindings as the settings file holds them, where the start
    /// changed those in effect without writing them (Q75, a debug action's
    /// contested key).
    pub file_bindings: Option<Bindings>,
    /// Where the settings file is written; `None` where the system gives no
    /// settings folder.
    pub settings_path: Option<PathBuf>,
    /// Whether the log folder is a custom one (section 10.9).
    pub log_dir_custom: bool,
    /// What makes a transport when the player hosts or joins (section 5.2).
    pub transports: TransportFactory,
    /// Section 13.1 (Q230): the start found `INSTANCE.running` left by a
    /// run that did not close cleanly, holding this start time when it held
    /// one. The main menu then offers a report (section 10.2).
    pub unclean_exit: Option<Option<String>>,
    /// Whether this run wrote `INSTANCE.running`, which a clean close
    /// deletes: not for a replay or the bench scene.
    pub running_marker: bool,
}

/// The window as the frame needs to know it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WindowInfo {
    /// The width of its drawable area, in logical pixels.
    pub width: f32,
    /// The height.
    pub height: f32,
    /// Physical pixels per logical pixel.
    pub scale_factor: f32,
    /// Whether the window is fullscreen at this moment.
    pub fullscreen: bool,
}

/// Something only the window or the operating system can do, which the
/// event loop carries out after the frame.
#[derive(Clone, PartialEq, Debug)]
pub enum Effect {
    /// Close the game.
    Quit,
    /// Put this text on the clipboard.
    CopyToClipboard(String),
    /// Read the clipboard and hand the text to [`Core::clipboard_read`].
    ReadClipboard,
    /// Ask the system's file manager to show this folder (section 13.1).
    /// The path contains the user's name and is never logged or shown.
    OpenFolder(PathBuf),
    /// The bench scene is over (section 9.3): print the report on standard
    /// output and exit with the status.
    BenchFinished {
        /// What is printed.
        report: String,
        /// The exit status: 0 within the limit, 1 not.
        status: u8,
    },
    /// Start the system's browser on this address: "Send on GitHub"
    /// (section 13.10). If it cannot be started, the event loop calls
    /// [`Core::browser_failed`].
    OpenBrowser(String),
    /// Ask the system's file manager to show this feedback file: "Send it
    /// myself" (section 13.10). The path contains the user's name and is
    /// never logged or shown.
    ShowFile(PathBuf),
    /// Put the window into this display mode (section 10.9).
    SetDisplay {
        /// What the window is to be.
        plan: DisplayPlan,
        /// Whether a windowed window is moved to the plan's monitor,
        /// centred: after a change of Monitor.
        centre: bool,
    },
}

/// What the interface's last frame left: for the drawing, for the events
/// that follow it, and for the next frame to carry out.
#[derive(Debug, Default)]
struct Shown {
    arena_view: ViewRect,
    /// The parts of the arena view the interface covers.
    arena_covers: Vec<ViewRect>,
    menu_open: bool,
    text_field_focused: bool,
    world: WorldOverlay,
    debug_views: DebugViewChoices,
    /// What the player asked of the match; the next frame hands the
    /// commands to the session before its update.
    commands: Vec<Command>,
    /// What a screen asked of `game`.
    requests: Vec<AppRequest>,
    /// The interface's part of the camera's input, for the next frame's
    /// camera step.
    camera: CameraInput,
    /// The board a round robin's Battle or Result screen shows (section
    /// 16.8), which the world and the camera follow.
    board_in_view: Option<u8>,
}

/// What the camera follows of a round robin's boards (section 16.8).
#[derive(Clone, Copy, Default, Debug)]
struct CameraBoard {
    /// The board shown last frame; `None` outside a round robin's Battle
    /// and Result screens.
    board: Option<u8>,
    /// Whether the camera is turned a half turn from the planning frame.
    turned: bool,
    /// Whether the next camera step turns the camera to the starting
    /// direction of the board shown.
    turn_to_start: bool,
}

/// The game without its window.
pub struct Core {
    game_version: String,
    debug_tools: bool,
    log_dir_custom: bool,
    settings_path: Option<PathBuf>,
    /// The client settings in effect.
    settings: Settings,
    /// The key bindings the file keeps in place of those in effect, until
    /// the player applies settings.
    file_bindings: Option<Bindings>,
    session: Session,
    /// The replay, the bench scene and the sandbox's battle: when one of
    /// them is shown, its view is shown in place of the session's.
    tools: Tools,
    ui: ui::Ui,
    camera: Camera,
    /// The match the camera was started for (section 10.12, "Start").
    camera_of: Option<MatchId>,
    /// Makes the next match ID the session draws the tutorial's (section
    /// 10.17).
    tutor: tutorial::Arm,
    /// The session's match is the tutorial `game` started: the interface
    /// shows its coach.
    tutorial: bool,
    /// What the camera was given in this frame's step 4: nothing while it
    /// did not move by input. The interface is handed it (section 10.17:
    /// the tutorial's camera checklist).
    camera_took: CameraInput,
    /// What the camera follows of a round robin (section 16.8): the board
    /// it last showed, whether it is turned a half turn from the planning
    /// frame, and whether the next camera step turns it to the board's
    /// starting direction.
    camera_board: CameraBoard,
    /// Section 16.8 (Q323): where the layout has a side view, as a
    /// free-for-all's has, whether the camera last followed a battle (the
    /// Battle and Result screens) rather than a build; `None` before the
    /// match's camera started.
    camera_fighting: Option<bool>,
    input: InputLayer,
    online: Online,
    log: Arc<dyn LogSink>,
    worker: Worker,
    shown: Shown,
    /// The presentation events of the last update, for the interface's next
    /// frame.
    ui_events: Vec<PresentationEvent>,
    /// The battle events of the last update, for the renderer.
    battle_events: Vec<BattleEvent>,
    /// The clipboard's text, once it was read.
    clipboard: Option<String>,
    monitors: Vec<MonitorInfo>,
    listed_monitors: Vec<Monitor>,
    exclusive_available: bool,
    /// The display mode in effect.
    plan: DisplayPlan,
    /// "Keep these settings?", while it awaits its answer.
    confirmation: Option<Confirmation>,
    /// The match whose file was kept, with the file's name.
    kept_match_file: Option<(MatchId, String)>,
    /// Section 10.2: "That match file could not be read."
    match_file_unreadable: bool,
    /// Section 10.2 (Q230): "The game closed unexpectedly last time." and
    /// its "Send feedback", until the player leaves the main menu.
    crash_offer: bool,
    /// The start time the marker of the run that did not close held.
    unclean_started: Option<String>,
    /// Whether this run wrote `INSTANCE.running`, which a clean close
    /// deletes.
    running_marker: bool,
    /// The graphics interface of the renderer (section 13.10).
    graphics_backend: GraphicsBackend,
    /// The Feedback screen's part that only `game` holds.
    feedback: Form,
    /// Where Send uploads a feedback file (R18.15, R18.16): the game's own
    /// service, which no setting changes. A build whose address is empty
    /// offers no Send. A shared match goes to the same service (R22.5).
    feedback_service: Service,
    /// Sharing finished matches (section 22): the match that could last be
    /// sent.
    sharing: Sharing,
    /// The file being replayed, for the files the Feedback screen offers.
    replay_path: Option<PathBuf>,
    /// The Replays screen's part that only `game` holds (section 10.16).
    replays: replays::Page,
    times: FrameTimes,
    ticks: TickTimes,
    /// The stopwatch of this frame's phases; only the bench scene has one
    /// (section 9.3; Q293).
    watch: Option<PhaseWatch>,
    now_ms: u64,
    window: WindowInfo,
    effects: Vec<Effect>,
    /// The camera and the arena view of the interface's last pass.
    #[cfg(test)]
    interface_saw: Option<(Camera, ViewRect)>,
}

/// What two interface passes of one frame returned, as one: the second
/// pass's output, with the first pass's commands and requests before its
/// own and the keys either pass took. A press is in the first pass's
/// events only, so a key the first pass lists stays listed.
/// [`Core::frame`] calls it.
fn merged_passes(first: UiOutput, second: UiOutput) -> UiOutput {
    let UiOutput {
        mut commands,
        mut requests,
        mut keys_taken,
        ..
    } = first;
    let mut out = second;
    commands.append(&mut out.commands);
    requests.append(&mut out.requests);
    out.commands = commands;
    out.requests = requests;
    for key in std::mem::take(&mut out.keys_taken) {
        if !keys_taken.contains(&key) {
            keys_taken.push(key);
        }
    }
    out.keys_taken = keys_taken;
    out
}

impl Core {
    /// The game at the main menu.
    pub fn new(config: CoreConfig, random: Box<dyn RandomSource>, log: Arc<dyn LogSink>) -> Core {
        let session_config = SessionConfig {
            game_version: config.game_version.clone(),
            corrupt_tick: config.corrupt_tick,
        };
        let plan = resolve(&config.settings.display, &[], true);
        let (random, tutor) = tutorial::Tutor::new(random);
        let mut session = Session::new(session_config, Box::new(random));
        // R22.12: the session holds the player's choice on Share matches
        // from the start, for the seat of a lobby it hosts or joins.
        let shares = config.settings.network.share_matches;
        let _never_refused = session.command(Command::SetShares(shares));
        Core {
            game_version: config.game_version,
            debug_tools: config.debug_tools,
            log_dir_custom: config.log_dir_custom,
            settings_path: config.settings_path,
            settings: config.settings,
            file_bindings: config.file_bindings,
            session,
            tools: Tools::new(config.corrupt_tick),
            ui: ui::Ui::new(),
            camera: Camera::default(),
            camera_of: None,
            tutor,
            tutorial: false,
            camera_took: CameraInput::default(),
            camera_board: CameraBoard::default(),
            camera_fighting: None,
            input: InputLayer::new(),
            online: Online::new(config.transports),
            worker: Worker::start(Arc::clone(&log), session::report::rerun),
            log,
            shown: Shown::default(),
            ui_events: Vec::new(),
            battle_events: Vec::new(),
            clipboard: None,
            monitors: Vec::new(),
            listed_monitors: Vec::new(),
            exclusive_available: true,
            plan,
            confirmation: None,
            kept_match_file: None,
            match_file_unreadable: false,
            crash_offer: config.unclean_exit.is_some(),
            unclean_started: config.unclean_exit.flatten(),
            running_marker: config.running_marker,
            graphics_backend: GraphicsBackend::None,
            feedback: Form::default(),
            feedback_service: Service::of_this_build(),
            sharing: Sharing::default(),
            replay_path: None,
            replays: replays::Page::default(),
            times: FrameTimes::default(),
            ticks: TickTimes::default(),
            watch: None,
            now_ms: 0,
            window: WindowInfo {
                width: 0.0,
                height: 0.0,
                scale_factor: 1.0,
                fullscreen: false,
            },
            effects: Vec::new(),
            #[cfg(test)]
            interface_saw: None,
        }
    }

    // -----------------------------------------------------------------
    // Step 1, as the window's events arrive.
    // -----------------------------------------------------------------

    /// A key went down. The answer says whether the interface is to see it.
    pub fn key_pressed(&mut self, press: &KeyPress) -> KeyRoute {
        let gate = self.gate();
        self.input
            .key_pressed(press, &self.settings.controls.bindings, gate)
    }

    /// A key went up. Returns whether the interface is to see the release.
    pub fn key_released(&mut self, key: &str) -> bool {
        self.input.key_released(key)
    }

    /// The cursor moved, in logical pixels; `None` when it left the window.
    pub fn cursor_moved(&mut self, position: Option<ScreenPoint>) {
        self.input.cursor_moved(position);
    }

    /// The middle button went down or up. `over_interface` says whether a
    /// panel of the interface floats under the cursor.
    pub fn middle_button(&mut self, pressed: bool, over_interface: bool) {
        let over = self.over_interface(over_interface);
        self.input
            .middle_button(pressed, self.shown.arena_view, over);
    }

    /// The right button went down or up: it drags the camera as the middle
    /// button does (section 10.12; A123).
    pub fn right_button(&mut self, pressed: bool, over_interface: bool) {
        let over = self.over_interface(over_interface);
        self.input
            .right_button(pressed, self.shown.arena_view, over);
    }

    /// The wheel turned by `notches`; positive zooms in.
    pub fn wheel(&mut self, notches: f32, over_interface: bool) {
        let over = self.over_interface(over_interface);
        self.input.wheel(notches, self.shown.arena_view, over);
    }

    /// Whether the interface has the pointer: a layer of it floats under
    /// the cursor (`floating`, which the window's event loop knows), or the
    /// last frame said the interface covers that part of the arena view,
    /// as the Build screen's info box does (section 10.12,
    /// "Whose the mouse is"; A123).
    fn over_interface(&self, floating: bool) -> bool {
        floating || self.input.cursor_is_in_any(&self.shown.arena_covers)
    }

    /// The window lost the keyboard focus.
    pub fn focus_lost(&mut self) {
        self.input.focus_lost();
    }

    /// The monitors and their modes, read at start and again when monitors
    /// change, and whether this display system has exclusive fullscreen.
    ///
    /// The display plan names its monitor by its place in the list, so it
    /// is resolved again. When the monitor a fullscreen window is on is
    /// gone, the window moves to the one the settings now resolve to
    /// (section 10.9: "If the saved monitor is gone, the primary monitor is
    /// used"); the setting stays. A windowed window is the system's to
    /// place.
    pub fn set_monitors(&mut self, monitors: Vec<MonitorInfo>, exclusive_available: bool) {
        let name_of = |plan: &DisplayPlan, monitors: &[MonitorInfo]| {
            let monitor = plan.monitor.and_then(|index| monitors.get(index));
            monitor.map(|monitor| monitor.name.clone())
        };
        let was_on = name_of(&self.plan, &self.monitors);
        self.listed_monitors = ui_monitors(&monitors);
        self.monitors = monitors;
        self.exclusive_available = exclusive_available;

        let resolved = self.resolved_display();
        let now_on = name_of(&resolved, &self.monitors);
        // Before the first list was read the window was on no monitor, and
        // with no monitor listed there is none to move to.
        let moved = was_on.is_some() && now_on.is_some() && was_on != now_on;
        if moved && resolved.mode != DisplayMode::Windowed {
            self.set_display(false, DisplayOutcome::Applied);
        } else {
            // The mode in effect stays; only the monitor's place in the
            // list is read again.
            self.plan.monitor = resolved.monitor;
        }
    }

    /// The display settings in effect resolved against the monitors that
    /// are there and whether the display system has an exclusive mode.
    fn resolved_display(&self) -> DisplayPlan {
        resolve(
            &self.settings.display,
            &self.monitors,
            self.exclusive_available,
        )
    }

    /// The display mode the window starts in: the settings resolved against
    /// the monitors that are there.
    pub fn start_display(&mut self) -> DisplayPlan {
        self.plan = self.resolved_display();
        self.plan
    }

    /// The clipboard was read, for [`Effect::ReadClipboard`]. A clipboard
    /// that holds no text reads as empty text.
    pub fn clipboard_read(&mut self, text: Option<String>) {
        let text = text.unwrap_or_default();
        self.clipboard = Some(text.chars().take(CLIPBOARD_LIMIT).collect());
    }

    // -----------------------------------------------------------------
    // One frame.
    // -----------------------------------------------------------------

    /// One frame of section 5.4, up to the drawing itself. `now_us` is the
    /// time since the program started; `raw` is what the interface library
    /// is given for this frame. The interface's picture comes back, to be
    /// painted over the world.
    ///
    /// The interface is laid out in step 5, after the update and the
    /// camera, so that what it puts on the arena goes through the camera
    /// and the state the world is drawn with. What it returns is therefore
    /// carried out at the start of the next frame: its commands before
    /// that frame's update ("what a command causes comes out of the next
    /// update"), its camera input in that frame's camera step. The edits of
    /// the draft plan that its commands begin with do not wait: they are
    /// applied before this frame is drawn, and the interface is laid out
    /// again over the changed plan (`carry_out_edits`). The window's
    /// events are still handed on in the order of step 1, as they arrive
    /// ([`Core::key_pressed`]), and the actions they fired are this
    /// frame's. The one exception is a press of Space or an arrow key
    /// alone, which a focused control may use (section 12.10): "the
    /// interface sees a key before the actions do", so its action begins
    /// after this frame's pass, if the pass left the key, and is carried
    /// out in the next frame with the rest of what the pass returned.
    pub fn frame(
        &mut self,
        now_us: u64,
        ctx: &egui::Context,
        mut raw: egui::RawInput,
        window: WindowInfo,
    ) -> egui::FullOutput {
        let time = self.times.advance(now_us);
        self.now_ms = time.now_ms;
        self.window = window;
        self.remember_window_size();

        // Step 1: the actions that began, and what the interface's last
        // frame asked for.
        let began = self.input.take_actions();
        if began.contains(&Action::DisplayToggleFullscreen) {
            self.toggle_fullscreen();
        }
        self.carry_out_what_the_interface_asked();
        self.revert_display_when_time_is_up();
        self.bench_mark(Phase::Input);

        // Steps 2 and 3: the update, with the battle ticks that are due.
        self.take_feedback_outcome();
        self.take_replays();
        let arrived = self.online.poll();
        let update_started = Instant::now();
        let output = self.session.update(time.now_ms, arrived);
        let update_us = micros_since(update_started);
        self.ticks.record(output.ticks_run, update_us);
        self.route(output);
        let network_session = has_network_session(&self.session.view().online);
        self.online.tend(time.now_ms, network_session);
        self.advance_tools(time.now_ms);
        // Section 10.2: the crash offer stays until the player leaves the
        // main menu.
        if !matches!(current_view(&self.tools, &self.session).place, Place::Menu) {
            self.crash_offer = false;
        }
        self.follow_tutorial();

        self.bench_mark(Phase::Update);

        // Step 4: the camera, in the arena view that is on screen.
        self.advance_camera(&began, time.dt_s);
        self.bench_mark(Phase::Camera);

        // Step 5: the interface, over the state and the camera the world
        // is drawn with.
        let (mut picture, mut out) = self.interface_frame(ctx, raw.take(), &began, true);
        if self.start_camera(out.arena_view) {
            // The first frame of a match: only now is it known which arena
            // view the camera starts in. The interface is laid out again
            // through the started camera, as the interface library does it
            // for a pass it discards: with the same input less its events.
            let (newer, again) = self.interface_frame(ctx, raw.take(), &[], false);
            picture.append(newer);
            out = merged_passes(out, again);
        }
        if self.carry_out_edits(&mut out.commands) {
            // Section 5.4, "Commands": the frame that asked for an edit
            // shows the plan with it, so the interface is laid out again
            // over the changed plan, as above.
            let (newer, again) = self.interface_frame(ctx, raw.take(), &[], false);
            picture.append(newer);
            out = merged_passes(out, again);
        }
        // Step 1 of this frame's keys, finished: the interface has now said
        // which of Space and the arrow keys a focused control used
        // (section 12.10), and the actions of those it left begin, for the
        // next frame, like everything else this pass returned.
        self.input
            .interface_used(&out.keys_taken, out.text_field_focused, out.menu_open);
        self.shown = Shown {
            arena_view: out.arena_view,
            arena_covers: out.arena_covers,
            menu_open: out.menu_open,
            text_field_focused: out.text_field_focused,
            world: out.world,
            debug_views: out.debug_views,
            commands: out.commands,
            requests: out.requests,
            camera: out.camera,
            board_in_view: out.board_in_view,
        };
        self.follow_screen();
        self.bench_mark(Phase::Interface);
        picture
    }

    /// Step 5: hands `draw` what the renderer draws the world from: the
    /// battle state and the draft plan from the session's view, the camera,
    /// and what the Build screen holds.
    pub fn with_world<R>(&self, draw: impl FnOnce(&render::FrameInput<'_>) -> R) -> R {
        let view = current_view(&self.tools, &self.session);
        // The board as the player is planning it, which the session keeps
        // between changes of the match state and the draft; the Build
        // screen lays its field out from the same one.
        let planning = match &view.place {
            Place::Match(in_match) => match &in_match.phase {
                PhaseView::Build(build) => Some(in_match.planning(build)),
                _ => None,
            },
            _ => None,
        };
        let shown = scene::Shown {
            board: self.shown.board_in_view,
            planning: planning.as_deref(),
        };
        let input = render::FrameInput {
            camera: &self.camera,
            view: self.shown.arena_view,
            scale_factor: self.window.scale_factor,
            settings: &self.settings.interface,
            now_ms: self.now_ms,
            world: scene::world(&view, &self.shown.world, &self.battle_events, shown),
            debug: scene::debug_views(&view, self.shown.debug_views),
        };
        draw(&input)
    }

    /// What the frame left for the event loop to carry out.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    /// The game closes: what the last frame's screen asked of `game` is
    /// still done (a name to save, settings to apply), the window's size is
    /// written (section 10.9), and the log writes what it was handed.
    pub fn closing(&mut self) {
        for request in std::mem::take(&mut self.shown.requests) {
            self.request(request);
        }
        self.write_settings();
        self.log.flush();
    }

    /// "Send on GitHub" could not start the browser: the Feedback screen
    /// says "Could not open the browser." (section 10.14).
    pub fn browser_failed(&mut self) {
        self.feedback.browser_failed = true;
    }

    /// The graphics interface the renderer runs on, for the feedback file's
    /// `graphics_backend` (section 13.10); `none` until a device is made.
    pub fn set_graphics_backend(&mut self, backend: GraphicsBackend) {
        self.graphics_backend = backend;
    }

    /// The game closes through Quit or the window's close button: the
    /// marker `INSTANCE.running` is deleted (section 13.1).
    pub fn close_cleanly(&mut self) {
        if std::mem::take(&mut self.running_marker) {
            self.log.clear_running();
        }
    }

    /// The client settings in effect.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The display mode in effect.
    #[cfg(test)]
    pub fn display_plan(&self) -> DisplayPlan {
        self.plan
    }

    /// What decides where a key press goes now: the state of the game, and
    /// whether a text field or a menu had the input in the last frame.
    pub fn gate(&self) -> Gate {
        self.gate_in(&current_view(&self.tools, &self.session))
    }

    /// The gate while `view` is the one shown.
    fn gate_in(&self, view: &View<'_>) -> Gate {
        Gate {
            context: scene::input_context(view, self.debug_tools),
            text_field: self.shown.text_field_focused,
            menu_open: self.shown.menu_open,
        }
    }

    // -----------------------------------------------------------------
    // The replay, the bench scene and the sandbox (sections 9.3, 13.3 and
    // 13.7).
    // -----------------------------------------------------------------

    /// The game's version, which a replayed match file must have been
    /// played with (section 13.3).
    pub fn game_version(&self) -> &str {
        &self.game_version
    }

    /// `--replay FILE`: the replay of the file read, or, when it could not
    /// be read or replayed, the main menu with "That match file could not
    /// be read." (section 13.3).
    pub fn start_replay(&mut self, file: Option<protocol::MatchFile>) {
        if file.is_none() {
            self.replay_path = None;
        }
        let started = file.is_some_and(|file| self.tools.start_replay(file, false));
        if !started {
            tracing::warn!("the match file to replay could not be read");
            self.match_file_unreadable = true;
        }
    }

    /// The file `--replay` names, whose match the Feedback screen offers
    /// while it is replayed (section 10.14).
    pub fn set_replay_path(&mut self, path: PathBuf) {
        self.replay_path = Some(path);
    }

    /// `--bench-scene duel-2000`, with `--bench-camera` when `moving`: a
    /// borderless window on the primary monitor, with vertical sync and the
    /// frame-rate cap off whatever the settings say (section 9.3). Those
    /// changes are the scene's own: the settings file is not written while
    /// it runs.
    pub fn start_bench(&mut self, moving: bool) {
        if !self.tools.start_bench(moving) {
            tracing::error!("sim has no bench scenario of that name");
            return;
        }
        let display = &mut self.settings.display;
        display.mode = DisplayMode::Borderless;
        display.monitor = String::new();
        display.vsync = false;
        display.frame_cap = 0;
    }

    /// A frame's input step begins: in the bench scene, and only there, a
    /// stopwatch starts for the frame's phases (section 9.3; Q293).
    pub fn bench_frame_started(&mut self) {
        self.watch = self.tools.bench_runs().then(PhaseWatch::start);
    }

    /// The time since the last mark was `phase`'s, when the bench scene's
    /// stopwatch runs.
    pub fn bench_mark(&mut self, phase: Phase) {
        if let Some(watch) = &mut self.watch {
            watch.mark(phase);
        }
    }

    /// Hands the frame's stopwatch to the event loop, which draws and
    /// presents.
    pub fn take_bench_watch(&mut self) -> Option<PhaseWatch> {
        self.watch.take()
    }

    /// A frame of the bench scene was presented: `frame_us` from the start
    /// of its input step to the end of presenting it, in a window of
    /// `window` pixels, with the stopwatch of its phases when one ran.
    /// After 60 s the report and the exit status come back as an effect.
    pub fn bench_frame_presented(
        &mut self,
        frame_us: u32,
        window: (u32, u32),
        mut watch: Option<PhaseWatch>,
    ) {
        // A frame builds the view shown in several of its phases, so one
        // building is timed here, after the frame's time was taken.
        if let Some(watch) = &mut watch {
            watch.time_view(|| drop(black_box(current_view(&self.tools, &self.session))));
        }
        let spans = watch.map(|watch| watch.spans());
        let presented = self
            .tools
            .frame_presented(self.now_ms, frame_us, window, spans.as_ref());
        if let Some(event) = presented {
            self.tool_event(event);
        }
    }

    /// Steps 2 and 3 for the battle of a tool, timed for the debug overlay
    /// like the session's (section 13.7). While a tool's view is shown, its
    /// battle's events are the ones drawn.
    fn advance_tools(&mut self, now_ms: u64) {
        let started = Instant::now();
        let frame = self.tools.advance(now_ms);
        let took_us = micros_since(started);
        self.ticks.record(frame.ticks, took_us);
        if self.tools.is_showing() {
            self.ui_events = frame
                .events
                .iter()
                .map(|event| PresentationEvent::Battle(*event))
                .collect();
            self.battle_events = frame.events;
        }
        if let Some(event) = frame.event {
            self.tool_event(event);
        }
    }

    /// Answers what a tool did.
    fn tool_event(&mut self, event: ToolEvent) {
        match event {
            ToolEvent::ReplayLeft { .. } => self.camera_of = None,
            // Section 13.3: back to where the replay was started, with "That
            // match file could not be read."
            ToolEvent::ReplayUnreadable { from_list } => {
                self.camera_of = None;
                if from_list {
                    self.replays.message = Some(ReplaysMessage::Unreadable);
                } else {
                    self.match_file_unreadable = true;
                }
            }
            ToolEvent::BenchFinished { report, status } => {
                self.effects.push(Effect::BenchFinished { report, status });
            }
        }
    }

    // -----------------------------------------------------------------
    // Step 5: the interface, and step 1 of the frame after it.
    // -----------------------------------------------------------------

    /// Hands on what the interface's last frame returned: the commands to
    /// the session, the requests to `game` itself.
    fn carry_out_what_the_interface_asked(&mut self) {
        for command in std::mem::take(&mut self.shown.commands) {
            self.command(command);
        }
        for request in std::mem::take(&mut self.shown.requests) {
            self.request(request);
        }
    }

    /// Section 5.4, "Commands": applies the edits of the draft plan that
    /// `commands` begins with and takes them out of it. Returns whether
    /// there were any. What follows another command waits for the next
    /// frame with it, so that everything is carried out in the order asked.
    fn carry_out_edits(&mut self, commands: &mut Vec<Command>) -> bool {
        let edits = commands
            .iter()
            .take_while(|command| matches!(command, Command::Draft(_)))
            .count();
        for edit in commands.drain(..edits) {
            self.command(edit);
        }
        edits > 0
    }

    /// Runs the interface for this frame and returns its picture and what
    /// the player asked for. `first_pass` is false when the frame lays the
    /// interface out a second time: that pass is told of nothing that
    /// happened, because the first was.
    fn interface_frame(
        &mut self,
        ctx: &egui::Context,
        raw: egui::RawInput,
        began: &[Action],
        first_pass: bool,
    ) -> (egui::FullOutput, UiOutput) {
        let captured_key = self.input.take_captured();
        let events: &[PresentationEvent] = if first_pass { &self.ui_events } else { &[] };
        let view = current_view(&self.tools, &self.session);
        let match_id = match &view.place {
            Place::Match(in_match) => Some(in_match.match_id),
            _ => None,
        };
        let kept_match_file = self
            .kept_match_file
            .as_ref()
            .filter(|(kept, _)| Some(*kept) == match_id)
            .map(|(_, name)| name.as_str());
        let app = AppStatus {
            game_version: &self.game_version,
            debug_tools: self.debug_tools,
            clipboard: self.clipboard.as_deref(),
            captured_key: captured_key.as_ref(),
            monitors: &self.listed_monitors,
            exclusive_available: self.exclusive_available,
            display_confirmation_s: self
                .confirmation
                .as_ref()
                .map(|confirmation| confirmation.seconds_left(self.now_ms)),
            log_dir_custom: self.log_dir_custom,
            kept_match_file,
            match_file_unreadable: self.match_file_unreadable,
            timings: DebugTimings {
                tick_last_us: self.ticks.last_us(),
                tick_average_us: self.ticks.average_us(),
                frame_us: self.times.frame_us(),
            },
            crash_offer: self.crash_offer,
            tutorial: self.tutorial
                && match_id == Some(TUTORIAL_MATCH_ID)
                && !self.tools.is_showing(),
            camera_input: if first_pass {
                self.camera_took
            } else {
                CameraInput::default()
            },
            ask_share_matches: self.asks_to_share_matches(),
            feedback: self.feedback.status(self.feedback_service.exists()),
            replays: self.replays.status(self.tools.replay_from_list()),
        };
        let input = UiInput {
            view: &view,
            settings: &self.settings,
            camera: &self.camera,
            actions: began,
            events,
            now_ms: self.now_ms,
            app: &app,
        };
        // One pass per call: the frame decides itself when the interface is
        // laid out again. `run_pass` rather than a pass begun and ended by
        // hand, because only it counts the interface library's frames, which
        // the screens wait on (the Join panel's clipboard read, focus).
        ctx.options_mut(|options| options.max_passes = NonZeroUsize::MIN);
        // Section 10.1, "The first frame" (A180): the theme and the scale
        // are on the context before the pass begins.
        ui::Ui::prepare(ctx, &self.settings);
        let mut out = UiOutput::default();
        let picture = ctx.run_pass(raw, |ctx| out = self.ui.frame(ctx, &input));
        #[cfg(test)]
        {
            self.interface_saw = Some((self.camera, out.arena_view));
        }
        (picture, out)
    }

    /// A command of the interface goes to the session, which applies it at
    /// once or refuses it; the view told the interface beforehand, so a
    /// refusal is only a diagnostics line.
    fn command(&mut self, command: Command) {
        if self.tools.is_showing() {
            if let Some(event) = self.tools.command(&command) {
                self.tool_event(event);
            }
            return;
        }
        if let Err(refusal) = self.session.command(command) {
            tracing::debug!(?refusal, "the session refused a command");
        }
    }

    /// Section 10.17: starts the tutorial's match from the main menu: a
    /// lobby against the AI at Easy with the settings such a lobby starts
    /// with, which no frame shows, and its match under the tutorial's match
    /// ID. The settings the file remembers are neither used nor changed,
    /// and are handed to the session again for the next lobby.
    fn start_tutorial(&mut self, name: &str) {
        let at_menu = matches!(self.session.view().place, Place::Menu);
        if self.tools.is_showing() || !at_menu {
            return;
        }
        for command in tutorial::lobby_commands(name) {
            self.command(command);
        }
        self.tutor.arm();
        self.command(Command::StartMatch);
        self.tutor.disarm();
        self.command(Command::Remember(Box::new(
            ui::screens::lobby::remembered::remembered_settings(&self.settings.lobby),
        )));
        let started = matches!(
            &self.session.view().place,
            Place::Match(in_match) if in_match.match_id == TUTORIAL_MATCH_ID
        );
        if started {
            self.tutorial = true;
            // Another run of the tutorial is another match under the same
            // match ID: nothing of the last one is carried over.
            self.kept_match_file = None;
            self.camera_of = None;
        } else {
            // The session refused a step: it is not left in a lobby that
            // no screen was meant to show.
            tracing::warn!("the tutorial's match did not start");
            if matches!(self.session.view().place, Place::Lobby(_)) {
                self.command(Command::Leave);
            }
        }
    }

    /// Section 10.17, "The setting": the main menu no longer offers the
    /// tutorial.
    fn tutorial_seen(&mut self) {
        if !self.settings.interface.tutorial_seen {
            self.settings.interface.tutorial_seen = true;
            self.write_settings();
        }
    }

    /// Section 10.17, "The setting": once the tutorial's match is left, by
    /// any way, it is over and `tutorial_seen` is set.
    fn follow_tutorial(&mut self) {
        if !self.tutorial {
            return;
        }
        let in_it = matches!(
            &self.session.view().place,
            Place::Match(in_match) if in_match.match_id == TUTORIAL_MATCH_ID
        );
        if !in_it {
            self.tutorial = false;
            self.tutorial_seen();
        }
    }

    /// Carries out what a screen asked of `game`.
    pub(crate) fn request(&mut self, request: AppRequest) {
        match request {
            AppRequest::Quit => self.effects.push(Effect::Quit),
            AppRequest::CopyToClipboard(text) => self.effects.push(Effect::CopyToClipboard(text)),
            AppRequest::ReadClipboard => self.effects.push(Effect::ReadClipboard),
            AppRequest::SaveDisplayName(name) => {
                self.settings.network.display_name = name.chars().take(NAME_LIMIT).collect();
                self.write_settings();
            }
            AppRequest::RememberMatchSettings {
                against_ai,
                mode,
                settings,
            } => {
                let tables = if against_ai {
                    &mut self.settings.lobby.against_ai
                } else {
                    &mut self.settings.lobby.online
                };
                tables[mode as usize] =
                    Some(ui::screens::lobby::remembered::lobby_table(&settings));
                self.write_settings();
            }
            AppRequest::RememberAiLevel(level) => {
                self.settings.lobby.ai_level = level;
                self.write_settings();
            }
            AppRequest::StartTutorial { name } => self.start_tutorial(&name),
            AppRequest::TutorialSeen => self.tutorial_seen(),
            AppRequest::DismissNotice => self.match_file_unreadable = false,
            AppRequest::ApplySettings(staged) => self.apply_settings(*staged),
            AppRequest::KeepMatchFile => self.keep_match_file(),
            AppRequest::AnswerShareMatches { share } => self.answer_share_matches(share),
            AppRequest::KeepDisplay => self.keep_display(),
            AppRequest::RevertDisplay => self.revert_display(),
            AppRequest::CaptureKey => self.input.start_capture(),
            AppRequest::CancelKeyCapture => self.input.cancel_capture(),
            AppRequest::OpenDataFolder => match self.log.data_folder() {
                Some(folder) => self.effects.push(Effect::OpenFolder(folder)),
                None => tracing::warn!("there is no data folder to open"),
            },
            AppRequest::OpenFeedback { after_crash } => self.open_feedback(after_crash),
            AppRequest::SaveFeedback(answers) => self.save_feedback(*answers, false),
            AppRequest::SendFeedback(answers) => self.save_feedback(*answers, true),
            AppRequest::SendFeedbackAgain => self.send_feedback_again(),
            AppRequest::SendFeedbackOnGitHub => {
                if let Some(saved) = self.feedback.saved() {
                    let address = feedback::issue_address(&saved.file, &saved.name);
                    self.feedback.browser_failed = false;
                    self.effects.push(Effect::OpenBrowser(address));
                }
            }
            AppRequest::ShowFeedbackFile => {
                if let Some(saved) = self.feedback.saved() {
                    self.effects.push(Effect::ShowFile(saved.path.clone()));
                }
            }
            AppRequest::ListReplays => {
                self.replays.message = None;
                self.read_replays(None);
            }
            AppRequest::WatchReplay { name, place } => self.watch_listed(&name, &place),
            AppRequest::SaveReplay { name } => {
                self.replays.message = None;
                self.read_replays(Some(name));
            }
            AppRequest::Debug(request) => self.tools.request(&request),
        }
    }

    // -----------------------------------------------------------------
    // The Replays screen (section 10.16).
    // -----------------------------------------------------------------

    /// Hands the worker a reading of the match files, after the Save of
    /// `save` when it is given.
    fn read_replays(&mut self, save: Option<String>) {
        let job = replays::Job {
            game_version: self.game_version.clone(),
            save,
        };
        if self.worker.read_replays(job) {
            self.replays.reading();
        } else {
            self.replays.nothing_read();
        }
    }

    /// The worker's readings of the match files, when it has any.
    fn take_replays(&mut self) {
        while let Some(read) = self.worker.take_replays() {
            self.replays.read(read);
        }
    }

    /// Watch: the replay of a listed file, which returns to the Replays
    /// screen. A file that was moved or changed since the list was read
    /// gives "That match file could not be read." and the list is read
    /// again.
    fn watch_listed(&mut self, name: &str, place: &ReplayPlace) {
        self.replays.message = None;
        let path = self
            .log
            .folders()
            .and_then(|folders| replays::path_of(&folders, name, place));
        let file = path
            .as_deref()
            .and_then(|path| crate::tools::load(path, &self.game_version));
        let started = file.is_some_and(|file| self.tools.start_replay(file, true));
        if started {
            self.replay_path = path;
        } else {
            tracing::warn!("the match file to watch could not be read");
            self.replays.message = Some(ReplaysMessage::Unreadable);
            self.read_replays(None);
        }
    }

    // -----------------------------------------------------------------
    // The Feedback screen (sections 10.14 and 13.10).
    // -----------------------------------------------------------------

    /// The Feedback screen opened: the files it offers are gathered, for
    /// the match it was opened in (the replayed file in a replay), for the
    /// newest recent match from outside a match, or for the run that did
    /// not close from the crash offer. The last save is forgotten.
    fn open_feedback(&mut self, after_crash: bool) {
        let view = current_view(&self.tools, &self.session);
        let replay = self
            .replay_path
            .clone()
            .filter(|_| self.tools.replay_runs());
        // A match screen of the session, or the replay; the Sandbox and the
        // bench scene are no match of the player's.
        let in_match = match &view.place {
            Place::Match(in_match) if !self.tools.is_showing() || replay.is_some() => {
                Some((in_match.match_id, in_match.state.round))
            }
            _ => None,
        };
        let (scope, round) = match in_match {
            _ if after_crash => (
                OfferScope::AfterCrash {
                    started: self.unclean_started.clone(),
                },
                None,
            ),
            Some((match_id, round)) => (
                OfferScope::Match {
                    match_id,
                    file: replay,
                },
                (round > 0).then_some(round),
            ),
            None => (OfferScope::Recent, None),
        };
        let offer = self.log.folders().map_or_else(Offer::default, |folders| {
            gamelog::feedback::offer(&folders, &self.log.instance(), &scope, SystemTime::now())
        });
        self.feedback = Form::opened(offer, round, after_crash);
        // The match on screen, even when its folder could not be read.
        if !after_crash && let Some((match_id, _)) = in_match {
            self.feedback.match_id = Some(match_id);
        }
    }

    /// Send and "Save only": the answers, with what only `game` knows, go
    /// to the worker, which gathers the ticked files and writes the file,
    /// and with `send` then uploads it (R18.15). A build with no service
    /// address only saves (R18.16).
    fn save_feedback(&mut self, answers: FeedbackAnswers, send: bool) {
        if self.feedback.is_working() {
            return;
        }
        let request = FeedbackRequest {
            game_version: self.game_version.clone(),
            os: this_os(),
            graphics_backend: self.graphics_backend,
            instance: self.log.instance(),
            form: answers.form,
            kind: answers.kind,
            severity: answers.severity,
            screen: answers.screen,
            repeats: answers.repeats,
            ratings: answers.ratings,
            match_id: self
                .feedback
                .match_id
                .filter(|_| !self.feedback.after_crash),
            round: self.feedback.round.filter(|_| !self.feedback.after_crash),
            after_crash: self.feedback.after_crash,
            details: answers.details,
            wanted: answers.wanted,
            enjoyed: answers.enjoyed,
            frustrated: answers.frustrated,
            too_strong: answers.too_strong,
            too_weak: answers.too_weak,
            settings: answers
                .settings
                .then(|| feedback::settings_table(&self.settings)),
            files: self.feedback.chosen(&answers.attach),
        };
        let sending = self.sending().filter(|_| send);
        self.feedback.save = if sending.is_some() {
            Save::Sending
        } else {
            Save::Saving
        };
        self.feedback.browser_failed = false;
        self.worker.save_feedback(request, sending);
    }

    /// "Try again": the file that was not sent goes to the worker again.
    fn send_feedback_again(&mut self) {
        let Some(sending) = self.sending() else {
            return;
        };
        if let Save::NotSent(saved) = &self.feedback.save {
            self.worker.send_feedback((**saved).clone(), sending);
            self.feedback.save = Save::Sending;
            self.feedback.browser_failed = false;
        }
    }

    /// Where an upload goes, when the build has a service address.
    fn sending(&self) -> Option<Sending> {
        self.feedback_service.exists().then(|| Sending {
            service: self.feedback_service.clone(),
            game_version: self.game_version.clone(),
        })
    }

    /// Points Send at another service: a test's own server (R18.15).
    #[cfg(test)]
    pub fn set_feedback_service(&mut self, service: Service) {
        self.feedback_service = service;
    }

    /// The worker's answer to a save or an upload, when it has one.
    fn take_feedback_outcome(&mut self) {
        if let Some(done) = self.worker.take_feedback() {
            self.feedback.take(done);
        }
    }

    /// Section 10.8, "Save match file": keeps the file of the match on
    /// screen, and remembers its name for the Game over screen.
    fn keep_match_file(&mut self) {
        let match_id = match &self.session.view().place {
            Place::Match(in_match) => in_match.match_id,
            _ => return,
        };
        if let Some(name) = self.log.keep_match_file(match_id) {
            self.kept_match_file = Some((match_id, name));
        }
    }

    // -----------------------------------------------------------------
    // Sharing finished matches (section 22).
    // -----------------------------------------------------------------

    /// R22.3: a match file was written. One that can be sent is sent when
    /// the player shares their matches; never the tutorial's match, and
    /// nothing while the debug tools are on.
    ///
    /// R22.4: the copy keeps the names of the seats in the slots `named`,
    /// the people who share, this player among them (R22.12), as the
    /// session's match said them with the file.
    fn share_match_file(&mut self, file: &protocol::MatchFile, named: &[u8]) {
        let may = !self.debug_tools && file.match_id != TUTORIAL_MATCH_ID;
        let to = self.sending();
        self.sharing.match_file_written(
            file,
            named,
            may,
            &self.settings.network,
            to.as_ref(),
            &self.log,
        );
    }

    /// R22.2: whether the main menu shows its prompt: the player has not
    /// answered and shares nothing, and this run could send a match: the
    /// build has a service and the debug tools are off.
    fn asks_to_share_matches(&self) -> bool {
        let network = &self.settings.network;
        !network.share_asked
            && !network.share_matches
            && !self.debug_tools
            && self.feedback_service.exists()
    }

    /// R22.2: the answer to the main menu's prompt. "Share matches" turns
    /// both keys on, "No thanks" turns `share_asked` on, and the settings
    /// file is written at once. An answer when nothing was asked changes
    /// nothing.
    fn answer_share_matches(&mut self, share: bool) {
        if !self.asks_to_share_matches() {
            return;
        }
        self.settings.network.share_asked = true;
        self.settings.network.share_matches = share;
        self.tell_session_of_sharing();
        self.write_settings();
    }

    /// R22.12: the player's choice on Share matches changed: the session is
    /// told, which holds it for the next lobby and says it to the other
    /// players' games of the lobby or match it is in.
    fn tell_session_of_sharing(&mut self) {
        let shares = self.settings.network.share_matches;
        let _never_refused = self.session.command(Command::SetShares(shares));
    }

    /// Waits for a match upload that is on its way to end.
    #[cfg(test)]
    pub fn wait_for_match_upload(&mut self) {
        self.sharing.wait();
    }

    // -----------------------------------------------------------------
    // Settings and display modes (section 10.9).
    // -----------------------------------------------------------------

    /// Apply: every staged change takes effect and the file is written.
    /// When Mode, Monitor or Resolution changed, "Keep these settings?"
    /// starts its countdown, and those three are written only on Keep.
    fn apply_settings(&mut self, staged: Settings) {
        self.remember_window_size();
        let before = DisplayChoice::of(&self.settings.display);
        let mut staged = staged;
        // Not on the Settings screen (section 12.11): what was staged
        // before the tutorial was seen does not bring its offer back.
        staged.interface.tutorial_seen |= self.settings.interface.tutorial_seen;
        // Nor is `share_asked` (R22.1): nothing sets it back, and a choice
        // made on the Settings screen is an answer to the prompt.
        let chose_sharing = staged.network.share_matches != self.settings.network.share_matches;
        staged.network.share_asked |= self.settings.network.share_asked || chose_sharing;
        let applied = apply_staged(&self.settings, staged);
        self.settings = applied.settings;
        if chose_sharing {
            self.tell_session_of_sharing();
        }
        // What the player applied is what the file holds from now on.
        self.file_bindings = None;
        self.log.set_levels(levels_of(&self.settings.logging));
        if applied.display_changed {
            let monitor_changed = before.monitor != self.settings.display.monitor;
            self.set_display(monitor_changed, DisplayOutcome::Applied);
            // An Apply while an answer is still awaited goes back, on
            // Revert, to what the file holds: the choice before the first.
            let previous = self
                .confirmation
                .take()
                .map_or(before, |confirmation| confirmation.previous);
            self.confirmation = Some(Confirmation::start(self.now_ms, previous));
        }
        self.write_settings();
    }

    /// Keep: the three display values are written.
    fn keep_display(&mut self) {
        if self.confirmation.take().is_some() {
            self.write_settings();
            self.log_display(DisplayOutcome::Kept);
        }
    }

    /// Revert, Escape, or no answer: back to the display from before the
    /// Apply. The other changes of that Apply stay.
    fn revert_display(&mut self) {
        let Some(confirmation) = self.confirmation.take() else {
            return;
        };
        let monitor_changed = confirmation.previous.monitor != self.settings.display.monitor;
        confirmation.previous.put_into(&mut self.settings.display);
        self.set_display(monitor_changed, DisplayOutcome::Reverted);
    }

    fn revert_display_when_time_is_up(&mut self) {
        let time_is_up = self
            .confirmation
            .as_ref()
            .is_some_and(|confirmation| confirmation.expired(self.now_ms));
        if time_is_up {
            self.revert_display();
        }
    }

    /// `display.toggle_fullscreen`: between windowed and borderless (from
    /// exclusive, to windowed) at once, with no dialog, and the mode is
    /// saved. While "Keep these settings?" awaits its answer the display is
    /// that dialog's, and the key does nothing.
    fn toggle_fullscreen(&mut self) {
        if self.confirmation.is_some() {
            return;
        }
        self.settings.display.mode = toggled_mode(self.plan.mode);
        self.set_display(false, DisplayOutcome::Applied);
        self.write_settings();
    }

    /// Puts the display settings in effect into effect.
    fn set_display(&mut self, centre: bool, outcome: DisplayOutcome) {
        self.plan = self.resolved_display();
        self.effects.push(Effect::SetDisplay {
            plan: self.plan,
            centre,
        });
        self.log_display(outcome);
    }

    /// Writes `display_changed` for the display in effect.
    fn log_display(&self, outcome: DisplayOutcome) {
        let (width, height) = self.plan.size(&self.monitors);
        self.log.event(app_event(EventKind::DisplayChanged {
            mode: match self.plan.mode {
                DisplayMode::Windowed => DisplayModeName::Windowed,
                DisplayMode::Borderless => DisplayModeName::Borderless,
                DisplayMode::Exclusive => DisplayModeName::Exclusive,
            },
            width,
            height,
            outcome,
        }));
    }

    /// The window's size in windowed mode is remembered by itself: it
    /// follows the window.
    fn remember_window_size(&mut self) {
        let window = self.window;
        let windowed = self.plan.mode == DisplayMode::Windowed && !window.fullscreen;
        if windowed && window.width >= 1.0 && window.height >= 1.0 {
            // A window's size in pixels is far inside a u32.
            self.settings.display.window_width = window.width.round() as u32;
            self.settings.display.window_height = window.height.round() as u32;
        }
    }

    /// Writes the settings file: the settings in effect, with Mode, Monitor
    /// and Resolution as before while "Keep these settings?" awaits its
    /// answer, and with the key bindings as the file held them where only
    /// the start changed them (Q75).
    fn write_settings(&self) {
        // The bench scene overrides the display settings for itself
        // (section 9.3): the player's file is left as it is.
        if self.tools.bench_runs() {
            return;
        }
        let awaiting = self
            .confirmation
            .as_ref()
            .map(|confirmation| &confirmation.previous);
        let mut on_file = file_settings(&self.settings, awaiting);
        if let Some(bindings) = &self.file_bindings {
            on_file.controls.bindings.clone_from(bindings);
        }
        save_settings(&on_file, self.settings_path.as_deref());
    }

    // -----------------------------------------------------------------
    // Step 2: what the update returned.
    // -----------------------------------------------------------------

    /// Hands on what an update returned: game events and match files to the
    /// log, a request for a mismatch report to the worker thread, transport
    /// requests to the transport, and the presentation events to the
    /// interface's next frame, the renderer and the camera.
    fn route(&mut self, output: Output) {
        for (index, file) in output.match_files.iter().enumerate() {
            // A file that comes with no seats keeps no person's name.
            let named = output
                .shared_names
                .get(index)
                .map_or(&[][..], Vec::as_slice);
            self.share_match_file(file, named);
        }
        hand_to_log(self.log.as_ref(), output.game_events, output.match_files);
        for request in output.report_requests {
            self.worker.request(request);
        }
        // The relay setting in effect now is the one a new session uses
        // (section 10.9).
        self.online
            .carry_out(output.transport, &self.settings.network.relay);
        if output
            .presentation
            .contains(&PresentationEvent::MatchStarted)
        {
            // Section 10.12, "Start": the camera is placed again.
            self.camera_of = None;
        }
        self.battle_events = output
            .presentation
            .iter()
            .filter_map(|event| match event {
                PresentationEvent::Battle(event) => Some(*event),
                PresentationEvent::MatchStarted => None,
            })
            .collect();
        self.ui_events = output.presentation;
    }

    // -----------------------------------------------------------------
    // Step 4: the camera.
    // -----------------------------------------------------------------

    /// Advances the camera by the real time since the last frame. Its
    /// input was made over the last frame's picture: the arena view, the
    /// interface's part of the input, and whether a menu or a text field
    /// has the input are that frame's. A camera that has not started for
    /// this match stays as it is: [`Core::start_camera`] places it.
    fn advance_camera(&mut self, began: &[Action], dt_s: f32) {
        let view = current_view(&self.tools, &self.session);
        let gate = self.gate_in(&view);
        let game_input = self.input.camera_input(gate, began);
        let from_interface = std::mem::take(&mut self.shown.camera);
        self.camera_took = CameraInput::default();
        let Place::Match(in_match) = &view.place else {
            self.camera_of = None;
            return;
        };
        if self.camera_of != Some(in_match.match_id) {
            return;
        }
        let Some(scene) = scene::match_camera_scene(in_match, self.shown.board_in_view) else {
            return;
        };
        let mut input = if gate.menu_open || gate.text_field {
            CameraInput::default()
        } else {
            scene::merged_camera_input(from_interface, game_input)
        };
        // Section 16.8: another board's tab turns the camera to that
        // board's starting direction, keeping its focus and zoom.
        input.reset_rotation |= std::mem::take(&mut self.camera_board.turn_to_start);
        let frame = CameraFrame {
            scene,
            view: self.shown.arena_view,
            window_width: self.window.width,
            window_height: self.window.height,
            settings: scene::camera_settings(&self.settings),
            dt: dt_s,
        };
        self.camera.update(&input, &frame);
        self.camera_took = input;
        if let Some(bench) = self
            .tools
            .bench_camera(self.now_ms, &scene, self.shown.arena_view)
        {
            self.camera = bench;
        }
    }

    /// Section 10.12, "When a match starts": a match's camera starts in the
    /// first arena view the match shows, because the zone fit is a height
    /// of that view; it is not placed again between rounds. Returns whether
    /// the camera started now.
    fn start_camera(&mut self, arena: ViewRect) -> bool {
        let view = current_view(&self.tools, &self.session);
        let Place::Match(in_match) = &view.place else {
            return false;
        };
        if self.camera_of == Some(in_match.match_id) || arena.width <= 0.0 || arena.height <= 0.0 {
            return false;
        }
        let Some(scene) = scene::camera_scene(in_match.state.layout, in_match.local_slot) else {
            return false;
        };
        self.camera = self
            .tools
            .bench_camera(self.now_ms, &scene, arena)
            .unwrap_or_else(|| {
                // Section 16.8 (Q323): a free-for-all starts on the
                // player's side of the field.
                if scene::has_side_view(in_match.state.layout) {
                    Camera::start_on_side(&scene, arena)
                } else {
                    Camera::start(&scene, arena)
                }
            });
        self.camera_of = Some(in_match.match_id);
        self.camera_board = CameraBoard::default();
        self.camera_fighting = Some(false);
        true
    }

    /// The camera follows the screen the match shows, after the interface
    /// has said which board that is: one step for every mode, from what
    /// [`scene::camera_follows`] says of the frame.
    ///
    /// Section 16.8: the camera follows the board a round robin's Battle and
    /// Result screens show. Between the Build screen and the player's own
    /// board, when they are in board seat 1 and so turned (R16.6), the
    /// camera turns a half turn about the arena's centre at once, and the
    /// picture stays as it was. Another board's tab keeps the focus and zoom
    /// and turns the camera to that board's starting direction in the next
    /// camera step.
    ///
    /// Section 16.8 (Q323): a free-for-all's camera follows the phases:
    /// each Battle screen starts by easing to the whole field, as
    /// `camera.recentre` does, and each Build screen after it eases back to
    /// the side view. Between those moments the camera is the player's.
    fn follow_screen(&mut self) {
        let view = current_view(&self.tools, &self.session);
        let Place::Match(in_match) = &view.place else {
            return;
        };
        if self.camera_of != Some(in_match.match_id) {
            return;
        }
        let follows = scene::camera_follows(in_match, self.shown.board_in_view);
        let planning = scene::camera_scene(in_match.state.layout, in_match.local_slot);

        let followed = &mut self.camera_board;
        if follows.turned != followed.turned {
            let switched = follows.board.is_some()
                && followed.board.is_some()
                && follows.board != followed.board;
            if switched {
                followed.turn_to_start = true;
            } else if let Some(scene) = &planning {
                scene::half_turn_camera(&mut self.camera, scene);
            }
            followed.turned = follows.turned;
        }
        followed.board = follows.board;

        let Some(fighting) = follows.fighting else {
            return;
        };
        if self.camera_fighting == Some(fighting) {
            return;
        }
        self.camera_fighting = Some(fighting);
        let arena = self.shown.arena_view;
        let Some(scene) = planning else {
            return;
        };
        if fighting {
            self.camera.recentre(&scene, arena);
        } else {
            self.camera.show_side(&scene, arena);
        }
    }
}
