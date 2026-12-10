//! The match file (SPECS.md section 13.3).
//!
//! The file is the 12 header bytes of R7.2 with type 100, followed by a
//! payload of up to 16 MiB: the fields of [`MatchFile`] in order, with the
//! encodings of section 7.2. It holds every input of the match, so replaying
//! it reproduces every battle (DV4), and no names, chat or addresses.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 5 fills them"
)]

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::envelope::DecodeError;
use crate::hash::{MatchId, Nonce, StateDigest};
use crate::message::{AiBuilder, MatchSettings, SeatKind, wire_enum};

/// The message type of a match file: a type that is never sent.
pub const MATCH_FILE_TYPE: u8 = 100;

/// The longest payload of a match file: 16 MiB.
pub const MAX_MATCH_FILE_PAYLOAD_LEN: usize = 16 * 1024 * 1024;

/// `winner_team` and `out_slot` when there is none.
pub const NOBODY: u8 = 255;

wire_enum! {
    /// The `status` of an attempt (section 13.3). The first three are also
    /// the status of a round result in the event log (section 13.2).
    AttemptStatus {
        /// 1: verified. Against the AI a finished battle has this status.
        Verified = 1,
        /// 2: not verified (R7.12).
        NotVerified = 2,
        /// 3: not confirmed (R7.13).
        NotConfirmed = 3,
        /// 4: not finished: the status never became final on this client.
        NotFinished = 4,
    }
}

wire_enum! {
    /// The `outcome` of a match. The event log and the harness write the
    /// last three as `win`, `draw` and `not_verified`.
    MatchOutcome {
        /// 0: not finished.
        NotFinished = 0,
        /// 1: a team won.
        Won = 1,
        /// 2: a draw.
        Draw = 2,
        /// 3: the results could not be verified.
        NotVerified = 3,
    }
}

wire_enum! {
    /// The `reason` of a match's outcome in the file.
    FileEndReason {
        /// 0: none; always with outcome 0 or 3.
        None = 0,
        /// 1: life points.
        LifePoints = 1,
        /// 2: a surrender.
        Surrender = 2,
        /// 3: a forfeit.
        Forfeit = 3,
        /// 4: both out.
        BothOut = 4,
        /// 5: both plans invalid.
        BothInvalid = 5,
    }
}

wire_enum! {
    /// `out_reason`: why the player in `out_slot` forfeited. The `forfeit`
    /// event writes the last five as `left`, `connection_lost`, `overdue`,
    /// `protocol_error` and `invalid_plan`.
    OutReason {
        /// 0: none, or a surrender.
        None = 0,
        /// 1: left.
        Left = 1,
        /// 2: connection lost.
        ConnectionLost = 2,
        /// 3: overdue.
        Overdue = 3,
        /// 4: protocol error.
        ProtocolError = 4,
        /// 5: invalid plan.
        InvalidPlan = 5,
    }
}

/// One seat of a match file. No names.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FileSeat {
    /// The slot.
    pub slot: u8,
    /// The team.
    pub team: u8,
    /// A person or the AI.
    pub kind: SeatKind,
    /// The colour entry, 1 to 8.
    pub colour: u8,
    /// For an AI seat the builder it used; random for a person.
    pub builder: AiBuilder,
}

/// One revealed plan or ban list, as it was revealed, valid or not.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FilePlan {
    /// The player.
    pub slot: u8,
    /// The nonce of its commitment.
    pub nonce: Nonce,
    /// The plan's bytes.
    pub plan: Vec<u8>,
}

/// One battle of a round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FileAttempt {
    /// 0, or 1 for the replay.
    pub attempt: u8,
    /// The tick the battle ended on, or had reached.
    pub final_tick: u32,
    /// The local final digest; 16 zero bytes for an attempt that is not
    /// finished.
    pub digest: StateDigest,
    /// The attempt's status.
    pub status: AttemptStatus,
}

/// One round. It gets its entry when every `Reveal` of it is in.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FileRound {
    /// The round's number.
    pub round: u32,
    /// One item per player who revealed, in slot order.
    pub plans: Vec<FilePlan>,
    /// The battles; empty for a round whose plans were invalid.
    pub attempts: Vec<FileAttempt>,
}

/// The payload of a match file: fields 1 to 9 of section 13.3, in order. It
/// has no `from`.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MatchFile {
    /// 1: the version of the game that played the match.
    pub game_version: String,
    /// 2: the match ID.
    pub match_id: MatchId,
    /// 3: the layout's number.
    pub layout: u8,
    /// 4: the match settings, as in `Lobby`.
    pub settings: MatchSettings,
    /// 5: the wall layout in use, 1 to 5, or 0 for none.
    pub walls_in_use: u8,
    /// 6: the seats.
    pub seats: Vec<FileSeat>,
    /// 7: the ban lists, in slot order; empty when draft/ban is off or the
    /// match ended before the bans were revealed.
    pub bans: Vec<FilePlan>,
    /// 8: the rounds.
    pub rounds: Vec<FileRound>,
    /// 9: the outcome.
    pub outcome: MatchOutcome,
    /// 9: the winning team; 255 for none.
    pub winner_team: u8,
    /// 9: the reason of the outcome.
    pub reason: FileEndReason,
    /// 9: the player who surrendered or forfeited; 255 for none.
    pub out_slot: u8,
    /// 9: why that player forfeited.
    pub out_reason: OutReason,
}

/// The whole file: the header with type 100, then the payload.
pub fn encode_match_file(file: &MatchFile) -> Vec<u8> {
    todo!()
}

/// Reads a whole match file. It never panics (R5.5); a file that cannot be
/// read is an error. Whether its `game_version` is this game's is the
/// caller's question.
pub fn decode_match_file(bytes: &[u8]) -> Result<MatchFile, DecodeError> {
    todo!()
}
