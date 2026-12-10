//! The pure layer's entry: one frame of the world as a draw list.

use super::canvas::DrawList;
use super::memory::Memory;
use super::unit_look::UnitLooks;
use crate::frame::FrameInput;

/// The world of `input` on a surface of `surface` (width, height) physical
/// pixels, as a draw list; `None` when nothing is drawn: no world, or no
/// arena view left on the surface.
pub(super) fn paint(
    input: &FrameInput<'_>,
    surface: [u32; 2],
    memory: &mut Memory,
    looks: &mut UnitLooks,
) -> Option<DrawList> {
    todo!()
}
