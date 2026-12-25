//! The rows of the look table and the geometry made from them (SPECS.md
//! section 12.9).

use sim::UnitKind;

use super::{LookRow, Proportions, Rgb, Shape, Triangle, WorldColours};
use crate::mesh::{Corner, Outline, ROUND, at_least_px, circle, on_circle};

/// Section 12.9, in the order of the kinds' numbers.
static LOOK_TABLE: [LookRow; UnitKind::TOTAL] = [
    row(UnitKind::Striker, Shape::Triangle, 10.0),
    row(UnitKind::Sentinel, Shape::Square, 20.0),
    row(UnitKind::Ranger, Shape::NarrowDiamond, 10.0),
    row(UnitKind::Scout, Shape::Ring, 8.0),
    row(UnitKind::Bruiser, Shape::Hexagon, 15.0),
    row(UnitKind::Artillery, Shape::Pentagon, 15.0),
    row(UnitKind::Chaff, Shape::Dot, 5.0),
    row(UnitKind::Sniper, Shape::Plus, 10.0),
    row(UnitKind::Skirmisher, Shape::Chevron, 5.0),
    row(UnitKind::Dragoon, Shape::Octagon, 15.0),
    row(UnitKind::Berserker, Shape::Star, 15.0),
    row(UnitKind::Shield, Shape::Trapezoid, 15.0),
    row(UnitKind::Interceptor, Shape::ThreeArms, 10.0),
    row(UnitKind::Echo, Shape::RingedDot, 12.0),
    row(UnitKind::Seeder, Shape::Semicircle, 12.0),
    row(UnitKind::Summoner, Shape::FramedDot, 15.0),
    row(UnitKind::Thrall, Shape::Teardrop, 6.0),
];

const fn row(kind: UnitKind, shape: Shape, radius: f32) -> LookRow {
    LookRow {
        kind,
        shape,
        radius,
    }
}

/// Section 12.9, "Proportions and times", and the hit flash of section 10.6.
static PROPORTIONS: Proportions = Proportions {
    narrow_diamond_length: 2.0,
    narrow_diamond_width: 11.0 / 10.0,
    ring_hole: 1.0 / 2.0,
    ringed_dot_centre: 1.0 / 2.0,
    ringed_dot_ring_width: 1.0 / 6.0,
    framed_dot_centre: 1.0 / 3.0,
    framed_dot_frame_width: 1.0 / 6.0,
    teardrop_body: 3.0 / 5.0,
    arm_width: 1.0 / 3.0,
    star_inner: 1.0 / 2.0,
    trapezoid_top: 1.0 / 2.0,
    health_bar_width: 2.0,
    health_bar_height: 1.0 / 4.0,
    health_bar_min_px: 3.0,
    health_bar_gap: 1.0 / 2.0,
    status_mark: 2.0,
    level_outline: [1.0 / 4.0, 5.0 / 16.0, 3.0 / 8.0],
    level_outline_min_px: 2.0,
    splash_ring_ms: 300,
    death_mark_ms: 600,
    hit_flash_ms: 100,
    damage_number_rise_points: 12.0,
    damage_number_ms: 600,
    damage_number_fade_ms: 200,
    projectile_min_px: 2.0,
    bullet_radius: 2.0,
    laser_length: 12.0,
    laser_width: 1.5,
    rocket_length: 8.0,
    rocket_width: 4.0,
    pulse_radius: 4.0,
    pulse_min_px: 3.0,
    canister_size: 4.0,
    canister_min_px: 3.0,
    frozen_ring: 5.0 / 4.0,
    state_outline: 3.0 / 2.0,
    state_outline_min_px: 4.0,
    shot_line_px: 2.0,
    shot_line_ms: 150,
};

/// Sections 12.6, 12.9 and 12.12.
static WORLD_COLOURS: WorldColours = WorldColours {
    ground: Rgb::hex(0x1B1E24),
    outside: Rgb::hex(0x14171C),
    arena_edge: Rgb::hex(0x3A424E),
    grid: Rgb::hex(0x262B33),
    light: Rgb::hex(0xE8ECF1),
    debug_reachable: Rgb::hex(0x5AB0FF),
    debug_unreached: Rgb::hex(0xFF5C8A),
    debug_uniform_grid: Rgb::hex(0xE8B84A),
    wall: Rgb::hex(0x6B7686),
    deploy_zone_line: Rgb::hex(0x8FA3B8),
    death_mark: Rgb::hex(0xA9B4C2),
    min_range: Rgb::hex(0xFF4D4D),
    level_silver: Rgb::hex(0xB8C2CF),
    level_gold: Rgb::hex(0xFFE680),
    level_ruby: Rgb::hex(0xE8274B),
    pattern_ink: Rgb::hex(0x14171C),
};

