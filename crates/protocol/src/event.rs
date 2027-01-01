//! The game events (SPECS.md section 13.2).
//!
//! The event type is plain data. `session` produces most events and `game`
//! the rest; `gamelog` writes each as one JSON object per line, adding `t`
//! (the time) and `instance`. A log never contains display names, chat text,
//! network addresses, user or machine names, or full paths (HR7): players
//! appear only as their slot.
//!
//! The `name()` and `ALL` of each enum of words come from `word_enum!`
//! (`words.rs`).

use sim::{Card, OfferedCard, PlanFault, RoundOutcome, RoundPlan, Slot, TeamId, UnitId, UnitKind};

use crate::feedback::{FeedbackKind, FeedbackScreen, Severity};
use crate::hash::{Commitment, MatchId, StateDigest};
use crate::match_file::{AttemptStatus, MatchOutcome, OutReason};
use crate::message::MatchSettings;
use crate::message::{BattleSpeed, SeatKind};
use crate::plan::PlanDecodeError;
use crate::words::word_enum;

/// The game event level of the settings (section 12.11).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EventLevel {
    /// The events of the table of section 13.2.
    Normal,
    /// Also `unit_died`, `unit_spawned`, `barrier_broken`,
    /// `rocket_intercepted` and `interception_missed`.
    Detail,
}

/// Where in a match an event happened: the fields `match`, `round`,
/// `attempt` and `tick` of its line. One match can be followed across both
/// clients' files by joining on them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EventContext {
    /// `match`, for an event inside a match.
    pub match_id: Option<MatchId>,
    /// `round`, for an event inside a round.
    pub round: Option<u32>,
    /// `attempt`, for an event inside a round.
    pub attempt: Option<u8>,
    /// `tick`, for an event inside a battle.
    pub tick: Option<u32>,
}

/// One game event: one line of the event file, without `t` and `instance`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameEvent {
    /// Where in a match it happened.
    pub context: EventContext,
    /// `ev` and the event's own fields.
    pub kind: EventKind,
}

word_enum! {
    /// How a connection reaches the other side.
    PathKind: name {
        Direct = "direct",
        Relay = "relay",
    }
}

word_enum! {
    serde
    /// `os` of `app_started` and of the feedback file (section 13.10).
    Os: name {
        Windows = "windows",
        Linux = "linux",
    }
}

word_enum! {
    /// `reason` of `settings_reset`.
    SettingsResetReason: name {
        Unreadable = "unreadable",
        NewerVersion = "newer_version",
    }
}

word_enum! {
    /// `mode` of `display_changed`.
    DisplayModeName: name {
        Windowed = "windowed",
        Borderless = "borderless",
        Exclusive = "exclusive",
    }
}

word_enum! {
    /// `outcome` of `display_changed`.
    DisplayOutcome: name {
        Applied = "applied",
        Kept = "kept",
        Reverted = "reverted",
    }
}

word_enum! {
    /// `reason` of `join_failed`: a failure of section 7.3.
    JoinFailure: name {
        InvalidInvite = "invalid_invite",
        Unreachable = "unreachable",
        Version = "version",
        Full = "full",
        Started = "started",
        Closed = "closed",
        Lost = "lost",
    }
}

word_enum! {
    /// `reason` of `connection_lost`.
    ConnectionLostReason: name {
        Left = "left",
        Closed = "closed",
        /// The transport gave up after its idle limit (Q297).
        TimedOut = "timed_out",
        /// The 30 s limit outside a match.
        Silent = "silent",
        /// The waiting allowance ran out.
        Overdue = "overdue",
        ProtocolError = "protocol_error",
        Version = "version",
    }
}

word_enum! {
    /// `phase` of `phase_started`: a state of section 4.
    PhaseName: name {
        Ban = "ban",
        Build = "build",
        Reveal = "reveal",
        Battle = "battle",
        Result = "result",
        GameOver = "game_over",
    }
}

word_enum! {
    /// `reason` of `plan_invalid` (R7.11).
    PlanInvalidReason: name {
        Commitment = "commitment",
        Decode = "decode",
        Leftover = "leftover",
        Card = "card",
        Sell = "sell",
        Move = "move",
        PackCount = "pack_count",
        Kind = "kind",
        Drop = "drop",
        UnitId = "unit_id",
        Placement = "placement",
        Tech = "tech",
        Level = "level",
        Beacon = "beacon",
        Gold = "gold",
        BanList = "ban_list",
    }
}

