//! Tests of the drop spot's search, from SPECS.md R8.24 and R8.25, on zones
//! and obstacles small enough to work out by hand, and against a search
//! that tries every whole point with `sim`'s own overlap test.

use sim::rules::rects_overlap;
use sim::{Direction, Fx, LayoutId, Rect, Vec2};

use super::{ONE, drops_rotated, nearest_free_centre, rows_outward};

/// The rectangle from (x0, y0) to (x1, y1), each in hundredths of a world
/// unit.
fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Rect {
    Rect {
        min: Vec2 {
            x: hundredths(x0),
            y: hundredths(y0),
        },
        max: Vec2 {
            x: hundredths(x1),
            y: hundredths(y1),
        },
    }
}

/// `n` hundredths of a world unit; `n` may be below zero.
fn hundredths(n: i64) -> Fx {
    if n < 0 {
        -Fx::from_decimal(-n, 100)
    } else {
        Fx::from_decimal(n, 100)
    }
}

/// A half size of (x, y) hundredths.
fn half(x: i64, y: i64) -> Vec2 {
    Vec2 {
        x: hundredths(x),
        y: hundredths(y),
    }
}

/// The whole point (x, y).
fn whole(x: i32, y: i32) -> Option<Vec2> {
    Some(Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    })
}

/// R8.24 by `sim`'s own tests, for a box of `half_size` centred on `centre`.
fn is_free(zone: &Rect, half_size: Vec2, obstacles: &[Rect], centre: Vec2) -> bool {
    let placed = Rect {
        min: centre - half_size,
        max: centre + half_size,
    };
    let inside = placed.min.x >= zone.min.x
        && placed.min.y >= zone.min.y
        && placed.max.x <= zone.max.x
        && placed.max.y <= zone.max.y;
    inside
        && !obstacles
            .iter()
            .any(|obstacle| rects_overlap(&placed, obstacle))
}

/// The rule of R8.25 as it is written: every whole point around the zone is
/// tried, and the best by distance, then y, then x is kept. Distances are
/// compared as the squares of twice the raw offsets, which is exact.
fn by_trying_every_point(zone: &Rect, half_size: Vec2, obstacles: &[Rect]) -> Option<Vec2> {
    let whole_part = |value: Fx| value.raw().div_euclid(Fx::ONE.raw());
    let twice_centre = (
        i64::from(zone.min.x.raw()) + i64::from(zone.max.x.raw()),
        i64::from(zone.min.y.raw()) + i64::from(zone.max.y.raw()),
    );
    let mut best: Option<(i64, i32, i32)> = None;
    for y in whole_part(zone.min.y) - 1..=whole_part(zone.max.y) + 1 {
        for x in whole_part(zone.min.x) - 1..=whole_part(zone.max.x) + 1 {
            let centre = Vec2 {
                x: Fx::from_int(x),
                y: Fx::from_int(y),
            };
            if !is_free(zone, half_size, obstacles, centre) {
                continue;
            }
            let across = 2 * i64::from(centre.x.raw()) - twice_centre.0;
            let down = 2 * i64::from(centre.y.raw()) - twice_centre.1;
            let candidate = (across * across + down * down, y, x);
            if best.is_none_or(|best| candidate < best) {
                best = Some(candidate);
            }
        }
    }
    best.and_then(|(_, y, x)| whole(x, y))
}

#[test]
fn a90_a_pack_drops_rotated_where_the_seat_looks_along_x() {
    // Section 12.5: both seats of `duel` look along x, every seat of
    // `test-8` along y.
    for seat in sim::data::layout(LayoutId::Duel).seats {
        assert!(drops_rotated(seat.camera_up), "{seat:?}");
    }
    for seat in sim::data::layout(LayoutId::Test8).seats {
        assert!(!drops_rotated(seat.camera_up), "{seat:?}");
    }
    assert!(drops_rotated(Direction { x: 1, y: 0 }));
    assert!(drops_rotated(Direction { x: -1, y: 0 }));
    assert!(!drops_rotated(Direction { x: 0, y: 1 }));
    assert!(!drops_rotated(Direction { x: 0, y: -1 }));
}

#[test]
fn an_empty_zone_gives_its_centre() {
    let zone = rect(0, 0, 48_000, 168_000);
    assert_eq!(
        nearest_free_centre(&zone, half(1_000, 3_500), &[]),
        whole(240, 840)
    );
}

#[test]
fn a_centre_between_whole_points_gives_the_one_with_the_smaller_y_then_x() {
    // Zone 0 to 5 both ways: centre (2.5, 2.5), and (2, 2), (3, 2), (2, 3)
    // and (3, 3) are equally near.
    let zone = rect(0, 0, 500, 500);
    assert_eq!(nearest_free_centre(&zone, half(100, 100), &[]), whole(2, 2));
    // With (2, 2) and (3, 2) taken by an obstacle from (1.5, 1.5) to
    // (3.5, 2.5), which a box of half size 0.25 overlaps at both: (2, 3).
    let obstacle = rect(150, 150, 350, 250);
    assert_eq!(
        nearest_free_centre(&zone, half(25, 25), &[obstacle]),
        whole(2, 3)
    );
}

