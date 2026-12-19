//! The boards a round is fought on, as every mode has them (SPECS.md rules
//! R8.14 and R16.6 to R16.8, sections 16.5 and 16.8).
//!
//! A duel and a free-for-all fight each round in one battle of every
//! player; a round robin on one board per pair. The view holds the one
//! battle in its Battle and Result states and a round robin's boards in
//! [`crate::view::RoundRobinView`]. [`MatchView::boards`] gives both as
//! one list, and [`MatchView::board_shown`] the one of them that is looked
//! at, so whoever shows a battle or its result does it one way: the mode
//! chooses which boards there are, not how one is read.

use protocol::event::PairingBoard;
use protocol::match_file::AttemptStatus;
use sim::{BattleState, RoundOutcome, RoundResult, TeamId, UnitId, Vec2};

use super::BattleView;
use super::BoardOutcome;
use super::BoardView;
use super::DamageRow;
use super::MatchView;
use super::PhaseView;
use super::ResultView;
use super::RoundSummary;
use crate::match_flow::board_number;

/// One board of the battle being fought, or of its Result screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RoundBoard<'a> {
    /// In a round robin, the board's number and who fights on it (R16.4,
    /// R16.5). `None` for the one battle of every other mode, which every
    /// player of the match fights in (section 16.5).
    pub pair: Option<PairingBoard>,
    /// The battle state after the latest tick; once the board is over, its
    /// final state (R16.7).
    pub battle: &'a BattleState,
    /// Section 6.8: where each unit stood one tick before `battle`. Empty
    /// on the Result screen of the one battle, where nothing moves.
    pub previous_positions: &'a [(UnitId, Vec2)],
    /// R8.16, R16.8: the board's result, once its battle is over on this
    /// client.
    pub result: Option<&'a RoundResult>,
    /// "Damage this round" for this board (UI10, section 16.8), once its
    /// battle is over; `None` too when the round does not count and the
    /// chart is not shown (section 10.7).
    pub damage: Option<&'a [DamageRow]>,
}

impl RoundBoard<'_> {
    /// The board's number: that of its pair in a round robin, and 0 for the
    /// one battle of every other mode (section 16.5).
    pub fn number(&self) -> u8 {
        board_number(self.pair.as_ref())
    }
}

impl<'a> From<&BoardView<'a>> for RoundBoard<'a> {
    fn from(board: &BoardView<'a>) -> RoundBoard<'a> {
        RoundBoard {
            pair: Some(board.pair),
            battle: board.battle,
            previous_positions: board.previous_positions,
            result: board.result,
            damage: board.damage,
        }
    }
}

impl<'a> From<&BattleView<'a>> for RoundBoard<'a> {
    /// The one battle of a duel or a free-for-all while it is fought.
    fn from(battle: &BattleView<'a>) -> RoundBoard<'a> {
        RoundBoard {
            pair: None,
            battle: battle.battle,
            previous_positions: battle.previous_positions,
            result: None,
            damage: None,
        }
    }
}

impl<'a> From<&ResultView<'a>> for RoundBoard<'a> {
    /// The one battle of a duel or a free-for-all on its Result screen.
    fn from(result: &ResultView<'a>) -> RoundBoard<'a> {
        RoundBoard {
            pair: None,
            battle: result.battle,
            previous_positions: &[],
            result: Some(result.result),
            damage: result.damage,
        }
    }
}

