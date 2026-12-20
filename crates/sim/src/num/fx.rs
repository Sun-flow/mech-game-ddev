//! The `Fx` fixed-point number (SPECS.md section 6.2).

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A fixed-point number: a signed 32-bit integer holding the value times
/// 65,536, so 16 fraction bits (section 6.2). "Raw" means that integer.
///
/// Every position, distance, speed, HP value, damage value and cooldown of the
/// simulation is an `Fx`. Comparison and ordering are those of the raw value.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Fx(i32);

/// An exact fraction `n / d`, as rule R6.10 applies every percentage:
/// x1.2 is 6/5, 30% is 3/10. `d` is positive and `n` is zero or positive.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Ratio {
    /// The numerator.
    pub n: i64,
    /// The denominator, above zero.
    pub d: i64,
}

impl Fx {
    /// The number of fraction bits.
    pub const FRACTION_BITS: u32 = 16;
    /// Zero.
    pub const ZERO: Fx = Fx(0);
    /// One: raw 65,536.
    pub const ONE: Fx = Fx(1 << Fx::FRACTION_BITS);
    /// The largest value: operations saturate here (R6.8).
    pub const MAX: Fx = Fx(i32::MAX);
    /// The smallest value: operations saturate here (R6.8).
    pub const MIN: Fx = Fx(i32::MIN);

    /// The `Fx` whose raw value is `raw`.
    ///
    /// This and [`Fx::raw`] are the definition of the type, not arithmetic:
    /// the data tables and `protocol` write and read raw values with them.
    pub const fn from_raw(raw: i32) -> Fx {
        Fx(raw)
    }

    /// The raw value: the number times 65,536.
    pub const fn raw(self) -> i32 {
        self.0
    }

    /// R6.7: the whole number `n` becomes raw `n` x 65,536.
    pub const fn from_int(n: i32) -> Fx {
        Fx::saturating_from_raw((n as i64) << Fx::FRACTION_BITS)
    }

    /// R6.7: the decimal `numerator / denominator` of a data table becomes
    /// floor(value x 65,536 + 1/2). The value is zero or positive and the
    /// denominator is above zero: `from_decimal(8, 10)` is 0.8, raw 52,429.
    pub const fn from_decimal(numerator: i64, denominator: i64) -> Fx {
        // floor(n / d x 65,536 + 1/2) = floor((2 x n x 65,536 + d) / (2 x d)).
        // In `i128`, so that no numerator or denominator can overflow.
        let scaled = ((numerator as i128) << (Fx::FRACTION_BITS + 1)) + denominator as i128;
        Fx::saturating_from_wide(scaled.div_euclid(2 * denominator as i128))
    }

    /// The `Fx` of a raw value computed in `i64`, saturated at the `i32`
    /// limits, as rules R6.8 to R6.11 saturate their results.
    pub(crate) const fn saturating_from_raw(raw: i64) -> Fx {
        if raw > i32::MAX as i64 {
            Fx::MAX
        } else if raw < i32::MIN as i64 {
            Fx::MIN
        } else {
            Fx(raw as i32)
        }
    }

    /// The `Fx` of a raw value computed in `i128`, saturated like
    /// [`Fx::saturating_from_raw`].
    const fn saturating_from_wide(raw: i128) -> Fx {
        if raw > i32::MAX as i128 {
            Fx::MAX
        } else if raw < i32::MIN as i128 {
            Fx::MIN
        } else {
            Fx(raw as i32)
        }
    }

    /// R6.30: the largest whole number at or below this one: the raw value
    /// shifted right by 16 bits, an arithmetic shift, so -2.5 gives -3.
    /// Exact for every `Fx`; a whole number is left as it is.
    pub const fn floor(self) -> i32 {
        self.0 >> Fx::FRACTION_BITS
    }

    /// R6.30: the smallest whole number at or above this one: [`Fx::floor`],
    /// plus 1 when any of the 16 fraction bits is set, so -2.5 gives -2.
    /// Exact for every `Fx`: the largest result is 32,768.
    pub const fn ceil(self) -> i32 {
        let has_fraction = self.0 & (Fx::ONE.0 - 1) != 0;
        self.floor() + has_fraction as i32
    }

    /// R6.10: multiply by the fraction `n / d`: (raw x `n`) / `d` in `i64`,
    /// truncating towards zero, saturated to `i32`. `d` is positive and `n`
    /// is zero or positive; each is a whole number or, where a rule says so,
    /// a raw value.
    pub fn ratio(self, n: i64, d: i64) -> Fx {
        // The product is taken in `i128` because `n` may be any `i64`; for
        // every product that fits in `i64` the result is the rule's.
        Fx::saturating_from_wide(i128::from(self.0) * i128::from(n) / i128::from(d))
    }

