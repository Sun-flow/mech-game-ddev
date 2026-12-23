//! The shapes of section 12.9 and the patterns of section 12.6 as the meshes
//! that the renderer and `ui` paint (UI8, UI9), measured against the spec.
//!
//! Both meshes are in the unit's own frame: radius 1, facing along +x, y
//! growing downward. "Up the screen" is -y, so a unit that faces up has its
//! left at -x; turned to face +x, its left is -y.

use render::look::Triangle;
use render::team::Pattern;
use settings::TeamPatterns;
use sim::UnitKind;

use std::f32::consts::PI;

// ---------------------------------------------------------------------------
// Measuring a mesh.
// ---------------------------------------------------------------------------

fn cross(o: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

fn area(mesh: &[Triangle]) -> f32 {
    mesh.iter().map(|[a, b, c]| cross(*a, *b, *c) / 2.0).sum()
}

fn contains(triangle: &Triangle, p: [f32; 2]) -> bool {
    let [a, b, c] = *triangle;
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive)
}

/// How many triangles of the mesh cover the point.
fn cover(mesh: &[Triangle], p: [f32; 2]) -> usize {
    mesh.iter().filter(|t| contains(t, p)).count()
}

fn inked(mesh: &[Triangle], p: [f32; 2]) -> bool {
    cover(mesh, p) > 0
}

/// Inked at the point or a hair's breadth from it: a point that falls on
/// the edge two triangles share may, by rounding, be in neither.
fn inked_near(mesh: &[Triangle], p: [f32; 2]) -> bool {
    const HAIR: f32 = 1e-5;
    [
        [0.0, 0.0],
        [HAIR, 0.0],
        [-HAIR, 0.0],
        [0.0, HAIR],
        [0.0, -HAIR],
    ]
    .iter()
    .any(|d| inked(mesh, [p[0] + d[0], p[1] + d[1]]))
}

fn polar(radius: f32, degrees: f32) -> [f32; 2] {
    let a = degrees.to_radians();
    [radius * a.cos(), radius * a.sin()]
}

fn norm(p: [f32; 2]) -> f32 {
    p[0].hypot(p[1])
}

fn vertices(mesh: &[Triangle]) -> impl Iterator<Item = [f32; 2]> + '_ {
    mesh.iter().flatten().copied()
}

/// Sample points on a grid that no edge of any mesh here runs along: the
/// offsets are irrational in the meshes' units, and differ between x and y
/// so that no point lies on a diagonal through the centre.
fn grid(step: f32) -> impl Iterator<Item = [f32; 2]> {
    let n = (2.0 / step) as i32;
    let (dx, dy) = (step * 0.381_966, step * 0.723_607);
    (0..n).flat_map(move |i| {
        (0..n).map(move |j| [-1.0 + dx + i as f32 * step, -1.0 + dy + j as f32 * step])
    })
}

/// A measure of a mesh that does not change when it is turned about the
/// centre: for each of ten circles about the centre, out to 0.95, the share
/// of the circle that is covered and the number of covered arcs.
fn turn_free_profile(mesh: &[Triangle]) -> Vec<(f32, usize)> {
    const STEPS: usize = 720;
    (0..10)
        .map(|i| {
            let radius = 0.05 + 0.1 * i as f32;
            let covered: Vec<bool> = (0..STEPS)
                .map(|k| {
                    inked(
                        mesh,
                        polar(radius, (k as f32 + 0.37) * 360.0 / STEPS as f32),
                    )
                })
                .collect();
            let share = covered.iter().filter(|c| **c).count() as f32 / STEPS as f32;
            let arcs = (0..STEPS)
                .filter(|&k| covered[k] && !covered[(k + STEPS - 1) % STEPS])
                .count();
            (share, arcs)
        })
        .collect()
}

/// Two meshes are told apart however each is turned: their profiles differ
/// by more than a sliver somewhere.
fn told_apart(a: &[(f32, usize)], b: &[(f32, usize)]) -> bool {
    a.iter()
        .zip(b)
        .any(|((sa, na), (sb, nb))| (sa - sb).abs() > 0.05 || na != nb)
}

/// Every triangle is wound the same way, (b - a) x (c - a) > 0, and has
/// some area.
fn assert_wound_and_whole(mesh: &[Triangle], what: &str) {
    for (index, [a, b, c]) in mesh.iter().enumerate() {
        let doubled = cross(*a, *b, *c);
        assert!(doubled > 1e-6, "{what}: triangle {index} {a:?} {b:?} {c:?}");
    }
}

/// No point is covered twice, so a translucent fill is even.
fn assert_no_overlap(mesh: &[Triangle], what: &str) {
    for p in grid(0.01) {
        assert!(cover(mesh, p) <= 1, "{what}: {p:?} is covered twice");
    }
}

// ---------------------------------------------------------------------------
// Section 12.9: the shapes.
// ---------------------------------------------------------------------------

fn shape_of(kind: UnitKind) -> Vec<Triangle> {
    render::look::kind_mesh(kind)
}

#[test]
fn section_12_9_every_shape_is_inside_the_circle_and_reaches_it() {
    for kind in UnitKind::EVERY {
        let mesh = shape_of(kind);
        assert!(!mesh.is_empty(), "{kind:?}");
        let farthest = vertices(&mesh).map(norm).fold(0.0, f32::max);
        assert!(farthest <= 1.0 + 1e-5, "{kind:?} reaches {farthest}");
        assert!(farthest >= 1.0 - 1e-4, "{kind:?} reaches only {farthest}");
    }
}

#[test]
fn section_12_9_every_shape_is_wound_one_way_and_covers_each_point_once() {
    for kind in UnitKind::EVERY {
        let mesh = shape_of(kind);
        assert_wound_and_whole(&mesh, &format!("{kind:?}"));
        assert_no_overlap(&mesh, &format!("{kind:?}"));
    }
}

