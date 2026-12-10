//! The graphics device and surface, and the frame that is drawn into
//! (SPECS.md section 5.1).
//!
//! Owned by package 11, which fills in every body in this file and chooses
//! the private fields of [`Renderer`].
//!
//! This crate is the only one that depends on the graphics library. `game`
//! paints the interface into the same frame with the library's types, which
//! the interface's own painter re-exports, so they are part of this
//! interface: the device, the queue, the surface format, and the encoder and
//! target of a [`Frame`].

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 11 fills them"
)]

use std::fmt;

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
        todo!()
    }
}

impl std::error::Error for RendererError {}

/// The graphics device and the surface of one window.
pub struct Renderer {
    _private: (),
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
    #[expect(dead_code, reason = "presented by package 11's code")]
    pub(crate) surface: wgpu::SurfaceTexture,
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
        todo!()
    }

    /// The window's drawable area changed size, or the display mode changed
    /// (section 10.9): the surface is configured again. A size with a zero
    /// side (a minimised window) is remembered and nothing is drawn until
    /// it changes.
    pub fn resize(&mut self, size: SurfaceSize) {
        todo!()
    }

    /// Applies the Vertical sync setting (section 12.11).
    pub fn set_vsync(&mut self, vsync: bool) {
        todo!()
    }

    /// Starts a frame: takes the surface's next texture and clears it to the
    /// arena ground colour. `Ok(None)` when there is nothing to draw to this
    /// time (the window is minimised, or the surface was lost and has been
    /// configured again): the caller skips the frame.
    pub fn begin_frame(&mut self) -> Result<Option<Frame>, RendererError> {
        todo!()
    }

    /// Ends a frame: submits what was recorded and presents the texture.
    pub fn present(&mut self, frame: Frame) {
        todo!()
    }

    /// The graphics device, for the interface's painter.
    pub fn device(&self) -> &wgpu::Device {
        todo!()
    }

    /// The device's queue, for the interface's painter.
    pub fn queue(&self) -> &wgpu::Queue {
        todo!()
    }

    /// The format of the surface's texture, for the interface's painter.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        todo!()
    }
}
