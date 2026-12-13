//! The mismatch report (SPECS.md section 13.4).
//!
//! The report type is plain data. The re-run that builds it is a function of
//! `session`; `gamelog` writes it; `mech-harness compare` reads two of them.

use sim::Slot;

use crate::hash::{MatchId, StateDigest, to_hex};

/// One digest sent or received in the round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReportDigest {
    /// The player who computed it; the local slot for one that was sent.
    pub player: Slot,
    /// The tick it is of.
    pub tick: u32,
    /// Whether it is a final one.
    pub last: bool,
    /// The digest.
    pub digest: StateDigest,
}

/// The hash of one unit or projectile at one tick.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntityHash {
    /// The unit ID or projectile ID.
    pub id: u32,
    /// The first 8 bytes of BLAKE3 over the entity's canonical bytes
    /// ([`crate::hash::entity_hash`]); 16 hexadecimal digits in the file.
    pub hash: [u8; 8],
}

/// One tick of the report's window, from the second run.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ReportTick {
    /// The tick.
    pub tick: u32,
    /// The state digest after that many ticks.
    pub digest: StateDigest,
    /// Every unit, in ID order.
    pub units: Vec<EntityHash>,
    /// Every projectile, in ID order.
    pub projectiles: Vec<EntityHash>,
}

/// Section 13.4: the mismatch report, one JSON object.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct MismatchReport {
    /// `match`.
    pub match_id: MatchId,
    /// `round`.
    pub round: u32,
    /// `attempt`.
    pub attempt: u8,
    /// `board`: the board that differs, 0 outside a round robin (section
    /// 16.9). One report is written for each board that differs.
    pub board: u8,
    /// `player`: the local slot.
    pub player: Slot,
    /// `match_file`: a whole match file, its 12 header bytes included, as it
    /// stands at this point; hexadecimal in the file.
    pub match_file: Vec<u8>,
    /// `first_bad_tick`: the lowest tick at which a received digest differed
    /// from the local one.
    pub first_bad_tick: u32,
    /// `digests`: every digest sent and received in the round.
    pub digests: Vec<ReportDigest>,
    /// `self_consistent`: whether the second run reproduced the digests this
    /// client sent during the battle.
    pub self_consistent: bool,
    /// `window`: one item for every tick from `first_bad_tick` - 30 (or 0,
    /// if that is higher) to `first_bad_tick`.
    pub window: Vec<ReportTick>,
}

/// The report's file name: `mismatch-XXXXXXXX-rN-aM.json`, with the first 8
/// hexadecimal digits of the match ID, the round and the attempt. The
/// `mismatch` event names it.
///
/// In a round robin the name gains the board, `mismatch-XXXXXXXX-rN-aM-bB.json`,
/// "so that two boards of one round do not write the same file" (section
/// 16.9); `board` 0, every other mode's, gives the name of section 13.4.
pub fn report_file_name(match_id: &MatchId, round: u32, attempt: u8, board: u8) -> String {
    let [b0, b1, b2, b3, ..] = match_id.0;
    let id = to_hex(&[b0, b1, b2, b3]);
    if board == 0 {
        format!("mismatch-{id}-r{round}-a{attempt}.json")
    } else {
        format!("mismatch-{id}-r{round}-a{attempt}-b{board}.json")
    }
}
