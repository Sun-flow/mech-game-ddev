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
