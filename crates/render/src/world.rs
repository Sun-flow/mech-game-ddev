//! Drawing the world (SPECS.md sections 5.1, 6.8, 10.5, 10.6 and 13.7).
//!
//! Owned by package 28, which fills in every body in this file and chooses
//! the private fields of [`WorldPainter`]. It builds on package 11's device,
//! tables, shapes and patterns and changes nothing in them.
//!
//! Drawing is split in two. The pure layer ([`paint`] and the modules it
//! calls) turns a [`FrameInput`], with what the painter remembers from
//! earlier frames, into a [`canvas::DrawList`]: coloured triangles in
//! physical pixels, in the order they are painted, and the rectangle they
//! are kept inside. It needs no graphics device, so it is tested headless.
//! The thin graphics layer ([`gpu`]) uploads that list and draws it.
//!
//! A team's pattern is clipped to what the rim encloses on the processor
//! ([`clip`]), once per kind, pattern and size ([`unit_look`]), so the
//! graphics layer needs no stencil and draws one list of triangles.

mod arena;
mod battle;
mod canvas;
mod clip;
mod debug;
mod digits;
mod gpu;
mod memory;
mod paint;
mod planning;
mod unit_look;

#[cfg(test)]
mod tests;

use crate::device::{Frame, Renderer};
use crate::frame::FrameInput;

use self::canvas::Vertex;
use self::gpu::GpuPainter;
use self::memory::Memory;
use self::paint::paint;
use self::unit_look::UnitLooks;

/// Draws everything that lives in the world. It keeps what drawing needs
/// from one frame to the next and the simulation does not hold: its
/// graphics resources, each unit's facing (section 12.9: display only), and
/// the marks that last a set time (splash rings, death marks, hit flashes).
pub struct WorldPainter {
    /// The pipeline and the vertex buffer.
    gpu: GpuPainter,
    /// Facings and timed marks.
    memory: Memory,
    /// The shapes and clipped patterns of units, kept between frames.
    looks: UnitLooks,
    /// The storage of the last frame's draw list, for the next one to be
    /// built in.
    spare: Vec<Vertex>,
}

impl WorldPainter {
    /// A painter for the renderer's device and surface format.
    pub fn new(renderer: &Renderer) -> WorldPainter {
        WorldPainter {
            gpu: GpuPainter::new(renderer.device(), renderer.surface_format()),
            memory: Memory::default(),
            looks: UnitLooks::default(),
            spare: Vec::new(),
        }
    }

    /// Section 5.4, step 5: draws the world of `input` into `frame`, inside
    /// the arena view: the view outside the arena in the outside colour,
    /// the ground and its edge, grid, centre and deploy-zone lines, walls,
    /// units with their patterns and rims blended between their last two
    /// tick positions (section 6.8), each shape and its pattern turned to
    /// the unit's facing, health bars, barrier rings, projectiles, splash
    /// and death marks, hit flashes, the mark of a pack that can still be
    /// moved, the selection, packs dragged over an invalid spot, and the
    /// debug views that are on. With no world in `input` it draws nothing.
    /// It reads the simulation's values and never changes them (CA4).
    pub fn draw(&mut self, renderer: &Renderer, frame: &mut Frame, input: &FrameInput<'_>) {
        let texture = frame.target.texture();
        let surface = [texture.width(), texture.height()];
        let list = paint(
            input,
            surface,
            &mut self.memory,
            &mut self.looks,
            &mut self.spare,
        );
        if let Some(list) = list {
            let fitted = self
                .gpu
                .draw(renderer.device(), renderer.queue(), frame, &list, surface);
            // A frame too large for one buffer is not kept: its storage goes
            // at the end of the frame, as the painter's bytes have.
            if fitted {
                self.spare = list.vertices;
            }
        }
    }
}
