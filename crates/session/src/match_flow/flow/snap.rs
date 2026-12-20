//! A match as the network side reads it (Q288): the facts that the checks
//! of R7.19, the confirmation of section 7.5 and the waiting allowance of
//! R7.14 ask about together, at one moment.
//!
//! The match fills them in from its own state: the phase from the same
//! pieces the view of the match is made of (`views.rs`), the players and
//! the round's boards from its own lists. The view itself, with what only
//! a screen is shown, is not made for it. A single fact has its own
//! function in `facts.rs`.

use protocol::MatchId;
use protocol::message::{PhaseKind, SeatKind};
use sim::Slot;

use super::Stage;
use super::game::{Match, MatchPhase};
use super::round_boards::board_number;
use crate::session::Session;
use crate::view::{BanStage, BuildStage, PhaseView, ResultClock};

/// A match as the network side reads it.
#[derive(Debug)]
pub(crate) struct MatchSnap {
    /// The match ID of `Start`.
    pub(crate) match_id: MatchId,
    /// The local player's slot.
    pub(crate) local: Slot,
    /// The state the match is in.
    pub(crate) step: Step,
    /// The players, in slot order.
    pub(crate) players: Vec<PlayerSnap>,
    /// The numbers of the boards of the round the match is in (R16.7): in a
    /// round robin those of the round's pairs, known from the start of its
    /// build phase (R16.4); in every other mode the one board 0 (section
    /// 16.5).
    pub(crate) boards: Vec<u8>,
    /// The match's longest battle in ticks (R8.15, section 4.4).
    pub(crate) longest_battle_ticks: u32,
}

/// One player of a match.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlayerSnap {
    /// The player's slot.
    pub(crate) slot: Slot,
    /// Whether a person sits there.
    pub(crate) person: bool,
    /// Whether the player is gone (section 7.6).
    pub(crate) gone: bool,
    /// Whether the player is out (R8.30).
    pub(crate) out: bool,
}

/// The states of section 4.1 after the lobby.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Step {
    /// Ban.
    Ban {
        /// Whether the local player confirmed its bans.
        confirmed: bool,
        /// Whether the bans were applied and are shown (R7.9).
        shown: bool,
        /// What is left of the phase's timer; `None` without one (R4.1).
        timer_left_ms: Option<u32>,
    },
    /// Build n and Reveal n.
    Build {
        /// The round.
        round: u32,
        /// Planning, locked in, or waiting for the plans.
        stage: BuildStage,
        /// What is left of the phase's timer; `None` in Reveal.
        timer_left_ms: Option<u32>,
    },
    /// Battle n.
    Battle {
        /// The round.
        round: u32,
        /// The attempt.
        attempt: u8,
        /// The tick the local battle has reached.
        tick: u32,
    },
    /// Result n.
    Result {
        /// The round.
        round: u32,
        /// The attempt.
        attempt: u8,
        /// The screen's clock.
        clock: ResultClock,
    },
    /// Game over.
    Over,
}

impl MatchSnap {
    /// Whether the match is on Game over.
    pub(crate) fn is_over(&self) -> bool {
        matches!(self.step, Step::Over)
    }

    /// R7.19: "the round and attempt it is in", against which "already
    /// over" and "not started yet" are judged. The ban phase is round 0;
    /// `None` on Game over.
    pub(crate) fn current(&self) -> Option<(u32, u8)> {
        match self.step {
            Step::Ban { .. } => Some((0, 0)),
            Step::Build { round, .. } => Some((round, 0)),
            Step::Battle { round, attempt, .. } | Step::Result { round, attempt, .. } => {
                Some((round, attempt))
            }
            Step::Over => None,
        }
    }

    /// The plan exchange the match is in, as (round, phase), with whether
    /// it is over: the plans were applied.
    pub(crate) fn exchange(&self) -> Option<(u32, PhaseKind, bool)> {
        match self.step {
            Step::Ban { shown, .. } => Some((0, PhaseKind::Ban, shown)),
            Step::Build { round, .. } => Some((round, PhaseKind::Build, false)),
            Step::Battle { round, .. } | Step::Result { round, .. } => {
                Some((round, PhaseKind::Build, true))
            }
            Step::Over => None,
        }
    }

    /// Whether the player in `slot` is in the match: a player of it who is
    /// not out.
    pub(crate) fn is_in(&self, slot: Slot) -> bool {
        self.players
            .iter()
            .any(|player| player.slot == slot && !player.out)
    }

    /// Whether the player in `slot` is gone.
    pub(crate) fn is_gone(&self, slot: Slot) -> bool {
        self.players
            .iter()
            .any(|player| player.slot == slot && player.gone)
    }

    /// The other people whose plans and digests the local client waits
    /// for: every other person still in the match.
    pub(crate) fn others_in(&self) -> impl Iterator<Item = &PlayerSnap> {
        self.players
            .iter()
            .filter(|player| player.slot != self.local && player.person && !player.out)
    }
}

impl Match {
    /// The match as the network side reads it, now.
    pub(super) fn snap(&self) -> MatchSnap {
        let step = match &self.phase {
            MatchPhase::Ban(ban) => {
                let ban = self.ban_view(ban);
                Step::Ban {
                    confirmed: !matches!(ban.stage, BanStage::Choosing),
                    shown: matches!(ban.stage, BanStage::Revealed(_)),
                    timer_left_ms: ban.timer_left_ms,
                }
            }
            MatchPhase::Build(build) => {
                let build = self.build_view(build);
                Step::Build {
                    round: build.round,
                    stage: build.stage,
                    timer_left_ms: build.timer_left_ms,
                }
            }
            MatchPhase::Fight(fight) => match self.fight_view(fight) {
                PhaseView::Result(result) => Step::Result {
                    round: result.round,
                    attempt: result.attempt,
                    clock: result.clock,
                },
                _ => Step::Battle {
                    round: fight.round,
                    attempt: fight.attempt,
                    // In a round robin the local battle has reached the
                    // tick of the board that ran longest (R16.7).
                    tick: fight.ticks(),
                },
            },
            MatchPhase::GameOver(_) => Step::Over,
        };
        MatchSnap {
            match_id: self.match_id,
            local: self.local_slot,
            step,
            players: self
                .players
                .iter()
                .map(|player| PlayerSnap {
                    slot: player.slot,
                    person: player.kind == SeatKind::Person,
                    gone: player.gone.is_some(),
                    out: self.is_out(player.slot),
                })
                .collect(),
            boards: self
                .boards_of_round()
                .into_iter()
                .map(|pair| board_number(pair.as_ref()))
                .collect(),
            longest_battle_ticks: self.state.rules.longest_battle_ticks,
        }
    }
}

/// The match the session is in, as the network side reads it. `None`
/// outside a match.
pub(crate) fn snapshot(session: &Session) -> Option<MatchSnap> {
    match &session.flow.stage {
        Stage::Match(game) => Some(game.snap()),
        Stage::Menu | Stage::Lobby(_) => None,
    }
}
