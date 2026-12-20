//! The graphics device and surface, and the frame that is drawn into
//! (SPECS.md section 5.1).
//!
//! This crate is the only one that depends on the graphics library. `game`
//! paints the interface into the same frame with the library's types, which
//! the interface's own painter re-exports, so they are part of this
//! interface: the device, the queue, the surface format, and the encoder and
//! target of a [`Frame`].
//!
//! Section 2.3: "Graphics through Direct3D 12 or Vulkan, with OpenGL as the
//! library's fallback." The renderer asks for an adapter among the primary
//! backends first and among OpenGL's only when none is found. The
//! environment variable `WGPU_BACKEND` (for example `gl`) replaces that
//! order with the backends it names, so the fallback can be tried on a
//! machine that has the primary ones.
//!
//! Among a backend's adapters the renderer asks for the high-performance one
//! (a discrete graphics card over an integrated one). The library's
//! environment variable `WGPU_POWER_PREF` (`low`, `high` or `none`) replaces
//! that preference, so the frame budgets of section 9.1 can be measured on
//! the integrated graphics of a machine that has both.
//!
//! The renderer never has more than two frames submitted that the device has
//! not finished ([`FRAMES_IN_FLIGHT`]): before it submits a frame it waits
//! for the one from two frames earlier.

mod window;

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use self::window::SharedWindow;
use crate::look::{Rgb, world_colours};

/// The size of the window's drawable area, in physical pixels.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SurfaceSize {
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

/// Why the renderer cannot draw.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RendererError {
    /// The system offers no graphics adapter that can draw to the window.
    NoAdapter,
    /// The adapter did not give a device.
    NoDevice,
    /// The surface could not be created or configured for the window.
    Surface,
    /// The graphics device ran out of memory.
    OutOfMemory,
}

impl fmt::Display for RendererError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RendererError::NoAdapter => "no graphics adapter can draw to the window",
            RendererError::NoDevice => "the graphics adapter gave no device, or lost it",
            RendererError::Surface => "the window's surface could not be created or configured",
            RendererError::OutOfMemory => "the graphics device ran out of memory",
        })
    }
}

impl std::error::Error for RendererError {}

/// The graphics device and the surface of one window.
pub struct Renderer {
    /// The window, kept so that a lost surface can be created again; `None`
    /// for a target that can be used only once.
    window: Option<SharedWindow>,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    /// The arena ground in the surface's format.
    clear: wgpu::Color,
    /// The largest side the device allows a surface.
    max_side: u32,
    /// The latest size, which may have a zero side.
    size: SurfaceSize,
    vsync: bool,
    /// The surface must be configured before its next texture is taken: the
    /// size or vertical sync changed, or the last texture was suboptimal.
    stale: bool,
    faults: Arc<Faults>,
    /// The adapter the device is on, as [`Renderer::adapter_summary`] gives
    /// it.
    adapter: String,
    /// The frames submitted that the device may not have finished.
    in_flight: InFlight<wgpu::SubmissionIndex>,
}

/// How many submitted frames the device may still be working on when
/// another is submitted.
const FRAMES_IN_FLIGHT: usize = 2;

/// The longest [`Renderer::present`] waits for the device to finish an
/// earlier frame; after it the frame is submitted all the same.
const FRAME_WAIT: Duration = Duration::from_secs(1);

/// The frames that were submitted and that the device may not have finished,
/// oldest first, never more than a limit.
///
/// Nothing else bounds how far the program runs ahead of the device: with
/// vertical sync off it can submit frames faster than they are drawn. On
/// some OpenGL drivers the memory of each frame's uploads is freed only when
/// the device has finished the frame, so the memory in use grows with the
/// number of frames waiting. The renderer therefore waits for the oldest
/// frame before it submits one more than the limit.
#[derive(Debug)]
struct InFlight<T> {
    limit: usize,
    submitted: VecDeque<T>,
}

impl<T> InFlight<T> {
    /// No frame submitted yet; at most `limit` in flight, and at least one.
    fn new(limit: usize) -> InFlight<T> {
        let limit = limit.max(1);
        InFlight {
            limit,
            submitted: VecDeque::with_capacity(limit),
        }
    }

