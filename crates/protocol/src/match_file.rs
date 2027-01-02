//! The match file (SPECS.md section 13.3).
//!
//! The file is the 12 header bytes of R7.2 with type 100, followed by a
//! payload of up to 16 MiB: the fields of [`MatchFile`] in order, with the
//! encodings of section 7.2. It holds every input of the match, so replaying
//! it reproduces every battle (DV4). Of personal information it holds only each
//! seat's display name (A133): no chat and no addresses.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::envelope::{
    DecodeError, decode_postcard, encode_with_header, split_header, split_own_header, take_payload,
};
use crate::event::PairingBoard;
use crate::hash::{MatchId, Nonce, StateDigest};
use crate::message::{
    AiLevel, MatchSettings, SeatKind, is_colour, is_game_version, is_layout, is_name, is_slot,
    is_walls_setting, require, wire_enum,
};
use crate::situation::FileSituation;
use sim::rules::situation::Situation;
use sim::{LayoutId, MatchState, Slot, WallLayoutId};

/// The message type of a match file: a type that is never sent.
pub const MATCH_FILE_TYPE: u8 = 100;

/// Section 16.9: the most pairs a round holds, the boards of a round robin
/// of eight.
pub const MAX_PAIRS: usize = 4;

/// The number of the round-robin layout, `rr-8` (section 16.1): the only
/// one whose rounds hold pairs.
const ROUND_ROBIN_LAYOUT: u8 = sim::LayoutId::Rr8 as u8;

/// The longest payload of a match file: 16 MiB.
pub const MAX_MATCH_FILE_PAYLOAD_LEN: usize = 16 * 1024 * 1024;

/// `winner_team` and `out_slot` when there is none.
pub const NOBODY: u8 = 255;

/// Section 16.7: the highest `walls_in_use`, wall layout 8. 0 is none, and
/// 6, the setting "random", is never a layout in use (R16.1).
pub(crate) const MAX_WALLS_IN_USE: u8 = 8;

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

/// One seat of a match file.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FileSeat {
    /// The slot.
    pub slot: u8,
    /// The team.
    pub team: u8,
    /// A person or the AI.
    pub kind: SeatKind,
    /// The colour entry, 1 to 8.
    pub colour: u8,
    /// For an AI seat the level it played at (R19.1), the random builder
    /// in a file the harness wrote; [`AiLevel::Random`] (0) for a person.
    pub builder: AiLevel,
    /// The name the match showed for the seat, at most 24 characters
    /// (A133); empty in the copy inside a mismatch report or a feedback
    /// file, and for every person but the sender in the copy a player
    /// shares (R22.4).
    pub name: String,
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

/// One pair of a round of a round robin, as its `pairings` event has it
/// (section 16.9).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FilePair {
    /// The board, 1 to 4: its place in the round's list, counted from 1.
    pub board: u8,
    /// The slot in board seat 0.
    pub seat0: u8,
    /// The slot in board seat 1.
    pub seat1: u8,
    /// Whether `seat1` is a copy of that player (R16.5).
    pub copy: bool,
}

impl From<PairingBoard> for FilePair {
    fn from(pair: PairingBoard) -> FilePair {
        FilePair {
            board: pair.board,
            seat0: pair.seat0.0,
            seat1: pair.seat1.0,
            copy: pair.copy,
        }
    }
}

impl From<FilePair> for PairingBoard {
    fn from(pair: FilePair) -> PairingBoard {
        PairingBoard {
            board: pair.board,
            seat0: Slot(pair.seat0),
            seat1: Slot(pair.seat1),
            copy: pair.copy,
        }
    }
}

/// One battle of a round.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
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
    /// Section 16.9: the players who were out when this attempt's battle
    /// was created, or in a round robin its boards, in ascending slot
    /// order; in every mode.
    pub out: Vec<u8>,
}

/// One player's place at the end of the match (R16.11).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FilePlacing {
    /// The player's slot.
    pub player: u8,
    /// The place, from 1 to the number of seats; players who share a place
    /// share its number.
    pub place: u8,
}

/// One round. It gets its entry when every `Reveal` of it is in.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FileRound {
    /// The round's number.
    pub round: u32,
    /// One item per player who revealed, in slot order.
    pub plans: Vec<FilePlan>,
    /// Section 16.9: the round's pairs in board order (R16.4, R16.5); empty
    /// outside a round robin.
    pub pairs: Vec<FilePair>,
    /// The battles; empty for a round whose plans were invalid.
    pub attempts: Vec<FileAttempt>,
    /// Section 13.3: the players who were out when the round's build phase
    /// started, slots in ascending order: who the round's offer was worked
    /// out for (R20.4), which a replay cannot tell from the plans.
    pub out_at_build: Vec<u8>,
}

