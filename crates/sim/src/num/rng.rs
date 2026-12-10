//! The generator (SPECS.md section 6.4).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 3 fills them"
)]

/// R6.22: the xoshiro256++ generator: four `u64` words `s0..s3`. All of its
/// arithmetic wraps at 64 bits.
///
/// The battle state holds the one generator every outcome-affecting random
/// number comes from (HR10). The AI's builders and the harness use separate
/// values of the same type (R8.31, section 13.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rng {
    /// The words `s0`, `s1`, `s2`, `s3`.
    pub s: [u64; 4],
}

impl Rng {
    /// R6.25: a chance roll is out of 16,777,216 (2 to the power 24).
    pub const CHANCE_DENOMINATOR: u32 = 1 << 24;

    /// R6.23: seed the four words from a 64-bit seed with SplitMix64.
    pub fn from_seed(seed: u64) -> Rng {
        todo!()
    }

    /// R6.24: the next value, advancing the state.
    pub fn next_u64(&mut self) -> u64 {
        todo!()
    }

    /// R6.25: a roll with probability `n` / 16,777,216: it draws one value
    /// and succeeds when `(value >> 40) < n`. A 25% roll uses 4,194,304.
    pub fn chance(&mut self, n: u32) -> bool {
        todo!()
    }
}