    /// Called before a frame is submitted: the frame that must be finished
    /// first, so that the new one is not one more than the limit, or `None`
    /// when there is room. The frame returned is no longer counted.
    fn make_room(&mut self) -> Option<T> {
        if self.submitted.len() < self.limit {
            return None;
        }
        self.submitted.pop_front()
    }

    /// A frame was submitted. Returns the frame to wait for when this one is
    /// one more than the limit, which does not happen after
    /// [`InFlight::make_room`].
    fn push(&mut self, frame: T) -> Option<T> {
        let oldest = self.make_room();
        self.submitted.push_back(frame);
        oldest
    }

    /// How many frames are counted as in flight.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.submitted.len()
    }
}

/// What the graphics library reports from its own threads.
#[derive(Default)]
struct Faults {
    out_of_memory: AtomicBool,
    device_lost: AtomicBool,
}

/// One frame being drawn: first the world ([`crate::WorldPainter::draw`]),
/// then the interface on top, then [`Renderer::present`] (section 5.4, step
/// 5).
pub struct Frame {
    /// The encoder every pass of the frame is recorded into.
    pub encoder: wgpu::CommandEncoder,
    /// The view of the surface's texture that every pass draws to.
    pub target: wgpu::TextureView,
    /// The surface's texture, kept until the frame is presented.
    pub(crate) surface: wgpu::SurfaceTexture,
}

impl Frame {
    /// The frame's (width, height) in physical pixels: the size of the
    /// texture it is drawn to. Everything in the frame is drawn at this
    /// size and not at the window's: the two differ when the window is
    /// larger than the device's largest texture, and when the window
    /// changes size after [`Renderer::resize`] was last told of it. A
    /// pass that reaches outside its target is an error of the graphics
    /// library.
    pub fn size(&self) -> [u32; 2] {
        let texture = self.target.texture();
        [texture.width(), texture.height()]
    }
}

impl Renderer {
    /// Creates the graphics device and the surface for the window `game`
    /// hands over, at `size`, with vertical sync on or off (section 12.11).
    /// It waits for the graphics library, so `game` blocks on it once at
    /// start.
    pub async fn new(
        window: impl Into<wgpu::SurfaceTarget<'static>>,
        size: SurfaceSize,
        vsync: bool,
    ) -> Result<Renderer, RendererError> {
        let attempts = backend_attempts(wgpu::Backends::from_env());
        let (window, instance, surface, adapter) = match window.into() {
            wgpu::SurfaceTarget::DisplayAndWindow(handles) => {
                let window = SharedWindow::new(handles);
                let (instance, surface, adapter) = open_shared(&window, &attempts).await?;
                (Some(window), instance, surface, adapter)
            }
            // A target without a display handle can make one surface only, so
            // every backend is offered at once and the library chooses.
            other => {
                let backends = attempts
                    .iter()
                    .fold(wgpu::Backends::empty(), |all, b| all | *b);
                let instance = make_instance(backends, None);
                let surface = instance.create_surface(other).map_err(|error| {
                    tracing::error!(%error, "cannot create the window's surface");
                    RendererError::Surface
                })?;
                let adapter = find_adapter(&instance, &surface).await?;
                (None, instance, surface, adapter)
            }
        };

        let info = adapter.get_info();
        tracing::info!(
            adapter = %info.name,
            device_type = ?info.device_type,
            backend = %info.backend,
            driver = %info.driver,
            "graphics adapter chosen"
        );
        let descriptor = wgpu::DeviceDescriptor {
            label: Some("renderer"),
            required_limits: device_limits(adapter.limits()),
            ..Default::default()
        };
        let (device, queue) = adapter.request_device(&descriptor).await.map_err(|error| {
            tracing::error!(%error, "the graphics adapter gave no device");
            RendererError::NoDevice
        })?;

        let faults = Arc::new(Faults::default());
        watch_faults(&device, &faults);

        let capabilities = surface.get_capabilities(&adapter);
        let format = choose_format(&capabilities.formats).ok_or_else(|| {
            tracing::error!("the window's surface offers no format to this adapter");
            RendererError::Surface
        })?;
        Ok(Renderer {
            window,
            instance,
            surface,
            max_side: device.limits().max_texture_dimension_2d,
            device,
            queue,
            format,
            clear: clear_colour(world_colours().ground, format),
            size,
            vsync,
            stale: true,
            faults,
            adapter: adapter_summary(&info.name, info.device_type, info.backend),
            in_flight: InFlight::new(FRAMES_IN_FLIGHT),
        })
    }

