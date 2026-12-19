//! The boards of a round in a replay, from their start to the Result screen
//! (SPECS.md sections 13.3, 16.3, 16.8 and 16.9). Every round is fought on
//! boards, as `session`'s stepper hands them out: the one battle of a duel
//! or a free-for-all, or the boards of a round robin's pairs: "A replay of
//! a round robin takes the pairs from the file as above and runs every
//! board of a round together, a tick of each in board order; the board in
//! view at the start of a battle is slot 0's own, or board 1 when slot 0 is
//! out, and the board keys and tabs change it."
//!
//! The pairs are the file's, and `session`'s stepper creates the boards
//! from them and counts what they end in (section 13.3, "One stepper"), so
//! a replay and a match cannot differ in them. What is here is what the
//! screens are shown: the boards as they run, each board's result and
//! chart when it ends, and for a round robin the view a live match gives,
//! with which the screens show the tabs and the Rounds panel of Game over.

use protocol::StateDigest;
use protocol::event::PairingBoard;
use protocol::match_file::{AttemptStatus, FileAttempt};
use protocol::message::BattleSpeed;
use session::match_flow::{BattlePacer, damage_rows};
use session::replay::{
    AttemptBoard, CountedAttempt, Fought, attempt_digest, counted, result_on, stop_tick,
};
use session::view::{
    BattleView, BoardOutcome, BoardView, DamageRow, MatchCheck, RoundBoards, RoundCheck,
    RoundRobinView, RoundSummary, TickDigest,
};
use sim::rules::{MatchState, RoundResult};
use sim::{BattleState, LayoutId, RoundOutcome, Slot};

use super::super::runner::{Advanced, Runner};
use super::{RESULT_MS, Replay, Resulted, Stage};

/// The boards of one round being shown on the Battle screen: one in a duel
/// or a free-for-all, a round robin's all.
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
    /// Who fights on it in a round robin; `None` for the one battle of
    /// every other mode.
    pair: Option<PairingBoard>,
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
    pair: Option<PairingBoard>,
    seed: u64,
    pub(super) battle: BattleState,
    /// `None` for a board that did not end: the attempt never finished.
    end: Option<(RoundResult, Vec<DamageRow>)>,
}

impl BoardsShown {
    /// The boards of `attempt` of `round` as the stepper created them
    /// (R8.14, R16.6), started. `state` is the match state they were
    /// created from.
    pub(super) fn begin(
        round: u32,
        attempt: FileAttempt,
        boards: Vec<AttemptBoard>,
        state: &MatchState,
    ) -> BoardsShown {
        // Section 16.8: slot 0's own board, as itself and not as a copy;
        // "a player who is out starts on board 1". The one battle of every
        // other mode is everybody's.
        let local = Slot(0);
        let local_is_in = state.player(local).is_some_and(|player| !player.out);
        let own = |pair: &Option<PairingBoard>| {
            pair.is_none_or(|pair| pair.seat0 == local || (pair.seat1 == local && !pair.copy))
        };
        let shown = if local_is_in {
            boards
                .iter()
                .position(|board| own(&board.pair))
                .unwrap_or(0)
        } else {
            0
        };
        let boards = boards
            .into_iter()
            .map(|board| BoardRun {
                pair: board.pair,
                seed: board.seed,
                runner: Runner::of(board.run),
                end: None,
            })
            .collect();
        BoardsShown {
            round,
            attempt,
            boards,
            shown,
        }
    }

