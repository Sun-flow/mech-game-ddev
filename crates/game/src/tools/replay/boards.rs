//! A round of a round robin in a replay (SPECS.md sections 16.3, 16.8 and
//! 16.9): "A replay of a round robin works out the pairs as above and runs
//! every board of a round together, a tick of each in board order; the
//! board in view at the start of a battle is slot 0's own, or board 1 when
//! slot 0 is out, and the board keys and tabs change it."
//!
//! The pairs and the boards come from the functions `session` runs a match
//! with (R16.4 to R16.6), so a replay and a match cannot differ in them.
//! What the interface reads is the round-robin view a live match gives:
//! with it the screens show the tabs, each board's result and the Rounds
//! panel of Game over.

use protocol::event::PairingBoard;
use protocol::hash::round_digest;
use protocol::match_file::{AttemptStatus, FileAttempt};
use protocol::message::BattleSpeed;
use protocol::{Nonce, StateDigest};
use session::match_flow::{
    BattlePacer, at_battle_start, board_result, counted_units, create_board, damage_rows,
};
use session::view::{
    BattleView, BoardOutcome, BoardView, DamageRow, MatchCheck, RoundBoards, RoundCheck,
    RoundRobinView, RoundSummary, TickDigest,
};
use sim::rules::{MatchState, RoundResult, apply_round_result, record_statistics};
use sim::{BattleState, RoundOutcome, Slot};

use super::super::runner::{Advanced, Runner};
use super::{
    RESULT_MS, Replay, Resulted, Stage, confirmation_of, life_points, lp_changes, match_status,
    unfinished_stop,
};

/// The boards of one round being shown on the Battle screen.
#[derive(Debug)]
pub(super) struct BoardsShown {
    round: u32,
    attempt: FileAttempt,
    /// The boards, in board order.
    boards: Vec<BoardRun>,
    /// The index of the board in view when the battle began.
    shown: usize,
}

/// One board whose battle runs.
#[derive(Debug)]
struct BoardRun {
    pair: PairingBoard,
    seed: u64,
    runner: Runner,
    /// The board's result and its "Damage this round" rows, once its battle
    /// is over: "a board that ends first stays on screen in its final
    /// state" (R16.7).
    end: Option<(RoundResult, Vec<DamageRow>)>,
}

/// One board on the Result screen: its final state and what it ended with.
#[derive(Debug)]
pub(super) struct BoardDone {
    pair: PairingBoard,
    seed: u64,
    pub(super) battle: BattleState,
    /// `None` for a board that did not end: the attempt never finished.
    end: Option<(RoundResult, Vec<DamageRow>)>,
}

impl BoardsShown {
    /// One frame: the ticks that are due, for every board alike, so that
    /// the boards run together (R16.6); a board that is over runs no
    /// longer. `state` is the match state the boards were created from.
    /// What is passed on of a frame's events is the board in view's.
    pub(super) fn advance(&mut self, state: &MatchState, elapsed_ms: u64, speed: u32) -> Advanced {
        let stop_at = unfinished_stop(&self.attempt);
        let mut advanced = Advanced::default();
        for (index, board) in self.boards.iter_mut().enumerate() {
            let ran =
                board
                    .runner
                    .advance(elapsed_ms, speed, BattlePacer::MAX_TICKS_PER_FRAME, stop_at);
            // The battle is over (R8.15), not only stopped at a tick.
            if board.end.is_none() && board.runner.is_done(None) {
                let battle = board.runner.battle();
                board.end = Some((
                    board_result(&board.pair, battle),
                    damage_rows(state, battle),
                ));
            }
            advanced.ticks = advanced.ticks.max(ran.ticks);
            if index == self.shown {
                advanced.events = ran.events;
            }
        }
        advanced
    }

    /// R16.7: whether every board is over, or has reached the tick at which
    /// the file says the attempt stopped.
    pub(super) fn is_done(&self) -> bool {
        let stop_at = unfinished_stop(&self.attempt);
        self.boards
            .iter()
            .all(|board| board.runner.is_done(stop_at))
    }