    /// R6.10 with the fraction as one value: `self.ratio(by.n, by.d)`.
    pub(crate) fn scaled(self, by: Ratio) -> Fx {
        self.ratio(by.n, by.d)
    }

    /// R6.11, second part: divide by the whole number `n`: raw / `n`,
    /// truncating towards zero. `n` is not zero.
    pub fn div_int(self, n: i32) -> Fx {
        Fx::saturating_from_raw(i64::from(self.0) / i64::from(n))
    }
}

/// R6.8: add the raw values, saturating at the `i32` limits.
impl Add for Fx {
    type Output = Fx;

    fn add(self, rhs: Fx) -> Fx {
        Fx(self.0.saturating_add(rhs.0))
    }
}

/// R6.8: add in place, saturating.
impl AddAssign for Fx {
    fn add_assign(&mut self, rhs: Fx) {
        *self = *self + rhs;
    }
}

/// R6.8: subtract the raw values, saturating at the `i32` limits.
impl Sub for Fx {
    type Output = Fx;

    fn sub(self, rhs: Fx) -> Fx {
        Fx(self.0.saturating_sub(rhs.0))
    }
}

/// R6.8: subtract in place, saturating.
impl SubAssign for Fx {
    fn sub_assign(&mut self, rhs: Fx) {
        *self = *self - rhs;
    }
}

/// R6.8: negate the raw value, saturating at the `i32` limits.
impl Neg for Fx {
    type Output = Fx;

    fn neg(self) -> Fx {
        Fx(self.0.saturating_neg())
    }
}

/// R6.9: (raw a x raw b, in `i64`) shifted right by 16 bits with an
/// arithmetic shift, saturated to `i32`.
impl Mul for Fx {
    type Output = Fx;

    fn mul(self, rhs: Fx) -> Fx {
        Fx::saturating_from_raw((i64::from(self.0) * i64::from(rhs.0)) >> Fx::FRACTION_BITS)
    }
}

/// R6.11: (raw a shifted left by 16, in `i64`) / raw b, truncating towards
/// zero, saturated to `i32`. The divisor is not zero: each rule that divides
/// says why.
impl Div for Fx {
    type Output = Fx;

    fn div(self, rhs: Fx) -> Fx {
        Fx::saturating_from_raw((i64::from(self.0) << Fx::FRACTION_BITS) / i64::from(rhs.0))
    }
}

#[cfg(test)]
mod tests {
    use super::{Fx, Ratio};

    #[test]
    fn r6_30_floor_is_the_whole_number_at_or_below() {
        let half = Fx::from_decimal(1, 2);
        let smallest = Fx::from_raw(1);
        assert_eq!(Fx::ZERO.floor(), 0);
        assert_eq!(Fx::from_int(7).floor(), 7);
        assert_eq!(Fx::from_int(-7).floor(), -7);
        assert_eq!((Fx::from_int(2) + half).floor(), 2);
        assert_eq!((Fx::from_int(-2) - half).floor(), -3);
        assert_eq!(smallest.floor(), 0);
        assert_eq!((-smallest).floor(), -1);
        assert_eq!((Fx::from_int(3) - smallest).floor(), 2);
        assert_eq!((Fx::from_int(-3) + smallest).floor(), -3);
        assert_eq!((Fx::from_int(-3) - smallest).floor(), -4);
        assert_eq!(Fx::MAX.floor(), 32_767);
        assert_eq!(Fx::MIN.floor(), -32_768);
    }

    #[test]
    fn r6_30_ceil_is_the_whole_number_at_or_above() {
        let half = Fx::from_decimal(1, 2);
        let smallest = Fx::from_raw(1);
        assert_eq!(Fx::ZERO.ceil(), 0);
        assert_eq!(Fx::from_int(7).ceil(), 7);
        assert_eq!(Fx::from_int(-7).ceil(), -7);
        assert_eq!((Fx::from_int(2) + half).ceil(), 3);
        assert_eq!((Fx::from_int(-2) - half).ceil(), -2);
        assert_eq!(smallest.ceil(), 1);
        assert_eq!((-smallest).ceil(), 0);
        assert_eq!((Fx::from_int(3) - smallest).ceil(), 3);
        assert_eq!((Fx::from_int(3) + smallest).ceil(), 4);
        assert_eq!((Fx::from_int(-3) + smallest).ceil(), -2);
        assert_eq!(Fx::MAX.ceil(), 32_768);
        assert_eq!(Fx::MIN.ceil(), -32_768);
    }

