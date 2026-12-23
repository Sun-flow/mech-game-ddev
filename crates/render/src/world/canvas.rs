//! The draw list and the canvas that fills it: coloured triangles in
//! physical pixels, and the shapes the world is built from (lines, rings,
//! arcs, boxes), in world units or on the screen.

use camera::{Camera, ViewRect, world_to_screen_transform};
use sim::{Fx, Rect, Vec2};

use crate::look::{Rgb, Triangle};
use crate::mesh::ROUND;

/// A colour with its opacity: the tables' sRGB values, and 255 for opaque.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct Rgba {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Opacity.
    pub a: u8,
}

impl Rgba {
    /// `colour`, opaque.
    pub(super) const fn opaque(colour: Rgb) -> Rgba {
        Rgba {
            r: colour.r,
            g: colour.g,
            b: colour.b,
            a: 255,
        }
    }

    /// `colour` with `opacity` from 0 to 1.
    pub(super) fn translucent(colour: Rgb, opacity: f32) -> Rgba {
        Rgba {
            a: (opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..Rgba::opaque(colour)
        }
    }

    /// The colour without its opacity.
    pub(super) fn rgb(self) -> Rgb {
        Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }
}

/// One corner of a drawn triangle.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Vertex {
    /// Where it is, in physical pixels from the window's top left corner.
    pub position: [f32; 2],
    /// Its colour.
    pub colour: Rgba,
}

/// The rectangle of the window that drawing is kept inside: the arena view,
/// in physical pixels.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct ClipRect {
    /// The left edge.
    pub x: u32,
    /// The top edge.
    pub y: u32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

impl ClipRect {
    /// The arena view `view`, in logical pixels, as whole physical pixels on
    /// a surface of `surface` (width, height); `None` when nothing of it is
    /// left on the surface.
    pub(super) fn of_view(
        view: ViewRect,
        scale_factor: f32,
        surface: [u32; 2],
    ) -> Option<ClipRect> {
        let edge = |logical: f32, limit: u32| {
            let physical = logical * scale_factor;
            if physical.is_finite() {
                physical.round().clamp(0.0, limit as f32) as u32
            } else {
                0
            }
        };
        let (left, right) = (
            edge(view.x, surface[0]),
            edge(view.x + view.width, surface[0]),
        );
        let (top, bottom) = (
            edge(view.y, surface[1]),
            edge(view.y + view.height, surface[1]),
        );
        (right > left && bottom > top).then_some(ClipRect {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }

    /// Whether any of the square about `centre`, `radius` to each side, is
    /// inside.
    fn touches(&self, centre: [f32; 2], radius: f32) -> bool {
        let (left, top) = (self.x as f32, self.y as f32);
        let (right, bottom) = (left + self.width as f32, top + self.height as f32);
        centre[0] + radius >= left
            && centre[0] - radius <= right
            && centre[1] + radius >= top
            && centre[1] - radius <= bottom
    }
}

/// What one frame of the world is drawn as.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct DrawList {
    /// The rectangle every triangle is kept inside.
    pub clip: ClipRect,
    /// The triangles, three corners each, in the order they are painted:
    /// a later one is painted over an earlier one.
    pub vertices: Vec<Vertex>,
}

/// The camera's world-to-screen transform in physical pixels: a world point
/// (x, y) lands at (`xx` x + `xy` y + `tx`, `yx` x + `yy` y + `ty`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct ScreenTransform {
    xx: f32,
    xy: f32,
    yx: f32,
    yy: f32,
    tx: f32,
    ty: f32,
}

impl ScreenTransform {
    /// The transform of `camera` in `view`, scaled to physical pixels;
    /// `None` when it is not a finite turn and zoom, as with a view height
    /// of 0.
    pub(super) fn new(
        camera: &Camera,
        view: ViewRect,
        scale_factor: f32,
    ) -> Option<ScreenTransform> {
        let affine = world_to_screen_transform(camera, view);
        let transform = ScreenTransform {
            xx: affine.xx * scale_factor,
            xy: affine.xy * scale_factor,
            yx: affine.yx * scale_factor,
            yy: affine.yy * scale_factor,
            tx: affine.tx * scale_factor,
            ty: affine.ty * scale_factor,
        };
        let numbers = [
            transform.xx,
            transform.xy,
            transform.yx,
            transform.yy,
            transform.tx,
            transform.ty,
        ];
        let scale = transform.pixels_per_unit();
        (numbers.iter().all(|n| n.is_finite()) && scale > 0.0 && scale.is_finite())
            .then_some(transform)
    }

