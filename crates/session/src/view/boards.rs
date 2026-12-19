//! The boards a round is fought on, as every mode has them (SPECS.md rules
//! R8.14 and R16.6 to R16.8, sections 16.5 and 16.8).
//!
//! A duel and a free-for-all fight each round in one battle of every
//! player; a round robin on one board per pair. The view holds the one
//! battle in its Battle and Result states and a round robin's boards in
//! [`crate::view::RoundRobinView`]. [`MatchView::boards`] gives both as
//! one list, so whoever shows a battle or its result does it one way: the
//! mode chooses which boards there are, not how one is read.

use protocol::event::PairingBoard;
use sim::{BattleState, RoundResult, UnitId, Vec2};

use super::BattleView;
use super::BoardView;
use super::DamageRow;
use super::MatchView;
use super::PhaseView;
use super::ResultView;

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
        self.pair.map_or(0, |pair| pair.board)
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
}