    /// R6.30, "neither rounds towards zero", and the forms the two replaced
    /// (Q394): Euclidean division of the raw value by 65,536, and that
    /// division with 65,535 added first. Across zero, around every whole
    /// number near it, and at both ends of the type.
    #[test]
    fn r6_30_floor_and_ceil_are_what_was_written_out_by_hand() {
        let one = i64::from(Fx::ONE.raw());
        let near_zero = -3 * 65_536 - 5..=3 * 65_536 + 5;
        let low_end = i32::MIN..=i32::MIN + 70_000;
        let high_end = i32::MAX - 70_000..=i32::MAX;
        for raw in near_zero.chain(low_end).chain(high_end) {
            let value = Fx::from_raw(raw);
            let wide = i64::from(raw);
            assert_eq!(i64::from(value.floor()), wide.div_euclid(one), "{raw}");
            assert_eq!(
                i64::from(value.ceil()),
                wide.div_euclid(one) + i64::from(wide.rem_euclid(one) != 0),
                "{raw}"
            );
            assert_eq!(
                i64::from(value.ceil()),
                (wide + one - 1).div_euclid(one),
                "{raw}"
            );
            assert!(Fx::from_int(value.floor()) <= value, "{raw}");
            assert!(value.ceil() - value.floor() <= 1, "{raw}");
            if raw % 65_536 == 0 {
                assert_eq!(value.floor(), value.ceil(), "{raw}");
                assert_eq!(Fx::from_int(value.floor()), value, "{raw}");
            }
            // Rounding towards zero differs from `floor` below zero.
            if raw < 0 && raw % 65_536 != 0 {
                assert_eq!(wide / one, i64::from(value.floor()) + 1, "{raw}");
                assert_eq!(wide / one, i64::from(value.ceil()), "{raw}");
            }
        }
    }

    #[test]
    fn r6_7_a_whole_number_becomes_raw_n_times_65536() {
        assert_eq!(Fx::from_int(0).raw(), 0);
        assert_eq!(Fx::from_int(1).raw(), 65_536);
        assert_eq!(Fx::from_int(1_680).raw(), 110_100_480);
        assert_eq!(Fx::from_int(-3).raw(), -196_608);
        assert_eq!(Fx::from_int(32_767).raw(), 2_147_418_112);
        assert_eq!(Fx::from_int(-32_768), Fx::MIN);
    }

    #[test]
    fn r6_7_a_whole_number_too_large_saturates() {
        assert_eq!(Fx::from_int(32_768), Fx::MAX);
        assert_eq!(Fx::from_int(i32::MAX), Fx::MAX);
        assert_eq!(Fx::from_int(-32_769), Fx::MIN);
        assert_eq!(Fx::from_int(i32::MIN), Fx::MIN);
    }

    #[test]
    fn r6_7_a_decimal_is_rounded_to_the_nearest_raw_value() {
        // The three examples of the rule.
        assert_eq!(Fx::from_decimal(8, 10).raw(), 52_429);
        assert_eq!(Fx::from_decimal(55, 100).raw(), 36_045);
        assert_eq!(Fx::from_decimal(25, 10).raw(), 163_840);
        assert_eq!(Fx::from_decimal(0, 10).raw(), 0);
        assert_eq!(Fx::from_decimal(7, 1).raw(), 458_752);
        // 1/3 x 65,536 = 21,845.33: down. 2/3 x 65,536 = 43,690.67: up.
        assert_eq!(Fx::from_decimal(1, 3).raw(), 21_845);
        assert_eq!(Fx::from_decimal(2, 3).raw(), 43_691);
        // 1/131,072 x 65,536 is exactly one half: floor(1/2 + 1/2) = 1.
        assert_eq!(Fx::from_decimal(1, 131_072).raw(), 1);
        assert_eq!(Fx::from_decimal(1, 131_073).raw(), 0);
        // Floor, also below zero: floor(-21,845.33 + 1/2) = -21,845.
        assert_eq!(Fx::from_decimal(-1, 3).raw(), -21_845);
    }

    #[test]
    fn r6_7_a_decimal_too_large_saturates() {
        assert_eq!(Fx::from_decimal(32_768, 1), Fx::MAX);
        assert_eq!(Fx::from_decimal(i64::MAX, 1), Fx::MAX);
    }