    /// Where the world point `p` lands.
    pub(super) fn apply(&self, p: [f32; 2]) -> [f32; 2] {
        let [x, y] = self.direction(p);
        [x + self.tx, y + self.ty]
    }

    /// The world direction or length `d` on the screen.
    pub(super) fn direction(&self, d: [f32; 2]) -> [f32; 2] {
        [
            self.xx * d[0] + self.xy * d[1],
            self.yx * d[0] + self.yy * d[1],
        ]
    }

    /// How many physical pixels one world unit covers.
    pub(super) fn pixels_per_unit(&self) -> f32 {
        self.xx.hypot(self.yx)
    }
}

/// An axis-aligned rectangle in world units.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Bounds {
    /// The corner with the smallest x and y.
    pub min: [f32; 2],
    /// The corner with the largest x and y.
    pub max: [f32; 2],
}

impl Bounds {
    /// A rectangle of the simulation.
    pub(super) fn of_rect(rect: &Rect) -> Bounds {
        Bounds {
            min: point(rect.min),
            max: point(rect.max),
        }
    }

    /// The rectangle about `centre` reaching `half` to each side.
    pub(super) fn about(centre: [f32; 2], half: [f32; 2]) -> Bounds {
        Bounds {
            min: [centre[0] - half[0], centre[1] - half[1]],
            max: [centre[0] + half[0], centre[1] + half[1]],
        }
    }

    /// The rectangle moved by `offset`.
    pub(super) fn moved(self, offset: [f32; 2]) -> Bounds {
        Bounds {
            min: add(self.min, offset),
            max: add(self.max, offset),
        }
    }

    /// The middle.
    pub(super) fn centre(&self) -> [f32; 2] {
        [
            (self.min[0] + self.max[0]) / 2.0,
            (self.min[1] + self.max[1]) / 2.0,
        ]
    }
}

/// A rectangle on the screen, in physical pixels, turned like the world: a
/// world rectangle seen through a camera that may be turned.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct ScreenBox {
    /// Its middle.
    pub centre: [f32; 2],
    /// The screen direction of the world's +x, of length 1.
    pub along: [f32; 2],
    /// The screen direction of the world's +y, of length 1.
    pub across: [f32; 2],
    /// Half its extent along `along` and along `across`.
    pub half: [f32; 2],
}

impl ScreenBox {
    /// The corner at `sign_along` and `sign_across` (each -1 or 1) of the
    /// box grown by `grow` pixels on every side.
    pub(super) fn corner(&self, sign_along: f32, sign_across: f32, grow: f32) -> [f32; 2] {
        let a = sign_along * (self.half[0] + grow);
        let b = sign_across * (self.half[1] + grow);
        [
            self.centre[0] + a * self.along[0] + b * self.across[0],
            self.centre[1] + a * self.along[1] + b * self.across[1],
        ]
    }

    /// The four corners of the box grown by `grow` pixels, in order round
    /// it, wound like every triangle of this crate.
    pub(super) fn corners(&self, grow: f32) -> [[f32; 2]; 4] {
        [
            self.corner(-1.0, -1.0, grow),
            self.corner(1.0, -1.0, grow),
            self.corner(1.0, 1.0, grow),
            self.corner(-1.0, 1.0, grow),
        ]
    }

    /// The two triangles of the box grown by `grow` pixels.
    pub(super) fn triangles(&self, grow: f32) -> [Triangle; 2] {
        let [a, b, c, d] = self.corners(grow);
        [[a, b, c], [a, c, d]]
    }
}

/// How a mesh in a unit's own frame lands on the screen: the frame's point
/// (x, y) is drawn at `centre` + x `axis_x` + y `axis_y`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Placement {
    /// Where the frame's origin lands.
    pub centre: [f32; 2],
    /// Where the frame's (1, 0) lands, from the centre.
    pub axis_x: [f32; 2],
    /// Where the frame's (0, 1) lands, from the centre.
    pub axis_y: [f32; 2],
}

impl Placement {
    /// Where the frame's point `p` lands.
    pub(super) fn apply(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.centre[0] + p[0] * self.axis_x[0] + p[1] * self.axis_y[0],
            self.centre[1] + p[0] * self.axis_x[1] + p[1] * self.axis_y[1],
        ]
    }
}

