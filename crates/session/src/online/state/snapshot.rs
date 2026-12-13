//! Where the match flow stands, as the network side reads it.
//!
//! The flow's fields are its own, so the network side reads
//! what every screen reads: the view of section 5.1. This file turns that
//! view into the few facts the checks of R7.19, the confirmation of section
//! 7.5 and the waiting allowance of R7.14 ask about.

use protocol::MatchId;
use protocol::message::{LobbyState, PhaseKind, SeatKind};
use sim::Slot;
use sim::rules::{MatchDecision, match_decision};

use crate::command::SurrenderBlocked;
use crate::match_flow;
use crate::session::Session;
use crate::view::{BanStage, BuildStage, Confirmation, PhaseView, Place, ResultClock};

/// The top of the state machine of section 4.1.
#[derive(Debug)]
pub(in crate::online) enum Stage {
    /// No lobby and no match.
    Menu,
    /// The Lobby state, as it stands.
    Lobby(LobbyState),
    /// Every state from Ban to Game over.
    Match(MatchSnap),
}

impl Stage {
    /// Whether a person sits in `slot`, in the lobby or in the match.
    pub(in crate::online) fn has_person(&self, slot: Slot) -> bool {
        match self {
            Stage::Menu => false,
            Stage::Lobby(lobby) => lobby
                .seats
                .iter()
                .any(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Person),
            Stage::Match(snap) => snap
                .players
                .iter()
                .any(|player| player.slot == slot && player.person),
        }
    }
}

/// A match as the network side reads it.
#[derive(Debug)]
pub(in crate::online) struct MatchSnap {
    /// The match ID of `Start`.
    pub(in crate::online) match_id: MatchId,
    /// The local player's slot.
    pub(in crate::online) local: Slot,
    /// The state the match is in.
    pub(in crate::online) step: Step,
    /// The players, in slot order.
    pub(in crate::online) players: Vec<PlayerSnap>,
    /// Whether more than one team is still in the match (R8.30).
    pub(in crate::online) undecided: bool,
    /// R7.21: whether every other player still in the match is gone.
    pub(in crate::online) others_gone: bool,
    /// The numbers of the boards of the round the match is in (R16.7): in a
    /// round robin those of the round's pairs, known from the start of its
    /// build phase (R16.4); in every other mode the one board 0 (section
    /// 16.5).
    pub(in crate::online) boards: Vec<u8>,
}

/// One player of a match.
#[derive(Clone, Copy, Debug)]
pub(in crate::online) struct PlayerSnap {
    /// The player's slot.
    pub(in crate::online) slot: Slot,
    /// Whether a person sits there.
    pub(in crate::online) person: bool,
    /// Whether the player is gone (section 7.6).
    pub(in crate::online) gone: bool,
    /// Whether the player is out (R8.30).
    pub(in crate::online) out: bool,
}

/// The states of section 4.1 after the lobby.
#[derive(Clone, Copy, Debug)]
pub(in crate::online) enum Step {
    /// Ban.
    Ban {
        /// Whether the local player confirmed its bans.
        confirmed: bool,
        /// Whether the bans were applied and are shown (R7.9).
        shown: bool,
        /// What is left of the phase's timer.
        timer_left_ms: u32,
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
        /// How the confirmation stands.
        confirmation: Confirmation,
        /// The screen's clock.
        clock: ResultClock,
    },
    /// Game over.
    Over,
}

impl MatchSnap {
    /// Whether the match is on Game over.
    pub(in crate::online) fn is_over(&self) -> bool {
        matches!(self.step, Step::Over)
    }

