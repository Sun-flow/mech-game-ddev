//! The generator (SPECS.md section 6.4).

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
    #[cfg(test)]
    pub(crate) const CHANCE_DENOMINATOR: u32 = 1 << 24;

    /// R6.23: seed the four words from a 64-bit seed with SplitMix64.
    pub fn from_seed(seed: u64) -> Rng {
        let mut state = seed;
        let mut s = [0_u64; 4];
        for word in &mut s {
            *word = split_mix_64(&mut state);
        }
        Rng { s }
    }

    /// R6.24: the next value, advancing the state.
    pub fn next_u64(&mut self) -> u64 {
        let [s0, s1, s2, s3] = &mut self.s;
        let result = s0.wrapping_add(*s3).rotate_left(23).wrapping_add(*s0);
        let t = *s1 << 17;
        *s2 ^= *s0;
        *s3 ^= *s1;
        *s1 ^= *s2;
        *s0 ^= *s3;
        *s2 ^= t;
        *s3 = s3.rotate_left(45);
        result
    }

    /// R6.25: a roll with probability `n` / 16,777,216: it draws one value
    /// and succeeds when `(value >> 40) < n`. A 25% roll uses 4,194,304.
    pub(crate) fn chance(&mut self, n: u32) -> bool {
        (self.next_u64() >> 40) < u64::from(n)
    }
}

/// One step of SplitMix64: advances `state` and gives the next value. All
/// of its arithmetic wraps at 64 bits. R6.23 seeds the generator with four
/// of these; the seeded random sources of the tests of `session` and `game`
/// draw their bytes from it.
pub fn split_mix_64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut x = *state;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[cfg(test)]
mod tests {
    use super::Rng;

    /// The state the test vectors of section 6.4 give for seed 1.
    const SEED_1_STATE: [u64; 4] = [
        0x910A_2DEC_8902_5CC1,
        0xBEEB_8DA1_658E_EC67,
        0xF893_A2EE_FB32_555E,
        0x71C1_8690_EE42_C90B,
    ];

    #[test]
    fn r6_23_seed_1_gives_the_state_of_the_test_vectors() {
        assert_eq!(Rng::from_seed(1).s, SEED_1_STATE);
    }

    /// R6.23: the four words are the first four values of SplitMix64 from
    /// the seed. Seed 0 gives the algorithm's published values; the fourth
    /// seed checks that the state wraps at 64 bits.
    #[test]
    fn r6_23_the_words_are_the_first_four_values_of_splitmix64() {
        assert_eq!(
            Rng::from_seed(0).s,
            [
                0xE220_A839_7B1D_CDAF,
                0x6E78_9E6A_A1B9_65F4,
                0x06C4_5D18_8009_454F,
                0xF88B_B8A8_724C_81EC,
            ]
        );
        assert_eq!(
            Rng::from_seed(1_234_567).s,
            [
                0x599E_D017_FB08_FC85,
                0x2C73_F084_5854_0FA5,
                0x883E_BCE5_A3F2_7C77,
                0x3FBE_F740_E917_7B3F,
            ]
        );
        assert_eq!(
            Rng::from_seed(u64::MAX).s,
            [
                0xE4D9_7177_1B65_2C20,
                0xE99F_F867_DBF6_82C9,
                0x382F_F84C_B272_81E9,
                0x6D1D_B36C_CBA9_82D2,
            ]
        );
    }

    #[test]
    fn r6_24_seed_1_gives_the_first_three_values_of_the_test_vectors() {
        let mut rng = Rng::from_seed(1);
        assert_eq!(rng.next_u64(), 0xCFC5_D07F_6F03_C29B);
        assert_eq!(rng.next_u64(), 0xBF42_4132_963F_E08D);
        assert_eq!(rng.next_u64(), 0x19A3_7D57_57AA_F520);
    }

    #[test]
    fn r6_24_seed_0_gives_the_first_value_of_the_test_vectors() {
        assert_eq!(Rng::from_seed(0).next_u64(), 0x5317_5D61_490B_23DF);
    }

    #[test]
    fn r6_24_one_step_by_hand_from_a_small_state() {
        // s = [1, 2, 3, 4]: result = rotl(1 + 4, 23) + 1 = 5 x 2^23 + 1.
        // t = 2 << 17 = 262,144; s2 = 3 ^ 1 = 2; s3 = 4 ^ 2 = 6;
        // s1 = 2 ^ 2 = 0; s0 = 1 ^ 6 = 7; s2 = 2 ^ 262,144 = 262,146;
        // s3 = rotl(6, 45) = 6 x 2^45.
        let mut rng = Rng { s: [1, 2, 3, 4] };
        assert_eq!(rng.next_u64(), 41_943_041);
        assert_eq!(rng.s, [7, 0, 262_146, 211_106_232_532_992]);
    }