/// A dash pattern: so many pixels drawn, then so many left out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Dash {
    /// The length of a dash, in physical pixels.
    pub on: f32,
    /// The length of a gap, in physical pixels.
    pub off: f32,
}

/// The list being drawn, with the camera it is seen through.
pub(super) struct Canvas {
    transform: ScreenTransform,
    scale_factor: f32,
    clip: ClipRect,
    vertices: Vec<Vertex>,
}

impl Canvas {
    /// An empty canvas. Its list is built in `vertices`, emptied first: the
    /// painter hands in the list of the frame before, so that a frame
    /// seldom allocates.
    pub(super) fn new(
        transform: ScreenTransform,
        scale_factor: f32,
        clip: ClipRect,
        mut vertices: Vec<Vertex>,
    ) -> Canvas {
        vertices.clear();
        Canvas {
            transform,
            scale_factor,
            clip,
            vertices,
        }
    }

    /// The finished list.
    pub(super) fn finish(self) -> DrawList {
        DrawList {
            clip: self.clip,
            vertices: self.vertices,
        }
    }

    /// The rectangle drawing is kept inside: the arena view.
    pub(super) fn clip(&self) -> ClipRect {
        self.clip
    }

    /// The camera's transform.
    pub(super) fn transform(&self) -> &ScreenTransform {
        &self.transform
    }

    /// Where the world point `p` lands, in physical pixels.
    pub(super) fn to_screen(&self, p: [f32; 2]) -> [f32; 2] {
        self.transform.apply(p)
    }

    /// How many physical pixels one world unit covers.
    pub(super) fn pixels_per_unit(&self) -> f32 {
        self.transform.pixels_per_unit()
    }

    /// `logical` logical pixels in physical pixels, and never less than one.
    pub(super) fn px(&self, logical: f32) -> f32 {
        (logical * self.scale_factor).max(1.0)
    }

    /// `logical` logical pixels in physical pixels.
    pub(super) fn exact_px(&self, logical: f32) -> f32 {
        logical * self.scale_factor
    }

    /// A dash pattern given in logical pixels, as the painters' constants
    /// hold them, in the physical pixels the dashed shapes take. The
    /// arena's centre line, a barrier's ring, a range circle, a focus line
    /// and an invalid spot's outline all scale theirs here.
    pub(super) fn dash(&self, logical: Dash) -> Dash {
        Dash {
            on: self.exact_px(logical.on),
            off: self.exact_px(logical.off),
        }
    }

    /// Whether anything within `radius` pixels of `centre` can be seen.
    pub(super) fn is_visible(&self, centre: [f32; 2], radius: f32) -> bool {
        self.clip.touches(centre, radius)
    }

    /// The world rectangle `bounds` on the screen.
    pub(super) fn screen_box(&self, bounds: &Bounds) -> ScreenBox {
        let along = self.transform.direction([1.0, 0.0]);
        let across = self.transform.direction([0.0, 1.0]);
        let scale = self.pixels_per_unit();
        ScreenBox {
            centre: self.to_screen(bounds.centre()),
            along: [along[0] / scale, along[1] / scale],
            across: [across[0] / scale, across[1] / scale],
            half: [
                (bounds.max[0] - bounds.min[0]) / 2.0 * scale,
                (bounds.max[1] - bounds.min[1]) / 2.0 * scale,
            ],
        }
    }

    /// One triangle, in physical pixels.
    pub(super) fn triangle(&mut self, triangle: Triangle, colour: Rgba) {
        self.vertices
            .extend(triangle.map(|position| Vertex { position, colour }));
    }

    /// Triangles in physical pixels.
    pub(super) fn triangles(&mut self, mesh: &[Triangle], colour: Rgba) {
        for triangle in mesh {
            self.triangle(*triangle, colour);
        }
    }

    /// A mesh of a unit's own frame, placed on the screen.
    pub(super) fn placed(&mut self, mesh: &[Triangle], placement: &Placement, colour: Rgba) {
        for triangle in mesh {
            self.triangle(triangle.map(|p| placement.apply(p)), colour);
        }
    }

    /// The convex quadrilateral with corners `corners`, in order round it.
    pub(super) fn quad(&mut self, corners: [[f32; 2]; 4], colour: Rgba) {
        let [a, b, c, d] = corners;
        self.triangle([a, b, c], colour);
        self.triangle([a, c, d], colour);
    }

