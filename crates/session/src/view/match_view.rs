//! What every match screen shows, and the phases of a match as one enum
//! (SPECS.md sections 4.1 and 10).

use protocol::event::PhaseName;
use protocol::match_file::AttemptStatus;
use protocol::message::{BattleSpeed, SeatKind};
use protocol::{MatchId, StateDigest};
use sim::{MatchState, Slot, TeamId};

use super::PlayMode;
use super::phases::{BanView, BattleView, BuildStage, BuildView};
use super::result::{GameOverView, ResultView};
use super::round_robin::RoundRobinView;
use crate::command::SurrenderBlocked;
use crate::match_flow::{WentOut, is_round_robin, scores_points};

/// Every state from Ban to Game over: what all match screens share, and the
/// phase the match is in.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MatchView<'a> {
    /// The way of playing.
    pub mode: PlayMode,
    /// The match ID of `Start`.
    pub match_id: MatchId,
    /// The local player's slot (section 5.4): whose draft plan the build
    /// controls edit, whose deploy zone is outlined, whose gold and pack
    /// count are shown, the camera's starting direction, who comes first on
    /// the heads-up display, and the win or lose wording. In a replay it is
    /// slot 0 (section 13.3).
    pub local_slot: Slot,
    /// The players of the match, in slot order.
    pub players: Vec<PlayerView<'a>>,
    /// The match state (R8.17): every player's life points, gold, placed
    /// packs and techs, whether they are out, the layout, the wall layout in
    /// use, the banned kinds, the round number and each pack's statistics.
    /// Another player's packs and techs of the current round are not in it
    /// until they are revealed.
    pub state: &'a MatchState,
    /// The phase the match is in, with what its screen shows.
    pub phase: PhaseView<'a>,
    /// What the escape menu offers (section 10.10).
    pub escape: EscapeOptions,
    /// Whether the timers and the battle are paused: only against the AI,
    /// while the escape menu is open (section 4.1).
    pub paused: bool,
    /// The latest state digest this client computed in the current battle,
    /// with its tick, for the debug overlay (section 13.7).
    pub last_digest: Option<TickDigest>,
    /// For the debug overlay (section 13.7): the status and the result code
    /// of the last finished round, which is the last round whose status
    /// became final. `None` until there is one. The result screens show
    /// neither (section 7.5).
    pub last_round: Option<RoundCheck>,
    /// For the debug overlay (section 13.7): the status and the result code
    /// of the match so far. `None` until a round has finished.
    pub match_check: Option<MatchCheck>,
    /// What a round robin's screens show besides (section 16.8): the
    /// round's pairs, every board of the battle and how each board of every
    /// round ended, as [`crate::match_flow::round_robin`] gives it. `None`
    /// in every other mode. Boxed, so that a match's view stays close in
    /// size to the lobby's.
    pub round_robin: Option<Box<RoundRobinView<'a>>>,
}

impl<'a> MatchView<'a> {
    /// The player in `slot`, when the match has one.
    pub fn player(&self, slot: Slot) -> Option<&PlayerView<'a>> {
        self.players.iter().find(|player| player.slot == slot)
    }

    /// The local player.
    pub fn local_player(&self) -> Option<&PlayerView<'a>> {
        self.player(self.local_slot)
    }

    /// The player of `team`: in every mode so far a team has one player
    /// (section 16.1); the first in slot order.
    pub fn player_of_team(&self, team: TeamId) -> Option<&PlayerView<'a>> {
        self.players.iter().find(|player| player.team == team)
    }

    /// R16.3: whether the match is played for points, with no life points
    /// ([`scores_points`]).
    pub fn scores_points(&self) -> bool {
        scores_points(self.state.layout)
    }

    /// Section 16.1: whether the match is a round robin, whose rounds are
    /// fought on one board per pair ([`is_round_robin`]).
    pub fn is_round_robin(&self) -> bool {
        is_round_robin(self.state.layout)
    }

    /// How the player in `slot` stands, as every list of the players shows
    /// it: their points where the match is played for points
    /// ([`MatchView::scores_points`]), their life points otherwise. 0 for
    /// a slot with no player.
    pub fn standing(&self, slot: Slot) -> i64 {
        if self.scores_points() {
            self.player(slot)
                .map_or(0, |player| i64::from(player.points))
        } else {
            self.state
                .player(slot)
                .map_or(0, |player| i64::from(player.lp))
        }
    }

    /// Whether the player in `slot` is out of the match (R8.30). `false`
    /// for a slot the match state has no player in.
    pub fn is_out(&self, slot: Slot) -> bool {
        self.state.player(slot).is_some_and(|player| player.out)
    }
}