#[test]
fn the_box_may_touch_the_zones_edge_and_an_obstacle() {
    // Zone x 0 to 10, y 0 to 2; box 2 x 2: the centre's y is 1 and its x is
    // 1 to 9. An obstacle from x 3 to 6 takes the centres strictly between
    // 2 and 7; the zone's centre is (5, 1). 7 is 2 away and 2 is 3 away.
    let zone = rect(0, 0, 1_000, 200);
    let obstacle = rect(300, 0, 600, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle]),
        whole(7, 1)
    );
    // From x 4 to 6: centres 3 and 7 are both 2 away; the smaller x.
    let obstacle = rect(400, 0, 600, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle]),
        whole(3, 1)
    );
}

#[test]
fn edges_between_whole_points_round_into_the_free_side() {
    // Zone x 0.5 to 9.5, y 0 to 2; box 2 x 2: the centre's x is 1.5 to 8.5,
    // so 2 to 8. An obstacle from x 3.25 to 5.75 takes the centres strictly
    // between 2.25 and 6.75: 3 to 6. The zone's centre is (5, 1): 7.
    let zone = rect(50, 0, 950, 200);
    let obstacle = rect(325, 0, 575, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle]),
        whole(7, 1)
    );
    // An obstacle from x 0 to 5.75 as well: 7 and 8 are left; then one
    // from 7.5 on takes those too.
    let left = rect(0, 0, 575, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle, left]),
        whole(7, 1)
    );
    let right = rect(750, 0, 950, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle, left, right]),
        None
    );
}

#[test]
fn a_zone_too_small_for_the_box_has_no_spot() {
    let zone = rect(0, 0, 1_000, 150);
    assert_eq!(nearest_free_centre(&zone, half(100, 100), &[]), None);
    // Wide enough, but with no whole point: the centre's x must be 1.25 to
    // 1.75.
    let zone = rect(25, 0, 275, 200);
    assert_eq!(nearest_free_centre(&zone, half(100, 100), &[]), None);
}

#[test]
fn a_zone_below_zero_rounds_the_same_way() {
    // Zone x -9.5 to -0.5: the centre's x is -8.5 to -1.5, so -8 to -2; the
    // zone's centre is (-5, 1).
    let zone = rect(-950, 0, -50, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[]),
        whole(-5, 1)
    );
    // An obstacle from x -5.75 to -3.25 takes -6 to -3: -7 and -2 are left.
    let obstacle = rect(-575, 0, -325, 200);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle]),
        whole(-7, 1)
    );
}

#[test]
fn an_obstacle_without_an_inside_blocks_nothing() {
    // R8.24: a span without a length shares nothing.
    let zone = rect(0, 0, 1_000, 1_000);
    let line = rect(500, 0, 500, 1_000);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[line]),
        whole(5, 5)
    );
}

#[test]
fn the_rows_are_searched_from_the_centres_row_outward() {
    let twice = |y: i64, half: i64| 2 * y * ONE + half * ONE;
    // A centre on a row: that row, then the pairs around it, the smaller
    // first; and on past the end of one side.
    assert_eq!(
        rows_outward((2, 7), twice(4, 0)).collect::<Vec<_>>(),
        [4, 3, 5, 2, 6, 7]
    );
    // A centre halfway between two rows.
    assert_eq!(
        rows_outward((2, 6), twice(3, 1)).collect::<Vec<_>>(),
        [3, 4, 2, 5, 6]
    );
    // A centre below the rows, above them, and rows below zero.
    assert_eq!(
        rows_outward((2, 4), twice(0, 0)).collect::<Vec<_>>(),
        [2, 3, 4]
    );
    assert_eq!(
        rows_outward((2, 4), twice(9, 1)).collect::<Vec<_>>(),
        [4, 3, 2]
    );
    assert_eq!(
        rows_outward((-3, -1), twice(-2, 0)).collect::<Vec<_>>(),
        [-2, -3, -1]
    );
    assert_eq!(rows_outward((5, 5), twice(5, 0)).collect::<Vec<_>>(), [5]);
}

