//! Clipping one mesh to another, so that a team's pattern is drawn only
//! where the rim encloses (section 12.6) without a stencil.

use crate::look::Triangle;

/// The parts of `subject` that lie inside `window`, as triangles wound like
/// both. Both meshes are wound so that (b - a) x (c - a) > 0, and the
/// triangles of `window` do not overlap, so no point is covered twice.
pub(super) fn clip_mesh(subject: &[Triangle], window: &[Triangle]) -> Vec<Triangle> {
    todo!()
}
