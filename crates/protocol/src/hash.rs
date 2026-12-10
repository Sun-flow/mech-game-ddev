//! The fixed-size values of the protocol and every BLAKE3 hash (SPECS.md
//! rules R6.27, R7.8 to R7.10 and R8.31, and section 13.4).
//!
//! Every hash input is a plain concatenation of the listed byte strings, with
//! BLAKE3 in its plain hashing mode; the text labels are ASCII without a
//! terminator (section 7.4).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 5 fills them"
)]

use serde::{Deserialize, Serialize};
use sim::WallLayoutId;

use crate::message::PhaseKind;

/// A match ID: 16 random bytes, fresh in every `Start` (section 7.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MatchId(pub [u8; 16]);

/// A nonce: 32 bytes from the random source, drawn when a plan is committed
/// (R7.8).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Nonce(pub [u8; 32]);

/// The commitment to a plan: 32 bytes (R7.8).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Commitment(pub [u8; 32]);

/// R6.27: the digest of a battle state: the first 16 bytes of the BLAKE3 hash
/// of its canonical bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct StateDigest(pub [u8; 16]);

impl StateDigest {
    /// R6.27: the "result code" of the result screens: the first 8
    /// hexadecimal digits, as two groups of four separated by a hyphen.
    pub fn result_code(&self) -> String {
        todo!()
    }
}

/// Bytes as lower-case hexadecimal digits, two per byte: a digest is 32
/// digits, a commitment 64 (sections 6.7 and 13.2).
pub fn to_hex(bytes: &[u8]) -> String {
    todo!()
}

/// The bytes that hexadecimal digits stand for, or `None` when the text is
/// not an even number of hexadecimal digits.
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    todo!()
}

/// R6.27: the digest of a state from its canonical bytes
/// (`sim::state::write_state_bytes`).
pub fn state_digest(canonical_bytes: &[u8]) -> StateDigest {
    todo!()
}

/// Section 13.4: the hash of one unit or projectile in a mismatch report: the
/// first 8 bytes of BLAKE3 over that entity's canonical bytes.
pub fn entity_hash(canonical_bytes: &[u8]) -> [u8; 8] {
    todo!()
}

/// R7.8: the commitment to a plan: BLAKE3(`mgd/plan/1`, `match_id`, `round`
/// as `u32` little-endian, `attempt` as one byte, `phase` as one byte, the
/// player's slot as one byte, the nonce, the plan's bytes).
pub fn plan_commitment(
    match_id: &MatchId,
    round: u32,
    attempt: u8,
    phase: PhaseKind,
    slot: u8,
    nonce: &Nonce,
    plan: &[u8],
) -> Commitment {
    todo!()
}

/// R7.9: the round seed: the first 8 bytes, as a little-endian `u64`, of
/// BLAKE3(`mgd/seed/1`, `match_id`, `round` as `u32` little-endian, `attempt`
/// as one byte, then the nonce of every player whose plan was applied this
/// round, in slot order).
pub fn round_seed(match_id: &MatchId, round: u32, attempt: u8, nonces: &[Nonce]) -> u64 {
    todo!()
}

/// R7.10: the wall layout of a match whose `walls` setting is "random":
/// number 1 + (v % 5), where v is the first 8 bytes, as a little-endian
/// `u64`, of BLAKE3(`mgd/walls/1`, `match_id`).
pub fn random_wall_layout(match_id: &MatchId) -> WallLayoutId {
    todo!()
}

/// R7.10: the wall layout in use for a `walls` setting (0 off, 1 to 5 that
/// layout, 6 random) in the match `match_id`.
pub fn walls_in_use(walls_setting: u8, match_id: &MatchId) -> WallLayoutId {
    todo!()
}

/// R8.31: the seed of the AI's generator for one round: the first 8 bytes,
/// as a little-endian `u64`, of BLAKE3(`mgd/ai/1`, the match ID, the round as
/// `u32` little-endian, the AI's slot as one byte).
pub fn ai_seed(match_id: &MatchId, round: u32, slot: u8) -> u64 {
    todo!()
}