    #[test]
    fn r6_24_the_arithmetic_wraps_at_64_bits() {
        // s0 = s3 = 2^63: the sum wraps to 0, so the result is
        // rotl(0, 23) + s0 = 2^63.
        let top = 1_u64 << 63;
        let mut rng = Rng {
            s: [top, 0, 0, top],
        };
        assert_eq!(rng.next_u64(), top);
        // u64::MAX + 1 wraps to 0; rotl(0, 23) + u64::MAX = u64::MAX.
        let mut rng = Rng {
            s: [u64::MAX, 0, 0, 1],
        };
        assert_eq!(rng.next_u64(), u64::MAX);
        // s = [2^64 - 1, 2^63, 0, 2]: s0 + s3 wraps to 1; rotl(1, 23) + s0 =
        // 2^23 + 2^64 - 1 wraps to 2^23 - 1; and t = 2^63 << 17 loses its
        // only bit, so s2 = (0 ^ s0) ^ 0 = 2^64 - 1. s3 = 2 ^ 2^63, then
        // s1 = 2^63 ^ (2^64 - 1) = 2^63 - 1, s0 = (2^64 - 1) ^ s3 = 2^63 - 3,
        // and s3 = rotl(2^63 + 2, 45) = 2^44 + 2^46.
        let mut rng = Rng {
            s: [u64::MAX, top, 0, 2],
        };
        assert_eq!(rng.next_u64(), (1 << 23) - 1);
        assert_eq!(rng.s, [top - 3, top - 1, u64::MAX, (1 << 44) + (1 << 46)]);
    }

    #[test]
    fn r6_24_a_value_advances_the_state() {
        let mut rng = Rng::from_seed(1);
        let before = rng;
        rng.next_u64();
        assert_ne!(rng, before);
        let mut again = Rng::from_seed(1);
        again.next_u64();
        assert_eq!(rng, again);
    }

    #[test]
    fn r6_25_three_25_percent_rolls_from_seed_1_fail_fail_succeed() {
        let mut rng = Rng::from_seed(1);
        assert!(!rng.chance(4_194_304));
        assert!(!rng.chance(4_194_304));
        assert!(rng.chance(4_194_304));
    }

    #[test]
    fn r6_25_a_roll_compares_the_top_24_bits_with_n() {
        // The first value of seed 1 has top 24 bits 13,616,592.
        assert!(!Rng::from_seed(1).chance(13_616_592));
        assert!(Rng::from_seed(1).chance(13_616_593));
        // The third has 1,680,253.
        let mut rng = Rng::from_seed(1);
        rng.next_u64();
        rng.next_u64();
        let mut copy = rng;
        assert!(!rng.chance(1_680_253));
        assert!(copy.chance(1_680_254));
    }

    #[test]
    fn r6_25_a_roll_draws_exactly_one_value() {
        let mut rolled = Rng::from_seed(1);
        let mut drawn = Rng::from_seed(1);
        rolled.chance(4_194_304);
        drawn.next_u64();
        assert_eq!(rolled, drawn);
    }

    #[test]
    fn r6_25_chance_0_never_succeeds_and_a_full_chance_always_does() {
        let mut rng = Rng::from_seed(7);
        for _ in 0..1_000 {
            assert!(!rng.chance(0));
            assert!(rng.chance(Rng::CHANCE_DENOMINATOR));
        }
        // An all-zero state gives the value 0: top 24 bits zero, so only
        // n = 0 fails.
        assert!(!Rng { s: [0, 0, 0, 0] }.chance(0));
        assert!(Rng { s: [0, 0, 0, 0] }.chance(1));
        // s0 = 0, s3 = u64::MAX: the value is rotl(u64::MAX, 23) + 0 =
        // u64::MAX, top 24 bits all one, so only a full chance succeeds.
        let all_ones = Rng {
            s: [0, 0, 0, u64::MAX],
        };
        let mut copy = all_ones;
        assert!(!copy.chance(Rng::CHANCE_DENOMINATOR - 1));
        let mut copy = all_ones;
        assert!(copy.chance(Rng::CHANCE_DENOMINATOR));
        let mut copy = all_ones;
        assert!(copy.chance(u32::MAX));
    }
}
