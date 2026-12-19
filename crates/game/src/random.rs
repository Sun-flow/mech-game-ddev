//! The random source (SPECS.md rule R5.3): the operating system's, through
//! `getrandom`.

use session::RandomSource;

/// The operating system's random source. `session` draws match IDs and
/// nonces from it; `game` draws the generated display name.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsRandom;

impl RandomSource for OsRandom {
    fn fill(&mut self, bytes: &mut [u8]) {
        if let Err(error) = getrandom::fill(bytes) {
            // A nonce that can be guessed would let the other player read a
            // committed plan (R7.8), so there is nothing to fall back on.
            panic!("the operating system gave no random bytes: {error}");
        }
    }
}

/// Random sources for tests: a run is the same every time (CQ5).
#[cfg(test)]
pub mod test_support {
    use session::RandomSource;

    /// A seeded generator (splitmix64).
    pub struct Seeded(u64);

    impl Seeded {
        pub fn new(seed: u64) -> Seeded {
            Seeded(seed)
        }

        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
    }

    impl RandomSource for Seeded {
        fn fill(&mut self, bytes: &mut [u8]) {
            for byte in bytes {
                *byte = (self.next() >> 56) as u8;
            }
        }
    }

    /// Gives the bytes it was made with, in order, and zeros after them.
    pub struct FixedBytes {
        bytes: Vec<u8>,
        next: usize,
    }

    impl FixedBytes {
        pub fn new(bytes: &[u8]) -> FixedBytes {
            FixedBytes {
                bytes: bytes.to_vec(),
                next: 0,
            }
        }
    }

    impl RandomSource for FixedBytes {
        fn fill(&mut self, bytes: &mut [u8]) {
            for byte in bytes {
                *byte = self.bytes.get(self.next).copied().unwrap_or(0);
                self.next += 1;
            }
        }
    }

    /// CQ5: the seeded source is SplitMix64, one value a byte, each value's
    /// highest byte. The bytes are worked from the published algorithm.
    #[test]
    fn the_seeded_source_gives_the_high_bytes_of_splitmix64() {
        let mut bytes = [0u8; 12];
        Seeded::new(1).fill(&mut bytes);
        assert_eq!(
            bytes,
            [145, 190, 248, 113, 113, 195, 224, 133, 73, 203, 103, 154]
        );
        Seeded::new(7).fill(&mut bytes);
        assert_eq!(bytes, [99, 4, 230, 149, 115, 63, 119, 83, 34, 105, 26, 245]);
        // The state wraps at 64 bits.
        Seeded::new(u64::MAX).fill(&mut bytes);
        assert_eq!(
            bytes,
            [228, 233, 56, 109, 180, 211, 241, 64, 196, 3, 3, 206]
        );
    }

    #[test]
    fn the_operating_system_source_fills_what_it_is_handed() {
        use super::OsRandom;
        let mut bytes = [0u8; 32];
        OsRandom.fill(&mut bytes);
        // 32 zero bytes from a working source: one chance in 2^256.
        assert_ne!(bytes, [0u8; 32]);
    }
}