/// The area of each shape from the proportions of section 12.9, with r = 1.
#[test]
fn section_12_9_every_shape_has_the_area_of_its_proportions() {
    let s3 = 3.0_f32.sqrt();
    // The plus sign's and the three arms' arms are 1/3 wide and end where
    // their corners meet the circle.
    let half_arm = 1.0_f32 / 6.0;
    let arm_end = (1.0 - half_arm * half_arm).sqrt();
    // The three arms meet in a small triangle whose corners lie between the
    // arms, at half_arm / sin 60 degrees from the centre.
    let hub = half_arm / (PI / 3.0).sin();
    let three_arms = 3.0 * (arm_end - hub / 2.0) * 2.0 * half_arm + 3.0 * s3 / 4.0 * hub * hub;
    // The trapezoid: its base between the corners at 120 and 240 degrees,
    // its top half as wide, both on the circle.
    let (base, top) = (s3, s3 / 2.0);
    let top_x = (1.0 - (top / 2.0) * (top / 2.0)).sqrt();
    let trapezoid = (base + top) / 2.0 * (top_x + 0.5);
    let expected = [
        (UnitKind::Striker, 3.0 * s3 / 4.0, 1e-3),
        (UnitKind::Sentinel, 2.0, 1e-3),
        (UnitKind::Ranger, 2.0 * 1.1 / 2.0, 1e-3),
        (UnitKind::Scout, PI * (1.0 - 0.25), 0.01),
        (UnitKind::Bruiser, 3.0 * s3 / 2.0, 1e-3),
        (UnitKind::Artillery, 2.5 * (2.0 * PI / 5.0).sin(), 1e-3),
        (UnitKind::Chaff, PI, 0.01),
        (
            UnitKind::Sniper,
            2.0 * (2.0 * arm_end * 2.0 * half_arm) - 4.0 * half_arm * half_arm,
            1e-3,
        ),
        // The triangle less the notch between its back corners and the
        // centre.
        (UnitKind::Skirmisher, 3.0 * s3 / 4.0 - s3 / 4.0, 1e-3),
        (UnitKind::Dragoon, 2.0 * 2.0_f32.sqrt(), 1e-3),
        // Ten triangles between an outer corner, an inner corner at 1/2 and
        // the centre.
        (
            UnitKind::Berserker,
            10.0 * 0.5 * 0.5 * (PI / 5.0).sin(),
            1e-3,
        ),
        (UnitKind::Shield, trapezoid, 1e-3),
        (UnitKind::Interceptor, three_arms, 1e-3),
    ];
    for (kind, want, tolerance) in expected {
        let got = area(&shape_of(kind));
        assert!(
            (got - want).abs() <= tolerance * want.max(1.0),
            "{kind:?}: area {got}, expected {want}"
        );
    }
}

/// Section 12.9 and A86: "No two kinds are the same shape turned." However
/// each shape is turned, no other kind's shape covers the same.
#[test]
fn section_12_9_no_two_kinds_are_the_same_shape_turned() {
    let profiles: Vec<_> = render::look::look_table()
        .iter()
        .map(|row| (row.kind, turn_free_profile(&shape_of(row.kind))))
        .collect();
    for (i, (a, pa)) in profiles.iter().enumerate() {
        for (b, pb) in &profiles[i + 1..] {
            assert!(told_apart(pa, pb), "{a:?} and {b:?} look alike turned");
        }
    }
}

/// "a round edge is a polygon fine enough to look round": the polygon
/// strays from the circle by at most 1/200 of the radius.
#[test]
fn section_12_9_a_round_edge_looks_round() {
    let dot = shape_of(UnitKind::Chaff);
    let ring = shape_of(UnitKind::Scout);
    for k in 0..720 {
        let degrees = k as f32 / 2.0 + 0.13;
        assert!(inked(&dot, polar(0.995, degrees)), "Chaff at {degrees}");
        assert!(inked(&ring, polar(0.995, degrees)), "Scout at {degrees}");
        assert!(
            !inked(&ring, polar(0.497, degrees)),
            "Scout's hole at {degrees}"
        );
        assert!(inked(&ring, polar(0.503, degrees)), "Scout at {degrees}");
    }
}

/// Section 12.9: "the Echo is a filled circle of radius r / 2 inside a ring
/// of outer radius r and width r / 6, which has no front, as the Scout's
/// ring has none, and differs from it by its filled centre" (A148).
#[test]
fn section_12_9_the_echo_is_a_filled_circle_inside_a_ring() {
    let echo = shape_of(UnitKind::Echo);
    let scout = shape_of(UnitKind::Scout);
    let inner_edge = 1.0 - 1.0 / 6.0;
    for k in 0..720 {
        // The same at every angle: it has no front.
        let degrees = k as f32 / 2.0 + 0.13;
        for radius in [0.02, 0.25, 0.497] {
            assert!(inked(&echo, polar(radius, degrees)), "centre: {radius}");
            assert!(!inked(&scout, polar(radius, degrees)), "Scout: {radius}");
        }
        for radius in [0.503, 0.66, inner_edge - 0.003] {
            assert!(!inked(&echo, polar(radius, degrees)), "gap: {radius}");
        }
        for radius in [inner_edge + 0.003, 0.92, 0.995] {
            assert!(inked(&echo, polar(radius, degrees)), "ring: {radius}");
        }
    }
    // π (1/4 + 1 - 25/36), less what the 48-cornered polygons cut off.
    let want = std::f32::consts::PI * (0.25 + 1.0 - 25.0 / 36.0);
    assert!((area(&echo) - want).abs() < 0.01, "{}", area(&echo));
}