#[test]
fn a_spot_far_from_the_centre_is_found_past_rows_that_are_full() {
    // Zone 0 to 40 both ways; box 2 x 2: centres 1 to 39. One obstacle
    // covers all but the top band, y 0 to 3: the centres left have y 1 or 2,
    // and the nearest to the centre (20, 20) is (20, 2).
    let zone = rect(0, 0, 4_000, 4_000);
    let obstacle = rect(0, 300, 4_000, 4_000);
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &[obstacle]),
        whole(20, 2)
    );
    // A nearer spot beside the centre's row wins over it: a hole in a
    // second obstacle's stead, x 30 to 32, y 18 to 20.
    let around = [
        rect(0, 300, 3_000, 4_000),
        rect(3_200, 300, 4_000, 4_000),
        rect(3_000, 300, 3_200, 1_800),
        rect(3_000, 2_000, 3_200, 4_000),
    ];
    assert_eq!(
        nearest_free_centre(&zone, half(100, 100), &around),
        whole(31, 19)
    );
}

/// A sequence of numbers that looks random and is the same in every run.
struct Numbers(u64);

impl Numbers {
    /// The next number, from `from` to `to`.
    fn next(&mut self, from: i64, to: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let span = u64::try_from(to - from + 1).expect("a span above zero");
        from + i64::try_from((self.0 >> 33) % span).expect("below the span")
    }
}

#[test]
fn the_search_agrees_with_trying_every_point() {
    let mut numbers = Numbers(26);
    let mut with_a_spot = 0;
    let mut off_centre = 0;
    for case in 0..400 {
        // A zone up to 60 x 40 with corners on quarters, a box with half
        // sizes on quarters, and up to 14 obstacles on quarters, most of
        // them crowded around the middle.
        let x0 = 25 * numbers.next(-40, 40);
        let y0 = 25 * numbers.next(-40, 40);
        let zone = rect(
            x0,
            y0,
            x0 + 25 * numbers.next(20, 240),
            y0 + 25 * numbers.next(20, 160),
        );
        let half_size = half(25 * numbers.next(1, 30), 25 * numbers.next(1, 30));
        let obstacles: Vec<Rect> = (0..numbers.next(0, 14))
            .map(|_| {
                let x = x0 + 25 * numbers.next(-20, 240);
                let y = y0 + 25 * numbers.next(-20, 160);
                rect(
                    x,
                    y,
                    x + 25 * numbers.next(0, 120),
                    y + 25 * numbers.next(0, 80),
                )
            })
            .collect();
        let found = nearest_free_centre(&zone, half_size, &obstacles);
        let expected = by_trying_every_point(&zone, half_size, &obstacles);
        assert_eq!(
            found, expected,
            "case {case}: zone {zone:?}, half size {half_size:?}, obstacles {obstacles:?}"
        );
        if let Some(spot) = found {
            with_a_spot += 1;
            off_centre += u32::from(nearest_free_centre(&zone, half_size, &[]) != Some(spot));
        }
    }
    // The cases are of every sort: with and without room, and with the
    // centre taken.
    assert!((100..350).contains(&with_a_spot), "{with_a_spot}");
    assert!(off_centre >= 50, "{off_centre}");
}

/// R23.7: the sandbox's search takes the free spot nearest any point, by
/// the same order of ties, with the margin of Q322 first where it is asked
/// for and any free spot only without one.
#[test]
fn r23_7_the_search_takes_the_free_spot_nearest_a_point() {
    use super::free_spot;
    let zone = rect(0, 0, 100_000, 100_000);
    let half = Vec2 {
        x: hundredths(1_000),
        y: hundredths(1_000),
    };
    let at = |x: i64, y: i64| Vec2 {
        x: hundredths(x * 100),
        y: hundredths(y * 100),
    };
    // A free point is its own nearest spot; without one, the zone's centre.
    assert_eq!(
        free_spot(&zone, half, &[], &[], Some(at(300, 700)), true),
        Some(at(300, 700))
    );
    assert_eq!(
        free_spot(&zone, half, &[], &[], None, true),
        Some(at(500, 500))
    );
    // A point outside the zone: the nearest centre inside it.
    assert_eq!(
        free_spot(&zone, half, &[], &[], Some(at(-50, 2_000)), false),
        Some(at(10, 990))
    );
    // Beside a pack that covers the point: 20 clear with the margin, and
    // touching without it. Of four spots as near, the smaller y wins.
    let pack = [rect(29_000, 69_000, 31_000, 71_000)];
    assert_eq!(
        free_spot(&zone, half, &pack, &[], Some(at(300, 700)), true),
        Some(at(300, 660))
    );
    assert_eq!(
        free_spot(&zone, half, &pack, &[], Some(at(300, 700)), false),
        Some(at(300, 680))
    );
    // A wall keeps no margin.
    assert_eq!(
        free_spot(&zone, half, &[], &pack, Some(at(300, 700)), true),
        Some(at(300, 680))
    );
    // No room at all.
    let full = [rect(0, 0, 100_000, 100_000)];
    assert_eq!(
        free_spot(&zone, half, &full, &[], Some(at(300, 700)), true),
        None
    );
}
