//! The battles of a round-robin round, one per board (SPECS.md rules R16.6
//! to R16.8, sections 16.3 and 16.9).
//!
//! A round of a round robin is fought as one battle per pair. Each is a
//! battle of its own, with its own seed, and "session steps every board once
//! per tick, in board order"; the round is over when every board is, and is
//! settled for all of them at once.
//!
//! The rules of a board (who fights on it, how its battle is created, what
//! its result is) are in `round_robin.rs`; this file runs the boards as the
//! one battle of a duel is run in `fight.rs`, and what follows the Result
//! screen is that file's for every mode.

use ai::LastRound;
use protocol::event::{EventKind, LpChange, PhaseName};
use protocol::hash::round_digest;
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use protocol::message::SeatKind;
use protocol::{EventContext, GameEvent, Nonce, StateDigest};
use sim::rules::{MatchDecision, apply_round_result, match_decision, record_statistics};
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleState, RoundOutcome, RoundResult, Slot, UnitId, Vec2};

use super::super::Ctx;
use super::super::game::{Match, MatchPhase};
use super::super::placings::{OutHow, WentOut};
use super::super::round_robin::{board_result, counted_units, create_board};
use super::super::statistics;
use super::{
    DIGEST_EVERY_TICKS, Ended, Fight, battle_digest, count_per_player, detail_event, say_digest,
};
use crate::constants::FLOW_CONSTANTS;
use crate::match_flow::fault::corrupt_if_due;
use crate::match_flow::pacing::BattlePacer;
use crate::output::PresentationEvent;
use crate::view::{
    BoardOutcome, DamageRow, MatchEnd, PlayMode, RoundBoards, RoundCheck, RoundSummary,
};
use protocol::event::PairingBoard;

/// The battles of one attempt of a round-robin round.
#[derive(Debug)]
pub(in crate::match_flow::flow) struct Boards {
    /// The boards, in board order (R16.4).
    pub(in crate::match_flow::flow) boards: Vec<Board>,
    /// The board the view of the match shows (section 16.8), as an index
    /// into `boards`.
    pub(in crate::match_flow::flow) shown: usize,
    /// The players who were out when these boards were created (R16.6), in
    /// slot order: the re-run of a mismatch report is handed them (section
    /// 16.9).
    pub(in crate::match_flow::flow) out_at_start: Vec<Slot>,
}

/// One board: the battle of one pair (R16.6).
#[derive(Debug)]
pub(in crate::match_flow::flow) struct Board {
    /// The board's number and who fights on it.
    pub(in crate::match_flow::flow) pair: PairingBoard,
    /// The seed of its battle.
    pub(in crate::match_flow::flow) seed: u64,
    /// The battle state after the latest tick; once the board is over, its
    /// final state: "a board that ends first stays on screen in its final
    /// state" (R16.7).
    pub(in crate::match_flow::flow) battle: BattleState,
    /// The working memory of its ticks.
    frame: TickFrame,
    /// Section 6.8: where each unit stood one tick before `battle`; empty
    /// once the board is over and another tick has passed.
    pub(in crate::match_flow::flow) previous: Vec<(UnitId, Vec2)>,
    /// What the board's battle ended with, once it is over on this client.
    pub(in crate::match_flow::flow) end: Option<BoardEnd>,
}

/// A board whose battle is over (R8.15).
#[derive(Debug)]
pub(in crate::match_flow::flow) struct BoardEnd {
    /// R16.8: the board's result: "that of R8.16 between its two players",
    /// with nothing for a copy to lose (R16.5).
    pub(in crate::match_flow::flow) result: RoundResult,
    /// "Damage this round" for this board (section 16.8).
    pub(in crate::match_flow::flow) damage: Vec<DamageRow>,
    /// This client's final digest of the board.
    pub(in crate::match_flow::flow) digest: StateDigest,
}

impl Boards {
    /// The board the view of the match shows.
    pub(in crate::match_flow::flow) fn in_view(&self) -> Option<&Board> {
        self.boards.get(self.shown)
    }

    /// How many ticks the board that ran longest has run: the round's
    /// battle "ends when every board is over" (R16.7).
    pub(in crate::match_flow::flow) fn ticks(&self) -> u32 {
        self.boards
            .iter()
            .map(|board| board.battle.tick)
            .max()
            .unwrap_or(0)
    }

    /// R16.7: whether every board is over.
    fn all_over(&self) -> bool {
        self.boards.iter().all(|board| board.end.is_some())
    }

    /// Section 16.9: the digest the match file holds for the attempt: that
    /// of every board's final digest, in board order.
    fn round_digest(&self) -> StateDigest {
        let digests: Vec<StateDigest> = self
            .boards
            .iter()
            .filter_map(|board| board.end.as_ref().map(|end| end.digest))
            .collect();
        round_digest(&digests)
    }
}