/// Section 12.9: "the Seeder is the front half of the disc of radius r, its
/// flat side a diameter across the unit's centre, at right angles to the way
/// it faces" (A159). The unit faces +x, so the front half is x > 0.
#[test]
fn section_12_9_the_seeder_is_the_front_half_of_its_disc() {
    let seeder = shape_of(UnitKind::Seeder);
    for k in 0..360 {
        let degrees = k as f32 + 0.37;
        let front = degrees < 89.0 || degrees > 271.0;
        let back = degrees > 91.0 && degrees < 269.0;
        for radius in [0.05, 0.5, 0.99] {
            let p = polar(radius, degrees);
            if front {
                assert!(inked(&seeder, p), "front: {radius} at {degrees}");
                assert_eq!(cover(&seeder, p), 1, "no triangle covers another");
            }
            if back {
                assert!(!inked(&seeder, p), "back: {radius} at {degrees}");
            }
        }
        assert!(!inked(&seeder, polar(1.01, degrees)), "inside the circle");
    }
    // The flat side is the diameter across the centre: its ends are on the
    // circle, straight to the unit's left and right.
    assert!(has_corner(&seeder, [0.0, 1.0]));
    assert!(has_corner(&seeder, [0.0, -1.0]));
    // Half the disc, less what the polygon cuts off.
    let want = std::f32::consts::PI / 2.0;
    assert!((area(&seeder) - want).abs() < 0.01, "{}", area(&seeder));
}

/// Section 12.9: the Summoner is "the Sentinel's square, a side at the front
/// and its corners on the circle of radius r, as a frame r / 6 wide, with a
/// filled circle of radius r / 3 at its centre" (A216).
#[test]
fn section_12_9_the_summoner_is_a_square_frame_round_a_filled_circle() {
    let summoner = shape_of(UnitKind::Summoner);
    let side = 0.5_f32.sqrt();
    let hole = side - 1.0 / 6.0;
    for k in 0..360 {
        let degrees = k as f32 + 0.37;
        for radius in [0.02, 0.2, 0.33] {
            assert!(inked(&summoner, polar(radius, degrees)), "centre: {radius}");
        }
        for radius in [0.337, 0.45, hole - 0.003] {
            assert!(!inked(&summoner, polar(radius, degrees)), "gap: {radius}");
        }
    }
    // Across each side, from the hole's edge to the square's.
    for across in [-0.5, -0.1, 0.0, 0.3, 0.6] {
        for out in [hole + 0.003, 0.62, side - 0.003] {
            for p in [[out, across], [-out, across], [across, out], [across, -out]] {
                assert!(inked(&summoner, p), "frame: {p:?}");
            }
        }
        let past = side + 0.003;
        for p in [
            [past, across],
            [-past, across],
            [across, past],
            [across, -past],
        ] {
            assert!(!inked(&summoner, p), "outside: {p:?}");
        }
    }
    for degrees in [45.0, 135.0, 225.0, 315.0] {
        assert!(has_corner(&summoner, polar(1.0, degrees)), "{degrees}");
    }
    let want = 2.0 - 4.0 * hole * hole + PI / 9.0;
    assert!((area(&summoner) - want).abs() < 0.01, "{}", area(&summoner));
}

/// Section 12.9: "the Thrall is a filled circle of radius 3 r / 5 whose back
/// touches the circle of radius r, drawn out to a point at the front on that
/// circle by the two straight lines that touch it" (A216). The unit faces
/// +x.
#[test]
fn section_12_9_the_thrall_is_a_teardrop_that_points_ahead() {
    let thrall = shape_of(UnitKind::Thrall);
    let (body, centre) = (0.6_f32, -0.4_f32);
    assert!(has_corner(&thrall, [1.0, 0.0]), "the point");
    for k in 0..360 {
        let [x, y] = polar(body - 0.005, k as f32 + 0.37);
        assert!(inked(&thrall, [centre + x, y]), "the body at {k}");
    }
    // Behind the body nothing is drawn, and ahead of it only between the
    // two lines, which lie `sin` = body / (1 - centre) from the axis.
    let slope = (body / (1.0 - centre)).asin().tan();
    for x in [0.1, 0.4, 0.7, 0.95] {
        let half = (1.0 - x) * slope;
        for side in [-1.0, 1.0] {
            assert!(inked(&thrall, [x, side * (half - 0.004)]), "inside at {x}");
            assert!(!inked(&thrall, [x, side * (half + 0.004)]), "beside at {x}");
        }
    }
    for degrees in [90.0, 135.0, 170.0, 200.0, 260.0] {
        let [x, y] = polar(body + 0.005, degrees);
        assert!(!inked(&thrall, [centre + x, y]), "behind at {degrees}");
    }
}

/// Section 12.6 on the two: the Summoner's frame, r / 6 wide, is all rim, as
/// the Echo's ring is, and its centre holds the pattern; the Thrall's rim
/// runs round its body and into its point.
#[test]
fn section_12_6_the_summoner_and_the_thrall_have_a_rim_and_room_for_a_pattern() {
    let (rim_mesh, inside) = (
        rim(UnitKind::Summoner, LARGE),
        inside_rim(UnitKind::Summoner, LARGE),
    );
    for p in [[0.55, 0.1], [0.62, -0.5], [0.69, 0.3], [0.3, 0.02]] {
        assert!(inked(&rim_mesh, p) && !inked(&inside, p), "rim: {p:?}");
    }
    for p in [[0.01, 0.02], [0.1, 0.15], [-0.2, 0.05]] {
        assert!(inked(&inside, p) && !inked(&rim_mesh, p), "inside: {p:?}");
    }
    let (rim_mesh, inside) = (
        rim(UnitKind::Thrall, LARGE),
        inside_rim(UnitKind::Thrall, LARGE),
    );
    for p in [[-0.95, 0.01], [-0.4, 0.55], [-0.4, -0.55], [0.9, 0.01]] {
        assert!(inked(&rim_mesh, p) && !inked(&inside, p), "rim: {p:?}");
    }
    for p in [[-0.85, 0.01], [-0.4, 0.45], [0.0, 0.1], [0.5, 0.01]] {
        assert!(inked(&inside, p) && !inked(&rim_mesh, p), "inside: {p:?}");
    }
}

