//! The battle of a round and its Result screen (SPECS.md sections 5.4 step
//! 3, 6.7, 7.5 and 8.8, rules R7.12, R7.13, R7.22 and R16.6 to R16.8).
//!
//! | File | Holds |
//! | --- | --- |
//! | `fight.rs` | A round's battles from their creation to the settled result, and the Result screen, for every mode |
//! | `fight/boards.rs` | A board: one battle of a round, and what a round's boards say together |

use ai::LastRound;
use protocol::envelope::FROM_HOST;
use protocol::event::{EventKind, LpChange, PhaseName, PlayerCount, PointsChange};
use protocol::hash::{DIGEST_EVERY_TICKS, battle_digest, round_seed};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome};
use protocol::message::{self as wire, PhaseKind, SeatKind};
use protocol::{EventContext, GameEvent, Message, Nonce, StateDigest};
use sim::rules::{MatchDecision, apply_round_result, match_decision, record_statistics};
use sim::state::create_battle;
use sim::{
    BattleEvent, BattleState, MatchState, RoundOutcome, RoundResult, Slot, Unit, UnitId, Vec2,
};

pub(super) use self::boards::Board;
use self::boards::BoardEnd;
use super::Ctx;
use super::game::{Match, MatchPhase, Player, note_who_went_out, timer_ms};
use super::outcome::match_end;
use super::placings::OutHow;
use super::points;
use super::round_robin::{counted_units, create_board};
use super::statistics;
use crate::constants::FLOW_CONSTANTS;
use crate::match_flow::fault::corrupt_if_due;
use crate::match_flow::pacing::BattlePacer;
use crate::match_flow::record::out_slots;
use crate::output::PresentationEvent;
use crate::view::{
    DamageRow, MatchEnd, PlayMode, RoundCheck, RoundStatistics, RoundSummary, TickDigest,
};

mod boards;

/// The battles of one attempt of a round, and its Result screen once they
/// are over.
#[derive(Debug)]
pub(super) struct Fight {
    /// The round.
    pub(super) round: u32,
    /// The attempt: 0, or 1 for the replay (R7.12).
    pub(super) attempt: u8,
    /// R7.9 and R16.6: the nonce of every plan applied this round, each
    /// with its player, in slot order. A replay makes its seeds from the
    /// same ones.
    nonces: Vec<(Slot, Nonce)>,
    /// The round's battles, in board order: the one battle of a duel or a
    /// free-for-all, or one per pair of a round robin (R16.6).
    pub(super) boards: Vec<Board>,
    /// The board the view of the match shows (section 16.8), as an index
    /// into `boards`.
    pub(super) shown: usize,
    /// The players who were out when these boards were created (R8.14,
    /// R16.6), in slot order: the re-run of a round robin's mismatch report
    /// is handed them (section 16.9).
    pub(super) out_at_start: Vec<Slot>,
    /// What the view shows of a round that has no board, as a round robin
    /// with nobody left to pair has: a battle with nothing in it.
    no_battle: BattleState,
    /// The accumulator of real time (section 5.4, step 3).
    pub(super) pacer: BattlePacer,
    /// R7.22: the players who sent `Continue` for this round and attempt.
    continued: Vec<Slot>,
    /// The Result screen, once every board is over on this client.
    pub(super) ended: Option<Ended>,
}

impl Fight {
    /// The battle state the view of the match shows, with where each of its
    /// units stood one tick before (section 6.8): the round's one battle,
    /// or in a round robin the board in view (section 16.8).
    pub(super) fn in_view(&self) -> (&BattleState, &[(UnitId, Vec2)]) {
        match self.boards.get(self.shown) {
            Some(board) => (&board.battle, &board.previous),
            None => (&self.no_battle, &[]),
        }
    }

    /// How many ticks of the round's battle have run: in a round robin,
    /// those of the board that ran longest (R16.7).
    pub(super) fn ticks(&self) -> u32 {
        boards::ticks(&self.boards)
    }
}

