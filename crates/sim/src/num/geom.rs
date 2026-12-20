//! Points, rectangles, distances and steps (SPECS.md rules R6.12 to R6.14).

use std::ops::{Add, Sub};

use super::Fx;

/// A point or a vector in arena units. x grows to the right and y grows
/// downward (section 12.5). Directions are vectors; there are no angles
/// (R6.15).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Vec2 {
    /// The x coordinate.
    pub x: Fx,
    /// The y coordinate.
    pub y: Fx,
}

impl Vec2 {
    /// The origin, and the zero vector.
    pub const ZERO: Vec2 = Vec2 {
        x: Fx::ZERO,
        y: Fx::ZERO,
    };
}

/// Add each coordinate (R6.8).
impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

/// Subtract each coordinate (R6.8).
impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

/// An axis-aligned rectangle given by its corner with the smallest
/// coordinates and its corner with the largest. Plain data: the rules that
/// test rectangles live with the packages whose sections define them
/// ([`crate::field`] for points and segments, [`crate::rules`] for overlap).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rect {
    /// The corner with the smallest x and y: the left and top edges.
    pub min: Vec2,
    /// The corner with the largest x and y: the right and bottom edges.
    pub max: Vec2,
}

/// R6.12: the squared distance between `p` and `q`: dx x dx + dy x dy on the
/// raw differences, in `i64`.
pub(crate) fn dist_sq(p: Vec2, q: Vec2) -> i64 {
    let dx = i64::from(q.x.raw()) - i64::from(p.x.raw());
    let dy = i64::from(q.y.raw()) - i64::from(p.y.raw());
    sum_of_squares(dx, dy)
}

/// `n` x `n`. Raw values and their differences span at most 33 bits, so the
/// product can pass the `i64` limit only far outside the ranges of R6.16; it
/// saturates there, the same in debug and release builds.
fn square(n: i64) -> i64 {
    n.saturating_mul(n)
}

/// dx x dx + dy x dy in `i64`, saturating like [`square`].
fn sum_of_squares(dx: i64, dy: i64) -> i64 {
    square(dx).saturating_add(square(dy))
}

/// The vector from `from` to `to` on raw values, in `i128`: wide enough that
/// neither the difference nor a product of two such differences can overflow,
/// whatever the `Fx` values. Wherever the rules' `i64` value exists, a
/// product of these is it. The segment tests use it ([`cross_raw`], and the
/// disc test of R8.8).
pub(crate) fn raw_delta(from: Vec2, to: Vec2) -> (i128, i128) {
    let raw = |value: Fx| i128::from(value.raw());
    (raw(to.x) - raw(from.x), raw(to.y) - raw(from.y))
}

/// The cross product (b - a) x (p - a) on raw values. Its sign says on which
/// side of the line through `a` and `b` the point `p` lies; 0 means on the
/// line (or that `a` and `b` are the same point). Section 8.3's "segment
/// against rectangle" reads it.
pub(crate) fn cross_raw(a: Vec2, b: Vec2, p: Vec2) -> i128 {
    let (line_x, line_y) = raw_delta(a, b);
    let (to_p_x, to_p_y) = raw_delta(a, p);
    line_x * to_p_y - line_y * to_p_x
}

/// Along one axis of a grid of `count` cells whose side is the raw value
/// `side`, the cell the raw coordinate `raw` falls in: `raw / side` rounded
/// down, or the nearest cell when the coordinate lies outside the grid (cell
/// 0 when the grid has none). The distance field (R8.2) and the uniform grid
/// (R8.4) both place a point with it.
#[inline]
pub(crate) fn cell_along(raw: i64, side: i64, count: usize) -> usize {
    let cell = raw.div_euclid(side).max(0);
    usize::try_from(cell)
        .unwrap_or(usize::MAX)
        .min(count.saturating_sub(1))
}

/// R6.12: "within distance `r`": `dist_sq(p, q) <= (raw r) x (raw r)`.
pub(crate) fn within(p: Vec2, q: Vec2, r: Fx) -> bool {
    dist_sq(p, q) <= square(i64::from(r.raw()))
}

/// R6.12: "closer than `r`": `dist_sq(p, q) < (raw r) x (raw r)`.
pub(crate) fn closer_than(p: Vec2, q: Vec2, r: Fx) -> bool {
    dist_sq(p, q) < square(i64::from(r.raw()))
}

/// R6.13: the length of the vector (`dx`, `dy`): the integer square root,
/// rounded down, of dx x dx + dy x dy on raw values in `i64`.
pub(crate) fn len(dx: Fx, dy: Fx) -> Fx {
    Fx::saturating_from_raw(isqrt(sum_of_squares(
        i64::from(dx.raw()),
        i64::from(dy.raw()),
    )))
}