/// The row of `kind`.
pub fn look(kind: UnitKind) -> &'static LookRow {
    // One row per kind, in the order of the kinds' numbers, so a kind's
    // number is always a row.
    &LOOK_TABLE[kind as usize]
}

/// The whole table, in the order of section 12.9, which is the order of the
/// kinds' numbers: `look_table()[kind as usize]` is the row of `kind`, the
/// Thrall's, a spawned kind's, among them.
pub fn look_table() -> &'static [LookRow; UnitKind::TOTAL] {
    &LOOK_TABLE
}

/// The proportions and times of section 12.9.
pub fn proportions() -> &'static Proportions {
    &PROPORTIONS
}

/// The colours of the world (sections 12.6, 12.9 and 12.12).
pub fn world_colours() -> &'static WorldColours {
    &WORLD_COLOURS
}

/// The shape of `kind` as triangles inside the circle of radius 1 about the
/// origin, facing along +x; a round edge is a polygon fine enough to look
/// round. The renderer scales it by the kind's radius and turns it to the
/// unit's facing, and the team's pattern with it
/// ([`crate::team::pattern_mesh`] is in the same frame); `ui` scales it to
/// an icon. Both paint this and nothing else for a kind, so a changed row
/// changes both (UI9).
///
/// The triangles do not overlap, so a translucent fill is even, and each is
/// wound the same way: with the coordinates as given, (b - a) x (c - a) > 0.
/// Every shape reaches the circle, so size shows the radius.
pub fn kind_mesh(kind: UnitKind) -> Vec<Triangle> {
    shape_mesh(look(kind).shape, &PROPORTIONS)
}

/// The edges of `kind`'s shape as closed loops, in the frame of
/// [`kind_mesh`], the outside edge first: what is left of a unit drawn as
/// its outline only (section 12.9, an intangible unit).
pub(crate) fn kind_edges(kind: UnitKind) -> Vec<Vec<[f32; 2]>> {
    shape_parts(look(kind).shape, &PROPORTIONS)
        .into_iter()
        .flat_map(Outline::into_loops)
        .collect()
}

/// Section 12.6: "A rim in the team's colour, r / 10 wide and never less
/// than one pixel, runs just inside the shape's edge, and the pattern is
/// not drawn on it, so the outline of a thin shape stays whole." The rim of
/// `kind` on a unit `radius_px` pixels in radius, in the frame of
/// [`kind_mesh`] and wound like it.
///
/// The rim follows every edge of the shape: the ring's hole has one as well
/// as its outside, and the three arms one along all their sides. It is
/// r / 10 wide, or 1 / `radius_px` where that is more, measured straight
/// across each edge; it reaches into outer corners and is a little wider
/// round inner ones. Where it leaves no room inside the shape, as on the
/// thin arms of a small plus sign, the rim is the whole shape. With
/// [`inside_rim_mesh`] it makes up [`kind_mesh`] exactly, each point once.
///
/// A unit is meant to be drawn with [`kind_mesh`] in the team's colour, then
/// the pattern clipped to [`inside_rim_mesh`] (for example through the
/// stencil); the rim is then the shape's own colour and needs no drawing.
/// This mesh is for a painter that draws the rim over the pattern instead,
/// clipping the pattern to the shape, and for the tests. `radius_px` that is
/// not a positive, finite number gives the rim of r / 10.
pub fn rim_mesh(kind: UnitKind, radius_px: f32) -> Vec<Triangle> {
    rim_and_inside(kind, radius_px).0
}