    /// The window's drawable area changed size, or the display mode changed
    /// (section 10.9): the surface is configured again. A size with a zero
    /// side (a minimised window) is remembered and nothing is drawn until
    /// it changes.
    ///
    /// The surface is configured at the start of the next frame, so this may
    /// be called while a frame is being drawn. The same size again does
    /// nothing, so it may be called in every frame.
    pub fn resize(&mut self, size: SurfaceSize) {
        if size != self.size {
            self.size = size;
            self.stale = true;
        }
    }

    /// Applies the Vertical sync setting (section 12.11), from the next
    /// frame.
    pub fn set_vsync(&mut self, vsync: bool) {
        if vsync != self.vsync {
            self.vsync = vsync;
            self.stale = true;
        }
    }

    /// Starts a frame: takes the surface's next texture and clears it to the
    /// arena ground colour. `Ok(None)` when there is nothing to draw to this
    /// time (the window is minimised, or the surface was lost and has been
    /// configured again): the caller skips the frame.
    pub fn begin_frame(&mut self) -> Result<Option<Frame>, RendererError> {
        if self.faults.device_lost.load(Ordering::Relaxed) {
            return Err(RendererError::NoDevice);
        }
        if self.faults.out_of_memory.load(Ordering::Relaxed) {
            return Err(RendererError::OutOfMemory);
        }
        // Before this frame uploads anything: so the uploads of at most
        // two frames, this one included, are alive at once.
        if let Some(earlier) = self.in_flight.make_room() {
            self.wait_for(earlier);
        }
        let Some(config) = configuration(self.size, self.format, self.vsync, self.max_side) else {
            return Ok(None);
        };
        if self.stale {
            self.surface.configure(&self.device, &config);
            self.stale = false;
        }
        let texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                self.stale = true;
                texture
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(None);
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &config);
                return Ok(None);
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.recreate_surface()?;
                self.surface.configure(&self.device, &config);
                return Ok(None);
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                tracing::error!("the window's surface gave no texture: a validation error");
                return Err(RendererError::Surface);
            }
        };

        let target = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        // The pass does nothing but clear; it ends when it is dropped.
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear to the arena ground"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(self.clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        Ok(Some(Frame {
            encoder,
            target,
            surface: texture,
        }))
    }

    /// Ends a frame: submits what was recorded and presents the texture.
    /// [`Renderer::begin_frame`] waited first until the device had finished
    /// the frame from two frames earlier ([`FRAMES_IN_FLIGHT`]), before this
    /// frame uploaded anything, so the program does not run further ahead
    /// of the device than that. A wait that fails or takes longer than a
    /// second is logged, and the frame goes on anyway.
    pub fn present(&mut self, frame: Frame) {
        let Frame {
            encoder, surface, ..
        } = frame;
        let submitted = self.queue.submit([encoder.finish()]);
        if let Some(earlier) = self.in_flight.push(submitted) {
            self.wait_for(earlier);
        }
        self.queue.present(surface);
    }

    /// Waits until the device has finished the submission `earlier`, for
    /// [`FRAME_WAIT`] at most.
    fn wait_for(&self, earlier: wgpu::SubmissionIndex) {
        let wait = wgpu::PollType::Wait {
            submission_index: Some(earlier),
            timeout: Some(FRAME_WAIT),
        };
        match self.device.poll(wait) {
            // A submission that failed has no index to wait for; the
            // library's own error for it is logged already.
            Ok(_) | Err(wgpu::PollError::WrongSubmissionIndex(..)) => {}
            Err(error) => {
                tracing::warn!(%error, "the graphics device did not finish an earlier frame");
            }
        }
    }

    /// The graphics device, for the interface's painter.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The device's queue, for the interface's painter.
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// The format of the surface's texture, for the interface's painter.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// The adapter the device is on, as `name (device type, backend)`: for
    /// example `Intel(R) UHD Graphics (IntegratedGpu, Vulkan)`. It says
    /// which graphics hardware a measurement was taken on.
    pub fn adapter_summary(&self) -> String {
        self.adapter.clone()
    }

    /// The surface was lost: it is made again for the same window, on the
    /// same instance and device.
    fn recreate_surface(&mut self) -> Result<(), RendererError> {
        let Some(window) = &self.window else {
            tracing::error!("the window's surface was lost and cannot be made again");
            return Err(RendererError::Surface);
        };
        self.surface = self
            .instance
            .create_surface(window.clone())
            .map_err(|error| {
                tracing::error!(%error, "cannot make the lost surface again");
                RendererError::Surface
            })?;
        tracing::warn!("the window's surface was lost and has been made again");
        Ok(())
    }
}