/// Section 12.6 on the Seeder: its rim runs along its round edge and along
/// its flat side, and the pattern is drawn inside both.
#[test]
fn section_12_6_the_seeders_rim_follows_its_round_edge_and_its_flat_side() {
    let (rim_mesh, inside) = (
        rim(UnitKind::Seeder, LARGE),
        inside_rim(UnitKind::Seeder, LARGE),
    );
    for y in [-0.8, -0.3, 0.0, 0.4, 0.8] {
        assert!(inked(&rim_mesh, [0.05, y]), "the flat side at {y}");
        assert!(!inked(&inside, [0.05, y]), "the flat side at {y}");
    }
    for degrees in [-80.0, -40.0, 0.0, 30.0, 80.0] {
        assert!(inked(&rim_mesh, polar(0.95, degrees)), "round: {degrees}");
    }
    for p in [[0.3, 0.0], [0.5, 0.5], [0.5, -0.5], [0.8, 0.0]] {
        assert!(inked(&inside, p), "inside: {p:?}");
        assert!(!inked(&rim_mesh, p), "inside: {p:?}");
    }
}

/// Section 12.6 on the Echo: its ring, r / 6 wide, has no room inside a rim
/// of r / 10 on each edge, so it is all rim and stays whole; the team's
/// pattern is drawn on its centre, inside that circle's own rim.
#[test]
fn section_12_6_the_echos_ring_is_all_rim_and_its_centre_holds_the_pattern() {
    let (rim_mesh, inside) = (
        rim(UnitKind::Echo, LARGE),
        inside_rim(UnitKind::Echo, LARGE),
    );
    for k in 0..72 {
        let degrees = k as f32 * 5.0 + 0.7;
        for radius in [0.84, 0.92, 0.99, 0.41, 0.49] {
            assert!(inked(&rim_mesh, polar(radius, degrees)), "rim: {radius}");
            assert!(!inked(&inside, polar(radius, degrees)), "rim: {radius}");
        }
        for radius in [0.05, 0.2, 0.39] {
            assert!(inked(&inside, polar(radius, degrees)), "inside: {radius}");
            assert!(
                !inked(&rim_mesh, polar(radius, degrees)),
                "inside: {radius}"
            );
        }
    }
}

fn has_corner(mesh: &[Triangle], corner: [f32; 2]) -> bool {
    vertices(mesh).any(|v| (v[0] - corner[0]).abs() < 1e-5 && (v[1] - corner[1]).abs() < 1e-5)
}

/// Each polygon is the regular one with its corners on the circle. The
/// triangle points the way the unit faces; the pentagon, the hexagon and the
/// star have a corner there too, and the square and the octagon a side (the
/// mockups' reading, section 12.9 does not say).
#[test]
fn section_12_9_the_regular_polygons_and_the_star() {
    let corners = [
        (UnitKind::Striker, 3, 0.0),
        (UnitKind::Sentinel, 4, 45.0),
        (UnitKind::Artillery, 5, 0.0),
        (UnitKind::Bruiser, 6, 0.0),
        (UnitKind::Dragoon, 8, 22.5),
        (UnitKind::Berserker, 5, 0.0),
    ];
    for (kind, count, first) in corners {
        let mesh = shape_of(kind);
        for k in 0..count {
            let corner = polar(1.0, first + k as f32 * 360.0 / count as f32);
            assert!(has_corner(&mesh, corner), "{kind:?}: corner {k} {corner:?}");
        }
    }
    // The star's inner corners are at r / 2, between the outer ones.
    let star = shape_of(UnitKind::Berserker);
    for k in 0..5 {
        let corner = polar(0.5, 36.0 + k as f32 * 72.0);
        assert!(has_corner(&star, corner), "star: inner corner {k}");
    }
    assert!(!inked(&star, polar(0.55, 36.0)), "star: between two points");
    assert!(inked(&star, polar(0.95, 0.0)), "star: its front point");
}

/// "the narrow diamond is 2 r long and 11/10 r wide", "its long axis the
/// way the unit faces".
#[test]
fn section_12_9_the_narrow_diamond() {
    let mesh = shape_of(UnitKind::Ranger);
    for corner in [[1.0, 0.0], [-1.0, 0.0], [0.0, 0.55], [0.0, -0.55]] {
        assert!(has_corner(&mesh, corner), "corner {corner:?}");
    }
    let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
    for v in vertices(&mesh) {
        for axis in 0..2 {
            min[axis] = min[axis].min(v[axis]);
            max[axis] = max[axis].max(v[axis]);
        }
    }
    assert!((max[0] - min[0] - 2.0).abs() < 1e-5, "length");
    assert!((max[1] - min[1] - 1.1).abs() < 1e-5, "width");
}

/// "the arms of the plus sign and of the three-armed shape are r / 3 wide
/// and reach from the centre to the circle".
#[test]
fn section_12_9_the_plus_sign_and_the_three_arms() {
    let plus = shape_of(UnitKind::Sniper);
    for degrees in [0.0, 90.0, 180.0, 270.0] {
        let along = polar(1.0, degrees);
        let across = polar(1.0, degrees + 90.0);
        let at = |a: f32, b: f32| [along[0] * a + across[0] * b, along[1] * a + across[1] * b];
        assert!(
            inked(&plus, at(0.98, 0.0)),
            "plus: arm {degrees} reaches the circle"
        );
        assert!(
            inked(&plus, at(0.6, 0.16)),
            "plus: arm {degrees} is 1/3 wide"
        );
        assert!(
            !inked(&plus, at(0.6, 0.175)),
            "plus: arm {degrees} is 1/3 wide"
        );
    }
    assert!(!inked(&plus, polar(0.5, 45.0)), "plus: between two arms");

    let arms = shape_of(UnitKind::Interceptor);
    for degrees in [0.0, 120.0, 240.0] {
        let along = polar(1.0, degrees);
        let across = polar(1.0, degrees + 90.0);
        let at = |a: f32, b: f32| [along[0] * a + across[0] * b, along[1] * a + across[1] * b];
        assert!(
            inked(&arms, at(0.98, 0.0)),
            "arms: {degrees} reaches the circle"
        );
        assert!(inked(&arms, at(0.6, -0.16)), "arms: {degrees} is 1/3 wide");
        assert!(!inked(&arms, at(0.6, 0.175)), "arms: {degrees} is 1/3 wide");
    }
    // One arm points the way the unit faces, so none points back.
    assert!(!inked(&arms, [-0.6, 0.0]), "arms: none points back");
    assert!(inked(&arms, [0.0, 0.0]), "arms: they meet at the centre");
}