    /// The latest digest of the board in view, for the debug overlay.
    pub(super) fn last_digest(&self) -> Option<TickDigest> {
        self.boards
            .get(self.shown)
            .map(|board| board.runner.last_digest())
    }

    /// The Battle state of the match's view: the board in view.
    pub(super) fn battle_view(&self, speed: BattleSpeed) -> Option<BattleView<'_>> {
        let board = self.boards.get(self.shown)?;
        Some(BattleView {
            round: self.round,
            attempt: self.attempt.attempt,
            battle: board.runner.battle(),
            previous_positions: board.runner.previous_positions(),
            tick_fraction: board.runner.tick_fraction(speed as u32),
            speed_in_use: speed,
        })
    }
}

impl Replay {
    /// R16.6: creates every board of the round the pairs were worked out
    /// for, for the attempt shown, and starts them. False when the round
    /// has no board: nobody was left to pair.
    pub(super) fn begin_boards(
        &mut self,
        round: u32,
        attempt: FileAttempt,
        nonces: &[(Slot, Nonce)],
    ) -> bool {
        if self.pairs.is_empty() {
            return false;
        }
        // R16.4: "a battle is fought when its round's boards were created,
        // whether or not the round then counted, and a round that is
        // replayed is one battle".
        self.history.fought(&self.state, &self.pairs);
        self.statistics.push(at_battle_start(&self.state, round));
        let boards: Vec<BoardRun> = self
            .pairs
            .iter()
            .map(|pair| {
                let (seed, battle) = create_board(
                    &self.state,
                    &self.file.match_id,
                    attempt.attempt,
                    pair,
                    nonces,
                );
                BoardRun {
                    pair: *pair,
                    seed,
                    runner: Runner::new(battle, self.corrupt_tick),
                    end: None,
                }
            })
            .collect();
        // Section 16.8: slot 0's own board, as itself and not as a copy;
        // "a player who is out starts on board 1".
        let local = Slot(0);
        let local_is_in = self.state.player(local).is_some_and(|player| !player.out);
        let shown = if local_is_in {
            self.pairs
                .iter()
                .position(|pair| pair.seat0 == local || (pair.seat1 == local && !pair.copy))
                .unwrap_or(0)
        } else {
            0
        };
        let shown = BoardsShown {
            round,
            attempt,
            boards,
            shown,
        };
        self.last_digest = shown.last_digest();
        self.stage = Stage::Boards(Box::new(shown));
        true
    }

