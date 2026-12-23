//! Triangles from simple outlines: the building blocks of the shapes of
//! section 12.9 and of the patterns of section 12.6.
//!
//! Every triangle made here is wound one way: with (x, y) as given,
//! (b - a) x (c - a) > 0. An outline handed in is wound the same way, which
//! is the way of angles that grow from +x towards +y.
//!
//! It also holds [`Outline`], a shape as the loops that bound it, from
//! which the rim of section 12.6 is cut, and [`at_least_px`], the one-pixel
//! minimum of the patterns' lines and of the rim.
//!
//! The look table's rows and the team table's rows both use it.

use crate::look::Triangle;

/// The corners of the polygon that stands for a circle about the origin: so
/// many that, at the largest a unit is drawn, the edge looks round.
pub(crate) const ROUND: usize = 48;

/// A convex outline as triangles that share its first corner.
pub(crate) fn push_fan(mesh: &mut Vec<Triangle>, outline: &[[f32; 2]]) {
    if let Some((&first, rest)) = outline.split_first() {
        for pair in rest.windows(2) {
            mesh.push([first, pair[0], pair[1]]);
        }
    }
}

/// The point at `radius` from `centre`, at the angle `turns` of a full turn
/// from +x.
pub(crate) fn on_circle(centre: [f32; 2], radius: f32, turns: f32) -> [f32; 2] {
    let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
    [centre[0] + radius * cos, centre[1] + radius * sin]
}

/// The outline of a circle of `corners` corners, the first at +x.
pub(crate) fn circle(centre: [f32; 2], radius: f32, corners: usize) -> Vec<[f32; 2]> {
    (0..corners)
        .map(|k| on_circle(centre, radius, k as f32 / corners as f32))
        .collect()
}

/// The ring between two circles about the origin, as quadrilaterals of two
/// triangles each.
pub(crate) fn push_annulus(mesh: &mut Vec<Triangle>, inner: f32, outer: f32) {
    let inside = circle([0.0, 0.0], inner, ROUND);
    let outside = circle([0.0, 0.0], outer, ROUND);
    for k in 0..ROUND {
        let next = (k + 1) % ROUND;
        mesh.push([inside[k], outside[k], outside[next]]);
        mesh.push([inside[k], outside[next], inside[next]]);
    }
}

/// `width`, a measure in r, or `min_px` pixels if that is more, on a unit
/// `radius_px` pixels in radius (section 12.6: "a line that would be thinner
/// than one pixel is drawn one pixel wide"; the rim is "never less than one
/// pixel"). A radius that is not a positive, finite number of pixels sets no
/// minimum, so a bad value cannot make a mesh of nonsense.
pub(crate) fn at_least_px(width: f32, min_px: f32, radius_px: f32) -> f32 {
    if radius_px > 0.0 && radius_px.is_finite() {
        width.max(min_px / radius_px)
    } else {
        width
    }
}

/// A corner of one of an [`Outline`]'s triangles.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Corner {
    /// Corner `index` of loop `which`: it moves when the outline is inset.
    Loop { which: usize, index: usize },
    /// A point that is not on the edge (the star's centre): it stays.
    Fixed([f32; 2]),
}

/// A shape as the loops that bound it and its triangles, made from their
/// corners. Each loop is wound so that the shape is on its left: an outside
/// edge the way of growing angles, the edge of a hole the other way. The
/// triangles are wound like every triangle here, cover the shape and do not
/// overlap.
///
/// Because the triangles name corners and not points, the same triangles
/// laid on the loops inset by a rim's width are what the rim encloses (see
/// [`Outline::rim`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Outline {
    loops: Vec<Vec<[f32; 2]>>,
    triangles: Vec<[Corner; 3]>,
}

impl Outline {
    /// A convex outline, as triangles that share its first corner.
    pub(crate) fn convex(points: Vec<[f32; 2]>) -> Outline {
        let mut outline = Outline::default();
        let which = outline.push_loop(points);
        let all: Vec<usize> = (0..outline.loops[which].len()).collect();
        outline.push_fan(which, &all);
        outline
    }

    /// Adds a loop and returns its number.
    pub(crate) fn push_loop(&mut self, points: Vec<[f32; 2]>) -> usize {
        self.loops.push(points);
        self.loops.len() - 1
    }

