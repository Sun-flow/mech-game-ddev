//! The random source a session is handed (SPECS.md rule R5.3).

/// R5.3: a source of random bytes, handed to the session when it is made.
///
/// The session draws from it when a value is needed and for nothing else: 16
/// bytes for a match ID (section 7.3), 32 bytes for a nonce (R7.8), an AI
/// seat's included (section 4.3). `game` hands in the operating system's
/// source; tests and the harness hand in a seeded one, so a run is the same
/// every time (CQ5). Nothing drawn here reaches the simulation except through
/// the round seed (R7.9).
pub trait RandomSource {
    /// Fills `bytes` with random bytes.
    fn fill(&mut self, bytes: &mut [u8]);
}

#[cfg(test)]
mod tests {
    use super::RandomSource;
    use crate::support::Seeded;

    /// CQ5: the seeded source of the tests is SplitMix64, one value a byte,
    /// each value's lowest byte. The bytes are worked from the published
    /// algorithm, so a test run draws the same match IDs and nonces every
    /// time.
    #[test]
    fn the_seeded_source_of_the_tests_gives_the_low_bytes_of_splitmix64() {
        let mut bytes = [0u8; 12];
        Seeded(1).fill(&mut bytes);
        assert_eq!(
            bytes,
            [193, 103, 94, 11, 185, 128, 165, 117, 168, 150, 97, 254]
        );
        Seeded(7).fill(&mut bytes);
        assert_eq!(
            bytes,
            [215, 28, 2, 203, 218, 17, 246, 254, 97, 105, 235, 44]
        );
        // The state wraps at 64 bits.
        Seeded(u64::MAX).fill(&mut bytes);
        assert_eq!(
            bytes,
            [32, 201, 233, 210, 174, 51, 165, 100, 132, 28, 21, 167]
        );
        // One stream: two draws of 6 give what one draw of 12 gives.
        let mut source = Seeded(1);
        let mut halves = [0u8; 12];
        let (first, second) = halves.split_at_mut(6);
        source.fill(first);
        source.fill(second);
        assert_eq!(
            halves,
            [193, 103, 94, 11, 185, 128, 165, 117, 168, 150, 97, 254]
        );
    }
}