/// Section 2.3: the primary backends (Direct3D 12, Vulkan), then OpenGL;
/// or only what `WGPU_BACKEND` names.
fn backend_attempts(from_env: Option<wgpu::Backends>) -> Vec<wgpu::Backends> {
    match from_env {
        Some(backends) => vec![backends],
        None => vec![wgpu::Backends::PRIMARY, wgpu::Backends::GL],
    }
}

/// An instance for `backends`, told the window's display when there is one
/// (OpenGL needs it under Wayland).
fn make_instance(backends: wgpu::Backends, display: Option<SharedWindow>) -> wgpu::Instance {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    descriptor.backends = backends;
    if let Some(display) = display {
        descriptor = descriptor.with_display_handle(Box::new(display));
    }
    wgpu::Instance::new(descriptor)
}

/// The first set of backends, in order, that gives an adapter for the window:
/// its instance, the window's surface on it, and the adapter.
async fn open_shared(
    window: &SharedWindow,
    attempts: &[wgpu::Backends],
) -> Result<(wgpu::Instance, wgpu::Surface<'static>, wgpu::Adapter), RendererError> {
    let mut failure = RendererError::NoAdapter;
    for &backends in attempts {
        let instance = make_instance(backends, Some(window.clone()));
        let surface = match instance.create_surface(window.clone()) {
            Ok(surface) => surface,
            Err(error) => {
                tracing::warn!(?backends, %error, "cannot create the window's surface");
                failure = RendererError::Surface;
                continue;
            }
        };
        match find_adapter(&instance, &surface).await {
            Ok(adapter) => return Ok((instance, surface, adapter)),
            Err(error) => failure = error,
        }
    }
    Err(failure)
}

/// The adapter that is asked for among a backend's: the high-performance
/// one, as suits a game (a discrete graphics card over an integrated one);
/// or what `WGPU_POWER_PREF` names.
fn power_preference(from_env: Option<wgpu::PowerPreference>) -> wgpu::PowerPreference {
    from_env.unwrap_or(wgpu::PowerPreference::HighPerformance)
}

/// An adapter as `name (device type, backend)`.
fn adapter_summary(name: &str, device_type: wgpu::DeviceType, backend: wgpu::Backend) -> String {
    format!("{name} ({device_type:?}, {backend:?})")
}

/// The adapter of the preferred kind ([`power_preference`]) that can present
/// to `surface`.
async fn find_adapter(
    instance: &wgpu::Instance,
    surface: &wgpu::Surface<'_>,
) -> Result<wgpu::Adapter, RendererError> {
    let options = wgpu::RequestAdapterOptions {
        power_preference: power_preference(wgpu::PowerPreference::from_env()),
        compatible_surface: Some(surface),
        ..Default::default()
    };
    instance.request_adapter(&options).await.map_err(|error| {
        tracing::warn!(%error, "no graphics adapter found");
        RendererError::NoAdapter
    })
}