/// The integer square root of `n`, rounded down, as R6.13 uses it. `n` is
/// zero or positive.
pub(crate) fn isqrt(n: i64) -> i64 {
    // Bit by bit, from the highest: keep each bit whose square still fits.
    // A root of an `i64` has at most 32 bits.
    let mut root: i64 = 0;
    let mut bit: i64 = 1 << 31;
    while bit != 0 {
        let candidate = root | bit;
        if candidate.checked_mul(candidate).is_some_and(|sq| sq <= n) {
            root = candidate;
        }
        bit >>= 1;
    }
    root
}

/// R6.14: the step of length `s` from `p` towards `q`. With (dx, dy) = q - p
/// and l = `len(dx, dy)`: (0, 0) if l = 0, otherwise (dx x s / l, dy x s / l),
/// each computed in `i64` on raw values and truncated towards zero. The
/// result is the step, not the new position.
pub(crate) fn step_towards(p: Vec2, q: Vec2, s: Fx) -> Vec2 {
    let delta = q - p;
    let length = i64::from(len(delta.x, delta.y).raw());
    if length == 0 {
        return Vec2::ZERO;
    }
    let scale = |d: Fx| Fx::saturating_from_raw(i64::from(d.raw()) * i64::from(s.raw()) / length);
    Vec2 {
        x: scale(delta.x),
        y: scale(delta.y),
    }
}

#[cfg(test)]
mod tests {
    use super::{Fx, Vec2, closer_than, dist_sq, isqrt, len, step_towards, within};
    use crate::testing::{point, raw_point};

    #[test]
    fn r6_8_vectors_add_and_subtract_each_coordinate() {
        assert_eq!(raw_point(1, 2) + raw_point(10, 20), raw_point(11, 22));
        assert_eq!(raw_point(1, 2) - raw_point(10, 20), raw_point(-9, -18));
        assert_eq!(Vec2::ZERO + raw_point(3, -4), raw_point(3, -4));
        assert_eq!(
            raw_point(i32::MAX, i32::MIN) + raw_point(1, -1),
            raw_point(i32::MAX, i32::MIN)
        );
        assert_eq!(
            raw_point(i32::MIN, i32::MAX) - raw_point(1, -1),
            raw_point(i32::MIN, i32::MAX)
        );
    }

    #[test]
    fn r6_12_squared_distance_is_computed_on_raw_differences_in_i64() {
        // 3 and 4 units: 196,608 squared + 262,144 squared.
        assert_eq!(dist_sq(point(0, 0), point(3, 4)), 107_374_182_400);
        assert_eq!(dist_sq(point(3, 4), point(0, 0)), 107_374_182_400);
        assert_eq!(dist_sq(point(10, 10), point(7, 14)), 107_374_182_400);
        assert_eq!(dist_sq(point(5, 5), point(5, 5)), 0);
        assert_eq!(dist_sq(raw_point(0, 0), raw_point(1, -1)), 2);
        // Across the whole arena (R6.16): 1,680 units, raw 110,100,480, on
        // each axis.
        assert_eq!(
            dist_sq(point(0, 0), point(1_680, 1_680)),
            2 * 110_100_480_i64 * 110_100_480_i64
        );
    }

    #[test]
    fn r6_12_squared_distance_never_overflows() {
        let far = dist_sq(raw_point(i32::MIN, i32::MIN), raw_point(i32::MAX, i32::MAX));
        assert_eq!(far, i64::MAX);
        assert_eq!(
            dist_sq(raw_point(i32::MIN, 0), raw_point(i32::MAX, 0)),
            i64::MAX
        );
        // 2,147,483,647 squared, exactly.
        assert_eq!(
            dist_sq(raw_point(0, 0), raw_point(i32::MAX, 0)),
            4_611_686_014_132_420_609
        );
    }

    #[test]
    fn r6_12_within_includes_the_distance_and_closer_than_excludes_it() {
        let p = point(0, 0);
        let q = point(3, 4);
        let five = Fx::from_int(5);
        assert!(within(p, q, five));
        assert!(!closer_than(p, q, five));
        assert!(!within(p, q, Fx::from_raw(327_679)));
        assert!(closer_than(p, q, Fx::from_raw(327_681)));
        assert!(within(p, p, Fx::ZERO));
        assert!(!closer_than(p, p, Fx::ZERO));
        assert!(within(p, point(1_680, 1_680), Fx::MAX));
    }