/// The name of a check of R8.22 or R8.29 that a plan failed.
impl From<PlanFault> for PlanInvalidReason {
    fn from(fault: PlanFault) -> PlanInvalidReason {
        match fault {
            PlanFault::Card => PlanInvalidReason::Card,
            PlanFault::Sell(_) => PlanInvalidReason::Sell,
            PlanFault::Move(_) => PlanInvalidReason::Move,
            PlanFault::Drop => PlanInvalidReason::Drop,
            PlanFault::Beacon(_) => PlanInvalidReason::Beacon,
            PlanFault::PackCount => PlanInvalidReason::PackCount,
            PlanFault::Kind => PlanInvalidReason::Kind,
            PlanFault::UnitId => PlanInvalidReason::UnitId,
            PlanFault::Placement(_) => PlanInvalidReason::Placement,
            PlanFault::Tech(_) => PlanInvalidReason::Tech,
            PlanFault::Level(_) => PlanInvalidReason::Level,
            PlanFault::Gold => PlanInvalidReason::Gold,
            PlanFault::BanList => PlanInvalidReason::BanList,
        }
    }
}

/// The name of a decoding failure of a revealed plan.
impl From<PlanDecodeError> for PlanInvalidReason {
    fn from(error: PlanDecodeError) -> PlanInvalidReason {
        match error {
            PlanDecodeError::Decode => PlanInvalidReason::Decode,
            PlanDecodeError::Leftover => PlanInvalidReason::Leftover,
        }
    }
}

word_enum! {
    /// `reason` of `match_ended`.
    MatchEndReason: name {
        Lp = "lp",
        Surrender = "surrender",
        Forfeit = "forfeit",
        BothOut = "both_out",
        BothInvalid = "both_invalid",
        NotVerified = "not_verified",
    }
}

/// One seat in `match_started`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EventSeat {
    /// `player`.
    pub player: Slot,
    /// `team`.
    pub team: TeamId,
    /// `kind`: "person" or "ai".
    pub kind: SeatKind,
}

/// A count per player: `units` of `battle_started`, `survivors` of
/// `battle_ended`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlayerCount {
    /// `player`.
    pub player: Slot,
    /// `count`.
    pub count: u32,
}

/// One player's life points in `round_result`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LpChange {
    /// `player`.
    pub player: Slot,
    /// `before`.
    pub before: i32,
    /// `after`.
    pub after: i32,
}

/// One player's points in `round_result` of a free-for-all (R16.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointsChange {
    /// `player`.
    pub player: Slot,
    /// `before`.
    pub before: u32,
    /// `after`.
    pub after: u32,
}

/// One board of `pairings` (section 16.9).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PairingBoard {
    /// `board`: 1 to 4.
    pub board: u8,
    /// `seat0`: the slot in board seat 0.
    pub seat0: Slot,
    /// `seat1`: the slot in board seat 1.
    pub seat1: Slot,
    /// `copy`: whether `seat1` is a copy of that player (R16.5).
    pub copy: bool,
}

impl PairingBoard {
    /// R16.4 and R16.5: whether the player in `slot` fights on this board
    /// as themselves: in board seat 0, or in board seat 1 when that seat
    /// is no copy of them. The player a copy is made of does not fight on
    /// the copy's board.
    ///
    /// Whoever asks which board is a player's own asks this: the match
    /// flow and the view of `session`, the screens of `ui`, and the world
    /// and the replay of `game`.
    pub fn is_fought_by(&self, slot: Slot) -> bool {
        self.seat0 == slot || self.is_turned_for(slot)
    }

    /// R16.6: whether the player in `slot` fights on this board from board
    /// seat 1, as themselves: the seat whose army is turned a half turn
    /// about the arena's centre. The camera of `game` and the unit counts
    /// of the Battle screen show such a player's board turned.
    pub fn is_turned_for(&self, slot: Slot) -> bool {
        self.seat1 == slot && !self.copy
    }

    /// R16.5: whether the army in board seat 1 is a copy of the player in
    /// `slot`. The screens name that side "copy of NAME", and it has no
    /// life points to lose and no statistics that count.
    pub fn has_copy_of(&self, slot: Slot) -> bool {
        self.copy && self.seat1 == slot
    }