/// The limits the device is asked for: the lowest that every backend offers,
/// OpenGL's included, so what is drawn on one backend is drawn on the
/// fallback too; but the adapter's texture sizes, so the surface can be as
/// large as the screen, and its buffer alignments.
fn device_limits(adapter: wgpu::Limits) -> wgpu::Limits {
    wgpu::Limits::downlevel_webgl2_defaults()
        .using_resolution(adapter.clone())
        .using_alignment(adapter)
}

/// Errors that the library reports outside a call: running out of memory and
/// losing the device end the frames; any other error is logged, and in a
/// debug build it stops the program as the library would.
fn watch_faults(device: &wgpu::Device, faults: &Arc<Faults>) {
    let on_error = Arc::clone(faults);
    device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
        if let wgpu::Error::OutOfMemory { .. } = error {
            on_error.out_of_memory.store(true, Ordering::Relaxed);
            tracing::error!("the graphics device ran out of memory");
        } else {
            tracing::error!(%error, "graphics error");
            if cfg!(debug_assertions) {
                panic!("graphics error: {error}");
            }
        }
    }));
    let on_lost = Arc::clone(faults);
    device.set_device_lost_callback(move |reason, message| {
        if reason != wgpu::DeviceLostReason::Destroyed {
            tracing::error!(?reason, %message, "the graphics device was lost");
            on_lost.device_lost.store(true, Ordering::Relaxed);
        }
    });
}

/// The surface's format: one the interface library paints into as it
/// prefers (8 bits a channel, not sRGB-encoded), else the surface's first.
fn choose_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    formats
        .iter()
        .copied()
        .find(|format| {
            matches!(
                format,
                wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
            )
        })
        .or_else(|| formats.first().copied())
}

/// The configuration for `size`, or `None` when a side is zero. A side
/// larger than the device allows is cut to the largest it does.
fn configuration(
    size: SurfaceSize,
    format: wgpu::TextureFormat,
    vsync: bool,
    max_side: u32,
) -> Option<wgpu::SurfaceConfiguration> {
    if size.width == 0 || size.height == 0 {
        return None;
    }
    Some(wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        color_space: wgpu::SurfaceColorSpace::Auto,
        width: size.width.min(max_side),
        height: size.height.min(max_side),
        present_mode: present_mode(vsync),
        desired_maximum_frame_latency: 2,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: Vec::new(),
    })
}