/// The life points of the real players of a board, from those of every
/// player: "a board's `round_result` lists the life points of its own
/// players, a copy left out" (section 16.9).
fn lp_of_board(pair: &PairingBoard, lp: &[LpChange]) -> Vec<LpChange> {
    lp.iter()
        .filter(|change| change.player == pair.seat0 || (change.player == pair.seat1 && !pair.copy))
        .copied()
        .collect()
}

impl Match {
    /// R16.6: creates the battle of every board of `round` from the applied
    /// plans, each with its own seed, and starts them at once. Every
    /// board's tick-0 digest is taken (R6.28, R16.7).
    pub(super) fn begin_boards(
        &mut self,
        ctx: &mut Ctx<'_>,
        round: u32,
        attempt: u8,
        nonces: Vec<Nonce>,
    ) {
        // R16.6: "the N of the pair's two players". Every plan the round's
        // entry of the match file holds was applied, or no battle would be
        // created (R7.11).
        let by_slot: Vec<(Slot, Nonce)> = self
            .record
            .latest_plans()
            .iter()
            .map(|plan| (Slot(plan.slot), plan.nonce))
            .collect();
        let pairs = self.robin.pairs.clone();
        if attempt == 0 {
            // R16.4: "a battle is fought when its round's boards were
            // created ... and a round that is replayed is one battle".
            self.robin.history.fought(&self.state, &pairs);
        }
        let shown = self.board_in_view();
        let mut out_at_start: Vec<Slot> = self
            .state
            .players
            .iter()
            .filter(|player| player.out)
            .map(|player| player.slot)
            .collect();
        out_at_start.sort_unstable();
        let mut boards = Vec::with_capacity(pairs.len());
        for pair in &pairs {
            let (seed, mut battle) =
                create_board(&self.state, &self.match_id, attempt, pair, &by_slot);
            // Section 13.7: "for 0: when the battle is created", before the
            // tick-0 digest. Every battle on the client goes through it.
            if let Some(corrupt_tick) = ctx.config.corrupt_tick {
                corrupt_if_due(&mut battle, corrupt_tick);
            }
            boards.push(Board {
                pair: *pair,
                seed,
                battle,
                frame: TickFrame::default(),
                previous: Vec::new(),
                end: None,
            });
        }

        self.record.start_attempt(attempt);
        let unfinished = RoundSummary {
            round,
            outcome: None,
            winner_team: None,
            status: AttemptStatus::NotFinished,
        };
        match self.summaries.last_mut() {
            // The replay of a round takes the place of its first battle.
            Some(summary) if summary.round == round => *summary = unfinished,
            _ => self.summaries.push(unfinished),
        }
        let unfinished = RoundBoards {
            round,
            status: AttemptStatus::NotFinished,
            boards: pairs
                .iter()
                .map(|pair| BoardOutcome {
                    pair: *pair,
                    outcome: None,
                    winner_team: None,
                })
                .collect(),
        };
        match self.robin.rounds.last_mut() {
            Some(entry) if entry.round == round => *entry = unfinished,
            _ => self.robin.rounds.push(unfinished),
        }
        // Section 10.8: "a round that was replayed has one entry, for its
        // last attempt".
        let points = statistics::at_battle_start(&self.state, round);
        match self.statistics.last_mut() {
            Some(entry) if entry.round == round => *entry = points,
            _ => self.statistics.push(points),
        }

        let started: Vec<(u8, u64, StateDigest, Vec<_>)> = boards
            .iter()
            .map(|board| {
                (
                    board.pair.board,
                    board.seed,
                    battle_digest(&board.battle, &mut Vec::new()),
                    count_per_player(&board.battle, |_| true),
                )
            })
            .collect();
        self.phase = MatchPhase::Fight(Box::new(Fight {
            round,
            attempt,
            nonces,
            // The battles are the boards': this one holds nothing.
            battle: counted_units(std::iter::empty()),
            frame: TickFrame::default(),
            pacer: BattlePacer::default(),
            previous: Vec::new(),
            continued: Vec::new(),
            ended: None,
            boards: Some(Boards {
                boards,
                shown,
                out_at_start,
            }),
        }));
        self.log(
            ctx,
            EventKind::PhaseStarted {
                phase: PhaseName::Battle,
            },
        );
        // Section 16.9: "`battle_started` ... gain `board` ... one event per
        // board".
        for (board, seed, digest, units) in &started {
            self.log(
                ctx,
                EventKind::BattleStarted {
                    board: *board,
                    seed: *seed,
                    units: units.clone(),
                    digest: *digest,
                },
            );
        }
        // R16.7: "every client ... sends a `Digest` for every board".
        for (index, (board, _, digest, _)) in started.iter().enumerate() {
            let said = say_digest(
                ctx,
                self.local_slot,
                self.context(),
                *board,
                0,
                false,
                *digest,
            );
            if index == shown {
                self.last_digest = Some(said);
            }
        }
        // A round with no board has no battle to wait for.
        if started.is_empty() {
            self.end_boards(ctx);
        }
    }

