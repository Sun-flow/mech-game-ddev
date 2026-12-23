//! A player's beacon (SPECS.md section 20.10, "Moves and beacons"; R20.25,
//! A223): the band as wide as its circle along its path, with chevrons
//! across it, the path's line and its marks while the player plans; and the
//! band, fainter, with arrowheads along its middle during the battle.
//!
//! Everything see-through is worked out as pieces that do not overlap, so
//! that no place of the band is darker than another.

use sim::data::rule_constants;
use sim::{PlannedBeacon, Vec2};

use super::arena::ArenaPlan;
use super::canvas::{Canvas, Dash, Rgba, fx, point};
use super::clip::cut;
use crate::frame::{BeaconPreview, PlanningColours};
use crate::look::{Rgb, world_colours};

/// The opacity of the band while the player plans, and of its chevrons on
/// it.
const BAND_OPACITY: f32 = 0.16;
const CHEVRON_OPACITY: f32 = 0.2;
/// The opacity of the band during the battle, and of its arrowheads.
const BATTLE_BAND_OPACITY: f32 = 0.11;
const BATTLE_ARROW_OPACITY: f32 = 0.35;
/// The distance between two chevrons and the width of one, in logical
/// pixels.
const CHEVRON_STEP: f32 = 26.0;
const CHEVRON_WIDTH: f32 = 9.0;
/// The distance between two arrowheads and the size of one, in logical
/// pixels.
const ARROW_STEP: f32 = 64.0;
const ARROW_SIZE: f32 = 9.0;
/// The width of the path's line and of the dark edge around it, in logical
/// pixels.
const LINE_WIDTH: f32 = 3.0;
const LINE_EDGE: f32 = 6.0;
/// How many corners stand for a half circle at the end of a leg.
const HALF_ROUND: usize = 24;
/// A piece of the band smaller than this, in square pixels, is left out.
const MIN_AREA: f32 = 0.01;

/// The dashes of the leg that is not set yet.
const DASH: Dash = Dash { on: 10.0, off: 7.0 };

/// The path of a beacon on the Build screen.
pub(super) struct Path {
    /// Its centre, its bend and its end, as far as they are set or follow
    /// the pointer.
    points: Vec<Vec2>,
    /// Whether the last point follows the pointer.
    following: bool,
    /// Whether the last point could be set where it is.
    valid: bool,
}

impl Path {
    /// The path of a beacon the draft holds.
    pub(super) fn drawn(beacon: &PlannedBeacon) -> Path {
        Path {
            points: vec![beacon.centre, beacon.bend, beacon.end],
            following: false,
            valid: true,
        }
    }

    /// The path of the beacon being drawn.
    pub(super) fn being_drawn(beacon: &BeaconPreview) -> Path {
        Path {
            points: [Some(beacon.centre), beacon.bend, beacon.end]
                .into_iter()
                .flatten()
                .collect(),
            following: true,
            valid: beacon.valid,
        }
    }

    fn on_screen(&self, canvas: &Canvas) -> Vec<[f32; 2]> {
        self.points
            .iter()
            .map(|&at| canvas.to_screen(point(at)))
            .collect()
    }
}

/// A convex polygon in physical pixels, wound the crate's way.
type Polygon = Vec<[f32; 2]>;

/// Something of the band to be cut to a leg.
struct Leg {
    from: [f32; 2],
    to: [f32; 2],
    /// The unit vector from `from` to `to`.
    along: [f32; 2],
    length: f32,
}

impl Leg {
    /// The leg between two points; `None` where they are the same.
    fn between(from: [f32; 2], to: [f32; 2]) -> Option<Leg> {
        let d = [to[0] - from[0], to[1] - from[1]];
        let length = d[0].hypot(d[1]);
        (length > 0.5).then(|| Leg {
            from,
            to,
            along: [d[0] / length, d[1] / length],
            length,
        })
    }

    /// The point `ahead` along the leg from its start and `aside` to the
    /// right of the way it goes.
    fn at(&self, ahead: f32, aside: f32) -> [f32; 2] {
        let [x, y] = self.along;
        [
            self.from[0] + x * ahead - y * aside,
            self.from[1] + y * ahead + x * aside,
        ]
    }