/// The payload of a match file: fields 1 to 11 of section 13.3, in order,
/// with `placings` after `outcome` (section 16.7) and `out_at_end` after
/// `out_reason` (section 16.9). It has no `from`.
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
    /// 5: the wall layout in use, 1 to 8, or 0 for none (section 16.7).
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
    /// 9: every player's place (section 16.7), after `outcome`.
    pub placings: Vec<FilePlacing>,
    /// 9: the winning team; 255 for none.
    pub winner_team: u8,
    /// 9: the reason of the outcome.
    pub reason: FileEndReason,
    /// 9: the player who surrendered or forfeited; 255 for none.
    pub out_slot: u8,
    /// 9: why that player forfeited.
    pub out_reason: OutReason,
    /// Section 16.9: the players who were out when the match ended, in
    /// ascending slot order; empty while `outcome` is 0.
    pub out_at_end: Vec<u8>,
    /// 10: when the match started, in milliseconds since 1970-01-01 UTC, or
    /// 0 when that is not known (A236). `gamelog` fills it in as it writes
    /// the file.
    pub started: u64,
    /// 11: the situation the match started from (section 13.11, A266);
    /// `None` for a match that began in round 1, as every match a player
    /// plays does.
    pub situation: Option<FileSituation>,
}

impl MatchFile {
    /// Section 13.11: the situation the match started from, if it did, with
    /// the match state it gives; an error when that situation is
    /// refused, which [`decode_match_file`] lets no file have.
    pub fn start_from_situation(&self) -> Result<Option<(Situation, MatchState)>, DecodeError> {
        let Some(written) = &self.situation else {
            return Ok(None);
        };
        let refused = DecodeError::OutOfRange;
        let layout = LayoutId::from_number(self.layout).ok_or(refused)?;
        let walls = WallLayoutId(self.walls_in_use);
        let situation = written.read().ok_or(refused)?;
        let state = situation
            .start(layout, walls, self.settings.rules())
            .map_err(|_| refused)?;
        Ok(Some((situation, state)))
    }

    /// The same file with every seat's `name` emptied: the copy that goes
    /// into a mismatch report (section 13.4) or a feedback file (section
    /// 13.10), so what a tester sends holds no display name (A133).
    pub fn without_names(mut self) -> MatchFile {
        for seat in &mut self.seats {
            seat.name.clear();
        }
        self
    }
}

impl MatchFile {
    /// R22.4: the copy of a finished match that a player shares: the file
    /// with no clock time of the player's machine and with the name of
    /// every person's seat emptied but those in the slots `named`. The
    /// game names its own seat (A269) and the seats of the other players
    /// who agreed (R22.12, A274); every other person's name goes (A273).
    /// The names the match gave its AI seats stay. With nothing named,
    /// where the game cannot tell which seat is its own, no person's name
    /// stays.
    pub fn shared_copy(&self, named: &[u8]) -> MatchFile {
        let mut copy = self.clone();
        copy.started = 0;
        for seat in &mut copy.seats {
            if seat.kind == SeatKind::Person && !named.contains(&seat.slot) {
                seat.name.clear();
            }
        }
        copy
    }
}

/// The whole file: the header with type 100, then the payload.
pub fn encode_match_file(file: &MatchFile) -> Vec<u8> {
    encode_with_header(MATCH_FILE_TYPE, file)
}

/// Reads a whole match file. It never panics (R5.5); a file that cannot be
/// read is an error. Its header carries the protocol version, so a file of
/// another version (one of version 1, from the first milestone) is
/// [`DecodeError::Version`]. Whether its `game_version` is this game's is the
/// caller's question.
///
/// Besides the checks of R7.3 it checks the ranges and the rules that section
/// 13.3 states for each field.
pub fn decode_match_file(bytes: &[u8]) -> Result<MatchFile, DecodeError> {
    let (header, rest) = split_own_header(bytes)?;
    if header.message_type != MATCH_FILE_TYPE {
        return Err(DecodeError::UnknownType {
            found: header.message_type,
        });
    }
    let payload = take_payload(header, rest, MAX_MATCH_FILE_PAYLOAD_LEN)?;
    let file: MatchFile = decode_postcard(payload)?;
    check_file(&file)?;
    Ok(file)
}

/// Field 1 alone, `game_version`, of a file that [`decode_match_file`]
/// cannot read: the Replays screen names the version of a file made by
/// another version of the game (section 10.16), whose other fields may have
/// another layout. The field is a text right after the 12 header bytes, so
/// it is read from there whatever the protocol version in the header; `None`
/// when the header is not that of a match file or the text is not a game
/// version (ASCII, at most 32 bytes).
pub fn read_game_version(bytes: &[u8]) -> Option<String> {
    let (header, rest) = split_header(bytes).ok()?;
    if header.message_type != MATCH_FILE_TYPE {
        return None;
    }
    let (version, _) = postcard::take_from_bytes::<String>(rest).ok()?;
    is_game_version(&version).then_some(version)
}