/// What the rim of [`rim_mesh`] encloses: the part of `kind`'s shape where
/// the team's pattern is drawn, on a unit `radius_px` pixels in radius, in
/// the frame of [`kind_mesh`] and wound like it. Empty where the rim leaves
/// no room, so no pattern is drawn.
///
/// The renderer fills [`kind_mesh`] with the team's colour and paints the
/// pattern ([`crate::team::pattern_mesh`], given the same `radius_px`)
/// clipped to this mesh, so the pattern stays off the rim and the rim shows
/// in the team's colour without a draw of its own. A translucent unit is
/// then even, because no point is painted twice in the team's colour.
pub fn inside_rim_mesh(kind: UnitKind, radius_px: f32) -> Vec<Triangle> {
    rim_and_inside(kind, radius_px).1
}

/// The rim of `kind` and what it encloses, on a unit `radius_px` pixels in
/// radius: the rim's measures are the team table's (section 12.6).
fn rim_and_inside(kind: UnitKind, radius_px: f32) -> (Vec<Triangle>, Vec<Triangle>) {
    let measures = crate::team::pattern_proportions();
    let width = at_least_px(measures.rim_width, measures.rim_min_px, radius_px);
    let mut rim = Vec::new();
    let mut inside = Vec::new();
    // Each part has its own rim: where one is too thin to hold a pattern,
    // as the Echo's ring and the Summoner's frame are, the others still show
    // it.
    if look(kind).shape == Shape::Semicircle {
        return semicircle_rim(width);
    }
    for part in shape_parts(look(kind).shape, &PROPORTIONS) {
        let (part_rim, part_inside) = part.rim(width);
        rim.extend(part_rim);
        inside.extend(part_inside);
    }
    (rim, inside)
}

/// The triangles of `shape`.
fn shape_mesh(shape: Shape, p: &Proportions) -> Vec<Triangle> {
    shape_parts(shape, p)
        .iter()
        .flat_map(Outline::mesh)
        .collect()
}

/// The parts `shape` is made of, which do not touch: one for every shape
/// but the Echo's and the Summoner's, whose ring or frame and centre are
/// two.
fn shape_parts(shape: Shape, p: &Proportions) -> Vec<Outline> {
    match shape {
        Shape::RingedDot => vec![
            ring(1.0 - p.ringed_dot_ring_width),
            Outline::convex(circle([0.0, 0.0], p.ringed_dot_centre, ROUND)),
        ],
        Shape::FramedDot => vec![
            frame(p.framed_dot_frame_width),
            Outline::convex(circle([0.0, 0.0], p.framed_dot_centre, ROUND)),
        ],
        _ => vec![shape_outline(shape, p)],
    }
}

/// Section 12.9: "each polygon is the regular one with its corners on the
/// circle of radius r". Where the spec does not say which way a polygon is
/// turned, it is turned as in the mockups: the triangle, the pentagon, the
/// hexagon and the star have a corner at the front, the square and the
/// octagon a side.
fn shape_outline(shape: Shape, p: &Proportions) -> Outline {
    match shape {
        Shape::Triangle => Outline::convex(regular(3, 0.0)),
        Shape::Square => Outline::convex(regular(4, 1.0 / 8.0)),
        Shape::Pentagon => Outline::convex(regular(5, 0.0)),
        Shape::Hexagon => Outline::convex(regular(6, 0.0)),
        Shape::Octagon => Outline::convex(regular(8, 1.0 / 16.0)),
        Shape::NarrowDiamond => {
            let (half_length, half_width) =
                (p.narrow_diamond_length / 2.0, p.narrow_diamond_width / 2.0);
            Outline::convex(vec![
                [half_length, 0.0],
                [0.0, half_width],
                [-half_length, 0.0],
                [0.0, -half_width],
            ])
        }
        Shape::Ring => ring(p.ring_hole),
        Shape::Dot => Outline::convex(circle([0.0, 0.0], 1.0, ROUND)),
        Shape::Plus => plus(p.arm_width / 2.0),
        Shape::Chevron => {
            // A triangle whose back is notched to its centre.
            let mut outline = Outline::default();
            let edge = outline.push_loop(vec![on(0.0), on(1.0 / 3.0), [0.0, 0.0], on(2.0 / 3.0)]);
            outline.push_fan(edge, &[0, 1, 2]);
            outline.push_fan(edge, &[0, 2, 3]);
            outline
        }
        Shape::Star => {
            let mut outline = Outline::default();
            let edge = outline.push_loop(
                (0..10)
                    .map(|k| {
                        let radius = if k % 2 == 0 { 1.0 } else { p.star_inner };
                        on_circle([0.0, 0.0], radius, k as f32 / 10.0)
                    })
                    .collect(),
            );
            for k in 0..10 {
                let corner = |index| Corner::Loop { which: edge, index };
                outline.push_triangle([Corner::Fixed([0.0, 0.0]), corner(k), corner((k + 1) % 10)]);
            }
            outline
        }
        Shape::Trapezoid => Outline::convex(trapezoid(p.trapezoid_top).to_vec()),
        Shape::ThreeArms => three_arms(p.arm_width / 2.0),
        // Its two parts are in `shape_parts`; this is the ring.
        Shape::RingedDot => ring(1.0 - p.ringed_dot_ring_width),
        // Its two parts are in `shape_parts`; this is the frame.
        Shape::FramedDot => frame(p.framed_dot_frame_width),
        Shape::Teardrop => Outline::convex(teardrop(p.teardrop_body)),
        // The front half of the disc: its round edge from a quarter turn on
        // one side of the facing to a quarter turn on the other, closed by
        // the diameter across the centre (A159).
        Shape::Semicircle => Outline::convex(semicircle_edge()),
    }
}