    /// R16.6: runs at most `due` ticks of the round: "session steps every
    /// board once per tick, in board order", a board that is over no
    /// longer. The round's battle ends when every board is over (R16.7).
    ///
    /// What [`Match::run_ticks`] does for the one battle of a duel, for each
    /// board: its digests carry the board's number, its `battle_ended` is
    /// written when it ends. The presentation events passed on (R6.6) are
    /// those of the board in view.
    pub(super) fn run_board_ticks(&mut self, ctx: &mut Ctx<'_>, due: u32, shown: bool) {
        let corrupt_tick = ctx.config.corrupt_tick;
        let context = self.context();
        let local = self.local_slot;
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        let Some(boards) = &mut fight.boards else {
            return;
        };
        let in_view = boards.shown;
        for _ in 0..due {
            if boards.all_over() {
                break;
            }
            for (index, board) in boards.boards.iter_mut().enumerate() {
                board.previous.clear();
                if board.end.is_some() {
                    continue;
                }
                board
                    .previous
                    .extend(board.battle.units.iter().map(|unit| (unit.id, unit.pos)));
                let over = step(&mut board.battle, &mut board.frame) == BattleStatus::Over;
                // Section 13.7: "when the state's tick count becomes TICK,
                // before that tick's digest is taken".
                if let Some(corrupt_tick) = corrupt_tick {
                    corrupt_if_due(&mut board.battle, corrupt_tick);
                }
                let tick = board.battle.tick;
                let at_tick = EventContext {
                    tick: Some(tick),
                    ..context
                };
                for event in &board.frame.events {
                    if shown && index == in_view {
                        ctx.pending
                            .presentation
                            .push(PresentationEvent::Battle(*event));
                    }
                    if let Some(kind) = detail_event(&board.battle, event) {
                        ctx.pending.game_events.push(GameEvent {
                            context: at_tick,
                            kind,
                        });
                    }
                }
                if !over && !tick.is_multiple_of(DIGEST_EVERY_TICKS) {
                    continue;
                }
                let digest = battle_digest(&board.battle, &mut Vec::new());
                let said = say_digest(ctx, local, context, board.pair.board, tick, over, digest);
                if index == in_view {
                    self.last_digest = Some(said);
                }
                if over {
                    ctx.pending.game_events.push(GameEvent {
                        context: at_tick,
                        kind: EventKind::BattleEnded {
                            board: board.pair.board,
                            survivors: count_per_player(&board.battle, |unit| unit.alive),
                            digest,
                        },
                    });
                    board.end = Some(BoardEnd {
                        result: board_result(&board.pair, &board.battle),
                        damage: statistics::damage_rows(&self.state, &board.battle),
                        digest,
                    });
                }
            }
            ctx.pending.ticks_run = ctx.pending.ticks_run.saturating_add(1);
        }
        let over = boards.all_over();
        self.record.set_progress(boards.ticks());
        if over {
            self.end_boards(ctx);
        }
    }

    /// R16.7: every board is over on this client, so the round's battle is:
    /// the Result screen opens, on the board in view. Against the AI the
    /// results need no confirmation (section 4.3).
    fn end_boards(&mut self, ctx: &mut Ctx<'_>) {
        let context = self.context();
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        let Some(boards) = &fight.boards else {
            return;
        };
        if fight.ended.is_some() {
            return;
        }
        ctx.pending.game_events.push(GameEvent {
            context,
            kind: EventKind::PhaseStarted {
                phase: PhaseName::Result,
            },
        });
        if let Some(entry) = self.robin.rounds.last_mut() {
            for (outcome, board) in entry.boards.iter_mut().zip(&boards.boards) {
                if let Some(end) = &board.end {
                    outcome.outcome = Some(end.result.outcome);
                    outcome.winner_team = end.result.winner_team;
                }
            }
        }
        // The screen of every mode shows one result: here that of the board
        // in view. A round with no board is nobody's.
        let in_view = boards.in_view().and_then(|board| board.end.as_ref());
        let result = in_view.map_or_else(
            || RoundResult {
                outcome: RoundOutcome::Draw,
                winner_team: None,
                lp_losses: Vec::new(),
            },
            |end| end.result.clone(),
        );
        if let Some(summary) = self.summaries.last_mut() {
            summary.outcome = Some(result.outcome);
            summary.winner_team = result.winner_team;
        }
        fight.ended = Some(Ended {
            result,
            damage: in_view.map_or_else(Vec::new, |end| end.damage.clone()),
            // Round robin: life points, never points (R16.3 is the free-for-all's).
            points: None,
            lp: self
                .state
                .players
                .iter()
                .map(|player| LpChange {
                    player: player.slot,
                    before: player.lp,
                    after: player.lp,
                })
                .collect(),
            // R16.3: points are the free-for-all's; a round robin has LP.
            points: None,
            digest: boards.round_digest(),
            status: None,
            left_ms: 0,
            done: false,
        });
        if self.mode == PlayMode::AgainstAi {
            self.settle(ctx, AttemptStatus::Verified);
        }
    }