/// "the chevron is a triangle whose back is notched to its centre".
#[test]
fn section_12_9_the_chevron() {
    let mesh = shape_of(UnitKind::Skirmisher);
    for corner in [
        polar(1.0, 0.0),
        polar(1.0, 120.0),
        polar(1.0, 240.0),
        [0.0, 0.0],
    ] {
        assert!(has_corner(&mesh, corner), "corner {corner:?}");
    }
    assert!(inked(&mesh, [0.1, 0.0]), "in front of the notch");
    assert!(!inked(&mesh, [-0.1, 0.0]), "the notch reaches the centre");
    assert!(inked(&mesh, polar(0.9, 118.0)), "a back corner");
}

/// "trapezoid, wide side at the base"; "the trapezoid's top is half its
/// base". The base is at the back, the side away from the facing; its
/// corners, like the top's, are on the circle, at 120 and 240 degrees (the
/// mockups' reading).
#[test]
fn section_12_9_the_trapezoid() {
    let mesh = shape_of(UnitKind::Shield);
    let s3 = 3.0_f32.sqrt();
    let top_x = (1.0 - (s3 / 4.0) * (s3 / 4.0)).sqrt();
    for corner in [
        [-0.5, s3 / 2.0],
        [-0.5, -s3 / 2.0],
        [top_x, s3 / 4.0],
        [top_x, -s3 / 4.0],
    ] {
        assert!(has_corner(&mesh, corner), "corner {corner:?}");
        assert!(
            (norm(corner) - 1.0).abs() < 1e-5,
            "{corner:?} on the circle"
        );
    }
    assert!(inked(&mesh, [-0.45, 0.8]), "the wide side is at the back");
    assert!(!inked(&mesh, [0.4, 0.7]), "the narrow side is at the front");
}

// ---------------------------------------------------------------------------
// Section 12.6: the patterns.
// ---------------------------------------------------------------------------

/// A unit this many pixels in radius: one pixel is thinner than any line,
/// so the measures are the spec's fractions of r.
const LARGE: f32 = 1000.0;

fn ink(pattern: Pattern) -> Vec<Triangle> {
    render::team::pattern_mesh(pattern, TeamPatterns::Normal, LARGE)
}

fn bold(pattern: Pattern) -> Vec<Triangle> {
    render::team::pattern_mesh(pattern, TeamPatterns::Bold, LARGE)
}

/// A point given across and along the 45-degree lines of stripes, the band
/// and one set of cross-hatch: `along` runs down and to the right, (1, 1),
/// `across` up and to the right, (1, -1).
fn diagonal(across: f32, along: f32) -> [f32; 2] {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    [h * (along + across), h * (along - across)]
}

#[test]
fn section_12_6_solid_has_no_ink_and_every_other_pattern_has_some() {
    for weight in [TeamPatterns::Normal, TeamPatterns::Bold] {
        for pattern in Pattern::ALL {
            for radius_px in [LARGE, 4.0, 1.0] {
                let mesh = render::team::pattern_mesh(pattern, weight, radius_px);
                assert_eq!(mesh.is_empty(), pattern == Pattern::Solid, "{pattern:?}");
            }
        }
    }
}

/// "the pattern scales with the unit and never extends beyond it": the
/// mesh is inside the square from (-1, -1) to (1, 1), wound one way, and
/// covers each point once, at every size, down to units so small that their
/// one-pixel lines meet, and for sizes that are no size at all.
#[test]
fn section_12_6_every_pattern_is_inside_the_square_and_covers_each_point_once() {
    let sizes = [
        LARGE,
        5.0,
        3.0,
        2.0,
        1.0,
        0.25,
        0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
    ];
    for weight in [TeamPatterns::Normal, TeamPatterns::Bold] {
        for pattern in Pattern::ALL {
            for radius_px in sizes {
                let mesh = render::team::pattern_mesh(pattern, weight, radius_px);
                let what = format!("{pattern:?} {weight:?} at {radius_px} px");
                for v in vertices(&mesh) {
                    assert!(
                        v[0].abs() <= 1.0 + 1e-5 && v[1].abs() <= 1.0 + 1e-5,
                        "{what}: {v:?}"
                    );
                }
                assert_wound_and_whole(&mesh, &what);
                assert_no_overlap(&mesh, &what);
            }
        }
    }
}

/// "stripes, parallel lines r / 2 apart", lines 1/5 r wide, 2/5 r bold, at
/// 45 degrees to the facing; one runs through the centre (the mockups'
/// reading).
#[test]
fn section_12_6_stripes() {
    for (mesh, half_width) in [(ink(Pattern::Stripes), 0.1), (bold(Pattern::Stripes), 0.2)] {
        for along in [-0.6, 0.0, 0.45] {
            for line in [-1.0_f32, 0.0, 1.0] {
                let centre = line * 0.5;
                assert!(inked(&mesh, diagonal(centre, along)));
                assert!(inked(&mesh, diagonal(centre + half_width - 0.01, along)));
                assert!(inked(&mesh, diagonal(centre - half_width + 0.01, along)));
                assert!(!inked(&mesh, diagonal(centre + half_width + 0.01, along)));
                assert!(!inked(&mesh, diagonal(centre - half_width - 0.01, along)));
            }
        }
    }
}

/// "one band, a single band r / 2 wide through the centre", at 45 degrees.
/// The band's width is given, so it is the same with bold lines.
#[test]
fn section_12_6_one_band() {
    for mesh in [ink(Pattern::OneBand), bold(Pattern::OneBand)] {
        for along in [-0.8, 0.0, 0.6] {
            assert!(inked(&mesh, diagonal(0.0, along)));
            assert!(inked(&mesh, diagonal(0.24, along)));
            assert!(inked(&mesh, diagonal(-0.24, along)));
            for across in [0.26, -0.26, 0.5, -0.5, 0.75, -0.75, 1.0, -1.0] {
                assert!(!inked(&mesh, diagonal(across, along)), "{across} {along}");
            }
        }
    }
}