/// The corners of the semicircle's round edge: from a quarter turn on one
/// side of the facing to a quarter turn on the other.
fn semicircle_edge() -> Vec<[f32; 2]> {
    (0..=ROUND / 2)
        .map(|k| on(k as f32 / ROUND as f32 - 0.25))
        .collect()
}

/// The rim of the semicircle, `width` wide, and what it encloses.
///
/// Moving every edge inward corner by corner, as [`Outline::rim`] does,
/// has no answer here: the flat side moved inward cuts off the ends of the
/// round edge, so the inside has fewer corners than the shape. The inside
/// is instead worked out whole: the round edge moved inward, cut by the
/// flat side moved inward. The rim is then, along the round edge, the band
/// between each of its sides and the moved one; along the flat side, the
/// band between it and the moved one; and at each end, where the two meet,
/// the corner piece as a fan about the inside's own corner there. Where the
/// width leaves no room, the whole shape is rim.
fn semicircle_rim(width: f32) -> (Vec<Triangle>, Vec<Triangle>) {
    let outer = semicircle_edge();
    let whole = || (Outline::convex(semicircle_edge()).mesh(), Vec::new());
    let last = outer.len() - 1;
    // A side of the round edge is cos(half its angle) from the centre, so
    // moved inward by `width` its corners are this far out.
    let reach = 1.0 - width / (std::f32::consts::PI / ROUND as f32).cos();
    let moved: Vec<[f32; 2]> = outer.iter().map(|p| [p[0] * reach, p[1] * reach]).collect();
    // The first moved corner ahead of the moved flat side; the shape is the
    // same on both sides of the facing, so the last is its mirror image.
    let Some(first) = (1..=last / 2).find(|&k| moved[k][0] > width) else {
        return whole();
    };
    if !(width > 0.0 && reach > 0.0) {
        return whole();
    }
    let end = last - first;
    // Where the moved flat side crosses the moved round edge.
    let cut = |inside: [f32; 2], outside: [f32; 2]| {
        let t = (width - outside[0]) / (inside[0] - outside[0]);
        [width, outside[1] + t * (inside[1] - outside[1])]
    };
    let low = cut(moved[first], moved[first - 1]);
    let high = cut(moved[end], moved[end + 1]);

    let mut inner = vec![low];
    inner.extend_from_slice(&moved[first..=end]);
    inner.push(high);
    let inside = Outline::convex(inner).mesh();

    let mut rim = Vec::new();
    for k in 0..first {
        rim.push([low, outer[k], outer[k + 1]]);
    }
    rim.push([low, outer[first], moved[first]]);
    for k in first..end {
        rim.push([outer[k], outer[k + 1], moved[k + 1]]);
        rim.push([outer[k], moved[k + 1], moved[k]]);
    }
    rim.push([high, moved[end], outer[end]]);
    for k in end..last {
        rim.push([high, outer[k], outer[k + 1]]);
    }
    rim.push([outer[last], outer[0], low]);
    rim.push([outer[last], low, high]);
    // A cut that falls on a corner leaves a piece with no area.
    let real = |t: &Triangle| crate::mesh::doubled_area(t) > 1e-7;
    if !inside.iter().all(real) {
        return whole();
    }
    rim.retain(real);
    (rim, inside)
}

