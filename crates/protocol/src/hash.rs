//! The fixed-size values of the protocol and every BLAKE3 hash (SPECS.md
//! rules R6.27, R7.8 to R7.10, R8.31, R16.4, R16.6, R16.9 and R16.10, and
//! sections 13.4 and 16.9).
//!
//! Every hash input is a plain concatenation of the listed byte strings, with
//! BLAKE3 in its plain hashing mode; the text labels are ASCII without a
//! terminator (section 7.4).

use serde::{Deserialize, Serialize};
use sim::state::write_state_bytes;
use sim::{BattleState, LayoutId, WallLayoutId};

use crate::message::{PhaseKind, WALLS_RANDOM};

/// A match ID: 16 random bytes, fresh in every `Start` (section 7.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MatchId(pub [u8; 16]);

impl MatchId {
    /// The first 8 hexadecimal digits of the ID, as file names carry them
    /// (sections 13.3 and 13.4).
    pub fn short_hex(&self) -> String {
        let [b0, b1, b2, b3, ..] = self.0;
        to_hex(&[b0, b1, b2, b3])
    }
}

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
        let [b0, b1, b2, b3, ..] = self.0;
        format!("{}-{}", to_hex(&[b0, b1]), to_hex(&[b2, b3]))
    }
}

/// R6.28: a digest is taken at tick 0, after every tick whose new tick count
/// is a multiple of this, and of the final state.
pub const DIGEST_EVERY_TICKS: u32 = 30;

/// R6.28: whether a digest is taken of the state at this tick count: of the
/// final state (`last`), and otherwise at every multiple of
/// [`DIGEST_EVERY_TICKS`], tick 0 included. The live match, the replays, the
/// harness's golden lines and the check of a received `Digest` (R7.19) all ask
/// here.
pub fn digest_due(tick: u32, last: bool) -> bool {
    last || tick.is_multiple_of(DIGEST_EVERY_TICKS)
}

/// Bytes as lower-case hexadecimal digits, two per byte: a digest is 32
/// digits, a commitment 64 (sections 6.7 and 13.2).
pub fn to_hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(hex_digit(byte >> 4));
        text.push(hex_digit(byte & 0x0F));
    }
    text
}

/// The lower-case hexadecimal digit of a value below 16.
fn hex_digit(nibble: u8) -> char {
    char::from_digit(u32::from(nibble), 16).unwrap_or('0')
}

/// The bytes that hexadecimal digits stand for, or `None` when the text is
/// not an even number of hexadecimal digits.
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if !rest.is_empty() {
        return None;
    }
    pairs
        .iter()
        .map(|&[high, low]| Some(hex_digit_value(high)? << 4 | hex_digit_value(low)?))
        .collect()
}

/// The value of one hexadecimal digit in either case.
fn hex_digit_value(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
}

/// BLAKE3 in its plain hashing mode over the concatenation of `parts`.
fn hash_of(parts: &[&[u8]]) -> [u8; 32] {
    hash_of_list(parts, [])
}

/// BLAKE3 in its plain hashing mode over the concatenation of `parts` and
/// then of `list`: the nonces or digests that some inputs end with, however
/// many there are.
fn hash_of_list<'a>(parts: &[&[u8]], list: impl IntoIterator<Item = &'a [u8]>) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    for part in parts {
        hasher.update(part);
    }
    for item in list {
        hasher.update(item);
    }
    *hasher.finalize().as_bytes()
}

/// The nonces as the byte strings a hash takes, in the order given.
fn nonce_bytes(nonces: &[Nonce]) -> impl Iterator<Item = &[u8]> {
    nonces.iter().map(|nonce| nonce.0.as_slice())
}

/// The first `N` bytes of a hash.
fn first_bytes<const N: usize>(hash: &[u8; 32]) -> [u8; N] {
    let mut out = [0; N];
    for (out_byte, hash_byte) in out.iter_mut().zip(hash) {
        *out_byte = *hash_byte;
    }
    out
}