/// The Result screen of a round whose battles are over (section 10.7).
#[derive(Debug)]
pub(super) struct Ended {
    /// The round result this client computed (R8.16): in a round robin
    /// that of the board in view (section 16.8).
    pub(super) result: RoundResult,
    /// Each player's life points before the round and as they stand; empty
    /// in a free-for-all, where no player has any (R16.3).
    pub(super) lp: Vec<LpChange>,
    /// In a free-for-all, each player's points before the round and as they
    /// stand (R16.3); `None` in every other match.
    pub(super) points: Option<Vec<PointsChange>>,
    /// "Damage this round" (UI10), from this client's own final state: in
    /// a round robin that of the board in view.
    pub(super) damage: Vec<DamageRow>,
    /// This client's final digest of the attempt (sections 13.3 and 16.9).
    pub(super) digest: StateDigest,
    /// How the confirmation ended; `None` while it is awaited.
    pub(super) status: Option<AttemptStatus>,
    /// What is left of the 10 s, counted from the moment the status is
    /// final (R7.22).
    pub(super) left_ms: u32,
    /// Whether the screen is done: what remains is the host's `Phase`.
    pub(super) done: bool,
}

/// How many units of the battle each player has that satisfy `counted`, in
/// slot order.
fn count_per_player(battle: &BattleState, counted: impl Fn(&Unit) -> bool) -> Vec<PlayerCount> {
    battle
        .players
        .iter()
        .map(|player| {
            let count = battle
                .units
                .iter()
                .filter(|unit| unit.owner == player.slot && counted(unit))
                .count();
            PlayerCount {
                player: player.slot,
                count: u32::try_from(count).unwrap_or(u32::MAX),
            }
        })
        .collect()
}

/// Section 13.2, the detail level: the game event of a tick's presentation
/// event, for the four that have one.
fn detail_event(battle: &BattleState, event: &BattleEvent) -> Option<EventKind> {
    match *event {
        BattleEvent::Died { victim, killer, .. } => Some(EventKind::UnitDied {
            unit: victim,
            kind: battle.unit(victim)?.kind,
            killer,
        }),
        BattleEvent::Spawned { unit, .. } => Some(EventKind::UnitSpawned {
            unit,
            kind: battle.unit(unit)?.kind,
        }),
        BattleEvent::BarrierBroken { unit } => Some(EventKind::BarrierBroken { unit }),
        BattleEvent::RocketIntercepted { interceptor, .. } => {
            Some(EventKind::RocketIntercepted { unit: interceptor })
        }
        _ => None,
    }
}

/// Section 13.2: writes a game event of the battle of `context` with the
/// tick it carries.
fn log_at_tick(ctx: &mut Ctx<'_>, context: EventContext, tick: u32, kind: EventKind) {
    ctx.pending.game_events.push(GameEvent {
        context: EventContext {
            tick: Some(tick),
            ..context
        },
        kind,
    });
}

/// Section 7.5: one digest of R6.28 of the battle in `context` (its match,
/// round and attempt): said as `Digest` and written as `digest_sent`.
/// `board` is 0, or in a round robin the board's number (section 16.5).
/// Returns it with its tick, for the debug overlay.
fn say_digest(
    ctx: &mut Ctx<'_>,
    from: Slot,
    context: EventContext,
    board: u8,
    tick: u32,
    last: bool,
    digest: StateDigest,
) -> TickDigest {
    ctx.outgoing.push(Message::Digest(wire::Digest {
        from: from.0,
        round: context.round.unwrap_or(0),
        attempt: context.attempt.unwrap_or(0),
        board,
        tick,
        last,
        digest,
    }));
    log_at_tick(
        ctx,
        context,
        tick,
        EventKind::DigestSent {
            board,
            last,
            digest,
        },
    );
    TickDigest { tick, digest }
}

/// Puts `entry` in a list that holds one entry per round that reached a
/// battle: "a round that was replayed has one entry, for its last attempt"
/// (section 10.8), so the replay of the list's latest round takes the place
/// of its first battle.
pub(super) fn put_round<T>(list: &mut Vec<T>, round_of: impl Fn(&T) -> u32, entry: T) {
    match list.last_mut() {
        Some(held) if round_of(held) == round_of(&entry) => *held = entry,
        _ => list.push(entry),
    }
}