/// The point on the circle of radius 1 at `turns` of a full turn from +x.
fn on(turns: f32) -> [f32; 2] {
    on_circle([0.0, 0.0], 1.0, turns)
}

/// The regular polygon of `corners` corners on the circle, the first at
/// `first` turns from the facing.
fn regular(corners: usize, first: f32) -> Vec<[f32; 2]> {
    (0..corners)
        .map(|k| on(first + k as f32 / corners as f32))
        .collect()
}

/// How far an arm of half-width `half` reaches along its middle, so that its
/// end's corners are on the circle and the arm stays inside it.
fn arm_end(half: f32) -> f32 {
    (1.0 - half * half).sqrt()
}

/// The rectangle from `x0` to `x1` along the direction `turns` from the
/// facing, `half` to either side of it.
fn arm(x0: f32, x1: f32, half: f32, turns: f32) -> [[f32; 2]; 4] {
    let [cos, sin] = on(turns);
    let place = |x: f32, y: f32| [x * cos - y * sin, x * sin + y * cos];
    [
        place(x0, -half),
        place(x1, -half),
        place(x1, half),
        place(x0, half),
    ]
}

/// The ring between the circle and the hole of radius `hole`. The hole's
/// edge runs the other way round, so the ring is on its left.
fn ring(hole: f32) -> Outline {
    let mut outline = Outline::default();
    let outside = outline.push_loop(circle([0.0, 0.0], 1.0, ROUND));
    let mut inside = circle([0.0, 0.0], hole, ROUND);
    inside.reverse();
    let inside = outline.push_loop(inside);
    // Corner k of the hole's circle, counted the way of growing angles.
    let hole_corner = |k: usize| Corner::Loop {
        which: inside,
        index: ROUND - 1 - k,
    };
    let outside_corner = |k: usize| Corner::Loop {
        which: outside,
        index: k,
    };
    for k in 0..ROUND {
        let next = (k + 1) % ROUND;
        outline.push_triangle([hole_corner(k), outside_corner(k), outside_corner(next)]);
        outline.push_triangle([hole_corner(k), outside_corner(next), hole_corner(next)]);
    }
    outline
}

/// The square with its corners on the circle and a side at the front, as a
/// frame `width` wide: the ring of straight sides. The hole's edge runs the
/// other way round, so the frame is on its left.
fn frame(width: f32) -> Outline {
    let square = regular(4, 1.0 / 8.0);
    // The hole's sides are `width` nearer the centre than the square's.
    let hole = 1.0 - width / std::f32::consts::FRAC_1_SQRT_2;
    let mut outline = Outline::default();
    let mut inside: Vec<[f32; 2]> = square.iter().map(|p| [p[0] * hole, p[1] * hole]).collect();
    inside.reverse();
    let corners = square.len();
    let outside = outline.push_loop(square);
    let inside = outline.push_loop(inside);
    // Corner k of the hole, counted the way of growing angles.
    let hole_corner = |k: usize| Corner::Loop {
        which: inside,
        index: corners - 1 - k,
    };
    let outside_corner = |k: usize| Corner::Loop {
        which: outside,
        index: k,
    };
    for k in 0..corners {
        let next = (k + 1) % corners;
        outline.push_triangle([hole_corner(k), outside_corner(k), outside_corner(next)]);
        outline.push_triangle([hole_corner(k), outside_corner(next), hole_corner(next)]);
    }
    outline
}

/// The teardrop: a circle of radius `body` whose back touches the circle of
/// radius 1, drawn out to a point at the front on that circle by the two
/// lines from the point that touch the body. Its corners are the point and
/// the body's round edge from one of those lines to the other.
fn teardrop(body: f32) -> Vec<[f32; 2]> {
    let centre = [body - 1.0, 0.0];
    // The angle at the body's centre between the facing and the place where
    // a line from the point touches the body, as a part of a full turn.
    let touch = (body / (1.0 - centre[0])).acos() / std::f32::consts::TAU;
    let round = 1.0 - 2.0 * touch;
    let steps = (round * ROUND as f32).ceil();
    let mut outline = vec![on(0.0)];
    outline.extend(
        (0..=steps as usize).map(|k| on_circle(centre, body, touch + round * k as f32 / steps)),
    );
    outline
}