/// The first 8 bytes of a hash, read as a little-endian `u64`: every seed
/// is one.
fn first_u64(hash: &[u8; 32]) -> u64 {
    u64::from_le_bytes(first_bytes(hash))
}

/// The seed that `parts` give: the first 8 bytes, as a little-endian `u64`,
/// of their BLAKE3 hash.
fn seed_of(parts: &[&[u8]]) -> u64 {
    first_u64(&hash_of(parts))
}

/// R6.27: the digest of a state from its canonical bytes
/// (`sim::state::write_state_bytes`).
pub fn state_digest(canonical_bytes: &[u8]) -> StateDigest {
    StateDigest(first_bytes(&hash_of(&[canonical_bytes])))
}

/// R6.27: the digest of `state`. `bytes` is cleared and reused for its
/// canonical bytes (R6.26), so a caller that takes many digests allocates
/// once.
pub fn battle_digest(state: &BattleState, bytes: &mut Vec<u8>) -> StateDigest {
    bytes.clear();
    write_state_bytes(state, bytes);
    state_digest(bytes)
}

/// Section 13.4: the hash of one unit or projectile in a mismatch report: the
/// first 8 bytes of BLAKE3 over that entity's canonical bytes.
pub fn entity_hash(canonical_bytes: &[u8]) -> [u8; 8] {
    first_bytes(&hash_of(&[canonical_bytes]))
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
    Commitment(hash_of(&[
        b"mgd/plan/1",
        &match_id.0,
        &round.to_le_bytes(),
        &[attempt, phase.number(), slot],
        &nonce.0,
        plan,
    ]))
}

/// R7.9: the round seed: the first 8 bytes, as a little-endian `u64`, of
/// BLAKE3(`mgd/seed/1`, `match_id`, `round` as `u32` little-endian, `attempt`
/// as one byte, then the nonce of every player whose plan was applied this
/// round, in slot order).
pub fn round_seed(match_id: &MatchId, round: u32, attempt: u8, nonces: &[Nonce]) -> u64 {
    first_u64(&hash_of_list(
        &[b"mgd/seed/1", &match_id.0, &round.to_le_bytes(), &[attempt]],
        nonce_bytes(nonces),
    ))
}

/// R7.10 and R16.1: the wall layout of a match on `layout` whose `walls`
/// setting is "random": the item v % k of the wall layouts `layout` allows,
/// in ascending number, k being their count and v the first 8 bytes, as a
/// little-endian `u64`, of BLAKE3(`mgd/walls/1`, `match_id`). For the duel
/// that is number 1 + (v % 5). A layout that allows no walls has none.
pub fn random_wall_layout(layout: LayoutId, match_id: &MatchId) -> WallLayoutId {
    let v = seed_of(&[b"mgd/walls/1", &match_id.0]);
    sim::data::layout(layout).random_wall_layout(v)
}

/// R7.10 and R16.1: the wall layout in use for a `walls` setting (0 off, a
/// wall layout that `layout` allows, 6 random) in the match `match_id`.
///
/// A setting the layout does not allow, which no lobby produces, is read as
/// no walls.
pub fn walls_in_use(layout: LayoutId, walls_setting: u8, match_id: &MatchId) -> WallLayoutId {
    let setting = WallLayoutId(walls_setting);
    if walls_setting == WALLS_RANDOM {
        random_wall_layout(layout, match_id)
    } else if sim::data::layout(layout).allows_walls(setting) {
        setting
    } else {
        WallLayoutId::NONE
    }
}

/// R8.31: the seed of the AI's generator for one round: the first 8 bytes,
/// as a little-endian `u64`, of BLAKE3(`mgd/ai/1`, the match ID, the round as
/// `u32` little-endian, the AI's slot as one byte).
pub fn ai_seed(match_id: &MatchId, round: u32, slot: u8) -> u64 {
    seed_of(&[b"mgd/ai/1", &match_id.0, &round.to_le_bytes(), &[slot]])
}