    #[test]
    fn r6_7_conversion_works_in_constants() {
        const SPEED: Fx = Fx::from_decimal(8, 10);
        const RANGE: Fx = Fx::from_int(2);
        const CLAMPED: Fx = Fx::saturating_from_raw(1 << 40);
        assert_eq!(SPEED.raw(), 52_429);
        assert_eq!(RANGE.raw(), 131_072);
        assert_eq!(CLAMPED, Fx::MAX);
    }

    #[test]
    fn a_raw_value_in_i64_saturates_at_the_i32_limits() {
        assert_eq!(Fx::saturating_from_raw(0).raw(), 0);
        assert_eq!(Fx::saturating_from_raw(-5).raw(), -5);
        assert_eq!(Fx::saturating_from_raw(2_147_483_647), Fx::MAX);
        assert_eq!(Fx::saturating_from_raw(2_147_483_648), Fx::MAX);
        assert_eq!(Fx::saturating_from_raw(-2_147_483_648), Fx::MIN);
        assert_eq!(Fx::saturating_from_raw(-2_147_483_649), Fx::MIN);
        assert_eq!(Fx::saturating_from_raw(i64::MAX), Fx::MAX);
        assert_eq!(Fx::saturating_from_raw(i64::MIN), Fx::MIN);
    }

    #[test]
    fn r6_8_add_and_subtract_work_on_the_raw_values() {
        assert_eq!((Fx::from_raw(5) + Fx::from_raw(7)).raw(), 12);
        assert_eq!((Fx::from_raw(5) - Fx::from_raw(7)).raw(), -2);
        assert_eq!((Fx::from_raw(-5) + Fx::from_raw(-7)).raw(), -12);
        assert_eq!((-Fx::from_raw(5)).raw(), -5);
        assert_eq!((-Fx::from_raw(-5)).raw(), 5);
        let mut value = Fx::from_int(10);
        value += Fx::from_int(2);
        assert_eq!(value, Fx::from_int(12));
        value -= Fx::from_int(5);
        assert_eq!(value, Fx::from_int(7));
    }

    #[test]
    fn r6_8_add_and_subtract_saturate() {
        assert_eq!(Fx::MAX + Fx::from_raw(1), Fx::MAX);
        assert_eq!(Fx::MAX + Fx::MAX, Fx::MAX);
        assert_eq!(Fx::MIN + Fx::from_raw(-1), Fx::MIN);
        assert_eq!(Fx::MIN - Fx::from_raw(1), Fx::MIN);
        assert_eq!(Fx::MAX - Fx::from_raw(-1), Fx::MAX);
        assert_eq!(Fx::ZERO - Fx::MIN, Fx::MAX);
        assert_eq!(-Fx::MIN, Fx::MAX);
        assert_eq!((-Fx::MAX).raw(), -2_147_483_647);
        let mut value = Fx::MAX;
        value += Fx::ONE;
        assert_eq!(value, Fx::MAX);
        let mut value = Fx::MIN;
        value -= Fx::ONE;
        assert_eq!(value, Fx::MIN);
    }

    #[test]
    fn r6_9_multiply_shifts_the_i64_product_right_by_16() {
        assert_eq!(Fx::from_int(3) * Fx::from_int(4), Fx::from_int(12));
        // 2.5 x 0.8: 163,840 x 52,429 = 8,589,967,360; >> 16 = 131,072.5,
        // rounded down.
        assert_eq!(
            (Fx::from_raw(163_840) * Fx::from_raw(52_429)).raw(),
            131_072
        );
        assert_eq!((Fx::from_raw(1) * Fx::from_raw(1)).raw(), 0);
        assert_eq!(Fx::from_int(-3) * Fx::from_int(4), Fx::from_int(-12));
        assert_eq!(Fx::from_int(-3) * Fx::from_int(-4), Fx::from_int(12));
    }

    #[test]
    fn r6_9_multiply_rounds_towards_negative_infinity() {
        // -3 x 32,768 = -98,304 = -1.5 x 65,536: -2, not -1.
        assert_eq!((Fx::from_raw(-3) * Fx::from_raw(32_768)).raw(), -2);
        assert_eq!((Fx::from_raw(3) * Fx::from_raw(32_768)).raw(), 1);
        assert_eq!((Fx::from_raw(-1) * Fx::from_raw(1)).raw(), -1);
    }

    #[test]
    fn r6_9_multiply_saturates() {
        assert_eq!(Fx::from_int(200) * Fx::from_int(200), Fx::MAX);
        assert_eq!(Fx::from_int(-200) * Fx::from_int(200), Fx::MIN);
        assert_eq!(Fx::MIN * Fx::MIN, Fx::MAX);
        assert_eq!(Fx::MIN * Fx::MAX, Fx::MIN);
    }