/// Fields 3 to 9 of section 13.3 hold only values the section allows.
fn check_file(file: &MatchFile) -> Result<(), DecodeError> {
    require(is_layout(file.layout) && is_walls_setting(file.settings.walls))?;
    require(file.settings.is_valid())?;
    // Section 16.7: 0 to 8, never 6, the setting "random" (R16.1).
    require(
        file.walls_in_use <= MAX_WALLS_IN_USE && file.walls_in_use != crate::message::WALLS_RANDOM,
    )?;
    for seat in &file.seats {
        check_seat(seat)?;
    }
    check_plans(&file.bans)?;
    for round in &file.rounds {
        check_plans(&round.plans)?;
        check_pairs(file.layout, &round.pairs)?;
        for attempt in &round.attempts {
            check_attempt(attempt)?;
        }
        check_out(&round.out_at_build)?;
    }
    check_placings(file)?;
    check_out(&file.out_at_end)?;
    check_outcome(file)?;
    check_situation(file)
}

/// Field 11: a situation that a match can start from (section 13.11), with
/// no bans, and the first round its own.
fn check_situation(file: &MatchFile) -> Result<(), DecodeError> {
    let Some((situation, _)) = file.start_from_situation()? else {
        return Ok(());
    };
    let first = file.rounds.first().map(|round| round.round);
    require(file.bans.is_empty() && first.is_none_or(|first| first == situation.round))
}

/// Section 16.9: pairs only in a round robin, at most 4; each `board` is
/// its place in the list, counted from 1; the seats are two different
/// slots 0 to 7.
fn check_pairs(layout: u8, pairs: &[FilePair]) -> Result<(), DecodeError> {
    require(layout == ROUND_ROBIN_LAYOUT || pairs.is_empty())?;
    require(pairs.len() <= MAX_PAIRS)?;
    require(pairs.iter().zip(1_usize..).all(|(pair, place)| {
        usize::from(pair.board) == place
            && is_slot(pair.seat0)
            && is_slot(pair.seat1)
            && pair.seat0 != pair.seat1
    }))
}

/// Section 16.9: `out` and `out_at_end` are slots 0 to 7 in ascending
/// order, each at most once.
fn check_out(out: &[u8]) -> Result<(), DecodeError> {
    require(are_slots_in_order(out.iter().copied()))
}

/// Whether the numbers are slots 0 to 7 in ascending order, each at most
/// once: the rule of every list of the file that is kept in slot order.
fn are_slots_in_order(mut slots: impl Iterator<Item = u8>) -> bool {
    let mut after = 0;
    slots.all(|slot| {
        let in_order = is_slot(slot) && slot >= after;
        after = slot.saturating_add(1);
        in_order
    })
}

/// Section 16.7: each placing names a slot 0 to 7 and a place from 1 to the
/// number of seats (R16.11).
fn check_placings(file: &MatchFile) -> Result<(), DecodeError> {
    require(file.placings.iter().all(|placing| {
        is_slot(placing.player)
            && placing.place >= 1
            && usize::from(placing.place) <= file.seats.len()
    }))
}

/// Field 6: a person or the AI, never empty; slot and team 0 to 7; a colour
/// 1 to 8; builder 0 for a person; a name of at most 24 characters.
fn check_seat(seat: &FileSeat) -> Result<(), DecodeError> {
    require(seat.kind != SeatKind::Empty)?;
    require(is_slot(seat.slot) && is_slot(seat.team) && is_colour(seat.colour))?;
    require(is_name(&seat.name))?;
    require(seat.kind == SeatKind::Ai || seat.builder == AiLevel::Random)
}

/// Fields 7 and 8: plans are listed in slot order, at most one per slot.
fn check_plans(plans: &[FilePlan]) -> Result<(), DecodeError> {
    require(are_slots_in_order(plans.iter().map(|plan| plan.slot)))
}

/// Field 8: attempt 0 or 1; an attempt that is not finished has 16 zero
/// bytes as its digest; its `out` is a list of slots in order (section
/// 16.9).
fn check_attempt(attempt: &FileAttempt) -> Result<(), DecodeError> {
    require(attempt.attempt <= 1)?;
    check_out(&attempt.out)?;
    require(attempt.status != AttemptStatus::NotFinished || attempt.digest == StateDigest([0; 16]))
}

/// Field 9: `winner_team` and `out_slot` are 0 to 7 or 255. With `outcome`
/// 0 or 3, `winner_team` is 255 and `reason` is 0; with `reason` 5,
/// `out_slot` is 255 and `out_reason` 0.
fn check_outcome(file: &MatchFile) -> Result<(), DecodeError> {
    require(is_slot_or_nobody(file.winner_team) && is_slot_or_nobody(file.out_slot))?;
    if matches!(
        file.outcome,
        MatchOutcome::NotFinished | MatchOutcome::NotVerified
    ) {
        require(file.winner_team == NOBODY && file.reason == FileEndReason::None)?;
    }
    if file.reason == FileEndReason::BothInvalid {
        require(file.out_slot == NOBODY && file.out_reason == OutReason::None)?;
    }
    Ok(())
}

/// Whether `n` is a slot or team 0 to 7, or 255 for none.
fn is_slot_or_nobody(n: u8) -> bool {
    n == NOBODY || is_slot(n)
}