    /// R16.8: the status of the round is final, for every board at once:
    /// "a round is verified only when every board is verified", and "LP
    /// changes are applied only when the round is verified, all at once".
    /// What [`Match::settle`] does for the one battle of a duel.
    pub(super) fn settle_boards(&mut self, ctx: &mut Ctx<'_>, status: AttemptStatus) {
        let context = self.context();
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        let Some(boards) = &fight.boards else {
            return;
        };
        let Some(ended) = &mut fight.ended else {
            return;
        };
        if ended.status.is_some() {
            return;
        }
        ended.status = Some(status);
        ended.left_ms = FLOW_CONSTANTS.result_screen_ms;
        // R8.30: a match that is decided stays decided.
        if status == AttemptStatus::Verified && self.decided.is_none() {
            // Section 16.3: "each pack's statistics come from the board it
            // fought on", and a copy's count for nobody (R16.5).
            let counted = counted_units(
                boards
                    .boards
                    .iter()
                    .map(|board| (&board.pair, &board.battle)),
            );
            record_statistics(&mut self.state, &counted);
            if let Some(entry) = self.statistics.last_mut() {
                entry.damage = Some(statistics::damage_rows(&self.state, &counted));
            }
            // Each player is a real player of one board, so every player's
            // life points change once, whatever the order of the boards.
            for end in boards.boards.iter().filter_map(|board| board.end.as_ref()) {
                apply_round_result(&mut self.state, &end.result);
            }
            // R16.11: who went out on life points after this round.
            let round = self.state.round;
            for player in &mut self.players {
                let out = self
                    .state
                    .player(player.slot)
                    .is_some_and(|state| state.out);
                if out && player.went_out.is_none() {
                    player.went_out = Some(WentOut {
                        round,
                        how: OutHow::LifePoints,
                    });
                }
            }
            for change in &mut ended.lp {
                if let Some(player) = self.state.player(change.player) {
                    change.after = player.lp;
                }
            }
            // Section 16.3: the counter-picking builder "counts as the
            // opposing army the units it fought in its last battle, a copy's
            // included": those of its own board.
            for player in &mut self.players {
                if player.kind != SeatKind::Ai {
                    continue;
                }
                let own = boards.boards.iter().find(|board| {
                    board.pair.seat0 == player.slot
                        || (board.pair.seat1 == player.slot && !board.pair.copy)
                });
                if let Some(board) = own
                    && let Some(end) = &board.end
                {
                    player.last_round =
                        LastRound::of_battle(&board.battle, &end.result, player.team);
                }
            }
            self.decided = match match_decision(&self.state) {
                MatchDecision::Undecided => None,
                MatchDecision::Won(team) => Some(MatchEnd {
                    outcome: MatchOutcome::Won,
                    winner_team: Some(team),
                    reason: FileEndReason::LifePoints,
                    out_slot: None,
                    out_reason: OutReason::None,
                    round,
                }),
                MatchDecision::Draw => Some(MatchEnd {
                    outcome: MatchOutcome::Draw,
                    winner_team: None,
                    reason: FileEndReason::BothOut,
                    out_slot: None,
                    out_reason: OutReason::None,
                    round,
                }),
            };
        }
        // Section 16.9: the attempt's final tick is that of the board that
        // ended last, its digest that of every board's.
        self.record
            .finish_attempt(boards.ticks(), ended.digest, status);
        // Section 13.7: "the last round whose status became final".
        self.last_check = Some(RoundCheck {
            round: fight.round,
            attempt: fight.attempt,
            status,
            digest: ended.digest,
        });
        if let Some(summary) = self.summaries.last_mut() {
            summary.status = status;
        }
        if let Some(entry) = self.robin.rounds.last_mut() {
            entry.status = status;
        }
        // Section 16.9: "`round_result` ... one event per board".
        for board in &boards.boards {
            let Some(end) = &board.end else {
                continue;
            };
            ctx.pending.game_events.push(GameEvent {
                context,
                kind: EventKind::RoundResult {
                    board: board.pair.board,
                    outcome: end.result.outcome,
                    winner_team: end.result.winner_team,
                    lp: lp_of_board(&board.pair, &ended.lp),
                    status,
                    points: None,
                },
            });
        }
    }
}