/// "cross-hatch, two sets of parallel lines at right angles, 3/4 r apart",
/// both at 45 degrees to the facing, lines 1/5 r wide, 2/5 r bold.
#[test]
fn section_12_6_cross_hatch() {
    for (mesh, half_width) in [
        (ink(Pattern::CrossHatch), 0.1),
        (bold(Pattern::CrossHatch), 0.2),
    ] {
        for line in [-0.75, 0.0, 0.75] {
            for other in [-0.375, 0.2, 0.375] {
                assert!(inked(&mesh, diagonal(line, other)), "set 1 at {line}");
                assert!(inked(&mesh, diagonal(other, line)), "set 2 at {line}");
                let edge = line + half_width - 0.01;
                assert!(inked(&mesh, diagonal(edge, other)), "set 1 edge");
                assert!(inked(&mesh, diagonal(other, edge)), "set 2 edge");
            }
        }
        // Between the lines of both sets there is no ink.
        for (a, b) in [(0.375, 0.375), (-0.375, 0.375), (0.375, -0.375)] {
            assert!(!inked(&mesh, diagonal(a, b)), "{a} {b}");
        }
        let off = half_width + 0.01;
        assert!(!inked(&mesh, diagonal(off, off)), "{off}");
    }
}

/// "dots, discs of radius 4/25 r on a square grid r / 2 apart, one at the
/// centre". The grid runs along and across the facing (the mockups'
/// reading); the discs' size is given, so it is the same with bold lines.
#[test]
fn section_12_6_dots() {
    for mesh in [ink(Pattern::Dots), bold(Pattern::Dots)] {
        for i in -1..=1 {
            for j in -1..=1 {
                let centre = [i as f32 * 0.5, j as f32 * 0.5];
                assert!(inked(&mesh, centre), "a disc at {centre:?}");
                for degrees in [0.0, 45.0, 100.0, 200.0, 300.0] {
                    let near = polar(0.155, degrees);
                    let far = polar(0.165, degrees);
                    let near = [centre[0] + near[0], centre[1] + near[1]];
                    let far = [centre[0] + far[0], centre[1] + far[1]];
                    assert!(inked(&mesh, near), "inside the disc at {centre:?}");
                    assert!(!inked(&mesh, far), "outside the disc at {centre:?}");
                }
                let between = [centre[0] + 0.25, centre[1] + 0.25];
                assert!(!inked(&mesh, between), "between discs at {between:?}");
            }
        }
    }
}

/// "half, the half of the shape on one side of a line through the centre,
/// in ink"; "the ink half is the left one" when the unit faces up. Facing
/// +x with y downward, its left is -y.
#[test]
fn section_12_6_half() {
    for mesh in [ink(Pattern::Half), bold(Pattern::Half)] {
        for p in grid(0.05) {
            if p[1].abs() > 0.005 {
                assert_eq!(inked(&mesh, p), p[1] < 0.0, "{p:?}");
            }
        }
    }
}

/// "quarters, the two opposite quarters of the shape that two lines at
/// right angles through the centre cut off, in ink", the lines at 45
/// degrees, "the ink quarters are the front and the back ones".
#[test]
fn section_12_6_quarters() {
    for mesh in [ink(Pattern::Quarters), bold(Pattern::Quarters)] {
        for p in grid(0.05) {
            if (p[0].abs() - p[1].abs()).abs() > 0.005 {
                assert_eq!(inked(&mesh, p), p[1].abs() < p[0].abs(), "{p:?}");
            }
        }
    }
}

/// "rings, two circles about the centre with radii 7/20 r and 3/4 r", their
/// lines 1/5 r wide, 2/5 r bold.
#[test]
fn section_12_6_rings() {
    for (mesh, half_width) in [(ink(Pattern::Rings), 0.1), (bold(Pattern::Rings), 0.2)] {
        for k in 0..72 {
            let degrees = k as f32 * 5.0 + 0.7;
            for ring in [0.35, 0.75] {
                assert!(inked(&mesh, polar(ring, degrees)));
                assert!(inked(&mesh, polar(ring + half_width - 0.01, degrees)));
                assert!(inked(&mesh, polar(ring - half_width + 0.01, degrees)));
            }
            assert!(!inked(&mesh, polar(0.35 - half_width - 0.01, degrees)));
            assert!(!inked(&mesh, polar(0.75 + half_width + 0.01, degrees)));
            if half_width < 0.2 {
                assert!(!inked(&mesh, polar(0.55, degrees)), "between the rings");
            }
        }
    }
}

/// Section 12.6: "So that a pattern is known whichever way it is turned, the
/// eight differ by what is drawn": no pattern, however turned, covers what
/// another covers, with either weight.
#[test]
fn section_12_6_the_eight_patterns_are_told_apart_however_they_are_turned() {
    for weight in [TeamPatterns::Normal, TeamPatterns::Bold] {
        let profiles: Vec<_> = Pattern::ALL
            .iter()
            .map(|p| {
                (
                    *p,
                    turn_free_profile(&render::team::pattern_mesh(*p, weight, LARGE)),
                )
            })
            .collect();
        for (i, (a, pa)) in profiles.iter().enumerate() {
            for (b, pb) in &profiles[i + 1..] {
                assert!(told_apart(pa, pb), "{a:?} and {b:?} ({weight:?})");
            }
        }
    }
}

