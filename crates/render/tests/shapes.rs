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

/// No point is covered twice, so a translucent fill (a ghost) is even.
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
    for kind in UnitKind::ALL {
        let mesh = shape_of(kind);
        assert!(!mesh.is_empty(), "{kind:?}");
        let farthest = vertices(&mesh).map(norm).fold(0.0, f32::max);
        assert!(farthest <= 1.0 + 1e-5, "{kind:?} reaches {farthest}");
        assert!(farthest >= 1.0 - 1e-4, "{kind:?} reaches only {farthest}");
    }
}

#[test]
fn section_12_9_every_shape_is_wound_one_way_and_covers_each_point_once() {
    for kind in UnitKind::ALL {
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
    let profiles: Vec<_> = UnitKind::ALL
        .iter()
        .map(|kind| (*kind, turn_free_profile(&shape_of(*kind))))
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

fn ink(pattern: Pattern) -> Vec<Triangle> {
    render::team::pattern_mesh(pattern, TeamPatterns::Normal)
}

fn bold(pattern: Pattern) -> Vec<Triangle> {
    render::team::pattern_mesh(pattern, TeamPatterns::Bold)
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
            let mesh = render::team::pattern_mesh(pattern, weight);
            assert_eq!(mesh.is_empty(), pattern == Pattern::Solid, "{pattern:?}");
        }
    }
}

/// "the pattern scales with the unit and never extends beyond it": the
/// mesh is inside the square from (-1, -1) to (1, 1), wound one way, and
/// covers each point once.
#[test]
fn section_12_6_every_pattern_is_inside_the_square_and_covers_each_point_once() {
    for weight in [TeamPatterns::Normal, TeamPatterns::Bold] {
        for pattern in Pattern::ALL {
            let mesh = render::team::pattern_mesh(pattern, weight);
            let what = format!("{pattern:?} {weight:?}");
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
                    turn_free_profile(&render::team::pattern_mesh(*p, weight)),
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