/// The plus sign: a bar along the facing and two half-bars across it, which
/// meet without covering each other. Its edge runs round the four arms,
/// from the front arm's end.
fn plus(half: f32) -> Outline {
    let end = arm_end(half);
    let mut outline = Outline::default();
    let edge = outline.push_loop(vec![
        [end, -half],
        [end, half],
        [half, half],
        [half, end],
        [-half, end],
        [-half, half],
        [-end, half],
        [-end, -half],
        [-half, -half],
        [-half, -end],
        [half, -end],
        [half, -half],
    ]);
    outline.push_fan(edge, &[7, 0, 1, 6]);
    outline.push_fan(edge, &[2, 3, 4, 5]);
    outline.push_fan(edge, &[8, 9, 10, 11]);
    outline
}

/// Three arms 120 degrees apart, one along the facing. Where they meet, the
/// sides of neighbouring arms cross on the line halfway between them, at
/// `half / sin 60°` from the centre; those three points make a triangle,
/// and each arm is the rectangle from that triangle's side to the circle.
/// The edge runs round the arms: for each, the point where it meets the arm
/// before it, and its end's two corners.
fn three_arms(half: f32) -> Outline {
    let hub = half / (std::f32::consts::FRAC_PI_3).sin();
    let (start, end) = (hub / 2.0, arm_end(half));
    let mut outline = Outline::default();
    let edge = outline.push_loop(
        (0..3)
            .flat_map(|k| {
                let [meet, right, left, _] = arm(start, end, half, k as f32 / 3.0);
                [meet, right, left]
            })
            .collect(),
    );
    outline.push_fan(edge, &[0, 3, 6]);
    for k in 0..3 {
        outline.push_fan(edge, &[3 * k, 3 * k + 1, 3 * k + 2, (3 * k + 3) % 9]);
    }
    outline
}

/// The trapezoid, wide side at the base: the base at the back between the
/// corners of the triangle's back (120 and 240 degrees), the top at the
/// front, `top` times as wide, with its corners on the circle too. Section
/// 12.9 gives the ratio and not where the base lies; this is the mockups'.
fn trapezoid(top: f32) -> [[f32; 2]; 4] {
    let [back_x, base_half] = on(1.0 / 3.0);
    let top_half = base_half * top;
    let top_x = arm_end(top_half);
    [
        [top_x, -top_half],
        [top_x, top_half],
        [back_x, base_half],
        [back_x, -base_half],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The proportions reach the geometry: a changed row changes the shape
    /// (UI9), so the table, not a constant in the code, decides.
    #[test]
    fn the_shapes_follow_the_proportions() {
        let mut wide = PROPORTIONS;
        wide.narrow_diamond_width = 1.6;
        wide.ring_hole = 0.25;
        let diamond = shape_mesh(Shape::NarrowDiamond, &wide);
        assert!(diamond.iter().flatten().any(|v| (v[1] - 0.8).abs() < 1e-6));
        let ring = shape_mesh(Shape::Ring, &wide);
        let nearest = ring
            .iter()
            .flatten()
            .map(|v| v[0].hypot(v[1]))
            .fold(f32::MAX, f32::min);
        assert!((nearest - 0.25).abs() < 1e-6);
    }

    /// The Echo's two measures reach its geometry too.
    #[test]
    fn the_echos_shape_follows_its_proportions() {
        let mut changed = PROPORTIONS;
        changed.ringed_dot_centre = 0.3;
        changed.ringed_dot_ring_width = 0.25;
        let mesh = shape_mesh(Shape::RingedDot, &changed);
        let mut radii: Vec<f32> = mesh.iter().flatten().map(|v| v[0].hypot(v[1])).collect();
        radii.sort_by(f32::total_cmp);
        radii.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
        // The centre of the disc's fan is one of its own corners, so the
        // radii are the disc's edge, the ring's inner edge and the circle.
        assert_eq!(radii.len(), 3);
        for (radius, expected) in radii.iter().zip([0.3, 0.75, 1.0]) {
            assert!((radius - expected).abs() < 1e-5, "{radius}");
        }
    }
}