/// Section 12.6: "a line that would be thinner than one pixel is drawn one
/// pixel wide". With a unit `radius_px` pixels in radius, one pixel is
/// 1 / `radius_px` of r: the lines of stripes, cross-hatch and rings are
/// that wide where 1/5 r (2/5 r bold) would be less, and 1/5 r (2/5 r)
/// where it is more.
#[test]
fn section_12_6_a_line_is_never_thinner_than_one_pixel() {
    let cases = [
        // The weight, the unit's radius in pixels, the line's half-width in r.
        (TeamPatterns::Normal, LARGE, 0.1),
        (TeamPatterns::Normal, 5.0, 0.1),
        (TeamPatterns::Normal, 4.0, 0.125),
        (TeamPatterns::Normal, 3.0, 1.0 / 6.0),
        (TeamPatterns::Bold, LARGE, 0.2),
        (TeamPatterns::Bold, 4.0, 0.2),
        (TeamPatterns::Bold, 2.5, 0.2),
    ];
    for (weight, radius_px, half) in cases {
        let what = format!("{weight:?} at {radius_px} px");
        let mesh = |pattern| render::team::pattern_mesh(pattern, weight, radius_px);

        let stripes = mesh(Pattern::Stripes);
        for along in [-0.6, 0.0, 0.45] {
            for line in [-1.0_f32, 0.0, 1.0] {
                let centre = line * 0.5;
                for side in [-1.0, 1.0] {
                    let inner = diagonal(centre + side * (half - 0.01), along);
                    let outer = diagonal(centre + side * (half + 0.01), along);
                    assert!(inked(&stripes, inner), "stripes, {what}: {inner:?}");
                    assert!(!inked(&stripes, outer), "stripes, {what}: {outer:?}");
                }
            }
        }

        let hatch = mesh(Pattern::CrossHatch);
        for side in [-1.0, 1.0] {
            let (inner, outer) = (side * (half - 0.01), side * (half + 0.01));
            assert!(inked(&hatch, diagonal(inner, 0.375)), "cross-hatch, {what}");
            assert!(
                !inked(&hatch, diagonal(outer, 0.375)),
                "cross-hatch, {what}"
            );
            assert!(inked(&hatch, diagonal(0.375, inner)), "cross-hatch, {what}");
            assert!(
                !inked(&hatch, diagonal(0.375, outer)),
                "cross-hatch, {what}"
            );
        }

        // Past a ring's edge there is no ink, unless the other ring is
        // there: bold lines of 2/5 r make the two meet.
        let rings = mesh(Pattern::Rings);
        let meet = half >= 0.19;
        for k in 0..36 {
            let degrees = k as f32 * 10.0 + 0.7;
            for (ring, away) in [(0.35, -1.0), (0.75, 1.0)] {
                for side in [-1.0, 1.0] {
                    let inner = polar(ring + side * (half - 0.01), degrees);
                    let outer = polar(ring + side * (half + 0.01), degrees);
                    assert!(inked(&rings, inner), "rings, {what}: {inner:?}");
                    if side == away || !meet {
                        assert!(!inked(&rings, outer), "rings, {what}: {outer:?}");
                    }
                }
            }
        }
    }
}

/// On a unit so small that one-pixel lines would overlap their neighbours,
/// the lines meet halfway instead of overlapping (the test of each point
/// covered once is above): stripes r / 2 apart, at 1 pixel of radius, cover
/// the whole square, and the two rings meet at 11/20 r, halfway between
/// 7/20 r and 3/4 r, and reach as far in and out as they reach towards
/// each other.
#[test]
fn section_12_6_one_pixel_lines_that_would_overlap_meet_instead() {
    let stripes = render::team::pattern_mesh(Pattern::Stripes, TeamPatterns::Normal, 1.0);
    for p in grid(0.05) {
        assert!(inked(&stripes, p), "stripes at 1 px: {p:?}");
    }
    let rings = render::team::pattern_mesh(Pattern::Rings, TeamPatterns::Normal, 1.0);
    for k in 0..36 {
        let degrees = k as f32 * 10.0 + 0.7;
        for radius in [0.16, 0.54, 0.56, 0.94] {
            assert!(inked(&rings, polar(radius, degrees)), "rings: {radius}");
        }
        for radius in [0.14, 0.96] {
            assert!(!inked(&rings, polar(radius, degrees)), "rings: {radius}");
        }
    }
}

// ---------------------------------------------------------------------------
// Section 12.6: the rim.
// ---------------------------------------------------------------------------

fn rim(kind: UnitKind, radius_px: f32) -> Vec<Triangle> {
    render::look::rim_mesh(kind, radius_px)
}

fn inside_rim(kind: UnitKind, radius_px: f32) -> Vec<Triangle> {
    render::look::inside_rim_mesh(kind, radius_px)
}

/// The rim's width in r on a unit `radius_px` pixels in radius: "r / 10
/// wide and never less than one pixel".
fn rim_width(radius_px: f32) -> f32 {
    0.1_f32.max(1.0 / radius_px)
}

/// The sizes the rim is measured at: large, where the rim is r / 10; 8 and
/// 5 pixels, where one pixel is more; 1 pixel, where nothing is left
/// inside the rim.
const RIM_SIZES: [f32; 4] = [LARGE, 8.0, 5.0, 1.0];

/// "A rim ... runs just inside the shape's edge, and the pattern is not
/// drawn on it": the rim and what it encloses, where the pattern goes, are
/// the shape, each point covered once, both wound like the shape.
#[test]
fn section_12_6_the_rim_and_what_it_encloses_make_up_the_shape() {
    for kind in UnitKind::EVERY {
        let shape = shape_of(kind);
        for radius_px in RIM_SIZES {
            let what = format!("{kind:?} at {radius_px} px");
            let (rim, inside) = (rim(kind, radius_px), inside_rim(kind, radius_px));
            assert!(!rim.is_empty(), "{what}: no rim");
            assert_wound_and_whole(&rim, &format!("{what}, rim"));
            assert_wound_and_whole(&inside, &format!("{what}, inside"));
            let (whole, parts) = (area(&shape), area(&rim) + area(&inside));
            assert!((whole - parts).abs() < 1e-4, "{what}: {parts} of {whole}");
            for p in grid(0.01) {
                let (r, i) = (cover(&rim, p), cover(&inside, p));
                assert!(r + i <= 1, "{what}: {p:?} is covered twice");
                assert_eq!(r + i, cover(&shape, p), "{what}: {p:?}");
            }
        }
    }
}

