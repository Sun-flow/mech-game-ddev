//! Drawing the world (SPECS.md sections 5.1, 6.8, 10.5, 10.6 and 13.7).
//!
//! Owned by package 28, which fills in every body in this file and chooses
//! the private fields of [`WorldPainter`]. It builds on package 11's device,
//! tables, shapes and patterns and changes nothing in them.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 28 fills them"
)]

use crate::device::{Frame, Renderer};
use crate::frame::FrameInput;

/// Draws everything that lives in the world. It keeps what drawing needs
/// from one frame to the next and the simulation does not hold: its
/// graphics resources, each unit's facing (section 12.9: display only), and
/// the marks that last a set time (splash rings, death marks, hit flashes).
pub struct WorldPainter {
    _private: (),
}

impl WorldPainter {
    /// A painter for the renderer's device and surface format.
    pub fn new(renderer: &Renderer) -> WorldPainter {
        todo!()
    }

    /// Section 5.4, step 5: draws the world of `input` into `frame`, inside
    /// the arena view: ground, grid, centre and deploy-zone lines, walls,
    /// units with their patterns and rims blended between their last two
    /// tick positions (section 6.8), each shape and its pattern turned to
    /// the unit's facing, health bars, barrier rings, projectiles, splash
    /// and death marks, hit flashes, the mark of a pack that can still be
    /// moved, the selection, the placement ghost, and the debug views that
    /// are on. With no world in `input` it draws nothing. It reads the
    /// simulation's values and never changes them (CA4).
    pub fn draw(&mut self, renderer: &Renderer, frame: &mut Frame, input: &FrameInput<'_>) {
        todo!()
    }
}