/// R20.4: the seed of the generator that draws the offer of `round`: the
/// first 8 bytes, as a little-endian `u64`, of BLAKE3(`mgd/cards/1`, the
/// match ID, the round as `u32` little-endian, the round seed of the round
/// before as `u64` little-endian).
pub fn card_offer_seed(match_id: &MatchId, round: u32, seed_of_round_before: u64) -> u64 {
    seed_of(&[
        b"mgd/cards/1",
        &match_id.0,
        &round.to_le_bytes(),
        &seed_of_round_before.to_le_bytes(),
    ])
}

/// R20.15: the seed of the generator that picks Wild Drop's kind for the
/// player in `slot`: "seeded as R20.4's with the player's slot as one more
/// byte at the end".
pub fn wild_drop_seed(match_id: &MatchId, round: u32, seed_of_round_before: u64, slot: u8) -> u64 {
    seed_of(&[
        b"mgd/cards/1",
        &match_id.0,
        &round.to_le_bytes(),
        &seed_of_round_before.to_le_bytes(),
        &[slot],
    ])
}

/// R16.9: the nonce of an AI seat of an online match for one round: the 32
/// bytes of BLAKE3(`mgd/ainonce/1`, the match ID, the round as `u32`
/// little-endian, the attempt as one byte, the AI's slot as one byte). Every
/// client works it out itself, so nothing about an AI travels on the wire.
pub fn ai_nonce(match_id: &MatchId, round: u32, attempt: u8, slot: u8) -> Nonce {
    Nonce(hash_of(&[
        b"mgd/ainonce/1",
        &match_id.0,
        &round.to_le_bytes(),
        &[attempt, slot],
    ]))
}

/// R16.10: the seed of the shuffle that orders the kinds of a ban vote with
/// the same count: the first 8 bytes, as a little-endian `u64`, of
/// BLAKE3(`mgd/bans/1`, the match ID).
pub fn ban_order_seed(match_id: &MatchId) -> u64 {
    seed_of(&[b"mgd/bans/1", &match_id.0])
}

/// R16.4: the seed of the generator that pairs one round of a round robin:
/// the first 8 bytes, as a little-endian `u64`, of BLAKE3(`mgd/pairs/1`, the
/// match ID, the round as `u32` little-endian).
pub fn pairs_seed(match_id: &MatchId, round: u32) -> u64 {
    seed_of(&[b"mgd/pairs/1", &match_id.0, &round.to_le_bytes()])
}

/// R16.6: the seed of one board's battle: the first 8 bytes, as a
/// little-endian `u64`, of BLAKE3(`mgd/board/1`, the match ID, the round as
/// `u32` little-endian, the attempt as one byte, the board number as one
/// byte, then the nonces of the board).
///
/// `nonces` are "the N of the pair's two players in slot order, or for a
/// copy the N of the real player and then that of the copied player", as the
/// caller orders them; "a player with no plan applied this round adds no N".
pub fn board_seed(match_id: &MatchId, round: u32, attempt: u8, board: u8, nonces: &[Nonce]) -> u64 {
    first_u64(&hash_of_list(
        &[
            b"mgd/board/1",
            &match_id.0,
            &round.to_le_bytes(),
            &[attempt, board],
        ],
        nonce_bytes(nonces),
    ))
}

/// Section 16.9: the digest the match file holds for an attempt of a round
/// robin: the first 16 bytes of BLAKE3(`mgd/round/1`, every board's final
/// digest in board order, 16 bytes each). The round's result code (R6.27) is
/// its start.
pub fn round_digest(board_digests: &[StateDigest]) -> StateDigest {
    let digests = board_digests.iter().map(|digest| digest.0.as_slice());
    StateDigest(first_bytes(&hash_of_list(&[b"mgd/round/1"], digests)))
}
