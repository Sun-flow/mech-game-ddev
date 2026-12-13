//! What the re-run of a mismatch report works from (SPECS.md section 13.4).
//!
//! Plain data: this file has no behaviour.

use protocol::MatchFile;
use protocol::event::PairingBoard;
use protocol::report::ReportDigest;
use sim::Slot;

/// Section 13.4: "the round's recorded inputs and the digests seen". It is
/// the worker thread's own copy (section 5.3): nothing in it is shared with
/// the session.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReportRequest {
    /// The match file as it stands at this point: the rounds up to and
    /// including this one, this attempt with the status it has (2, or 3 in
    /// the case of R7.13), and `outcome` 0. It holds every input the re-run
    /// needs, and the report carries it.
    pub match_file: MatchFile,
    /// The round that was not verified.
    pub round: u32,
    /// The attempt.
    pub attempt: u8,
    /// The board that differed: 0 outside a round robin, where the round
    /// has one battle; in a round robin one request is made for each board
    /// that differs (section 16.9).
    pub board: u8,
    /// In a round robin, the round's pairs in board order (R16.4, R16.5),
    /// as this client holds them and the match file records them: the
    /// re-run builds the board of the pair it is handed (section 16.9).
    /// Empty in every other mode.
    pub pairs: Vec<PairingBoard>,
    /// In a round robin, the players who were out when this attempt's
    /// boards were created (R16.6), in slot order, as the attempt's `out`
    /// in the match file has them (section 16.9). Empty in every other
    /// mode, where the re-run reads the file's.
    pub out: Vec<Slot>,
    /// The local slot: the report's `player`.
    pub player: Slot,
    /// Every digest sent (with the local slot) and received in the round and
    /// attempt, for that board.
    pub digests: Vec<ReportDigest>,
    /// Fault injection (section 13.7): the tick of `--debug-corrupt`, which
    /// applies to the re-run as to every battle on this client.
    pub corrupt_tick: Option<u32>,
}