impl<'a> MatchView<'a> {
    /// The boards of the battle being fought or of its Result screen, in
    /// board order: a round robin's boards where the view lists them, and
    /// otherwise the one battle of the Battle or Result state, which has
    /// no pair. Empty in every other state.
    pub fn boards(&self) -> Vec<RoundBoard<'a>> {
        let listed = self
            .round_robin
            .as_deref()
            .map_or(&[][..], |robin| robin.boards.as_slice());
        if !listed.is_empty() {
            return listed.iter().map(RoundBoard::from).collect();
        }
        match &self.phase {
            PhaseView::Battle(battle) => vec![battle.into()],
            PhaseView::Result(result) => vec![result.into()],
            PhaseView::Ban(_) | PhaseView::Build(_) | PhaseView::GameOver(_) => Vec::new(),
        }
    }

    /// The number of the board the Battle and Result states of this view
    /// are of (section 16.8): in a round robin the board the session has
    /// in view, the local player's own or board 1 for one who is out.
    /// `None` in every other mode, whose one battle has no number to
    /// choose, and while a round robin's round has no boards.
    pub fn board_in_view(&self) -> Option<u8> {
        self.round_robin
            .as_deref()
            .and_then(|robin| robin.board_in_view)
    }

    /// The board that is looked at, of the battle being fought or of its
    /// Result screen: the one of [`MatchView::boards`] with the number
    /// `chosen`, which the interface chose with a round robin's tabs and
    /// board keys (section 16.8); with no such board, the battle of the
    /// Battle or Result state itself, which is the one battle of a duel or
    /// a free-for-all and, in a round robin, the board the session has in
    /// view. `None` in every other state.
    ///
    /// The one place that says which battle is on screen in every mode:
    /// the Battle and Result screens read it for what they write about the
    /// battle, and `game` for the world it hands the renderer.
    pub fn board_shown(&self, chosen: Option<u8>) -> Option<RoundBoard<'a>> {
        self.boards()
            .into_iter()
            .find(|board| board.pair.map(|pair| pair.board) == chosen)
            .or_else(|| match &self.phase {
                PhaseView::Battle(battle) => Some(battle.into()),
                PhaseView::Result(result) => Some(result.into()),
                PhaseView::Ban(_) | PhaseView::Build(_) | PhaseView::GameOver(_) => None,
            })
    }

    /// Whether the battle events the session hands out this frame are of
    /// the board of `pair` (section 16.8): they are of the battle of the
    /// Battle state, which is the one battle of a duel or a free-for-all,
    /// no pair's, and in a round robin the board in view
    /// ([`MatchView::board_in_view`]). Another board is shown without
    /// them: no damage numbers and no effects.
    ///
    /// Asked by the Battle screen for its damage numbers and by `game` for
    /// the events it hands the renderer.
    pub fn events_are_of(&self, pair: Option<&PairingBoard>) -> bool {
        pair.is_none_or(|pair| self.board_in_view() == Some(pair.board))
    }
}

/// How one battle of a finished round ended: the round's one battle, or
/// one board of a round robin.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BattleOutcome {
    /// In a round robin, the board's number and who fought on it. `None`
    /// for the one battle of every other mode.
    pub pair: Option<PairingBoard>,
    /// How the battle ended on this client; `None` when it did not finish.
    pub outcome: Option<RoundOutcome>,
    /// The team that won it, when one did: a copy's is the copied
    /// player's.
    pub winner_team: Option<TeamId>,
}

impl From<&RoundSummary> for BattleOutcome {
    fn from(summary: &RoundSummary) -> Self {
        BattleOutcome {
            pair: None,
            outcome: summary.outcome,
            winner_team: summary.winner_team,
        }
    }
}

impl From<&BoardOutcome> for BattleOutcome {
    fn from(board: &BoardOutcome) -> Self {
        BattleOutcome {
            pair: Some(board.pair),
            outcome: board.outcome,
            winner_team: board.winner_team,
        }
    }
}

/// One round of a match that is over, as the Game over screen's Rounds
/// panel lists it in every mode (sections 10.8 and 16.8).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RoundOutcomes {
    /// The round.
    pub round: u32,
    /// The status of the round's last attempt: one for all its battles
    /// (R16.8).
    pub status: AttemptStatus,
    /// The round's battles: one, or in a round robin its boards in board
    /// order.
    pub battles: Vec<BattleOutcome>,
}

impl MatchView<'_> {
    /// The rounds of a match that is over, each with how its battles
    /// ended: the rounds of the Game over state, one battle each, or in a
    /// round robin the rounds its view lists, with their boards. A round
    /// robin's round takes its status from the Game over state's summary
    /// of that round, which the screen's warning line is made from too,
    /// and its own where there is none. Empty before Game over.
    pub fn round_outcomes(&self) -> Vec<RoundOutcomes> {
        let PhaseView::GameOver(over) = &self.phase else {
            return Vec::new();
        };
        let Some(robin) = self.round_robin.as_deref() else {
            return over
                .rounds
                .iter()
                .map(|summary| RoundOutcomes {
                    round: summary.round,
                    status: summary.status,
                    battles: vec![summary.into()],
                })
                .collect();
        };
        robin
            .rounds
            .iter()
            .map(|round| RoundOutcomes {
                round: round.round,
                status: over
                    .rounds
                    .iter()
                    .find(|summary| summary.round == round.round)
                    .map_or(round.status, |summary| summary.status),
                battles: round.boards.iter().map(BattleOutcome::from).collect(),
            })
            .collect()
    }
}