    /// The other side of this board as the player in `slot`, who fights
    /// on it, sees it: the opponent's slot, and whether it is a copy of
    /// that player (R16.5).
    pub fn opponent_of(&self, slot: Slot) -> (Slot, bool) {
        if self.seat0 == slot {
            (self.seat1, self.copy)
        } else {
            (self.seat0, false)
        }
    }
}

/// One player's place in `match_ended` (R16.11).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Placing {
    /// `player`.
    pub player: Slot,
    /// `place`: 1 to the number of seats.
    pub place: u8,
}

/// The events of section 13.2. A variant's name is the event's name in upper
/// camel case (`AppStarted` is `app_started`); its fields are the "extra
/// fields" of the table, and `tick`, where the table lists it, is in the
/// event's context.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EventKind {
    /// The game starts.
    AppStarted {
        /// The game's version.
        version: String,
        /// The protocol version.
        protocol: u16,
        /// The operating system.
        os: Os,
    },
    /// The settings file could not be used.
    SettingsReset {
        /// Why.
        reason: SettingsResetReason,
    },
    /// A display mode is applied, kept or reverted.
    DisplayChanged {
        /// The mode.
        mode: DisplayModeName,
        /// The width in pixels.
        width: u32,
        /// The height in pixels.
        height: u32,
        /// What happened to it.
        outcome: DisplayOutcome,
    },
    /// Hosting starts.
    SessionHosted,
    /// Connect is pressed.
    JoinAttempt,
    /// A failure of section 7.3.
    JoinFailed {
        /// Which.
        reason: JoinFailure,
    },
    /// A connection is up.
    ConnectionOpened {
        /// The player at the other end; `None` (written `null`) while the
        /// connection has no slot yet.
        player: Option<Slot>,
        /// Direct or relayed.
        path: PathKind,
    },
    /// The transport reports a change of path.
    ConnectionPathChanged {
        /// The player at the other end, if the connection has a slot.
        player: Option<Slot>,
        /// Direct or relayed.
        path: PathKind,
    },
    /// A connection closes.
    ConnectionLost {
        /// The player at the other end, if the connection has a slot.
        player: Option<Slot>,
        /// Why.
        reason: ConnectionLostReason,
    },
    /// A player becomes late, or stops being late (R7.14).
    PlayerLate {
        /// The player.
        player: Slot,
        /// True when it starts, false when it stops.
        late: bool,
        /// The allowance left, in milliseconds.
        allowance_ms: u32,
    },
    /// R7.3, R7.4 or R7.19.
    ProtocolError {
        /// The player whose message it was, if the connection has a slot.
        player: Option<Slot>,
        /// A fixed phrase naming the check that failed, never the message's
        /// contents.
        detail: &'static str,
    },
    /// `Start`.
    MatchStarted {
        /// The layout's number.
        layout: u8,
        /// The `walls` setting, 0 to 8 (section 16.5).
        walls: u8,
        /// The wall layout in use, 0 to 8 (section 16.7).
        walls_in_use: u8,
        /// Whether draft/ban is on.
        draft_ban: bool,
        /// The match settings; the log writes those of section 4.4 beside
        /// the fields above (A142).
        settings: MatchSettings,
        /// The seats.
        seats: Vec<EventSeat>,
    },
    /// A state of section 4 is entered.
    PhaseStarted {
        /// The state.
        phase: PhaseName,
    },
    /// A `Commit` is sent or received.
    PlanCommitted {
        /// The player whose plan it is.
        player: Slot,
        /// The commitment.
        commitment: Commitment,
    },
    /// A plan is applied.
    PlanRevealed {
        /// The player whose plan it is.
        player: Slot,
        /// `packs` and `techs`.
        plan: RoundPlan,
        /// The player's gold after the round.
        gold_after: u32,
    },
    /// R7.11.
    PlanInvalid {
        /// The player whose plan it is.
        player: Slot,
        /// What failed.
        reason: PlanInvalidReason,
        /// The index of the failing entry, if it is about one.
        index: Option<u32>,
    },
    /// The plans of a round with an offer are revealed (R20.4).
    CardOffered {
        /// The offer's cards, in the order drawn.
        cards: Vec<OfferedCard>,
    },
    /// A plan is applied in a round with an offer (R20.6).
    CardTaken {
        /// The player whose plan it is.
        player: Slot,
        /// The card taken, or `None` for a skip.
        card: Option<Card>,
        /// The kind the held card records (R20.7), if any.
        kind: Option<UnitKind>,
    },
    /// The ban phase ends.
    BansRevealed {
        /// The banned kinds.
        banned: Vec<UnitKind>,
    },
    /// The start of each round-robin build phase (section 16.9).
    Pairings {
        /// The round's boards, in board order.
        boards: Vec<PairingBoard>,
    },
    /// The battle is created; in a round robin, one per board.
    BattleStarted {
        /// The board: 0 outside a round robin (section 16.9).
        board: u8,
        /// The round seed.
        seed: u64,
        /// The units of each player.
        units: Vec<PlayerCount>,
        /// The digest of tick 0.
        digest: StateDigest,
    },
    /// Every digest of R6.28. `tick` is in the context.
    DigestSent {
        /// The board: 0 outside a round robin (section 16.9).
        board: u8,
        /// Whether it is the final one.
        last: bool,
        /// The digest.
        digest: StateDigest,
    },
    /// Every digest received, once compared. `tick` is in the context.
    DigestReceived {
        /// The board: 0 outside a round robin (section 16.9).
        board: u8,
        /// The player who sent it.
        player: Slot,
        /// Whether it is their final one.
        last: bool,
        /// The digest.
        digest: StateDigest,
        /// Whether it equals the local one.
        same: bool,
    },
    /// The battle is over; in a round robin, one per board. `tick` is in the
    /// context.
    BattleEnded {
        /// The board: 0 outside a round robin (section 16.9).
        board: u8,
        /// The living units of each player.
        survivors: Vec<PlayerCount>,
        /// The final digest.
        digest: StateDigest,
    },
    /// The result is final; in a round robin, one per board.
    RoundResult {
        /// The board: 0 outside a round robin (section 16.9).
        board: u8,
        /// Win, draw or timeout.
        outcome: RoundOutcome,
        /// The winning team, if any.
        winner_team: Option<TeamId>,
        /// Every player's life points.
        lp: Vec<LpChange>,
        /// Verified, not verified or not confirmed.
        status: AttemptStatus,
        /// Every player's points in a free-for-all (section 16.9); `None`
        /// (written `null`) in the other modes, where it does not apply.
        points: Option<Vec<PointsChange>>,
    },
    /// R7.12. `tick` in the context is the report's `first_bad_tick`.
    Mismatch {
        /// The board that differs: 0 outside a round robin (section 16.9).
        board: u8,
        /// The report's file name.
        report: String,
    },
    /// R7.18.
    SpeedChanged {
        /// The player who chose.
        player: Slot,
        /// The speed chosen.
        speed: BattleSpeed,
        /// The speed in use: the lowest any player has chosen.
        in_use: BattleSpeed,
    },
    /// A surrender takes effect.
    Surrender {
        /// The player.
        player: Slot,
    },
    /// A player forfeits (section 4.1).
    Forfeit {
        /// The player.
        player: Slot,
        /// Why.
        reason: OutReason,
    },
    /// A `Rematch` is sent or received.
    Rematch {
        /// The player.
        player: Slot,
        /// Whether they want one.
        wanted: bool,
    },
    /// Game over.
    MatchEnded {
        /// Win, draw or not verified.
        outcome: MatchOutcome,
        /// The winning team, if any.
        winner_team: Option<TeamId>,
        /// Why it ended.
        reason: MatchEndReason,
        /// How many rounds were played.
        rounds: u32,
        /// Every player's place (R16.11).
        placings: Vec<Placing>,
    },
    /// A match file is written or kept. The event's match says which: the
    /// file's name holds display names, which no log may (A236).
    MatchFileSaved {
        /// Whether the file is in `matches/kept/`.
        kept: bool,
    },
    /// A feedback file is written (section 13.10).
    FeedbackSaved {
        /// The file's name only.
        file: String,
        /// The About choice.
        kind: FeedbackKind,
        /// How bad; `None` for "Not sure" and for what is not a problem.
        severity: Option<Severity>,
        /// Where.
        screen: FeedbackScreen,
        /// How many files it holds.
        attachments: u32,
    },
    /// An upload of a feedback file has ended, sent or not: once for each
    /// attempt (R18.15).
    FeedbackSent {
        /// The file's name only.
        file: String,
        /// The file's size.
        bytes: u64,
        /// Whether the service took it.
        ok: bool,
    },
    /// The game tried to send a finished match to its service, once for
    /// each such match (R22.5). The event's `match` says which.
    MatchSent {
        /// The size of the copy that was to be sent, unpacked.
        bytes: u64,
        /// Whether the service took it.
        ok: bool,
    },
    /// The start found that the previous run did not close cleanly
    /// (section 13.1).
    UncleanExit {
        /// The start time the file `INSTANCE.running` held; `None` when it
        /// held no time in the format of section 13.2.
        started: Option<String>,
    },
    /// Detail level. `tick` is in the context.
    UnitDied {
        /// The unit.
        unit: UnitId,
        /// Its kind.
        kind: UnitKind,
        /// The unit credited with the kill.
        killer: UnitId,
    },
    /// Detail level. `tick` is in the context.
    UnitSpawned {
        /// The unit.
        unit: UnitId,
        /// Its kind.
        kind: UnitKind,
    },
    /// Detail level. `tick` is in the context.
    BarrierBroken {
        /// The unit whose barrier it was.
        unit: UnitId,
    },
    /// Detail level. `tick` is in the context.
    RocketIntercepted {
        /// The Interceptor.
        unit: UnitId,
    },
    /// Detail level. `tick` is in the context. An Interceptor's shot at a
    /// rocket missed (R8.7, A186).
    InterceptionMissed {
        /// The Interceptor.
        unit: UnitId,
    },
}

