//! The rows of the look table and the geometry made from them (SPECS.md
//! section 12.9).
//!
//! Owned by package 11, which fills in every body in this file and adds the
//! tests that compare the rows with section 12.9 and the colours with
//! section 12.12.

mod mesh;

use sim::UnitKind;

use self::mesh::{ROUND, circle, on_circle, push_annulus, push_fan};
use super::{LookRow, Proportions, Rgb, Shape, Triangle, WorldColours};

/// Section 12.9, in the order of the kinds' numbers.
static LOOK_TABLE: [LookRow; UnitKind::COUNT] = [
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
    arm_width: 1.0 / 3.0,
    star_inner: 1.0 / 2.0,
    trapezoid_top: 1.0 / 2.0,
    health_bar_width: 2.0,
    health_bar_height: 1.0 / 4.0,
    health_bar_min_px: 3.0,
    health_bar_gap: 1.0 / 2.0,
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
};

/// Sections 12.6, 12.9 and 12.12.
static WORLD_COLOURS: WorldColours = WorldColours {
    ground: Rgb::hex(0x1B1E24),
    wall: Rgb::hex(0x6B7686),
    deploy_zone_line: Rgb::hex(0x8FA3B8),
    death_mark: Rgb::hex(0xA9B4C2),
    pattern_ink: Rgb::hex(0x14171C),
};

/// The row of `kind`.
pub fn look(kind: UnitKind) -> &'static LookRow {
    // The table has one row per kind, so a kind's number is always a row.
    &LOOK_TABLE[kind as usize]
}

/// The whole table, in the order of section 12.9, which is the order of the
/// kinds' numbers: `look_table()[kind as usize]` is the row of `kind`.
pub fn look_table() -> &'static [LookRow; UnitKind::COUNT] {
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

/// Section 12.9: "each polygon is the regular one with its corners on the
/// circle of radius r". Where the spec does not say which way a polygon is
/// turned, it is turned as in the mockups: the triangle, the pentagon, the
/// hexagon and the star have a corner at the front, the square and the
/// octagon a side.
fn shape_mesh(shape: Shape, p: &Proportions) -> Vec<Triangle> {
    let mut mesh = Vec::new();
    match shape {
        Shape::Triangle => push_fan(&mut mesh, &regular(3, 0.0)),
        Shape::Square => push_fan(&mut mesh, &regular(4, 1.0 / 8.0)),
        Shape::Pentagon => push_fan(&mut mesh, &regular(5, 0.0)),
        Shape::Hexagon => push_fan(&mut mesh, &regular(6, 0.0)),
        Shape::Octagon => push_fan(&mut mesh, &regular(8, 1.0 / 16.0)),
        Shape::NarrowDiamond => {
            let (half_length, half_width) =
                (p.narrow_diamond_length / 2.0, p.narrow_diamond_width / 2.0);
            push_fan(
                &mut mesh,
                &[
                    [half_length, 0.0],
                    [0.0, half_width],
                    [-half_length, 0.0],
                    [0.0, -half_width],
                ],
            );
        }
        Shape::Ring => push_annulus(&mut mesh, p.ring_hole, 1.0),
        Shape::Dot => push_fan(&mut mesh, &circle([0.0, 0.0], 1.0, ROUND)),
        Shape::Plus => push_plus(&mut mesh, p.arm_width / 2.0),
        Shape::Chevron => {
            // A triangle whose back is notched to its centre.
            let [front, left, right] = [on(0.0), on(1.0 / 3.0), on(2.0 / 3.0)];
            mesh.push([front, left, [0.0, 0.0]]);
            mesh.push([front, [0.0, 0.0], right]);
        }
        Shape::Star => {
            let outline: Vec<[f32; 2]> = (0..10)
                .map(|k| {
                    let radius = if k % 2 == 0 { 1.0 } else { p.star_inner };
                    on_circle([0.0, 0.0], radius, k as f32 / 10.0)
                })
                .collect();
            for k in 0..outline.len() {
                let next = (k + 1) % outline.len();
                mesh.push([[0.0, 0.0], outline[k], outline[next]]);
            }
        }
        Shape::Trapezoid => push_fan(&mut mesh, &trapezoid(p.trapezoid_top)),
        Shape::ThreeArms => push_three_arms(&mut mesh, p.arm_width / 2.0),
    }
    mesh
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

/// The plus sign: a bar along the facing and two half-bars across it, which
/// meet without covering each other.
fn push_plus(mesh: &mut Vec<Triangle>, half: f32) {
    let end = arm_end(half);
    push_fan(mesh, &arm(-end, end, half, 0.0));
    push_fan(mesh, &arm(half, end, half, 0.25));
    push_fan(mesh, &arm(half, end, half, 0.75));
}

/// Three arms 120 degrees apart, one along the facing. Where they meet, the
/// sides of neighbouring arms cross on the line halfway between them, at
/// `half / sin 60°` from the centre; those three points make a triangle,
/// and each arm is the rectangle from that triangle's side to the circle.
fn push_three_arms(mesh: &mut Vec<Triangle>, half: f32) {
    let hub = half / (std::f32::consts::FRAC_PI_3).sin();
    push_fan(
        mesh,
        &[
            on_circle([0.0, 0.0], hub, 1.0 / 6.0),
            on_circle([0.0, 0.0], hub, 3.0 / 6.0),
            on_circle([0.0, 0.0], hub, 5.0 / 6.0),
        ],
    );
    let (start, end) = (hub / 2.0, arm_end(half));
    for k in 0..3 {
        push_fan(mesh, &arm(start, end, half, k as f32 / 3.0));
    }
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
}