/// Every player's life points as they stand, for a round in which none
/// changed yet: one item per player of the match, `after` equal to
/// `before`.
fn unchanged_lp(state: &MatchState) -> Vec<LpChange> {
    state
        .players
        .iter()
        .map(|player| LpChange {
            player: player.slot,
            before: player.lp,
            after: player.lp,
        })
        .collect()
}

/// A round counts (R7.12): its statistics are kept, its result is applied
/// as life points (R8.16) or points (R16.3), and the match may be decided
/// by it (R8.30, R16.3). `boards` are the round's battles, all over, and
/// `ended` its Result screen, which shows what changed. Answers how the
/// match was decided, if it was.
///
/// Called by [`Match::settle`], once per round, when the round is verified
/// and the match is not decided yet.
fn count_round(
    state: &mut MatchState,
    players: &mut [Player],
    statistics: Option<&mut RoundStatistics>,
    boards: &[Board],
    ended: &mut Ended,
) -> Option<MatchEnd> {
    let scores_points = points::scores_points(state.layout);
    // Section 16.3: "each pack's statistics come from the board it fought
    // on", and a copy's count for nobody (R16.5).
    let counted = boards::counted(boards);
    record_statistics(state, &counted);
    // Section 10.8: only a round that counts has its damage in the match
    // statistics; any other "shows as a gap".
    if let Some(entry) = statistics {
        entry.damage = Some(statistics::damage_rows(state, &counted));
    }
    if scores_points {
        // R16.3: points, not life points; nobody goes out on them.
        ended.points = Some(points::count_round(players, &counted));
    } else {
        // R16.8: "LP changes are applied, all at once". Each player is a
        // real player of one board, so every player's life points change
        // once, whatever the order of the boards.
        for end in boards.iter().filter_map(|board| board.end.as_ref()) {
            apply_round_result(state, &end.result);
        }
    }
    // R16.11: who went out on life points after this round.
    note_who_went_out(state, players, OutHow::LifePoints);
    for change in &mut ended.lp {
        if let Some(player) = state.player(change.player) {
            change.after = player.lp;
        }
    }
    remember_for_ai_seats(players, boards);
    let round = state.round;
    // R16.3: a free-for-all is decided on points, won or drawn.
    let (decision, draw_reason) = if scores_points {
        (
            points::decision(players, state.rules.points_to_win),
            FileEndReason::LifePoints,
        )
    } else {
        (match_decision(state), FileEndReason::BothOut)
    };
    match decision {
        MatchDecision::Undecided => None,
        MatchDecision::Won(team) => Some(match_end(
            MatchOutcome::Won,
            Some(team),
            FileEndReason::LifePoints,
            round,
        )),
        MatchDecision::Draw => Some(match_end(MatchOutcome::Draw, None, draw_reason, round)),
    }
}

/// R8.33: what a counter-picking AI knows of the last round that counted:
/// the battle it fought in. In a round robin that is its own board, "a
/// copy's included" (section 16.3); an AI with no board this round keeps
/// what it knew.
fn remember_for_ai_seats(players: &mut [Player], boards: &[Board]) {
    for player in players {
        if player.kind != SeatKind::Ai {
            continue;
        }
        let own = boards.iter().find(|board| board.is_fought_by(player.slot));
        if let Some(board) = own
            && let Some(end) = &board.end
        {
            player.last_round = LastRound::of_battle(&board.battle, &end.result, player.team);
        }
    }
}

impl Match {
    /// R8.14 and R16.6: the battles of `attempt` of `round`, the round the
    /// match is in, as they are created from the applied plans, in board
    /// order. `nonces` holds the nonce of every plan applied this round,
    /// with its player, in slot order.
    ///
    /// In a round robin there is one board per pair of the round, each
    /// from that pair's two players and its own seed (R16.6). In every
    /// other mode there is the one battle of every player who is not out,
    /// from the round seed of R7.9, as board 0 (section 16.5).
    fn create_boards(&self, round: u32, attempt: u8, nonces: &[(Slot, Nonce)]) -> Vec<Board> {
        if self.is_round_robin() {
            return self
                .robin
                .pairs
                .iter()
                .map(|pair| {
                    let (seed, battle) =
                        create_board(&self.state, &self.match_id, attempt, pair, nonces);
                    Board::new(pair.board, Some(*pair), seed, battle)
                })
                .collect();
        }
        let in_slot_order: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
        let seed = round_seed(&self.match_id, round, attempt, &in_slot_order);
        vec![Board::new(0, None, seed, create_battle(&self.state, seed))]
    }