    /// Adds the convex polygon of corners `indices` of loop `which` as
    /// triangles that share its first corner.
    pub(crate) fn push_fan(&mut self, which: usize, indices: &[usize]) {
        if let Some((&first, rest)) = indices.split_first() {
            for pair in rest.windows(2) {
                self.push_triangle(
                    [first, pair[0], pair[1]].map(|index| Corner::Loop { which, index }),
                );
            }
        }
    }

    /// Adds one triangle.
    pub(crate) fn push_triangle(&mut self, corners: [Corner; 3]) {
        self.triangles.push(corners);
    }

    /// The shape's triangles.
    pub(crate) fn mesh(&self) -> Vec<Triangle> {
        self.mesh_on(&self.loops)
    }

    /// The loops that bound the shape, its outside edge first.
    pub(crate) fn into_loops(self) -> Vec<Vec<[f32; 2]>> {
        self.loops
    }

    /// The triangles laid on `loops`, which have the corners of the
    /// outline's own.
    fn mesh_on(&self, loops: &[Vec<[f32; 2]>]) -> Vec<Triangle> {
        let point = |corner: Corner| match corner {
            Corner::Loop { which, index } => loops[which][index],
            Corner::Fixed(point) => point,
        };
        self.triangles
            .iter()
            .map(|corners| corners.map(point))
            .collect()
    }

    /// The rim `width` wide just inside every edge of the shape, and what it
    /// encloses: (rim, inside). Together they are the shape, and no point is
    /// in both.
    ///
    /// Each edge is moved inward by `width` and each corner goes where its
    /// two moved edges meet, so the rim is exactly `width` wide across every
    /// edge; at an outer corner it reaches into the point, and at an inner
    /// corner it is a little wider, up to √2 times at a right angle. Where
    /// the width leaves no room inside, the whole shape is rim and the
    /// inside is empty.
    pub(crate) fn rim(&self, width: f32) -> (Vec<Triangle>, Vec<Triangle>) {
        let whole = || (self.mesh(), Vec::new());
        let inset: Option<Vec<_>> = self.loops.iter().map(|l| inset(l, width)).collect();
        let Some(inset) = inset else {
            return whole();
        };
        let inside = self.mesh_on(&inset);
        if inside.iter().any(|t| doubled_area(t) <= MIN_DOUBLED_AREA) {
            return whole();
        }
        let mut rim = Vec::new();
        for (outer, inner) in self.loops.iter().zip(&inset) {
            for k in 0..outer.len() {
                let next = (k + 1) % outer.len();
                rim.push([outer[k], outer[next], inner[next]]);
                rim.push([outer[k], inner[next], inner[k]]);
            }
        }
        (rim, inside)
    }
}

/// A triangle with less than this doubled area is no triangle.
const MIN_DOUBLED_AREA: f32 = 1e-7;

/// A moved edge shorter than this has met its neighbours: no room is left.
const MIN_EDGE: f32 = 1e-4;

/// (b - a) x (c - a).
pub(crate) fn doubled_area([a, b, c]: &Triangle) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The loop with every edge moved `width` to its left, the shape's side,
/// each corner where its two moved edges meet; `None` where a moved edge
/// has shrunk to nothing or turned round, so the width leaves no room.
fn inset(points: &[[f32; 2]], width: f32) -> Option<Vec<[f32; 2]>> {
    let n = points.len();
    // Each edge's direction, of length 1, and the normal to its left.
    let edges: Vec<([f32; 2], [f32; 2])> = (0..n)
        .map(|k| {
            let (a, b) = (points[k], points[(k + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = dx.hypot(dy);
            ([dx / length, dy / length], [-dy / length, dx / length])
        })
        .collect();
    let mut moved = Vec::with_capacity(n);
    for k in 0..n {
        let (_, before) = edges[(k + n - 1) % n];
        let (_, after) = edges[k];
        let meet = 1.0 + before[0] * after[0] + before[1] * after[1];
        if meet <= MIN_EDGE {
            return None;
        }
        let scale = width / meet;
        moved.push([
            points[k][0] + scale * (before[0] + after[0]),
            points[k][1] + scale * (before[1] + after[1]),
        ]);
    }
    for k in 0..n {
        let (along, _) = edges[k];
        let (a, b) = (moved[k], moved[(k + 1) % n]);
        let length = (b[0] - a[0]) * along[0] + (b[1] - a[1]) * along[1];
        if length.is_nan() || length <= MIN_EDGE {
            return None;
        }
    }
    Some(moved)
}