    #[test]
    fn r6_13_integer_square_root_rounds_down() {
        let expected = [
            (0, 0),
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 2),
            (15, 3),
            (16, 4),
            (17, 4),
            (99, 9),
            (100, 10),
            (107_374_182_400, 327_680),
            (107_374_182_399, 327_679),
            // 3,037,000,499 squared = 9,223,372,030,926,249,001;
            // 3,037,000,500 squared = 9,223,372,037,000,250,000.
            (9_223_372_030_926_249_001, 3_037_000_499),
            (9_223_372_030_926_249_000, 3_037_000_498),
            (i64::MAX, 3_037_000_499),
            // Outside the rule (n is zero or positive): no panic.
            (-1, 0),
            (i64::MIN, 0),
        ];
        for (n, root) in expected {
            assert_eq!(isqrt(n), root, "isqrt({n})");
        }
    }

    #[test]
    fn r6_13_length_is_the_square_root_of_the_raw_squares() {
        assert_eq!(len(Fx::from_int(3), Fx::from_int(4)), Fx::from_int(5));
        assert_eq!(len(Fx::from_int(-3), Fx::from_int(-4)), Fx::from_int(5));
        assert_eq!(len(Fx::ZERO, Fx::ZERO), Fx::ZERO);
        assert_eq!(len(Fx::from_int(7), Fx::ZERO), Fx::from_int(7));
        assert_eq!(len(Fx::from_raw(1), Fx::from_raw(1)).raw(), 1);
        // The diagonal of a unit square: the root of 8,589,934,592 lies
        // between 92,681 (squared 8,589,767,761) and 92,682 (8,589,953,124).
        assert_eq!(len(Fx::ONE, Fx::ONE).raw(), 92_681);
    }

    #[test]
    fn r6_13_length_saturates() {
        assert_eq!(len(Fx::MAX, Fx::ZERO), Fx::MAX);
        assert_eq!(len(Fx::MAX, Fx::MAX), Fx::MAX);
        assert_eq!(len(Fx::MIN, Fx::MIN), Fx::MAX);
    }

    #[test]
    fn r6_14_a_step_is_scaled_by_the_length_and_truncated_towards_zero() {
        let one = Fx::ONE;
        // Towards (3, 4), length 5 (raw 327,680): 196,608 x 65,536 / 327,680
        // = 39,321.6 and 262,144 x 65,536 / 327,680 = 52,428.8.
        assert_eq!(
            step_towards(point(0, 0), point(3, 4), one),
            raw_point(39_321, 52_428)
        );
        assert_eq!(
            step_towards(point(0, 0), point(-3, -4), one),
            raw_point(-39_321, -52_428)
        );
        assert_eq!(
            step_towards(point(10, 20), point(13, 16), one),
            raw_point(39_321, -52_428)
        );
        assert_eq!(
            step_towards(point(0, 0), point(9, 0), Fx::from_decimal(8, 10)),
            raw_point(52_429, 0)
        );
    }

    #[test]
    fn r6_14_a_step_across_the_whole_arena() {
        // The diagonal to (1,680, 1,680): dx = dy = 110,100,480 raw and
        // l = 155,705,592. One unit: 110,100,480 x 65,536 / l = 46,340.9;
        // 0.8 of a unit: 110,100,480 x 52,429 / l = 37,072.9.
        assert_eq!(
            step_towards(point(0, 0), point(1_680, 1_680), Fx::ONE),
            raw_point(46_340, 46_340)
        );
        assert_eq!(
            step_towards(point(1_680, 1_680), point(0, 0), Fx::from_decimal(8, 10)),
            raw_point(-37_072, -37_072)
        );
    }

    #[test]
    fn r6_14_a_step_to_the_same_point_is_zero() {
        assert_eq!(step_towards(point(4, 4), point(4, 4), Fx::ONE), Vec2::ZERO);
        assert_eq!(step_towards(point(4, 4), point(4, 4), Fx::ZERO), Vec2::ZERO);
    }

    #[test]
    fn r6_14_a_step_is_the_step_and_does_not_stop_at_the_target() {
        // Distance 5, step 10: (6, 8), past the target.
        assert_eq!(
            step_towards(point(0, 0), point(3, 4), Fx::from_int(10)),
            point(6, 8)
        );
        assert_eq!(step_towards(point(0, 0), point(3, 4), Fx::ZERO), Vec2::ZERO);
    }

    #[test]
    fn r6_14_a_step_between_neighbouring_raw_points_uses_the_rounded_down_length() {
        // (1, 1) raw: l = 1, so each coordinate is 1 x s / 1 = s.
        assert_eq!(
            step_towards(raw_point(0, 0), raw_point(1, 1), Fx::from_raw(5)),
            raw_point(5, 5)
        );
    }
}
