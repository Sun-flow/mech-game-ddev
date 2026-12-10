//! Triangles from simple outlines: the building blocks of the shapes of
//! section 12.9 and of the patterns of section 12.6.
//!
//! Every triangle made here is wound one way: with (x, y) as given,
//! (b - a) x (c - a) > 0. An outline handed in is wound the same way, which
//! is the way of angles that grow from +x towards +y.
//!
//! Owned by package 11. The look table's rows and the team table's rows both
//! use it; `team/rows.rs` includes this file by its path, because a module
//! that both could name would have to be declared in `lib.rs`.

use crate::look::Triangle;

/// The corners of the polygon that stands for a circle about the origin: so
/// many that, at the largest a unit is drawn, the edge looks round.
pub(super) const ROUND: usize = 48;

/// A convex outline as triangles that share its first corner.
pub(super) fn push_fan(mesh: &mut Vec<Triangle>, outline: &[[f32; 2]]) {
    if let Some((&first, rest)) = outline.split_first() {
        for pair in rest.windows(2) {
            mesh.push([first, pair[0], pair[1]]);
        }
    }
}

/// The point at `radius` from `centre`, at the angle `turns` of a full turn
/// from +x.
pub(super) fn on_circle(centre: [f32; 2], radius: f32, turns: f32) -> [f32; 2] {
    let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
    [centre[0] + radius * cos, centre[1] + radius * sin]
}

/// The outline of a circle of `corners` corners, the first at +x.
pub(super) fn circle(centre: [f32; 2], radius: f32, corners: usize) -> Vec<[f32; 2]> {
    (0..corners)
        .map(|k| on_circle(centre, radius, k as f32 / corners as f32))
        .collect()
}

/// The ring between two circles about the origin, as quadrilaterals of two
/// triangles each.
pub(super) fn push_annulus(mesh: &mut Vec<Triangle>, inner: f32, outer: f32) {
    let inside = circle([0.0, 0.0], inner, ROUND);
    let outside = circle([0.0, 0.0], outer, ROUND);
    for k in 0..ROUND {
        let next = (k + 1) % ROUND;
        mesh.push([inside[k], outside[k], outside[next]]);
        mesh.push([inside[k], outside[next], inside[next]]);
    }
}
