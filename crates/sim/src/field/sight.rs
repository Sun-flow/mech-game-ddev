//! Segments against rectangles, and line of sight (SPECS.md section 8.3).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 13 fills them"
)]

use crate::data::Wall;
use crate::num::{Fx, Rect, Vec2};

/// Whether the point `p` lies in `rect`, edges included.
pub fn point_in_rect(p: Vec2, rect: &Rect) -> bool {
    todo!()
}

/// Section 8.3, "segment against rectangle": whether the segment from `a` to
/// `b` touches `rect`, edges included.
pub fn segment_touches_rect(a: Vec2, b: Vec2, rect: &Rect) -> bool {
    todo!()
}

/// The wall's rectangle grown by `by` on every side.
pub fn grown_wall(wall: &Wall, by: Fx) -> Rect {
    todo!()
}

/// R8.13: whether the segment from `a` to `b` touches no wall rectangle grown
/// by 3 on every side. With no walls it always holds. The same test stops a
/// projectile (R8.8) and hides a rocket from an Interceptor (R8.7).
pub fn has_line_of_sight(walls: &[Wall], a: Vec2, b: Vec2) -> bool {
    todo!()
}