    #[test]
    fn r6_10_ratio_multiplies_then_divides_truncating_towards_zero() {
        // The fractions the rule names, on 100 HP.
        let hundred = Fx::from_int(100);
        assert_eq!(hundred.ratio(6, 5), Fx::from_int(120));
        assert_eq!(hundred.ratio(23, 20), Fx::from_int(115));
        assert_eq!(hundred.ratio(1, 2), Fx::from_int(50));
        assert_eq!(hundred.ratio(3, 10), Fx::from_int(30));
        assert_eq!(hundred.ratio(3, 20), Fx::from_int(15));
        assert_eq!(hundred.ratio(3, 25), Fx::from_int(12));
        assert_eq!(hundred.ratio(11, 10), Fx::from_int(110));
        assert_eq!(hundred.ratio(0, 7), Fx::ZERO);
        // 10 x 3 / 25 = 1.2 and 7 / 2 = 3.5: the fraction is dropped.
        assert_eq!(Fx::from_raw(10).ratio(3, 25).raw(), 1);
        assert_eq!(Fx::from_raw(7).ratio(1, 2).raw(), 3);
        // Towards zero, where multiplying by 0.5 (R6.9) gives -4.
        assert_eq!(Fx::from_raw(-7).ratio(1, 2).raw(), -3);
        assert_eq!((Fx::from_raw(-7) * Fx::from_raw(32_768)).raw(), -4);
    }

    #[test]
    fn r6_10_ratio_takes_raw_values_and_saturates() {
        // 0.8 of 2.5 with raw values as the fraction: 163,840 x 52,429 /
        // 65,536 = 131,072.5, truncated.
        assert_eq!(Fx::from_raw(163_840).ratio(52_429, 65_536).raw(), 131_072);
        assert_eq!(Fx::from_int(30_000).ratio(2, 1), Fx::MAX);
        assert_eq!(Fx::from_int(-30_000).ratio(2, 1), Fx::MIN);
        assert_eq!(Fx::MAX.ratio(i64::MAX, 1), Fx::MAX);
        assert_eq!(Fx::MIN.ratio(i64::MAX, 1), Fx::MIN);
        assert_eq!(Fx::MAX.ratio(i64::MAX, i64::MAX), Fx::MAX);
    }

    #[test]
    fn r6_10_scaled_is_ratio_with_the_fraction_as_one_value() {
        let by = Ratio { n: 23, d: 20 };
        assert_eq!(Fx::from_int(100).scaled(by), Fx::from_int(115));
        assert_eq!(Fx::from_raw(-7).scaled(Ratio { n: 1, d: 2 }).raw(), -3);
    }

    #[test]
    fn r6_11_divide_shifts_left_then_divides_truncating_towards_zero() {
        assert_eq!(Fx::from_int(12) / Fx::from_int(4), Fx::from_int(3));
        // 1 / 3 = 21,845.33 raw.
        assert_eq!((Fx::ONE / Fx::from_int(3)).raw(), 21_845);
        assert_eq!((Fx::from_int(-1) / Fx::from_int(3)).raw(), -21_845);
        assert_eq!((Fx::ONE / Fx::from_int(-3)).raw(), -21_845);
        // 1 / 0.8 with 0.8 as 52,429: 4,294,967,296 / 52,429 = 81,919.6.
        assert_eq!((Fx::ONE / Fx::from_raw(52_429)).raw(), 81_919);
        assert_eq!((Fx::ZERO / Fx::from_raw(1)).raw(), 0);
    }

    #[test]
    fn r6_11_divide_saturates() {
        assert_eq!(Fx::ONE / Fx::from_raw(1), Fx::MAX);
        assert_eq!(Fx::ONE / Fx::from_raw(-1), Fx::MIN);
        assert_eq!(Fx::MIN / Fx::from_raw(1), Fx::MIN);
        assert_eq!(Fx::MIN / Fx::from_int(-1), Fx::MAX);
    }

    #[test]
    fn r6_11_divide_by_a_whole_number_truncates_the_raw_value() {
        assert_eq!(Fx::from_int(10).div_int(4).raw(), 163_840);
        assert_eq!(Fx::from_raw(7).div_int(2).raw(), 3);
        assert_eq!(Fx::from_raw(-7).div_int(2).raw(), -3);
        assert_eq!(Fx::from_raw(7).div_int(-2).raw(), -3);
        assert_eq!(Fx::MIN.div_int(-1), Fx::MAX);
    }
}
