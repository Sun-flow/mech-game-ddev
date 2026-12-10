//! The `Fx` fixed-point number (SPECS.md section 6.2).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 3 fills them"
)]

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
    /// This and [`Fx::raw`] are the definition of the type, not arithmetic.
    /// Package 1 wrote them, alone among the functions of this folder, so
    /// that the data tables and `protocol` can write and read raw values
    /// before package 3 is merged.
    pub const fn from_raw(raw: i32) -> Fx {
        Fx(raw)
    }

    /// The raw value: the number times 65,536.
    pub const fn raw(self) -> i32 {
        self.0
    }

    /// R6.7: the whole number `n` becomes raw `n` x 65,536.
    pub const fn from_int(n: i32) -> Fx {
        todo!()
    }

    /// R6.7: the decimal `numerator / denominator` of a data table becomes
    /// floor(value x 65,536 + 1/2). The value is zero or positive and the
    /// denominator is above zero: `from_decimal(8, 10)` is 0.8, raw 52,429.
    pub const fn from_decimal(numerator: i64, denominator: i64) -> Fx {
        todo!()
    }

    /// The `Fx` of a raw value computed in `i64`, saturated at the `i32`
    /// limits, as rules R6.8 to R6.11 saturate their results.
    pub const fn saturating_from_raw(raw: i64) -> Fx {
        todo!()
    }

    /// R6.10: multiply by the fraction `n / d`: (raw x `n`) / `d` in `i64`,
    /// truncating towards zero, saturated to `i32`. `d` is positive and `n`
    /// is zero or positive; each is a whole number or, where a rule says so,
    /// a raw value.
    pub fn ratio(self, n: i64, d: i64) -> Fx {
        todo!()
    }

    /// R6.10 with the fraction as one value: `self.ratio(by.n, by.d)`.
    pub fn scaled(self, by: Ratio) -> Fx {
        todo!()
    }

    /// R6.11, second part: divide by the whole number `n`: raw / `n`,
    /// truncating towards zero. `n` is not zero.
    pub fn div_int(self, n: i32) -> Fx {
        todo!()
    }
}

/// R6.8: add the raw values, saturating at the `i32` limits.
impl Add for Fx {
    type Output = Fx;

    fn add(self, rhs: Fx) -> Fx {
        todo!()
    }
}

/// R6.8: add in place, saturating.
impl AddAssign for Fx {
    fn add_assign(&mut self, rhs: Fx) {
        todo!()
    }
}

/// R6.8: subtract the raw values, saturating at the `i32` limits.
impl Sub for Fx {
    type Output = Fx;

    fn sub(self, rhs: Fx) -> Fx {
        todo!()
    }
}

/// R6.8: subtract in place, saturating.
impl SubAssign for Fx {
    fn sub_assign(&mut self, rhs: Fx) {
        todo!()
    }
}

/// R6.8: negate the raw value, saturating at the `i32` limits.
impl Neg for Fx {
    type Output = Fx;

    fn neg(self) -> Fx {
        todo!()
    }
}

/// R6.9: (raw a x raw b, in `i64`) shifted right by 16 bits with an
/// arithmetic shift, saturated to `i32`.
impl Mul for Fx {
    type Output = Fx;

    fn mul(self, rhs: Fx) -> Fx {
        todo!()
    }
}

/// R6.11: (raw a shifted left by 16, in `i64`) / raw b, truncating towards
/// zero, saturated to `i32`. The divisor is not zero: each rule that divides
/// says why.
impl Div for Fx {
    type Output = Fx;

    fn div(self, rhs: Fx) -> Fx {
        todo!()
    }
}