    /// One frame: the ticks that are due at `speed` (at most 8, as in a
    /// match), for every board alike, so that the boards run together
    /// (R16.6); a board that is over runs no longer. `state` is the match
    /// state the boards were created from. What is passed on of a frame's
    /// events is the board in view's.
    pub(super) fn advance(&mut self, state: &MatchState, elapsed_ms: u64, speed: u32) -> Advanced {
        let stop_at = stop_tick(&self.attempt);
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
                    result_on(board.pair.as_ref(), battle),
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

    /// Whether every board is over (R16.7), or has reached the tick at
    /// which the file says the attempt stopped.
    pub(super) fn is_done(&self) -> bool {
        let stop_at = stop_tick(&self.attempt);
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
    /// Every board of the round shown is over (R16.7), or the attempt has
    /// reached the tick at which the file says it stopped. The round's
    /// result and the status the file recorded go to the Result screen, on
    /// the board in view; an attempt that never finished has no Result
    /// screen, and the replay goes on to what follows it (Game over: such
    /// an attempt is the match's last).
    pub(super) fn end_battle(&mut self) {
        let Stage::Battle(shown) = std::mem::replace(&mut self.stage, Stage::GameOver) else {
            return;
        };
        let BoardsShown {
            round,
            attempt,
            boards,
            shown,
        } = *shown;
        let status = attempt.status;
        let digests: Vec<(Option<PairingBoard>, StateDigest)> = boards
            .iter()
            .map(|board| (board.pair, board.runner.digest_now()))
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
        // Section 16.8: the Rounds panel of Game over has a round robin's
        // boards; the one battle of another mode is no pair's.
        let outcomes: Vec<BoardOutcome> = done
            .iter()
            .filter_map(|board| {
                Some(BoardOutcome {
                    pair: board.pair?,
                    outcome: board.end.as_ref().map(|(result, _)| result.outcome),
                    winner_team: board
                        .end
                        .as_ref()
                        .and_then(|(result, _)| result.winner_team),
                })
            })
            .collect();
        if !outcomes.is_empty() {
            self.robin_rounds.push(RoundBoards {
                round,
                status,
                boards: outcomes,
            });
        }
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
        // Sections 13.3 and 16.9: the file holds the tick on which the
        // battle ended, in a round robin "the tick on which its last board
        // ended", and the final digest, there that of every board's.
        let tick = done
            .iter()
            .map(|board| board.battle.tick)
            .max()
            .unwrap_or(0);
        let digest = attempt_digest(&digests);
        if tick != attempt.final_tick || digest != attempt.digest {
            let what = match done.as_slice() {
                [BoardDone { pair: None, .. }] => {
                    "the replayed battle does not end as the match file recorded"
                }
                _ => "the replayed boards do not end as the match file recorded",
            };
            tracing::warn!(round, attempt = attempt.attempt, "{what}");
        }
        let Some(stepper) = &mut self.stepper else {
            return;
        };
        let fought: Vec<Fought<'_>> = done
            .iter()
            .map(|board| (board.pair, &board.battle))
            .collect();
        // Sections 10.7 and 10.8: only a round that counts has a chart and
        // its damage in the match statistics; any other shows no chart and
        // "shows as a gap", because those statistics are discarded (Q223).
        // The damage is of the packs as they stood for the battle, and in a
        // round robin "each pack's statistics come from the board it fought
        // on", a copy's counting for nobody (section 16.3, R16.5).
        if status == AttemptStatus::Verified
            && let Some(entry) = self.statistics.last_mut()
        {
            entry.damage = Some(damage_rows(stepper.state(), &counted(&fought)));
        }
        // "Life points change only after an attempt with status 1", in a
        // round robin "all at once, only when the round is verified"
        // (R16.8), and so do the points of a free-for-all (R16.3), whose
        // Result screen shows the points of every player of the match and
        // no life points; the best packs of the match come from the rounds
        // that counted, as in a live match (section 10.8, A117). The
        // stepper counts all three, from every board's result.
        let CountedAttempt {
            lp,
            points,
            confirmation,
            ..
        } = stepper.count_attempt(status, &fought);
        let match_status = stepper.match_status();
        if status == AttemptStatus::Verified {
            self.note_out_on_life_points(round);
        }
        // The screen of every mode shows one result: that of the board in
        // view.
        let Some(in_view) = done.get(shown) else {
            self.next_battle();
            return;
        };
        let result = in_view.end.as_ref().map_or_else(
            || RoundResult {
                outcome: RoundOutcome::Draw,
                winner_team: None,
                lp_losses: Vec::new(),
            },
            |(result, _)| result.clone(),
        );
        // Section 10.7: only a round that counts shows a chart.
        let damage = (status == AttemptStatus::Verified)
            .then_some(in_view.end.as_ref())
            .flatten()
            .map(|(_, damage)| damage.clone());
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
            status: match_status,
            digest,
        });
        self.stage = Stage::Result(Box::new(Resulted {
            round,
            attempt: attempt.attempt,
            result,
            lp,
            damage,
            points,
            boards: done,
            shown,
            confirmation,
            left_ms: RESULT_MS,
        }));
    }

    /// What the screens of a round robin are shown besides the view of the
    /// match (section 16.8), as a live match gives it; `None` in every
    /// other mode. `layout` is the match's.
    pub(super) fn round_robin_view(&self, layout: LayoutId) -> Option<Box<RoundRobinView<'_>>> {
        if layout != LayoutId::Rr8 {
            return None;
        }
        let (in_view, boards): (Option<usize>, Vec<BoardView<'_>>) = match &self.stage {
            Stage::Battle(shown) => (
                Some(shown.shown),
                shown
                    .boards
                    .iter()
                    .filter_map(|board| {
                        Some(BoardView {
                            pair: board.pair?,
                            seed: board.seed,
                            battle: board.runner.battle(),
                            previous_positions: board.runner.previous_positions(),
                            result: board.end.as_ref().map(|(result, _)| result),
                            damage: board.end.as_ref().map(|(_, damage)| damage.as_slice()),
                        })
                    })
                    .collect(),
            ),
            Stage::Result(resulted) => (
                Some(resulted.shown),
                resulted
                    .boards
                    .iter()
                    .filter_map(|board| {
                        Some(BoardView {
                            pair: board.pair?,
                            seed: board.seed,
                            battle: &board.battle,
                            previous_positions: &[],
                            result: board.end.as_ref().map(|(result, _)| result),
                            damage: board.end.as_ref().map(|(_, damage)| damage.as_slice()),
                        })
                    })
                    .collect(),
            ),
            Stage::GameOver | Stage::Broken => (None, Vec::new()),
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