    /// The quadrilateral of the line from `a` to `b`, `width` wide, with
    /// square ends that stop at `a` and `b`; nothing for a line of no
    /// length.
    pub(super) fn line_quad(a: [f32; 2], b: [f32; 2], width: f32) -> Option<[[f32; 2]; 4]> {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        if length <= f32::EPSILON || !length.is_finite() {
            return None;
        }
        let half = width / 2.0;
        let normal = [-dy / length * half, dx / length * half];
        Some([
            [a[0] - normal[0], a[1] - normal[1]],
            [b[0] - normal[0], b[1] - normal[1]],
            [b[0] + normal[0], b[1] + normal[1]],
            [a[0] + normal[0], a[1] + normal[1]],
        ])
    }

    /// A line from `a` to `b` in physical pixels, `width` pixels wide.
    pub(super) fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, colour: Rgba) {
        if let Some(quad) = Canvas::line_quad(a, b, width) {
            self.quad(quad, colour);
        }
    }

    /// A cross upright on the screen at `centre`: the two diagonals of the
    /// square that reaches `half` pixels each way, `width` pixels wide. A
    /// death mark (section 12.9) and an invalid spot's cross are drawn
    /// with it.
    pub(super) fn cross(&mut self, centre: [f32; 2], half: f32, width: f32, colour: Rgba) {
        let [x, y] = centre;
        self.line([x - half, y - half], [x + half, y + half], width, colour);
        self.line([x - half, y + half], [x + half, y - half], width, colour);
    }

    /// A line from the world point `a` to the world point `b`, `width`
    /// physical pixels wide.
    pub(super) fn world_line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, colour: Rgba) {
        self.line(self.to_screen(a), self.to_screen(b), width, colour);
    }

    /// A dashed line from `a` to `b` in physical pixels, its first dash at
    /// `a`.
    pub(super) fn dashed_line(
        &mut self,
        a: [f32; 2],
        b: [f32; 2],
        width: f32,
        dash: Dash,
        colour: Rgba,
    ) {
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        let period = dash.on + dash.off;
        if !(length.is_finite() && period > 0.0) {
            return;
        }
        let at = |s: f32| {
            [
                a[0] + (b[0] - a[0]) * s / length,
                a[1] + (b[1] - a[1]) * s / length,
            ]
        };
        let mut start = 0.0;
        while start < length {
            self.line(at(start), at((start + dash.on).min(length)), width, colour);
            start += period;
        }
    }

    /// The closed line through `points`, in physical pixels.
    pub(super) fn closed_line(&mut self, points: &[[f32; 2]], width: f32, colour: Rgba) {
        for (k, &a) in points.iter().enumerate() {
            self.line(a, points[(k + 1) % points.len()], width, colour);
        }
    }

    /// The closed line through `points`, in physical pixels, dashed: as many
    /// whole dashes as fit round it, a dash bending round the corners it
    /// meets.
    pub(super) fn dashed_closed_line(
        &mut self,
        points: &[[f32; 2]],
        width: f32,
        dash: Dash,
        colour: Rgba,
    ) {
        let edges = || {
            points
                .iter()
                .enumerate()
                .map(|(k, &a)| (a, points[(k + 1) % points.len()]))
        };
        let length_of = |(a, b): ([f32; 2], [f32; 2])| (b[0] - a[0]).hypot(b[1] - a[1]);
        let whole: f32 = edges().map(length_of).sum();
        let period = dash.on + dash.off;
        if !(whole.is_finite() && whole > 0.0 && period > 0.0) {
            return;
        }
        let count = (whole / period).round().max(1.0);
        let period = whole / count;
        let on = period * dash.on / (dash.on + dash.off);
        // Each edge draws the parts of the dashes that lie on it.
        let mut before = 0.0;
        for (a, b) in edges() {
            let length = length_of((a, b));
            if length <= 0.0 {
                continue;
            }
            let at = |s: f32| {
                [
                    a[0] + (b[0] - a[0]) * s / length,
                    a[1] + (b[1] - a[1]) * s / length,
                ]
            };
            let first = (before / period).floor() as u32;
            let last = ((before + length) / period).floor() as u32;
            for k in first..=last {
                let start = (k as f32 * period - before).max(0.0);
                let end = (k as f32 * period + on - before).min(length);
                if start < end {
                    self.line(at(start), at(end), width, colour);
                }
            }
            before += length;
        }
    }

    /// A filled circle about `centre`, in physical pixels.
    pub(super) fn disc(&mut self, centre: [f32; 2], radius: f32, colour: Rgba) {
        let corner = |k: usize| on_screen_circle(centre, radius, k as f32 / ROUND as f32);
        for k in 0..ROUND {
            self.triangle([centre, corner(k), corner(k + 1)], colour);
        }
    }

    /// A ring about `centre` whose middle is at `radius`, `width` wide, in
    /// physical pixels.
    pub(super) fn ring(&mut self, centre: [f32; 2], radius: f32, width: f32, colour: Rgba) {
        self.arc(centre, radius, width, 0.0, 1.0, colour);
    }

    /// A dashed ring, like [`Canvas::ring`]: as many whole dashes as fit
    /// round it.
    pub(super) fn dashed_ring(
        &mut self,
        centre: [f32; 2],
        radius: f32,
        width: f32,
        dash: Dash,
        colour: Rgba,
    ) {
        let circumference = std::f32::consts::TAU * radius;
        let period = dash.on + dash.off;
        if !(circumference.is_finite() && period > 0.0) {
            return;
        }
        let count = (circumference / period).round().max(1.0);
        let turn = 1.0 / count;
        let dash_turns = turn * dash.on / period;
        for k in 0..count as u32 {
            self.arc(centre, radius, width, k as f32 * turn, dash_turns, colour);
        }
    }

    /// The outer edge of a group of circles, dashed: each circle of
    /// `circles` (centre and radius, in physical pixels) is dashed as
    /// [`Canvas::dashed_ring`] dashes it, and each piece of a dash that lies
    /// inside another circle of the group is left out, so overlapping
    /// circles show one outline (section 10.5, A128).
    pub(super) fn dashed_outline(
        &mut self,
        circles: &[([f32; 2], f32)],
        width: f32,
        dash: Dash,
        colour: Rgba,
    ) {
        let period = dash.on + dash.off;
        if !(period.is_finite() && period > 0.0) {
            return;
        }
        for (index, &(centre, radius)) in circles.iter().enumerate() {
            let circumference = std::f32::consts::TAU * radius;
            if !(circumference.is_finite() && radius > 0.0) || !self.is_visible(centre, radius) {
                continue;
            }
            // Another circle hides a point when the point is inside it by
            // more than a hair, so two circles that only touch both show.
            let hidden = |point: [f32; 2]| {
                circles.iter().enumerate().any(|(other, &(c, r))| {
                    other != index && (point[0] - c[0]).hypot(point[1] - c[1]) < r - 0.5
                })
            };
            let count = (circumference / period).round().max(1.0);
            let turn = 1.0 / count;
            let piece = turn * dash.on / period / DASH_PIECES as f32;
            for k in 0..count as u32 {
                for p in 0..DASH_PIECES {
                    let start = k as f32 * turn + p as f32 * piece;
                    if !hidden(on_screen_circle(centre, radius, start + piece / 2.0)) {
                        self.arc(centre, radius, width, start, piece, colour);
                    }
                }
            }
        }
    }

    /// The area of a group of circles (centre and radius, in physical
    /// pixels) filled once, so overlaps are no darker: a fan about their
    /// mean centre, reaching along each ray to the farthest circle's edge,
    /// while that centre is inside every circle, as it is for the units of
    /// one pack and their minimum range; otherwise one disc each (A128).
    pub(super) fn filled_union(&mut self, circles: &[([f32; 2], f32)], colour: Rgba) {
        let count = circles.len() as f32;
        if count == 0.0 {
            return;
        }
        let mean = circles.iter().fold([0.0, 0.0], |sum, (c, _)| {
            [sum[0] + c[0] / count, sum[1] + c[1] / count]
        });
        let inside_all = circles
            .iter()
            .all(|&(c, r)| (c[0] - mean[0]).hypot(c[1] - mean[1]) < r);
        if !inside_all {
            for &(centre, radius) in circles {
                self.disc(centre, radius, colour);
            }
            return;
        }
        let reach = |turns: f32| {
            let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
            let along = [sin, -cos];
            let farthest = circles
                .iter()
                .map(|&(c, r)| {
                    let d = [c[0] - mean[0], c[1] - mean[1]];
                    let ahead = d[0] * along[0] + d[1] * along[1];
                    let square = ahead * ahead - (d[0] * d[0] + d[1] * d[1]) + r * r;
                    ahead + square.max(0.0).sqrt()
                })
                .fold(0.0, f32::max);
            [mean[0] + along[0] * farthest, mean[1] + along[1] * farthest]
        };
        let steps = 2 * ROUND;
        for k in 0..steps {
            let a = reach(k as f32 / steps as f32);
            let b = reach((k + 1) as f32 / steps as f32);
            self.triangle([mean, a, b], colour);
        }
    }

    /// Part of a ring: from `start` turns to `start + sweep` turns, counted
    /// from straight up the screen and clockwise on it.
    pub(super) fn arc(
        &mut self,
        centre: [f32; 2],
        radius: f32,
        width: f32,
        start: f32,
        sweep: f32,
        colour: Rgba,
    ) {
        let sweep = sweep.clamp(0.0, 1.0);
        if sweep <= 0.0 || !radius.is_finite() {
            return;
        }
        let steps = ((ROUND as f32 * sweep).ceil() as usize).max(1);
        let (inner, outer) = ((radius - width / 2.0).max(0.0), radius + width / 2.0);
        let at =
            |k: usize, r: f32| on_screen_circle(centre, r, start + sweep * k as f32 / steps as f32);
        for k in 0..steps {
            self.quad(
                [
                    at(k, inner),
                    at(k, outer),
                    at(k + 1, outer),
                    at(k + 1, inner),
                ],
                colour,
            );
        }
    }

    /// The rectangle from (`x0`, `y0`) to (`x1`, `y1`) in physical pixels,
    /// upright on the screen; nothing where it has no width or height.
    pub(super) fn screen_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, colour: Rgba) {
        if x1 > x0 && y1 > y0 {
            self.quad([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], colour);
        }
    }

    /// The world rectangle `bounds`, filled.
    pub(super) fn world_rect(&mut self, bounds: &Bounds, colour: Rgba) {
        let screen_box = self.screen_box(bounds);
        self.quad(screen_box.corners(0.0), colour);
    }

    /// The box grown by `grow` pixels, filled.
    pub(super) fn box_fill(&mut self, screen_box: &ScreenBox, grow: f32, colour: Rgba) {
        self.quad(screen_box.corners(grow), colour);
    }

    /// The outline of the box grown by `grow` pixels: a band `width` wide
    /// centred on its edge.
    pub(super) fn box_outline(
        &mut self,
        screen_box: &ScreenBox,
        grow: f32,
        width: f32,
        colour: Rgba,
    ) {
        let outer = screen_box.corners(grow + width / 2.0);
        let inner = screen_box.corners(grow - width / 2.0);
        for k in 0..4 {
            let next = (k + 1) % 4;
            self.quad([outer[k], outer[next], inner[next], inner[k]], colour);
        }
    }

    /// The edges of the box grown by `grow` pixels, dashed, `width` wide.
    pub(super) fn box_dashed_outline(
        &mut self,
        screen_box: &ScreenBox,
        grow: f32,
        width: f32,
        dash: Dash,
        colour: Rgba,
    ) {
        let corners = screen_box.corners(grow);
        for k in 0..4 {
            self.dashed_line(corners[k], corners[(k + 1) % 4], width, dash, colour);
        }
    }
}