    /// R7.9, R8.14 and R16.6: creates the battles of `round` from the
    /// applied plans and their seeds, and starts them at once. Every
    /// board's tick-0 digest is taken (R6.28, R16.7).
    pub(super) fn begin_battle(
        &mut self,
        ctx: &mut Ctx<'_>,
        round: u32,
        attempt: u8,
        nonces: Vec<(Slot, Nonce)>,
    ) {
        self.note_boards_fought(attempt);
        let mut boards = self.create_boards(round, attempt, &nonces);
        // Section 13.7: "for 0: when the battle is created", before the
        // tick-0 digest. Every battle on the client goes through it.
        if let Some(corrupt_tick) = ctx.config.corrupt_tick {
            for board in &mut boards {
                corrupt_if_due(&mut board.battle, corrupt_tick);
            }
        }
        self.record.start_attempt(attempt, &self.state);
        let unfinished = RoundSummary {
            round,
            outcome: None,
            winner_team: None,
            status: AttemptStatus::NotFinished,
        };
        put_round(&mut self.summaries, |summary| summary.round, unfinished);
        self.note_boards_begun(round);
        let at_start = statistics::at_battle_start(&self.state, round);
        put_round(&mut self.statistics, |entry| entry.round, at_start);
        self.phase = MatchPhase::Fight(Box::new(Fight {
            round,
            attempt,
            nonces,
            boards,
            shown: self.board_in_view(),
            out_at_start: out_slots(&self.state),
            no_battle: counted_units(std::iter::empty()),
            pacer: BattlePacer::default(),
            continued: Vec::new(),
            ended: None,
        }));
        self.log(
            ctx,
            EventKind::PhaseStarted {
                phase: PhaseName::Battle,
            },
        );
        self.say_battles_started(ctx);
        // A round with no board has no battle to wait for.
        if matches!(&self.phase, MatchPhase::Fight(fight) if fight.boards.is_empty()) {
            self.end_battle(ctx);
        }
    }

    /// Sections 13.2 and 16.9: writes `battle_started` for every board of
    /// the battle that just began, then says every board's tick-0 digest
    /// (R6.28): "every client ... sends a `Digest` for every board"
    /// (R16.7).
    fn say_battles_started(&mut self, ctx: &mut Ctx<'_>) {
        let MatchPhase::Fight(fight) = &self.phase else {
            return;
        };
        let shown = fight.shown;
        let started: Vec<(u8, u64, StateDigest, Vec<PlayerCount>)> = fight
            .boards
            .iter()
            .map(|board| {
                (
                    board.number,
                    board.seed,
                    battle_digest(&board.battle, &mut Vec::new()),
                    count_per_player(&board.battle, |_| true),
                )
            })
            .collect();
        // `battle_started` carries the tick-0 digest as a field; the digest
        // itself is the first event "inside the battle", with its tick.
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
    }

    /// Section 5.4, step 3: runs the ticks that are due after `elapsed_ms`
    /// more of real time, at the speed in use and at most 8. The tick's
    /// presentation events are passed on unchanged (R6.6); digests are taken
    /// at every 30th tick and at the end (R6.28).
    pub(super) fn run_battle(&mut self, ctx: &mut Ctx<'_>, elapsed_ms: u64) {
        let speed = u32::from(self.speed_in_use().number());
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        if fight.ended.is_some() {
            return;
        }
        let due = fight
            .pacer
            .ticks_due(elapsed_ms, speed, BattlePacer::MAX_TICKS_PER_FRAME);
        self.run_ticks(ctx, due, true);
    }