/// The rim follows every edge of the shape, outside edges and the ring's
/// hole alike: every point inside the rim is at least the rim's width from
/// the edge, and every point of the rim is near it, within the width, or a
/// little more where the rim turns round an inner corner of the shape (by
/// at most √2 of the width, at the right-angled inner corners of the plus
/// sign).
#[test]
fn section_12_6_the_rim_runs_along_every_edge() {
    const DIRECTIONS: usize = 128;
    let around = |p: [f32; 2], distance: f32| {
        (0..DIRECTIONS).map(move |k| {
            let u = polar(distance, (k as f32 + 0.5) * 360.0 / DIRECTIONS as f32);
            [p[0] + u[0], p[1] + u[1]]
        })
    };
    for kind in UnitKind::EVERY {
        let shape = shape_of(kind);
        for radius_px in RIM_SIZES {
            let what = format!("{kind:?} at {radius_px} px");
            let width = rim_width(radius_px);
            let (rim, inside) = (rim(kind, radius_px), inside_rim(kind, radius_px));
            for p in grid(0.02) {
                if inked(&inside, p) {
                    for q in around(p, width - 1e-3) {
                        assert!(inked_near(&shape, q), "{what}: {p:?} is near the edge");
                    }
                }
                if inked(&rim, p) {
                    let near = around(p, 1.5 * width).any(|q| !inked(&shape, q));
                    assert!(near, "{what}: {p:?} of the rim is far from the edge");
                }
            }
        }
    }
}

/// "r / 10 wide and never less than one pixel", measured across the sides
/// of the Sentinel's square (whose sides are 1/√2 from the centre) and the
/// edges of the Scout's ring: on a unit 10 pixels in radius or more the rim
/// is r / 10, on one of 8 pixels it is one pixel, r / 8, and on one of 5
/// pixels r / 5. The rim of a square of side s is 4 s w - 4 w² in area.
#[test]
fn section_12_6_the_rim_is_a_tenth_of_r_wide_and_never_less_than_one_pixel() {
    let side = std::f32::consts::FRAC_1_SQRT_2;
    for (radius_px, width) in [(LARGE, 0.1), (10.0, 0.1), (8.0, 0.125), (5.0, 0.2)] {
        assert!((rim_width(radius_px) - width).abs() < 1e-6);
        let (rim_mesh, inside) = (
            rim(UnitKind::Sentinel, radius_px),
            inside_rim(UnitKind::Sentinel, radius_px),
        );
        for degrees in [0.0_f32, 90.0, 180.0, 270.0, 20.0, 250.0] {
            // Along a line from the centre at `degrees`, the square's side
            // is `edge` out, and a step of `scale` along it is a step of 1
            // straight across the side.
            let a = degrees.to_radians();
            let edge = side / a.cos().abs().max(a.sin().abs());
            let scale = edge / side;
            let rim_in = polar(edge - (width - 0.005) * scale, degrees);
            let inner = polar(edge - (width + 0.005) * scale, degrees);
            assert!(inked(&rim_mesh, rim_in), "{radius_px} px: {rim_in:?}");
            assert!(!inked(&rim_mesh, inner), "{radius_px} px: {inner:?}");
            assert!(inked(&inside, inner), "{radius_px} px: {inner:?}");
        }
        let s = std::f32::consts::SQRT_2;
        let want = 4.0 * s * width - 4.0 * width * width;
        let got = area(&rim_mesh);
        assert!(
            (got - want).abs() < 1e-4,
            "{radius_px} px: {got}, not {want}"
        );

        let ring = rim(UnitKind::Scout, radius_px);
        let ring_inside = inside_rim(UnitKind::Scout, radius_px);
        for k in 0..72 {
            let degrees = k as f32 * 5.0 + 0.7;
            for radius in [1.0 - width + 0.01, 0.5 + width - 0.01] {
                assert!(inked(&ring, polar(radius, degrees)), "ring: {radius}");
            }
            for radius in [1.0 - width - 0.01, 0.5 + width + 0.01] {
                assert!(!inked(&ring, polar(radius, degrees)), "ring: {radius}");
                assert!(
                    inked(&ring_inside, polar(radius, degrees)),
                    "ring: {radius}"
                );
            }
        }
    }
}

/// Where the rim leaves no room inside the shape, the whole shape is rim:
/// the outline stays whole and no pattern is drawn. The arms of the plus
/// sign and of the three-armed shape are r / 3 wide, so a rim of r / 5 on
/// either side meets in the middle of them, and one of r / 8 does not; at
/// one pixel of radius every shape is all rim.
#[test]
fn section_12_6_a_shape_with_no_room_inside_its_rim_is_all_rim() {
    for kind in [UnitKind::Sniper, UnitKind::Interceptor] {
        assert!(inside_rim(kind, 5.0).is_empty(), "{kind:?} at 5 px");
        assert!(!inside_rim(kind, 8.0).is_empty(), "{kind:?} at 8 px");
    }
    for kind in UnitKind::EVERY {
        assert!(inside_rim(kind, 1.0).is_empty(), "{kind:?} at 1 px");
        let (whole, rim) = (area(&shape_of(kind)), area(&rim(kind, 1.0)));
        assert!((whole - rim).abs() < 1e-4, "{kind:?}: {rim} of {whole}");
    }
}

/// A size that is no size (zero, negative, not a number, infinite) gives
/// the rim of r / 10, so a bad value from the camera cannot make a mesh of
/// nonsense.
#[test]
fn section_12_6_the_rim_of_a_size_that_is_no_size_is_a_tenth_of_r() {
    for kind in UnitKind::EVERY {
        let want = area(&rim(kind, LARGE));
        for radius_px in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let got = area(&rim(kind, radius_px));
            assert!((got - want).abs() < 1e-5, "{kind:?} at {radius_px}");
        }
    }
}