    /// R7.19: "the round and attempt it is in", against which "already
    /// over" and "not started yet" are judged. The ban phase is round 0;
    /// `None` on Game over.
    pub(in crate::online) fn current(&self) -> Option<(u32, u8)> {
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
    pub(in crate::online) fn exchange(&self) -> Option<(u32, PhaseKind, bool)> {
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
    pub(in crate::online) fn is_in(&self, slot: Slot) -> bool {
        self.players
            .iter()
            .any(|player| player.slot == slot && !player.out)
    }

    /// Whether the player in `slot` is gone.
    pub(in crate::online) fn is_gone(&self, slot: Slot) -> bool {
        self.players
            .iter()
            .any(|player| player.slot == slot && player.gone)
    }

    /// The other people whose plans and digests the local client waits
    /// for: every other person still in the match.
    pub(in crate::online) fn others_in(&self) -> impl Iterator<Item = &PlayerSnap> {
        self.players
            .iter()
            .filter(|player| player.slot != self.local && player.person && !player.out)
    }

    /// R7.7 for a player who is out (treemom, 2026-12-11): whether the
    /// local player is out and `asked` is a later phase than the one this
    /// client is in. Such a client follows the host's later phases; the
    /// order of rounds and phases still only moves forward. Later is a
    /// build phase of a later round, the replay of a later round, or the
    /// replay of the round whose attempt 0 this client is in.
    ///
    /// Later is not yet "can be followed": whether the match can go there
    /// from where this client stands is the match flow's to say, and a
    /// later `Phase` it cannot follow is still a protocol error
    /// (`traffic/client.rs`, `follow_as_out`).
    pub(in crate::online) fn out_player_may_follow(&self, asked: (u32, u8, PhaseKind)) -> bool {
        if self.is_in(self.local) {
            return false;
        }
        let Some((current_round, _)) = self.current() else {
            return false;
        };
        let (round, attempt, kind) = asked;
        // "Build phases use the round's number and attempt 0. A replay is
        // announced with Phase (the round, attempt 1, phase 3)."
        let replay_of_this_attempt = matches!(
            self.step,
            Step::Battle { attempt: 0, .. } | Step::Result { attempt: 0, .. }
        );
        match kind {
            PhaseKind::Ban => false,
            PhaseKind::Build => attempt == 0 && round > current_round,
            PhaseKind::Replay => {
                attempt == 1
                    && (round > current_round || (round == current_round && replay_of_this_attempt))
            }
        }
    }

    /// R7.7: the one `Phase` that follows from the match's state, if one
    /// does.
    pub(in crate::online) fn phase_that_follows(&self) -> Option<(u32, u8, PhaseKind)> {
        match self.step {
            Step::Ban { shown: true, .. } => Some((1, 0, PhaseKind::Build)),
            Step::Result {
                round,
                attempt,
                confirmation,
                ..
            } => match confirmation {
                Confirmation::NotVerified if attempt == 0 => Some((round, 1, PhaseKind::Replay)),
                // With more than two players a round that is not confirmed
                // can leave the match undecided: the match flow then goes
                // on to the next build phase, as after a verified round.
                Confirmation::Verified | Confirmation::NotConfirmed if self.undecided => {
                    Some((round.saturating_add(1), 0, PhaseKind::Build))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// Where the session is, read from the view of the match flow.
pub(in crate::online) fn snapshot(session: &Session) -> Stage {
    let view = match match_flow::view(session) {
        Place::Menu => return Stage::Menu,
        Place::Lobby(lobby) => return Stage::Lobby(lobby.lobby.clone()),
        Place::Match(view) => view,
    };
    let robin = match_flow::round_robin(session);
    let step = match &view.phase {
        PhaseView::Ban(ban) => Step::Ban {
            confirmed: !matches!(ban.stage, BanStage::Choosing),
            shown: matches!(ban.stage, BanStage::Revealed(_)),
            timer_left_ms: ban.timer_left_ms,
        },
        PhaseView::Build(build) => Step::Build {
            round: build.round,
            stage: build.stage,
            timer_left_ms: build.timer_left_ms,
        },
        PhaseView::Battle(battle) => Step::Battle {
            round: battle.round,
            attempt: battle.attempt,
            // In a round robin the view shows one board; the local battle
            // has reached the tick of the board that ran longest (R16.7).
            tick: robin
                .iter()
                .flat_map(|robin| &robin.boards)
                .map(|board| board.battle.tick)
                .max()
                .unwrap_or(battle.battle.tick),
        },
        PhaseView::Result(result) => Step::Result {
            round: result.round,
            attempt: result.attempt,
            confirmation: result.confirmation,
            clock: result.clock,
        },
        PhaseView::GameOver(_) => Step::Over,
    };
    let players = view
        .players
        .iter()
        .map(|player| PlayerSnap {
            slot: player.slot,
            person: player.kind == SeatKind::Person,
            gone: player.gone,
            out: view.state.player(player.slot).is_none_or(|state| state.out),
        })
        .collect();
    Stage::Match(MatchSnap {
        match_id: view.match_id,
        local: view.local_slot,
        step,
        players,
        // A free-for-all is decided on points (R16.3), which the match
        // state does not hold: the match flow says whether it is decided.
        undecided: match_decision(view.state) == MatchDecision::Undecided
            && !match_flow::is_decided(session),
        others_gone: view.escape.surrender == Err(SurrenderBlocked::OtherPlayerLeft),
        boards: match &robin {
            Some(robin) => robin.pairs.iter().map(|pair| pair.board).collect(),
            None => vec![0],
        },
    })
}
