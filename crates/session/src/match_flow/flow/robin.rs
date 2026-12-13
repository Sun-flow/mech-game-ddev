//! The match flow's side of a round robin outside its battles (SPECS.md
//! sections 16.3 and 16.9): what the match keeps from round to round, the
//! pairing at the start of each build phase (R16.4), and what the screens
//! of a round robin are shown.
//!
//! The rules themselves are in `round_robin.rs`; the battles of the boards
//! are in `fight/boards.rs`.

use protocol::event::{EventKind, PairingBoard};
use sim::LayoutId;

use super::Ctx;
use super::game::{Match, MatchPhase};
use super::round_robin::PairingHistory;
use crate::view::{BoardView, RoundBoards, RoundRobinView};

/// What a match keeps of a round robin. Its default is a match that is not
/// one, or one in which nothing was paired yet.
#[derive(Debug, Default)]
pub(super) struct Robin {
    /// R16.4: what the next round is paired by.
    pub(super) history: PairingHistory,
    /// R16.4 and R16.5: the pairs of the round being planned or fought, in
    /// board order. "The pairs stand for the whole round" (R16.6).
    pub(super) pairs: Vec<PairingBoard>,
    /// Every round that reached a battle, with how each board ended, for
    /// the Rounds panel of Game over (section 16.8).
    pub(super) rounds: Vec<RoundBoards>,
}

impl Match {
    /// Whether the match is a round robin: its layout is `rr-8` (section
    /// 16.1).
    pub(super) fn is_round_robin(&self) -> bool {
        self.state.layout == LayoutId::Rr8
    }

    /// R16.4: "At the start of each build phase n, every client works out
    /// the round's pairs the same way", and writes them as `pairings`
    /// (section 16.9). Nothing happens in any other mode.
    pub(super) fn pair_round(&mut self, ctx: &mut Ctx<'_>) {
        if !self.is_round_robin() {
            return;
        }
        self.robin.pairs = self.robin.history.pair(&self.match_id, &self.state);
        self.log(
            ctx,
            EventKind::Pairings {
                boards: self.robin.pairs.clone(),
            },
        );
    }

    /// The board the view of the match shows in Battle and Result (section
    /// 16.8): the board the local player fights on, as themselves and not
    /// as a copy; "a player who is out starts on board 1". The index into
    /// the round's pairs.
    pub(super) fn board_in_view(&self) -> usize {
        let local = self.local_slot;
        // "A player who is out starts on board 1", whatever board the
        // round's pairs still give them (R16.6).
        if self.state.player(local).is_none_or(|player| player.out) {
            return 0;
        }
        self.robin
            .pairs
            .iter()
            .position(|pair| pair.seat0 == local || (pair.seat1 == local && !pair.copy))
            .unwrap_or(0)
    }

    /// What the screens of a round robin are shown besides the view of the
    /// match (section 16.8); `None` in every other mode.
    pub(super) fn round_robin_view(&self) -> Option<RoundRobinView<'_>> {
        if !self.is_round_robin() {
            return None;
        }
        let boards = match &self.phase {
            MatchPhase::Fight(fight) => fight.boards.as_ref(),
            MatchPhase::Ban(_) | MatchPhase::Build(_) | MatchPhase::GameOver(_) => None,
        };
        // While the boards are fought and on their Result screen, the board
        // the battle began on: "a player who is out starts on board 1", and
        // one who goes out during the battle stays on the board in view.
        let in_view = boards.map_or_else(|| self.board_in_view(), |boards| boards.shown);
        let board_in_view = self.robin.pairs.get(in_view).map(|pair| pair.board);
        Some(RoundRobinView {
            pairs: &self.robin.pairs,
            board_in_view,
            boards: boards.map_or_else(Vec::new, |boards| {
                boards
                    .boards
                    .iter()
                    .map(|board| BoardView {
                        pair: board.pair,
                        seed: board.seed,
                        battle: &board.battle,
                        previous_positions: &board.previous,
                        result: board.end.as_ref().map(|end| &end.result),
                        damage: board.end.as_ref().map(|end| end.damage.as_slice()),
                    })
                    .collect()
            }),
            rounds: &self.robin.rounds,
        })
    }
}

#[cfg(test)]
mod tests;