/// The point at `radius` from `centre`, `turns` of a full turn clockwise on
/// the screen from straight up.
fn on_screen_circle(centre: [f32; 2], radius: f32, turns: f32) -> [f32; 2] {
    let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
    [centre[0] + radius * sin, centre[1] - radius * cos]
}

/// The pieces each dash of [`Canvas::dashed_outline`] is cut into, each
/// left out on its own where another circle hides it.
const DASH_PIECES: u32 = 4;

/// The sum of two points or directions.
pub(super) fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// `b` - `a`.
pub(super) fn sub(b: [f32; 2], a: [f32; 2]) -> [f32; 2] {
    [b[0] - a[0], b[1] - a[1]]
}

/// The direction from `from` to `to`, of length 1; `None` when they are
/// the same point.
pub(super) fn direction(from: [f32; 2], to: [f32; 2]) -> Option<[f32; 2]> {
    let [dx, dy] = sub(to, from);
    let length = dx.hypot(dy);
    (length > 1e-6 && length.is_finite()).then(|| [dx / length, dy / length])
}

/// A number of the simulation as a float, for drawing only (section 6.8).
pub(super) fn fx(value: Fx) -> f32 {
    value.raw() as f32 / Fx::ONE.raw() as f32
}

/// A point of the simulation as floats.
pub(super) fn point(value: Vec2) -> [f32; 2] {
    [fx(value.x), fx(value.y)]
}
