//! Clipping one mesh to another, so that a team's pattern is drawn only
//! where the rim encloses (section 12.6) without a stencil.

use crate::look::Triangle;

/// A piece of a clipped triangle with less than this doubled area is
/// dropped.
const MIN_DOUBLED_AREA: f32 = 1e-9;

/// The parts of `subject` that lie inside `window`, as triangles wound like
/// both. Both meshes are wound so that (b - a) x (c - a) > 0, and the
/// triangles of `window` do not overlap, so no point is covered twice.
pub(super) fn clip_mesh(subject: &[Triangle], window: &[Triangle]) -> Vec<Triangle> {
    let mut clipped = Vec::new();
    for piece in subject {
        let piece_bounds = bounds(piece);
        for frame in window {
            if overlaps(piece_bounds, bounds(frame)) {
                push_fan(&mut clipped, &clip_triangle(piece, frame));
            }
        }
    }
    clipped
}

/// The polygon of `subject` inside `window` (Sutherland and Hodgman): the
/// subject cut by each of the window's three edges in turn.
fn clip_triangle(subject: &Triangle, window: &Triangle) -> Vec<[f32; 2]> {
    let mut polygon = subject.to_vec();
    for k in 0..3 {
        let (a, b) = (window[k], window[(k + 1) % 3]);
        polygon = cut(&polygon, a, b);
        if polygon.len() < 3 {
            return Vec::new();
        }
    }
    polygon
}

/// The part of `polygon` on the left of the edge from `a` to `b`, the side
/// of a triangle wound the crate's way.
fn cut(polygon: &[[f32; 2]], a: [f32; 2], b: [f32; 2]) -> Vec<[f32; 2]> {
    let side = |p: [f32; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (k, &current) in polygon.iter().enumerate() {
        let previous = polygon[(k + polygon.len() - 1) % polygon.len()];
        let (now, before) = (side(current), side(previous));
        if (now >= 0.0) != (before >= 0.0) {
            let t = before / (before - now);
            kept.push([
                previous[0] + t * (current[0] - previous[0]),
                previous[1] + t * (current[1] - previous[1]),
            ]);
        }
        if now >= 0.0 {
            kept.push(current);
        }
    }
    kept
}

/// A convex polygon as triangles that share its first corner, leaving out
/// slivers of no area.
fn push_fan(mesh: &mut Vec<Triangle>, polygon: &[[f32; 2]]) {
    if let Some((&first, rest)) = polygon.split_first() {
        for pair in rest.windows(2) {
            let triangle = [first, pair[0], pair[1]];
            if doubled_area(&triangle) > MIN_DOUBLED_AREA {
                mesh.push(triangle);
            }
        }
    }
}

/// (b - a) x (c - a).
fn doubled_area([a, b, c]: &Triangle) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The smallest and largest x and y of a triangle.
fn bounds(triangle: &Triangle) -> [f32; 4] {
    triangle.iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[x0, y0, x1, y1], p| [x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1])],
    )
}

/// Whether two boxes of [`bounds`] overlap.
fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}
