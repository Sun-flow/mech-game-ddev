//! The battle of a round and its Result screen (SPECS.md sections 5.4 step
//! 3, 6.7, 7.5 and 8.8, rules R7.12, R7.13, R7.22 and R16.6 to R16.8).
//!
//! | File | Holds |
//! | --- | --- |
//! | `fight.rs` | A round's battles from their creation to the settled result, for every mode |
//! | `fight/boards.rs` | A board: one battle of a round, and what a round's boards say together |
//! | `fight/result.rs` | The Result screen: its 10 s, `Continue`, and what its end leads to |
//! | `fight/phases.rs` | The host's `Phase` after a battle: which follows, and how it is entered |

use ai::LastRound;
use protocol::event::{EventKind, LpChange, PhaseName, PlayerCount, PointsChange};
use protocol::hash::{battle_digest, digest_due, round_seed};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome};
use protocol::message::{self as wire, SeatKind};
use protocol::{EventContext, GameEvent, Message, Nonce, StateDigest};
use sim::rules::{MatchDecision, apply_round_result, match_decision, record_statistics};
use sim::state::create_battle;
use sim::{
    BattleEvent, BattleState, MatchState, RoundOutcome, RoundResult, Slot, Unit, UnitId, Vec2,
};

pub(super) use self::boards::Board;
use self::boards::BoardEnd;
use super::Ctx;
use super::game::{Match, MatchPhase, Player, note_who_went_out};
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
mod phases;
mod result;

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

/// The events of the tick a board just ran: passed on unchanged to the
/// screen when the player watches that board (R6.6), and written as detail
/// events (section 13.2).
fn pass_on_events(ctx: &mut Ctx<'_>, context: EventContext, board: &Board, watched: bool) {
    let tick = board.battle.tick;
    for event in board.events() {
        if watched {
            ctx.pending
                .presentation
                .push(PresentationEvent::Battle(*event));
        }
        // A detail event carries the tick value after the tick it happened
        // in, as that tick's digest does.
        if let Some(kind) = detail_event(&board.battle, event) {
            log_at_tick(ctx, context, tick, kind);
        }
    }
}

/// R8.15: a board's battle is over on this client with the final `digest`:
/// `battle_ended` is written, and the board keeps its result (R8.16), its
/// damage rows and that digest.
fn end_board(
    ctx: &mut Ctx<'_>,
    context: EventContext,
    state: &MatchState,
    board: &mut Board,
    digest: StateDigest,
    scores_points: bool,
) {
    log_at_tick(
        ctx,
        context,
        board.battle.tick,
        EventKind::BattleEnded {
            board: board.number,
            survivors: count_per_player(&board.battle, |unit| unit.alive),
            digest,
        },
    );
    board.end = Some(BoardEnd {
        result: board.result(scores_points),
        damage: statistics::damage_rows(state, &board.battle),
        digest,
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
    /// The round's boards are those of [`Match::boards_of_round`]. A
    /// board of a pair is created from that pair's two players and its own
    /// seed (R16.6). The one board of every other mode is the battle of
    /// every player who is not out, from the round seed of R7.9.
    fn create_boards(&self, round: u32, attempt: u8, nonces: &[(Slot, Nonce)]) -> Vec<Board> {
        self.boards_of_round()
            .into_iter()
            .map(|(number, pair)| {
                let (seed, battle) = match &pair {
                    Some(pair) => create_board(&self.state, &self.match_id, attempt, pair, nonces),
                    None => {
                        let in_slot_order: Vec<Nonce> =
                            nonces.iter().map(|(_, nonce)| *nonce).collect();
                        let seed = round_seed(&self.match_id, round, attempt, &in_slot_order);
                        (seed, create_battle(&self.state, seed))
                    }
                };
                Board::new(number, pair, seed, battle)
            })
            .collect()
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
                pass_on_events(ctx, context, board, shown && index == in_view);
                // "When the battle ends on a 30th tick, one Digest is sent
                // for that tick, with last set."
                if !digest_due(tick, over) {
                    continue;
                }
                let digest = battle_digest(&board.battle, &mut Vec::new());
                let said = say_digest(ctx, local, context, board.number, tick, over, digest);
                if index == in_view {
                    self.last_digest = Some(said);
                }
                if over {
                    end_board(ctx, context, &self.state, board, digest, scores_points);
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
}