    /// R16.7 and R16.8: every board is over, or the attempt has reached the
    /// tick at which the file says it stopped. The round's result and the
    /// status the file recorded go to the Result screen, on the board in
    /// view; an attempt that never finished has no Result screen.
    pub(super) fn end_boards(&mut self) {
        let Stage::Boards(shown) = std::mem::replace(&mut self.stage, Stage::GameOver) else {
            return;
        };
        let BoardsShown {
            round,
            attempt,
            boards,
            shown,
        } = *shown;
        let status = attempt.status;
        let digests: Vec<StateDigest> = boards
            .iter()
            .map(|board| board.runner.digest_now())
            .collect();
        let done: Vec<BoardDone> = boards
            .into_iter()
            .map(|board| BoardDone {
                pair: board.pair,
                seed: board.seed,
                battle: board.runner.into_battle(),
                end: board.end,
            })
            .collect();
        self.robin_rounds.push(RoundBoards {
            round,
            status,
            boards: done
                .iter()
                .map(|board| BoardOutcome {
                    pair: board.pair,
                    outcome: board.end.as_ref().map(|(result, _)| result.outcome),
                    winner_team: board
                        .end
                        .as_ref()
                        .and_then(|(result, _)| result.winner_team),
                })
                .collect(),
        });
        if status == AttemptStatus::NotFinished {
            self.summaries.push(RoundSummary {
                round,
                outcome: None,
                winner_team: None,
                status,
            });
            self.next_battle();
            return;
        }
        // Section 16.9: the file holds "the tick on which its last board
        // ended" and the digest of every board's final digest.
        let tick = done
            .iter()
            .map(|board| board.battle.tick)
            .max()
            .unwrap_or(0);
        let digest = round_digest(&digests);
        if tick != attempt.final_tick || digest != attempt.digest {
            tracing::warn!(
                round,
                attempt = attempt.attempt,
                "the replayed boards do not end as the match file recorded"
            );
        }
        let before = life_points(&self.state);
        // R16.8: "LP changes are applied, all at once, only when the round
        // is verified."
        if status == AttemptStatus::Verified {
            // Section 16.3: "each pack's statistics come from the board it
            // fought on", and a copy's count for nobody (R16.5).
            let counted = counted_units(done.iter().map(|board| (&board.pair, &board.battle)));
            record_statistics(&mut self.state, &counted);
            if let Some(entry) = self.statistics.last_mut() {
                entry.damage = Some(damage_rows(&self.state, &counted));
            }
            for (result, _) in done.iter().filter_map(|board| board.end.as_ref()) {
                apply_round_result(&mut self.state, result);
            }
            self.note_out_on_life_points(round);
        }
        let lp = lp_changes(&before, &life_points(&self.state));
        // The screen of every mode shows one result: that of the board in
        // view.
        let in_view = done.get(shown);
        let result = in_view.and_then(|board| board.end.as_ref()).map_or_else(
            || RoundResult {
                outcome: RoundOutcome::Draw,
                winner_team: None,
                lp_losses: Vec::new(),
            },
            |(result, _)| result.clone(),
        );
        // Section 10.7: only a round that counts shows a chart.
        let damage = (status == AttemptStatus::Verified)
            .then(|| in_view.and_then(|board| board.end.as_ref()))
            .flatten()
            .map(|(_, damage)| damage.clone());
        let Some(battle) = in_view.map(|board| board.battle.clone()) else {
            self.next_battle();
            return;
        };
        self.summaries.push(RoundSummary {
            round,
            outcome: Some(result.outcome),
            winner_team: result.winner_team,
            status,
        });
        self.last_round = Some(RoundCheck {
            round,
            attempt: attempt.attempt,
            status,
            digest,
        });
        self.match_check = Some(MatchCheck {
            status: match_status(&self.summaries),
            digest,
        });
        self.stage = Stage::Result(Box::new(Resulted {
            round,
            attempt: attempt.attempt,
            battle,
            result,
            lp,
            damage,
            points: None,
            boards: done,
            shown,
            confirmation: confirmation_of(status),
            left_ms: RESULT_MS,
        }));
    }

    /// What the screens of a round robin are shown besides the view of the
    /// match (section 16.8), as a live match gives it; `None` in every
    /// other mode.
    pub(super) fn round_robin_view(&self) -> Option<Box<RoundRobinView<'_>>> {
        if self.state.layout != sim::LayoutId::Rr8 {
            return None;
        }
        let (in_view, boards): (Option<usize>, Vec<BoardView<'_>>) = match &self.stage {
            Stage::Boards(shown) => (
                Some(shown.shown),
                shown
                    .boards
                    .iter()
                    .map(|board| BoardView {
                        pair: board.pair,
                        seed: board.seed,
                        battle: board.runner.battle(),
                        previous_positions: board.runner.previous_positions(),
                        result: board.end.as_ref().map(|(result, _)| result),
                        damage: board.end.as_ref().map(|(_, damage)| damage.as_slice()),
                    })
                    .collect(),
            ),
            Stage::Result(resulted) => (
                Some(resulted.shown),
                resulted
                    .boards
                    .iter()
                    .map(|board| BoardView {
                        pair: board.pair,
                        seed: board.seed,
                        battle: &board.battle,
                        previous_positions: &[],
                        result: board.end.as_ref().map(|(result, _)| result),
                        damage: board.end.as_ref().map(|(_, damage)| damage.as_slice()),
                    })
                    .collect(),
            ),
            Stage::Battle(_) | Stage::GameOver | Stage::Broken => (None, Vec::new()),
        };
        let board_in_view = in_view
            .and_then(|index| boards.get(index))
            .map(|board| board.pair.board);
        Some(Box::new(RoundRobinView {
            pairs: &self.pairs,
            board_in_view,
            boards,
            rounds: &self.robin_rounds,
        }))
    }
}