    /// Runs at most `due` ticks of the round's battles, and ends the
    /// battle when every board is over (R8.15, R16.7): "session steps every
    /// board once per tick, in board order" (R16.6), a board that is over
    /// no longer. Each board's digests carry its number, and its
    /// `battle_ended` is written when it ends.
    ///
    /// `shown` says the player watches these ticks, so the presentation
    /// events of the board in view are passed on (R6.6). Those of a battle
    /// caught up on within one update ([`Match::out_player_follows`]) are
    /// dropped: "a slow frame never causes a burst" (section 5.4, step 3).
    /// The state, the game events (section 13.2), the digests and the
    /// result are the same either way.
    fn run_ticks(&mut self, ctx: &mut Ctx<'_>, due: u32, shown: bool) {
        let corrupt_tick = ctx.config.corrupt_tick;
        let context = self.context();
        let local = self.local_slot;
        let scores_points = points::scores_points(self.state.layout);
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        if fight.ended.is_some() {
            return;
        }
        let in_view = fight.shown;
        for _ in 0..due {
            if boards::all_over(&fight.boards) {
                break;
            }
            for (index, board) in fight.boards.iter_mut().enumerate() {
                board.previous.clear();
                if board.end.is_some() {
                    continue;
                }
                let over = board.step(corrupt_tick);
                let tick = board.battle.tick;
                for event in board.events() {
                    if shown && index == in_view {
                        ctx.pending
                            .presentation
                            .push(PresentationEvent::Battle(*event));
                    }
                    // A detail event carries the tick value after the tick
                    // it happened in, as that tick's digest does.
                    if let Some(kind) = detail_event(&board.battle, event) {
                        log_at_tick(ctx, context, tick, kind);
                    }
                }
                // "When the battle ends on a 30th tick, one Digest is sent
                // for that tick, with last set."
                if !over && !tick.is_multiple_of(DIGEST_EVERY_TICKS) {
                    continue;
                }
                let digest = battle_digest(&board.battle, &mut Vec::new());
                let said = say_digest(ctx, local, context, board.number, tick, over, digest);
                if index == in_view {
                    self.last_digest = Some(said);
                }
                if over {
                    log_at_tick(
                        ctx,
                        context,
                        tick,
                        EventKind::BattleEnded {
                            board: board.number,
                            survivors: count_per_player(&board.battle, |unit| unit.alive),
                            digest,
                        },
                    );
                    board.end = Some(BoardEnd {
                        result: board.result(scores_points),
                        damage: statistics::damage_rows(&self.state, &board.battle),
                        digest,
                    });
                }
            }
            ctx.pending.ticks_run = ctx.pending.ticks_run.saturating_add(1);
        }
        let over = boards::all_over(&fight.boards);
        self.record.set_progress(fight.ticks());
        if over {
            self.end_battle(ctx);
        }
    }

