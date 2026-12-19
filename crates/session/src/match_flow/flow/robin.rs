//! The match flow's side of a round robin outside its battles (SPECS.md
//! sections 16.3 and 16.9): what the match keeps from round to round, the
//! pairing at the start of each build phase (R16.4), and what the screens
//! of a round robin are shown.
//!
//! The rules themselves are in `round_robin.rs`; the boards are fought as
//! every mode's battles are, in `fight.rs`.

use protocol::event::{EventKind, PairingBoard};
use protocol::match_file::AttemptStatus;
use sim::LayoutId;

use super::Ctx;
use super::fight::{Board, put_round};
use super::game::{Match, MatchPhase};
use super::round_robin::PairingHistory;
use crate::view::{BoardOutcome, BoardView, RoundBoards, RoundRobinView};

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

impl Robin {
    /// The boards of the round's battle are over (R16.7): how each ended is
    /// kept for the Rounds panel. `boards` are the round's, in board order.
    /// Nothing happens outside a round robin, where no round was noted.
    pub(super) fn note_board_results(&mut self, boards: &[Board]) {
        let Some(entry) = self.rounds.last_mut() else {
            return;
        };
        for (outcome, board) in entry.boards.iter_mut().zip(boards) {
            if let Some(end) = &board.end {
                outcome.outcome = Some(end.result.outcome);
                outcome.winner_team = end.result.winner_team;
            }
        }
    }

    /// R16.8: the status of the round became final, "one for all its
    /// boards". Nothing happens outside a round robin.
    pub(super) fn note_round_status(&mut self, status: AttemptStatus) {
        if let Some(entry) = self.rounds.last_mut() {
            entry.status = status;
        }
    }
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

    /// The boards of the round the match is in, in board order, each with
    /// its number and who fights on it. In a round robin there is one per
    /// pair of the round, numbered as the pairs are and known from the
    /// start of the build phase (R16.4); in every other mode there is the
    /// one board 0, which every player fights on (section 16.5).
    ///
    /// The one place that says which boards a mode's round has: the
    /// battles are created from it ([`Match::begin_battle`]), and the
    /// network side expects digests for these boards
    /// ([`Match::snap`]).
    pub(super) fn boards_of_round(&self) -> Vec<(u8, Option<PairingBoard>)> {
        if self.is_round_robin() {
            self.robin
                .pairs
                .iter()
                .map(|pair| (pair.board, Some(*pair)))
                .collect()
        } else {
            vec![(0, None)]
        }
    }

    /// R16.4: "a battle is fought when its round's boards were created ...
    /// and a round that is replayed is one battle": the round's pairs are
    /// each other's recent opponents from now on. Called as the boards of
    /// `attempt` are created; nothing happens for a replay, and in any
    /// other mode.
    pub(super) fn note_boards_fought(&mut self, attempt: u8) {
        if self.is_round_robin() && attempt == 0 {
            self.robin.history.fought(&self.state, &self.robin.pairs);
        }
    }

    /// The battle of `round` begins: the round has its entry in the Rounds
    /// panel of Game over (section 16.8), with no board finished; the
    /// replay of a round takes the place of its first battle. Nothing
    /// happens in any other mode.
    pub(super) fn note_boards_begun(&mut self, round: u32) {
        if !self.is_round_robin() {
            return;
        }
        let unfinished = RoundBoards {
            round,
            status: AttemptStatus::NotFinished,
            boards: self
                .robin
                .pairs
                .iter()
                .map(|pair| BoardOutcome {
                    pair: *pair,
                    outcome: None,
                    winner_team: None,
                })
                .collect(),
        };
        put_round(&mut self.robin.rounds, |entry| entry.round, unfinished);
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
        let fight = match &self.phase {
            MatchPhase::Fight(fight) => Some(fight),
            MatchPhase::Ban(_) | MatchPhase::Build(_) | MatchPhase::GameOver(_) => None,
        };
        // While the boards are fought and on their Result screen, the board
        // the battle began on: "a player who is out starts on board 1", and
        // one who goes out during the battle stays on the board in view.
        let in_view = fight.map_or_else(|| self.board_in_view(), |fight| fight.shown);
        let board_in_view = self.robin.pairs.get(in_view).map(|pair| pair.board);
        Some(RoundRobinView {
            pairs: &self.robin.pairs,
            board_in_view,
            boards: fight.map_or_else(Vec::new, |fight| {
                fight
                    .boards
                    .iter()
                    .filter_map(|board| {
                        Some(BoardView {
                            pair: board.pair?,
                            seed: board.seed,
                            battle: &board.battle,
                            previous_positions: &board.previous,
                            result: board.end.as_ref().map(|end| &end.result),
                            damage: board.end.as_ref().map(|end| end.damage.as_slice()),
                        })
                    })
                    .collect()
            }),
            rounds: &self.robin.rounds,
        })
    }
}

#[cfg(test)]
mod tests;