impl EventKind {
    /// The event's name, the `ev` of its line: `app_started` and so on.
    pub fn name(&self) -> &'static str {
        match self {
            EventKind::AppStarted { .. } => "app_started",
            EventKind::SettingsReset { .. } => "settings_reset",
            EventKind::DisplayChanged { .. } => "display_changed",
            EventKind::SessionHosted => "session_hosted",
            EventKind::JoinAttempt => "join_attempt",
            EventKind::JoinFailed { .. } => "join_failed",
            EventKind::ConnectionOpened { .. } => "connection_opened",
            EventKind::ConnectionPathChanged { .. } => "connection_path_changed",
            EventKind::ConnectionLost { .. } => "connection_lost",
            EventKind::PlayerLate { .. } => "player_late",
            EventKind::ProtocolError { .. } => "protocol_error",
            EventKind::MatchStarted { .. } => "match_started",
            EventKind::PhaseStarted { .. } => "phase_started",
            EventKind::PlanCommitted { .. } => "plan_committed",
            EventKind::PlanRevealed { .. } => "plan_revealed",
            EventKind::PlanInvalid { .. } => "plan_invalid",
            EventKind::CardOffered { .. } => "card_offered",
            EventKind::CardTaken { .. } => "card_taken",
            EventKind::BansRevealed { .. } => "bans_revealed",
            EventKind::Pairings { .. } => "pairings",
            EventKind::BattleStarted { .. } => "battle_started",
            EventKind::DigestSent { .. } => "digest_sent",
            EventKind::DigestReceived { .. } => "digest_received",
            EventKind::BattleEnded { .. } => "battle_ended",
            EventKind::RoundResult { .. } => "round_result",
            EventKind::Mismatch { .. } => "mismatch",
            EventKind::SpeedChanged { .. } => "speed_changed",
            EventKind::Surrender { .. } => "surrender",
            EventKind::Forfeit { .. } => "forfeit",
            EventKind::Rematch { .. } => "rematch",
            EventKind::MatchEnded { .. } => "match_ended",
            EventKind::MatchFileSaved { .. } => "match_file_saved",
            EventKind::FeedbackSaved { .. } => "feedback_saved",
            EventKind::FeedbackSent { .. } => "feedback_sent",
            EventKind::MatchSent { .. } => "match_sent",
            EventKind::UncleanExit { .. } => "unclean_exit",
            EventKind::UnitDied { .. } => "unit_died",
            EventKind::UnitSpawned { .. } => "unit_spawned",
            EventKind::BarrierBroken { .. } => "barrier_broken",
            EventKind::RocketIntercepted { .. } => "rocket_intercepted",
            EventKind::InterceptionMissed { .. } => "interception_missed",
        }
    }

    /// The level at which the event is written: detail for the last five,
    /// normal for the rest.
    pub fn level(&self) -> EventLevel {
        match self {
            EventKind::UnitDied { .. }
            | EventKind::UnitSpawned { .. }
            | EventKind::BarrierBroken { .. }
            | EventKind::RocketIntercepted { .. }
            | EventKind::InterceptionMissed { .. } => EventLevel::Detail,
            _ => EventLevel::Normal,
        }
    }
}