    /// The ground within `radius` of the leg: its band with a half circle
    /// at each end.
    fn capsule(&self, radius: f32) -> Polygon {
        let half_round = |centre: f32, turned: f32| {
            (0..=HALF_ROUND).map(move |step| {
                let turn = std::f32::consts::PI * (step as f32 / HALF_ROUND as f32 - 0.5) + turned;
                let (sin, cos) = turn.sin_cos();
                (centre + radius * cos, radius * sin)
            })
        };
        half_round(self.length, 0.0)
            .chain(half_round(0.0, std::f32::consts::PI))
            .map(|(ahead, aside)| self.at(ahead, aside))
            .collect()
    }
}

/// The area of a polygon wound the crate's way.
fn area(polygon: &[[f32; 2]]) -> f32 {
    let doubled: f32 = (0..polygon.len())
        .map(|k| {
            let (a, b) = (polygon[k], polygon[(k + 1) % polygon.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    doubled / 2.0
}

/// The parts of the convex `polygon` outside the convex `hole`, as convex
/// pieces that do not overlap.
fn outside(polygon: Polygon, hole: &Polygon) -> Vec<Polygon> {
    let mut rest = polygon;
    let mut pieces = Vec::new();
    for (k, &a) in hole.iter().enumerate() {
        let b = hole[(k + 1) % hole.len()];
        // Outside this edge and inside every edge before it.
        let piece = cut(&rest, b, a);
        if area(&piece) > MIN_AREA {
            pieces.push(piece);
        }
        rest = cut(&rest, a, b);
        if rest.len() < 3 {
            break;
        }
    }
    pieces
}

/// `polygon` cut to the convex `window`.
fn inside(polygon: Polygon, window: &[[f32; 2]]) -> Polygon {
    let mut kept = polygon;
    for (k, &a) in window.iter().enumerate() {
        kept = cut(&kept, a, window[(k + 1) % window.len()]);
        if kept.len() < 3 {
            return Vec::new();
        }
    }
    kept
}

/// The band of the path through `points`, as pieces that do not overlap:
/// the first leg's, then what the second leg's adds to it. For a single
/// point it is the circle.
fn band(points: &[[f32; 2]], radius: f32) -> Vec<Polygon> {
    let mut covered: Vec<Polygon> = Vec::new();
    let mut pieces = Vec::new();
    for leg in legs(points) {
        let mut fresh = vec![leg.capsule(radius)];
        for before in &covered {
            fresh = fresh
                .into_iter()
                .flat_map(|piece| outside(piece, before))
                .collect();
        }
        pieces.append(&mut fresh);
        covered.push(leg.capsule(radius));
    }
    if pieces.is_empty()
        && let Some(&centre) = points.first()
    {
        let circle = Leg {
            from: centre,
            to: centre,
            along: [1.0, 0.0],
            length: 0.0,
        };
        pieces.push(circle.capsule(radius));
    }
    pieces
}

/// The legs of the path through `points`.
fn legs(points: &[[f32; 2]]) -> Vec<Leg> {
    points
        .windows(2)
        .filter_map(|pair| Leg::between(pair[0], pair[1]))
        .collect()
}

/// The chevrons across the band, `width` wide and `step` apart, pointing the
/// way each leg goes. The circles at the start and at the bend stay plain;
/// where the two legs overlap, each keeps the side nearer its own line.
fn chevrons(points: &[[f32; 2]], radius: f32, step: f32, width: f32) -> Vec<Polygon> {
    let legs = legs(points);
    let mut pieces = Vec::new();
    for (index, leg) in legs.iter().enumerate() {
        let last = index + 1 == legs.len();
        let window = leg.capsule(radius);
        let stop = if last {
            leg.length + radius * 0.8
        } else {
            leg.length - radius - width * 0.7
        };
        let mut tip = radius * 1.12 + width * 0.7;
        while tip <= stop {
            for side in [1.0, -1.0] {
                // One arm, from the leg's line to past the band's edge,
                // going back half as far as it goes aside.
                let (reach, back) = (radius * 1.2 * side, radius * 0.6);
                let mut arm = vec![
                    leg.at(tip - width / 2.0, 0.0),
                    leg.at(tip + width / 2.0, 0.0),
                    leg.at(tip + width / 2.0 - back, reach),
                    leg.at(tip - width / 2.0 - back, reach),
                ];
                if side < 0.0 {
                    arm.reverse();
                }
                let mut piece = inside(arm, &window);
                for (other, way) in [(index.checked_sub(1), 1.0), (index.checked_add(1), -1.0)] {
                    if let Some(other) = other.and_then(|other| legs.get(other)) {
                        piece = nearer(piece, leg, other, way);
                    }
                }
                if piece.len() >= 3 {
                    pieces.push(piece);
                }
            }
            tip += step;
        }
    }
    pieces
}

/// The part of `piece` nearer to `leg` than to `other`, the leg before it
/// (`way` 1) or after it (`way` -1), beside the bend they share.
fn nearer(piece: Polygon, leg: &Leg, other: &Leg, way: f32) -> Polygon {
    let bend = if way > 0.0 { leg.from } else { leg.to };
    let normal = [
        way * (leg.along[0] + other.along[0]),
        way * (leg.along[1] + other.along[1]),
    ];
    if normal[0].hypot(normal[1]) < 1e-3 {
        // The path turns straight back: the two cover the same ground.
        return piece;
    }
    // The edge through the bend whose kept side is where `normal` points.
    let to = [bend[0] + normal[1], bend[1] - normal[0]];
    cut(&piece, bend, to)
}

/// Fills `pieces`, cut to the arena, with `colour`.
fn fill(canvas: &mut Canvas, pieces: Vec<Polygon>, arena: &[[f32; 2]], colour: Rgba) {
    for piece in pieces {
        let kept = inside(piece, arena);
        if let Some((&first, rest)) = kept.split_first() {
            for pair in rest.windows(2) {
                canvas.triangle([first, pair[0], pair[1]], colour);
            }
        }
    }
}

/// The arena's corners in physical pixels, wound the crate's way.
fn arena_corners(canvas: &Canvas, arena: &ArenaPlan) -> Polygon {
    let mut corners = canvas.screen_box(&arena.bounds).corners(0.0).to_vec();
    if area(&corners) < 0.0 {
        corners.reverse();
    }
    corners
}

/// The radius of a beacon's circle in physical pixels.
fn radius_on(canvas: &Canvas) -> f32 {
    fx(rule_constants().beacon_radius) * canvas.pixels_per_unit()
}

/// The beacon while the player plans, under the packs: the band and its
/// chevrons.
pub(super) fn paint_planned_band(canvas: &mut Canvas, path: &Path, owner: Rgb, arena: &ArenaPlan) {
    let points = path.on_screen(canvas);
    let radius = radius_on(canvas);
    let corners = arena_corners(canvas, arena);
    fill(
        canvas,
        band(&points, radius),
        &corners,
        Rgba::translucent(owner, BAND_OPACITY),
    );
    let (step, width) = (
        canvas.exact_px(CHEVRON_STEP),
        canvas.exact_px(CHEVRON_WIDTH),
    );
    fill(
        canvas,
        chevrons(&points, radius, step, width),
        &corners,
        Rgba::translucent(owner, CHEVRON_OPACITY),
    );
}

/// The beacon while the player plans, over the packs: the ring of its
/// circle, the line of its path, its bend and the one arrowhead it ends in.
/// The leg that follows the pointer is dashed, and in the warning colour
/// with a cross where it cannot be.
pub(super) fn paint_planned_path(
    canvas: &mut Canvas,
    path: &Path,
    owner: Rgb,
    colours: &PlanningColours,
) {
    let points = path.on_screen(canvas);
    let light = Rgba::opaque(world_colours().light);
    let dark = Rgba::opaque(world_colours().pattern_ink);
    let ink = Rgba::opaque(owner);
    let radius = radius_on(canvas);
    let count = points.len();
    let colour_of = |index: usize| {
        if path.valid || index + 1 < count {
            ink
        } else {
            Rgba::opaque(colours.invalid)
        }
    };
    let Some(&centre) = points.first() else {
        return;
    };
    canvas.ring(centre, radius, canvas.px(4.0), light);
    canvas.ring(centre, radius, canvas.px(2.0), colour_of(0));
    let (width, edge) = (canvas.px(LINE_WIDTH), canvas.px(LINE_EDGE));
    for (index, pair) in points.windows(2).enumerate() {
        canvas.line(pair[0], pair[1], edge, dark);
        if path.following && index + 2 == count {
            canvas.dashed_line(
                pair[0],
                pair[1],
                width,
                canvas.dash(DASH),
                colour_of(index + 1),
            );
        } else {
            canvas.line(pair[0], pair[1], width, colour_of(index + 1));
        }
    }
    if let Some(&bend) = points.get(1) {
        let half = canvas.px(6.0);
        let square = |half: f32| {
            [
                [bend[0] - half, bend[1] - half],
                [bend[0] + half, bend[1] - half],
                [bend[0] + half, bend[1] + half],
                [bend[0] - half, bend[1] + half],
            ]
        };
        canvas.quad(square(half + canvas.px(1.5)), light);
        canvas.quad(square(half), colour_of(1));
    }
    if let [.., before, end] = points.as_slice()
        && count == 3
        && let Some(leg) = Leg::between(*before, *end)
    {
        let size = canvas.exact_px(16.0);
        arrowhead(canvas, &leg, leg.length, size * 1.25, light);
        arrowhead(canvas, &leg, leg.length, size, colour_of(2));
    }
    if !path.valid
        && let Some(&last) = points.last()
    {
        let half = canvas.px(7.0);
        canvas.cross(last, half, canvas.px(2.0), Rgba::opaque(colours.invalid));
    }
}

/// An arrowhead of `size` whose middle is `ahead` along `leg`, pointing the
/// way it goes.
fn arrowhead(canvas: &mut Canvas, leg: &Leg, ahead: f32, size: f32, colour: Rgba) {
    let tip = leg.at(ahead + size, 0.0);
    let notch = leg.at(ahead - size * 0.35, 0.0);
    let right = leg.at(ahead - size * 0.85, size * 0.7);
    let left = leg.at(ahead - size * 0.85, -size * 0.7);
    canvas.triangle([tip, right, notch], colour);
    canvas.triangle([tip, notch, left], colour);
}

/// A beacon during the battle, on the lowest layer of the field: the band,
/// faint, and arrowheads along its middle.
pub(super) fn paint_battle_band(
    canvas: &mut Canvas,
    beacon: &PlannedBeacon,
    owner: Rgb,
    arena: &ArenaPlan,
) {
    let points = [beacon.centre, beacon.bend, beacon.end].map(|at| canvas.to_screen(point(at)));
    let radius = radius_on(canvas);
    let corners = arena_corners(canvas, arena);
    fill(
        canvas,
        band(&points, radius),
        &corners,
        Rgba::translucent(owner, BATTLE_BAND_OPACITY),
    );
    let (step, size) = (canvas.exact_px(ARROW_STEP), canvas.exact_px(ARROW_SIZE));
    let colour = Rgba::translucent(owner, BATTLE_ARROW_OPACITY);
    for leg in legs(&points) {
        let count = ((leg.length - step * 0.6) / step).floor().max(1.0);
        for index in 1..=count as usize {
            let ahead = leg.length * index as f32 / (count + 1.0);
            arrowhead(canvas, &leg, ahead, size, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the convex polygon holds the point. An edge of next to no
    /// length has no side.
    fn holds(polygon: &Polygon, point: [f32; 2]) -> bool {
        polygon.iter().enumerate().all(|(k, a)| {
            let b = polygon[(k + 1) % polygon.len()];
            let along = [b[0] - a[0], b[1] - a[1]];
            along[0].hypot(along[1]) < 0.01
                || along[0] * (point[1] - a[1]) - along[1] * (point[0] - a[0]) > 0.0
        })
    }

    fn distance(point: [f32; 2], from: [f32; 2], to: [f32; 2]) -> f32 {
        let d = [to[0] - from[0], to[1] - from[1]];
        let square = d[0] * d[0] + d[1] * d[1];
        let ahead = (point[0] - from[0]) * d[0] + (point[1] - from[1]) * d[1];
        let t = if square > 0.0 {
            (ahead / square).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (point[0] - from[0] - d[0] * t).hypot(point[1] - from[1] - d[1] * t)
    }

    /// Paths with a sharp, a wide and no bend, one that turns back on
    /// itself, and one with a leg of no length.
    const PATHS: [[[f32; 2]; 3]; 5] = [
        [[800.0, 440.0], [520.0, 262.0], [770.0, 130.0]],
        [[100.0, 500.0], [300.0, 400.0], [600.0, 420.0]],
        [[100.0, 500.0], [300.0, 500.0], [600.0, 500.0]],
        [[100.0, 500.0], [400.0, 500.0], [150.0, 500.0]],
        [[100.0, 500.0], [100.0, 500.0], [300.0, 300.0]],
    ];

    /// Section 20.10: "a see-through band as wide as the circle". Each
    /// place within the radius of the path is covered once, and no other
    /// place is covered.
    #[test]
    fn section_20_10_the_band_covers_the_ground_beside_the_path_once() {
        let radius = 47.0;
        for path in PATHS {
            let pieces = band(&path, radius);
            assert!(pieces.iter().all(|piece| area(piece) > 0.0));
            for x in (0..900).step_by(7) {
                for y in (0..600).step_by(7) {
                    let point = [x as f32 + 0.37, y as f32 + 0.61];
                    let near =
                        distance(point, path[0], path[1]).min(distance(point, path[1], path[2]));
                    let count =
                        |point: [f32; 2]| pieces.iter().filter(|piece| holds(piece, point)).count();
                    // A point on the seam of two pieces is in neither.
                    let times = match count(point) {
                        0 => count([point[0] + 0.05, point[1] + 0.03]),
                        times => times,
                    };
                    if near < radius - 1.0 {
                        assert_eq!(times, 1, "{path:?} {point:?}");
                    } else if near > radius + 1.0 {
                        assert_eq!(times, 0, "{path:?} {point:?}");
                    }
                }
            }
        }
    }

    /// Section 20.10: "the circles at the start and the bend stay plain;
    /// where the two legs overlap, each keeps the side nearer its own
    /// line", and no chevron leaves the band.
    #[test]
    fn section_20_10_the_chevrons_leave_the_circles_plain() {
        let radius = 47.0;
        for path in &PATHS[..3] {
            let pieces = chevrons(path, radius, 26.0, 9.0);
            assert!(pieces.len() > 10, "{path:?}");
            for piece in &pieces {
                assert!(area(piece) > 0.0, "{path:?}");
                let count = piece.len() as f32;
                let middle = piece.iter().fold([0.0, 0.0], |sum, corner| {
                    [sum[0] + corner[0] / count, sum[1] + corner[1] / count]
                });
                let near =
                    distance(middle, path[0], path[1]).min(distance(middle, path[1], path[2]));
                assert!(near < radius, "{path:?} {middle:?}");
                for tip in &path[..2] {
                    let from = (middle[0] - tip[0]).hypot(middle[1] - tip[1]);
                    assert!(from > radius * 0.5, "{path:?} {middle:?}");
                }
                let covered = pieces.iter().filter(|other| holds(other, middle)).count();
                assert_eq!(covered, 1, "{path:?} {middle:?}");
            }
        }
    }

    /// The circle alone, before the bend is set.
    #[test]
    fn section_20_10_a_beacon_of_one_point_is_its_circle() {
        let pieces = band(&[[200.0, 200.0]], 40.0);
        let whole: f32 = pieces.iter().map(|piece| area(piece)).sum();
        assert!(
            (whole - std::f32::consts::PI * 1_600.0).abs() < 30.0,
            "{whole}"
        );
        assert!(chevrons(&[[200.0, 200.0]], 40.0, 26.0, 9.0).is_empty());
    }
}
