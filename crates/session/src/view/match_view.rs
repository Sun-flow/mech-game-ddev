//! What every match screen shows, and the phases of a match as one enum
//! (SPECS.md sections 4.1 and 10).

use protocol::event::PhaseName;
use protocol::message::{BattleSpeed, SeatKind};
use protocol::{MatchId, StateDigest};
use sim::{MatchState, Slot, TeamId};

use super::PlayMode;
use super::phases::{BanView, BattleView, BuildStage, BuildView};
use super::result::{GameOverView, ResultView};
use crate::command::SurrenderBlocked;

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
    /// "Player" and the slot number plus 1. In a replay, "Player 1" and
    /// "Player 2" (section 13.3).
    pub name: &'a str,
    /// The team entry 1 to 8 of section 12.6: colour and pattern.
    pub colour: u8,
    /// The battle speed this player has chosen (R7.18).
    pub speed: BattleSpeed,
    /// Whether this player has asked for a rematch (R7.16).
    pub wants_rematch: bool,
    /// Whether this player is gone: their connection closed or their
    /// waiting allowance ran out (section 7.6).
    pub gone: bool,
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