/// Vertical sync on or off; each falls back to what the system offers.
fn present_mode(vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

/// A colour of the spec's tables as the clear value of a surface of
/// `format`. The tables' colours are sRGB; a surface that encodes sRGB
/// itself is handed linear light, any other the values as written.
fn clear_colour(colour: Rgb, format: wgpu::TextureFormat) -> wgpu::Color {
    let channel = |value: u8| {
        let encoded = f64::from(value) / 255.0;
        if !format.is_srgb() {
            encoded
        } else if encoded <= 0.04045 {
            encoded / 12.92
        } else {
            ((encoded + 0.055) / 1.055).powf(2.4)
        }
    };
    wgpu::Color {
        r: channel(colour.r),
        g: channel(colour.g),
        b: channel(colour.b),
        a: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_HD: SurfaceSize = SurfaceSize {
        width: 1920,
        height: 1080,
    };

    #[test]
    fn section_2_3_the_primary_backends_come_first_then_opengl() {
        assert_eq!(
            backend_attempts(None),
            [wgpu::Backends::PRIMARY, wgpu::Backends::GL]
        );
        assert!(wgpu::Backends::PRIMARY.contains(wgpu::Backends::DX12));
        assert!(wgpu::Backends::PRIMARY.contains(wgpu::Backends::VULKAN));
        assert!(!wgpu::Backends::PRIMARY.contains(wgpu::Backends::GL));
        assert_eq!(
            backend_attempts(Some(wgpu::Backends::GL)),
            [wgpu::Backends::GL]
        );
    }

    /// The high-performance adapter unless `WGPU_POWER_PREF` names another
    /// preference, so a budget can be measured on integrated graphics
    /// (section 9.1).
    #[test]
    fn the_high_performance_adapter_is_asked_for_unless_the_environment_names_another() {
        use wgpu::PowerPreference::{HighPerformance, LowPower, None as NoPreference};
        assert_eq!(power_preference(None), HighPerformance);
        assert_eq!(power_preference(Some(LowPower)), LowPower);
        assert_eq!(power_preference(Some(NoPreference)), NoPreference);
        assert_eq!(power_preference(Some(HighPerformance)), HighPerformance);
    }

    #[test]
    fn the_adapter_summary_names_the_adapter_its_type_and_its_backend() {
        assert_eq!(
            adapter_summary(
                "Intel(R) UHD Graphics",
                wgpu::DeviceType::IntegratedGpu,
                wgpu::Backend::Vulkan
            ),
            "Intel(R) UHD Graphics (IntegratedGpu, Vulkan)"
        );
        assert_eq!(
            adapter_summary(
                "Some Card",
                wgpu::DeviceType::DiscreteGpu,
                wgpu::Backend::Gl
            ),
            "Some Card (DiscreteGpu, Gl)"
        );
    }

    /// With a limit of 2, the first two frames wait for nothing; before the
    /// third is submitted the first must be finished, before the fourth the
    /// second, and so on: always the frame from two frames earlier.
    #[test]
    fn a_frame_waits_for_the_one_from_two_frames_earlier() {
        assert_eq!(FRAMES_IN_FLIGHT, 2);
        let mut in_flight = InFlight::new(FRAMES_IN_FLIGHT);
        let mut waited = Vec::new();
        for frame in 1..=6_u32 {
            waited.push(in_flight.make_room());
            assert_eq!(in_flight.push(frame), None, "room was made for {frame}");
        }
        assert_eq!(waited, [None, None, Some(1), Some(2), Some(3), Some(4)]);
    }

    /// Whatever the limit, no more frames than it are ever counted in
    /// flight, before or after a frame is submitted.
    #[test]
    fn no_more_frames_are_in_flight_than_the_limit() {
        for limit in 1..=4_usize {
            let mut in_flight = InFlight::new(limit);
            for frame in 0..20_usize {
                let earlier = in_flight.make_room();
                assert!(in_flight.len() < limit, "room for frame {frame}");
                assert_eq!(earlier, frame.checked_sub(limit), "limit {limit}");
                assert_eq!(in_flight.push(frame), None);
                assert!(in_flight.len() <= limit);
                assert_eq!(in_flight.len(), (frame + 1).min(limit));
            }
        }
    }

    /// A frame submitted without room made for it still leaves no more than
    /// the limit: the oldest comes back to be waited for.
    #[test]
    fn a_frame_pushed_without_room_gives_the_oldest_to_wait_for() {
        let mut in_flight = InFlight::new(2);
        assert_eq!(in_flight.push('a'), None);
        assert_eq!(in_flight.push('b'), None);
        assert_eq!(in_flight.push('c'), Some('a'));
        assert_eq!(in_flight.push('d'), Some('b'));
        assert_eq!(in_flight.len(), 2);
        assert_eq!(in_flight.make_room(), Some('c'));
        assert_eq!(in_flight.len(), 1);
        assert_eq!(in_flight.make_room(), None);
    }

    /// A limit of nothing would wait for a frame that was never submitted:
    /// it counts as 1.
    #[test]
    fn the_limit_is_at_least_one_frame() {
        let mut in_flight = InFlight::new(0);
        assert_eq!(in_flight.make_room(), None);
        assert_eq!(in_flight.push(1), None);
        assert_eq!(in_flight.make_room(), Some(1));
    }

    #[test]
    fn a_size_with_a_zero_side_is_not_drawn_to() {
        let format = wgpu::TextureFormat::Bgra8Unorm;
        for size in [(0, 0), (0, 720), (1280, 0)] {
            let size = SurfaceSize {
                width: size.0,
                height: size.1,
            };
            assert_eq!(configuration(size, format, true, 8192), None, "{size:?}");
        }
        let config = configuration(FULL_HD, format, true, 8192).expect("drawable");
        assert_eq!((config.width, config.height), (1920, 1080));
        assert_eq!(config.format, format);
        assert_eq!(config.usage, wgpu::TextureUsages::RENDER_ATTACHMENT);
    }

    #[test]
    fn a_side_larger_than_the_device_allows_is_cut() {
        let huge = SurfaceSize {
            width: 10_000,
            height: 3_000,
        };
        let config =
            configuration(huge, wgpu::TextureFormat::Bgra8Unorm, false, 8192).expect("drawable");
        assert_eq!((config.width, config.height), (8192, 3000));
    }

    #[test]
    fn section_12_11_vertical_sync_chooses_the_present_mode() {
        let format = wgpu::TextureFormat::Bgra8Unorm;
        let on = configuration(FULL_HD, format, true, 8192).expect("drawable");
        let off = configuration(FULL_HD, format, false, 8192).expect("drawable");
        assert_eq!(on.present_mode, wgpu::PresentMode::AutoVsync);
        assert_eq!(off.present_mode, wgpu::PresentMode::AutoNoVsync);
    }

    #[test]
    fn the_format_the_interface_painter_prefers_is_chosen() {
        use wgpu::TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8Unorm, Rgba16Float};
        assert_eq!(
            choose_format(&[Bgra8UnormSrgb, Bgra8Unorm]),
            Some(Bgra8Unorm)
        );
        assert_eq!(choose_format(&[Rgba16Float, Rgba8Unorm]), Some(Rgba8Unorm));
        assert_eq!(choose_format(&[Bgra8UnormSrgb]), Some(Bgra8UnormSrgb));
        assert_eq!(choose_format(&[]), None);
    }

    /// The frame is cleared to the arena ground `#1B1E24` (section 12.12),
    /// whichever way the surface encodes colour.
    #[test]
    fn section_12_12_the_frame_is_cleared_to_the_arena_ground() {
        let ground = world_colours().ground;
        let plain = clear_colour(ground, wgpu::TextureFormat::Bgra8Unorm);
        assert_eq!(
            (plain.r, plain.g, plain.b, plain.a),
            (27.0 / 255.0, 30.0 / 255.0, 36.0 / 255.0, 1.0)
        );
        // In linear light, by the sRGB curve: 0x1B is 0.01096, 0x1E 0.01298,
        // 0x24 0.01764.
        let linear = clear_colour(ground, wgpu::TextureFormat::Bgra8UnormSrgb);
        assert!((linear.r - 0.010_960).abs() < 1e-5, "{}", linear.r);
        assert!((linear.g - 0.012_983).abs() < 1e-5, "{}", linear.g);
        assert!((linear.b - 0.017_642).abs() < 1e-5, "{}", linear.b);
        assert_eq!(linear.a, 1.0);
        // The ends of the curve.
        let white = clear_colour(Rgb::hex(0xFFFFFF), wgpu::TextureFormat::Rgba8UnormSrgb);
        let black = clear_colour(Rgb::hex(0x000000), wgpu::TextureFormat::Rgba8UnormSrgb);
        assert!((white.r - 1.0).abs() < 1e-12 && black.r == 0.0);
    }

    /// The device never asks for more than an adapter offers, whichever
    /// backend it is on, and keeps the adapter's texture sizes so a surface
    /// can be as large as the screen.
    #[test]
    fn the_device_limits_are_within_every_adapters() {
        for adapter in [
            wgpu::Limits::default(),
            wgpu::Limits::downlevel_defaults(),
            wgpu::Limits::downlevel_webgl2_defaults(),
        ] {
            let asked = device_limits(adapter.clone());
            assert!(asked.check_limits(&adapter), "{adapter:?}");
            assert_eq!(
                asked.max_texture_dimension_2d,
                adapter.max_texture_dimension_2d
            );
        }
    }

    #[test]
    fn every_error_says_what_went_wrong() {
        let all = [
            RendererError::NoAdapter,
            RendererError::NoDevice,
            RendererError::Surface,
            RendererError::OutOfMemory,
        ];
        let texts: Vec<String> = all.iter().map(ToString::to_string).collect();
        for (i, text) in texts.iter().enumerate() {
            assert!(!text.is_empty());
            assert!(!texts[i + 1..].contains(text), "{text}");
        }
    }
}