    /// R8.15, R8.16 and R16.7: every board is over on this client, so the
    /// round's battle is: the Result screen opens, on the board in view.
    /// Against the AI the result needs no confirmation (section 4.3).
    fn end_battle(&mut self, ctx: &mut Ctx<'_>) {
        let context = self.context();
        let scores_points = points::scores_points(self.state.layout);
        let MatchPhase::Fight(fight) = &mut self.phase else {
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
        self.robin.note_board_results(&fight.boards);
        // The screen of every mode shows one result: that of the board in
        // view. A round with no board is nobody's.
        let in_view = fight
            .boards
            .get(fight.shown)
            .and_then(|board| board.end.as_ref());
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
            // R16.3: points are the free-for-all's, which has no LP.
            lp: if scores_points {
                Vec::new()
            } else {
                unchanged_lp(&self.state)
            },
            points: scores_points.then(|| points::unchanged(&self.players)),
            digest: boards::attempt_digest(&fight.boards),
            status: None,
            left_ms: 0,
            done: false,
        });
        if self.mode == PlayMode::AgainstAi {
            self.settle(ctx, AttemptStatus::Verified);
        }
    }

    /// Section 7.5: the status of the round on the Result screen is final,
    /// for every board at once: "a round is verified only when every board
    /// is verified" (R16.8). "LP changes are applied in exactly one case:
    /// the round is verified (or, against the AI, the battle has ended)";
    /// the statistics of a round that does not count are discarded. The
    /// screen's 10 s start now (R7.22).
    pub(super) fn settle(&mut self, ctx: &mut Ctx<'_>, status: AttemptStatus) {
        if status == AttemptStatus::NotFinished {
            return;
        }
        let context = self.context();
        let MatchPhase::Fight(fight) = &mut self.phase else {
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
            self.decided = count_round(
                &mut self.state,
                &mut self.players,
                self.statistics.last_mut(),
                &fight.boards,
                ended,
            );
        }
        // Section 16.9: the attempt's final tick is that of the board that
        // ended last, its digest that of every board's.
        self.record
            .finish_attempt(boards::ticks(&fight.boards), ended.digest, status);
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
        self.robin.note_round_status(status);
        // Section 16.9: "`round_result` ... one event per board".
        for board in &fight.boards {
            let Some(end) = &board.end else {
                continue;
            };
            ctx.pending.game_events.push(GameEvent {
                context,
                kind: EventKind::RoundResult {
                    board: board.number,
                    outcome: end.result.outcome,
                    winner_team: end.result.winner_team,
                    lp: board.lp_of(&ended.lp),
                    status,
                    points: ended.points.clone(),
                },
            });
        }
    }

    /// Lets the Result screen's 10 s run down, once the status is final.
    pub(super) fn count_result_clock(&mut self, elapsed_ms: u64) {
        if let MatchPhase::Fight(fight) = &mut self.phase
            && let Some(ended) = &mut fight.ended
            && ended.status.is_some()
            && !ended.done
        {
            ended.left_ms = ended.left_ms.saturating_sub(timer_ms(elapsed_ms));
        }
    }

    /// R7.22: the round and attempt the local player may send `Continue`
    /// for: on the Result screen, once the status is final, before the
    /// screen is done, once.
    pub(super) fn local_may_continue(&self) -> Option<(u32, u8)> {
        let MatchPhase::Fight(fight) = &self.phase else {
            return None;
        };
        let ended = fight.ended.as_ref()?;
        let may = ended.status.is_some()
            && !ended.done
            && self.local_is_person()
            && !fight.continued.contains(&self.local_slot);
        may.then_some((fight.round, fight.attempt))
    }

    /// R7.22: a player's `Continue` for the round and attempt of the battle
    /// this client is in. One that arrives while the local battle still
    /// runs is kept: the other client's battle ended first.
    pub(super) fn hear_continue(&mut self, said: &wire::Continue) {
        let slot = Slot(said.from);
        if self.player(slot).is_none() {
            return;
        }
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        if (said.round, said.attempt) == (fight.round, fight.attempt)
            && !fight.continued.contains(&slot)
        {
            fight.continued.push(slot);
        }
    }

    /// R7.22: whether "the local player and every other player who is not
    /// gone have sent Continue". An AI seat continues at once (section
    /// 8.12).
    fn all_continued(&self, fight: &Fight) -> bool {
        self.players
            .iter()
            .filter(|player| player.kind == SeatKind::Person && player.gone.is_none())
            .all(|player| fight.continued.contains(&player.slot))
    }

    /// R7.7: the one `Phase` that follows from the match's state, if one
    /// does: the first build phase once the bans are applied and shown
    /// (R7.9), or what follows the Result screen
    /// ([`Match::phase_after_result`]). None follows from a build phase or
    /// from Game over.
    pub(super) fn phase_that_follows(&self) -> Option<(u32, u8, PhaseKind)> {
        match &self.phase {
            MatchPhase::Ban(ban) => ban.shown.is_some().then_some((1, 0, PhaseKind::Build)),
            MatchPhase::Fight(_) => self.phase_after_result(),
            MatchPhase::Build(_) | MatchPhase::GameOver(_) => None,
        }
    }

    /// R7.7: the `Phase` that follows from the Result screen the match is
    /// on, if one does: the next build phase after a round that counted and
    /// did not decide the match, or the replay of a round that was not
    /// verified on attempt 0.
    fn phase_after_result(&self) -> Option<(u32, u8, PhaseKind)> {
        let MatchPhase::Fight(fight) = &self.phase else {
            return None;
        };
        let status = fight.ended.as_ref()?.status?;
        match status {
            AttemptStatus::NotVerified if fight.attempt == 0 => {
                Some((fight.round, 1, PhaseKind::Replay))
            }
            AttemptStatus::NotVerified | AttemptStatus::NotFinished => None,
            // A round that is not confirmed ends a duel (R7.13). With more
            // than two players the match can go on, and the spec does not
            // say how (the first milestone has two): here the round simply
            // did not count, and the next build phase follows as after a
            // verified round.
            AttemptStatus::Verified | AttemptStatus::NotConfirmed => self
                .decided
                .is_none()
                .then_some((fight.round.saturating_add(1), 0, PhaseKind::Build)),
        }
    }

    /// One step of what follows from the Result screen as it stands; `true`
    /// when something moved.
    pub(super) fn result_step(&mut self, ctx: &mut Ctx<'_>) -> bool {
        let MatchPhase::Fight(fight) = &self.phase else {
            return false;
        };
        let Some(ended) = &fight.ended else {
            return false;
        };
        if ended.status.is_none() {
            return false;
        }
        if !ended.done {
            // R7.22: "The screen is done when the timer ends, or earlier
            // when ... every other player who is not gone have sent
            // Continue".
            if ended.left_ms == 0 || self.all_continued(fight) {
                self.finish_result(ctx);
                return true;
            }
            return false;
        }
        // "The host sends the next Phase when its own screen is done."
        if self.paces()
            && let Some((round, attempt, phase)) = self.phase_after_result()
        {
            self.say_and_hear(
                ctx,
                Message::Phase(wire::Phase {
                    from: self.local_slot.0,
                    round,
                    attempt,
                    phase,
                }),
            );
            return true;
        }
        false
    }

    /// R7.22 and section 7.6: the Result screen is done. A round that
    /// settled the match leads to Game over; otherwise a player who is gone
    /// forfeits now; and if the match goes on, the match file is handed
    /// over ("after every Result screen") and the host's `Phase` is
    /// awaited.
    pub(super) fn finish_result(&mut self, ctx: &mut Ctx<'_>) {
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        let Some(ended) = &mut fight.ended else {
            return;
        };
        ended.done = true;
        let not_verified_again =
            ended.status == Some(AttemptStatus::NotVerified) && fight.attempt > 0;
        if let Some(end) = self.decided {
            self.end_match(ctx, end);
            return;
        }
        if not_verified_again {
            // R7.12: "the match ends with ... no winner".
            let round = self.state.round;
            self.end_match(
                ctx,
                match_end(MatchOutcome::NotVerified, None, FileEndReason::None, round),
            );
            return;
        }
        self.gone_players_forfeit(ctx);
        if self.is_over() {
            // The one file written now holds the outcome: a Result screen
            // that ends the match is saved once, not twice.
            return;
        }
        ctx.pending.match_files.push(self.record.file());
    }

    /// R7.7 for a player who is out (treemom, 2026-12-11): whether the
    /// local player is out and `asked` is a later phase than the one this
    /// client is in. Such a client follows the host's later phases; the
    /// order of rounds and phases still only moves forward. Later is a
    /// build phase of a later round, the replay of a later round, or the
    /// replay of the round whose attempt 0 this client is in. The ban phase
    /// counts as round 0; nothing is later than Game over.
    ///
    /// Later is not yet "can be followed": whether the match can go there
    /// from where this client stands is [`Match::out_player_follows`], and
    /// a later `Phase` it cannot follow is still a protocol error
    /// (`online/traffic/client.rs`, `follow_as_out`).
    pub(super) fn out_player_may_follow(&self, asked: (u32, u8, PhaseKind)) -> bool {
        if !self.is_out(self.local_slot) {
            return false;
        }
        let (current_round, in_attempt_0) = match &self.phase {
            MatchPhase::Ban(_) => (0, false),
            MatchPhase::Build(build) => (build.exchange.round, false),
            MatchPhase::Fight(fight) => (fight.round, fight.attempt == 0),
            MatchPhase::GameOver(_) => return false,
        };
        let (round, attempt, kind) = asked;
        // "Build phases use the round's number and attempt 0. A replay is
        // announced with Phase (the round, attempt 1, phase 3)."
        match kind {
            PhaseKind::Ban => false,
            PhaseKind::Build => attempt == 0 && round > current_round,
            PhaseKind::Replay => {
                attempt == 1 && (round > current_round || (round == current_round && in_attempt_0))
            }
        }
    }

    /// R7.7 for a player who is out (treemom, 2026-12-11): nobody waits for
    /// the client of a player who is out (R8.30), so the host's `Phase` can
    /// arrive before its own battle is over or its own round is settled.
    /// `true` when `asked` is entered now, as if it followed: the next build
    /// phase, or the replay of the round from attempt 0. An honest host
    /// sends no other.
    ///
    /// A battle that still runs is first run to its end, at once and
    /// unshown: this client computes the round's result itself (HR3), and
    /// "the battle still plays to its end" also before a replay (R7.12).
    /// That answers `false`: [`crate::online`] compares the digests, settles
    /// the round (section 7.5), which writes its `round_result` and, where a
    /// digest differed, the mismatch report and the `mismatch` event, and
    /// hands the `Phase` in again. It then follows in the ordinary way,
    /// through the end of the Result screen, where a player who is gone
    /// forfeits (section 7.6; for a replay, before it begins: R7.12).
    ///
    /// Where the round is still not settled after that, the phase is
    /// entered all the same, and the round does not count on this client.
    /// So is the next build phase after an attempt 0 that was not verified
    /// here. A replay is not followed from an attempt 0 that was verified
    /// here, and a match that is decided on this client follows nothing.
    fn out_player_follows(&mut self, ctx: &mut Ctx<'_>, asked: (u32, u8, PhaseKind)) -> bool {
        if !self.is_out(self.local_slot) || self.decided.is_some() {
            return false;
        }
        let MatchPhase::Fight(fight) = &self.phase else {
            return false;
        };
        let (round, attempt) = (fight.round, fight.attempt);
        let running = fight.ended.is_none();
        let status = fight.ended.as_ref().and_then(|ended| ended.status);
        let replay = asked == (round, 1, PhaseKind::Replay) && attempt == 0;
        let next_build = asked == (round.saturating_add(1), 0, PhaseKind::Build);
        if !replay && !next_build {
            return false;
        }
        if running {
            self.run_ticks(ctx, u32::MAX, false);
            return false;
        }
        if replay {
            status != Some(AttemptStatus::Verified)
        } else {
            status.is_none() || (status == Some(AttemptStatus::NotVerified) && attempt == 0)
        }
    }

    /// R7.7: the host's `Phase` arrived (on the client that paces the
    /// match: was sent). Only the one that follows from the match's state
    /// is of use, or, on the client of a player who is out, a later one
    /// that can be followed ([`Match::out_player_follows`]). One that
    /// arrives while the Result screen is still counting "ends the screen
    /// at once" (R7.22).
    pub(super) fn hear_phase(&mut self, ctx: &mut Ctx<'_>, said: &wire::Phase) {
        if said.from != FROM_HOST {
            return;
        }
        let asked = (said.round, said.attempt, said.phase);
        match &self.phase {
            MatchPhase::Ban(_) => {
                if self.phase_that_follows() == Some(asked) {
                    self.enter_build(ctx);
                }
            }
            MatchPhase::Fight(_) => {
                if self.phase_after_result() != Some(asked) && !self.out_player_follows(ctx, asked)
                {
                    return;
                }
                let MatchPhase::Fight(fight) = &self.phase else {
                    return;
                };
                if fight.ended.as_ref().is_some_and(|ended| !ended.done) {
                    self.finish_result(ctx);
                }
                // The end of the screen may have ended the match.
                let MatchPhase::Fight(fight) = &mut self.phase else {
                    return;
                };
                match said.phase {
                    PhaseKind::Replay => {
                        // "For a replay nothing is exchanged again: the
                        // plans and nonces are those of attempt 0."
                        let nonces = std::mem::take(&mut fight.nonces);
                        let round = fight.round;
                        self.begin_battle(ctx, round, said.attempt, nonces);
                    }
                    PhaseKind::Build | PhaseKind::Ban => self.enter_build(ctx),
                }
            }
            MatchPhase::Build(_) | MatchPhase::GameOver(_) => {}
        }
    }
}
