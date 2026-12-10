//! The window, shared between the graphics instance and the surface.
//!
//! Owned by package 11. The OpenGL backend needs the window's display
//! when its instance is made (under Wayland it cannot present without it),
//! and the surface needs the window itself, so both hold this handle to
//! one window. It also lets a lost surface be made again.

use std::fmt;
use std::sync::Arc;

use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle};

/// The window `game` handed over, with its display, behind a shared
/// pointer.
#[derive(Clone)]
pub(super) struct SharedWindow(Arc<dyn wgpu::DisplayAndWindowHandle>);

impl SharedWindow {
    pub(super) fn new(handles: Box<dyn wgpu::DisplayAndWindowHandle>) -> SharedWindow {
        SharedWindow(Arc::from(handles))
    }
}

impl HasWindowHandle for SharedWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl HasDisplayHandle for SharedWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.0.display_handle()
    }
}

impl fmt::Debug for SharedWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedWindow")
    }
}