/// How the last finished round was confirmed, for the debug overlay (section
/// 13.7). The same status is in the `round_result` event of the log, and the
/// digest in `battle_ended` (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RoundCheck {
    /// The round.
    pub round: u32,
    /// The attempt the status is of: 0, or 1 for the replay of a round that
    /// was not verified.
    pub attempt: u8,
    /// Verified, not verified or not confirmed. Against the AI a finished
    /// battle is verified (section 4.3).
    pub status: AttemptStatus,
    /// This client's final digest of that battle. Its first 8 hexadecimal
    /// digits, as two groups of four with a hyphen between them, are the
    /// round's result code (R6.27).
    pub digest: StateDigest,
}

/// How the match so far was confirmed, for the debug overlay (section 13.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MatchCheck {
    /// Verified while every finished round was; otherwise not verified if
    /// the last attempt of some round was not verified, and not confirmed if
    /// none was but one was not confirmed.
    pub status: AttemptStatus,
    /// The final digest of the last finished round: its first 8 digits are
    /// the result code of the match. It equals [`RoundCheck::digest`] of
    /// [`MatchView::last_round`] by definition; it is kept here so the
    /// overlay's match line reads from one place.
    pub digest: StateDigest,
}

/// One player of a match: what the screens show next to the numbers of
/// [`MatchView::state`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlayerView<'a> {
    /// The player's slot.
    pub slot: Slot,
    /// The player's team.
    pub team: TeamId,
    /// A person or the AI.
    pub kind: SeatKind,
    /// The display name as it is shown (section 10.1); empty is shown as
    /// "Player" and the slot number plus 1. In a replay, the name the match
    /// file holds for the seat (section 13.3).
    pub name: &'a str,
    /// The team entry 1 to 8 of section 12.6: colour and pattern.
    pub colour: u8,
    /// The battle speed this player has chosen (R7.18).
    pub speed: BattleSpeed,
    /// Whether this player has asked for a rematch (R7.16).
    pub wants_rematch: bool,
    /// R22.12: whether this player shares their matches, as their game last
    /// said: the copy of the match that is sent keeps the names of the
    /// players it is true for (R22.4). No screen shows it. Never an AI's,
    /// and no in a replay.
    pub shares: bool,
    /// Whether this player is gone: their connection closed or their
    /// waiting allowance ran out (section 7.6).
    pub gone: bool,
    /// The player's points in a free-for-all (R16.3), as they stand: a
    /// player who is out keeps theirs. 0 in every other match, where the
    /// life points of [`MatchView::state`] count; in a free-for-all those
    /// are not used.
    pub points: u32,
    /// When and how the player went out of the match (R8.30, R16.11), once
    /// they are out: what Game over's placings table says of them
    /// ("0 LP in round n", "surrendered in round n", "forfeited in round
    /// n"; section 16.7). `None` for a player still in.
    pub went_out: Option<WentOut>,
}

/// What the escape menu offers in the present state (section 10.10, R7.21).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EscapeOptions {
    /// Whether Surrender is available, or why it is disabled.
    pub surrender: Result<(), SurrenderBlocked>,
    /// Whether leaving costs the match: "Leave? You will lose this match."
    /// when it does, "Leave the match?" when the other player is gone or the
    /// round on the Result screen already settled the match.
    pub leaving_forfeits: bool,
}

/// A state digest with the tick it is of (R6.28).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TickDigest {
    /// The tick.
    pub tick: u32,
    /// The digest; shown as 32 hexadecimal digits.
    pub digest: StateDigest,
}

/// The phase a match is in: the states of section 4.1 after the lobby. The
/// Reveal state has no variant of its own: it keeps the Build screen up with
/// its controls disabled, so it is a stage of [`BuildView`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PhaseView<'a> {
    /// Ban (section 10.4).
    Ban(BanView<'a>),
    /// Build n and Reveal n (section 10.5).
    Build(BuildView<'a>),
    /// Battle n, attempt 0 or 1 (section 10.6).
    Battle(BattleView<'a>),
    /// Result n (section 10.7).
    Result(ResultView<'a>),
    /// Game over (section 10.8).
    GameOver(GameOverView<'a>),
}

impl PhaseView<'_> {
    /// The state of section 4.1 this is, as the event log names it (section
    /// 13.2).
    pub fn name(&self) -> PhaseName {
        match self {
            PhaseView::Ban(_) => PhaseName::Ban,
            PhaseView::Build(build) => match build.stage {
                BuildStage::Planning | BuildStage::LockedIn => PhaseName::Build,
                BuildStage::WaitingForPlans => PhaseName::Reveal,
            },
            PhaseView::Battle(_) => PhaseName::Battle,
            PhaseView::Result(_) => PhaseName::Result,
            PhaseView::GameOver(_) => PhaseName::GameOver,
        }
    }
}
