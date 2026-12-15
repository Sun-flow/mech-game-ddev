//! The battle of a round and its Result screen (SPECS.md sections 5.4 step
//! 3, 6.7, 7.5 and 8.8, rules R7.12, R7.13 and R7.22).
//!
//! | File | Holds |
//! | --- | --- |
//! | `fight.rs` | The one battle of a duel or free-for-all round, and the Result screen of every mode |
//! | `fight/boards.rs` | The battles of a round-robin round, one per board (R16.6 to R16.8) |

use ai::LastRound;
use protocol::envelope::FROM_HOST;
use protocol::event::{EventKind, LpChange, PhaseName, PlayerCount, PointsChange};
use protocol::hash::{DIGEST_EVERY_TICKS, battle_digest, round_seed};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome};
use protocol::message::{self as wire, PhaseKind, SeatKind};
use protocol::{EventContext, GameEvent, Message, Nonce, StateDigest};
use sim::rules::{
    MatchDecision, apply_round_result, match_decision, record_statistics, round_result,
};
use sim::state::{BattleStatus, TickFrame, create_battle, step};
use sim::{BattleEvent, BattleState, RoundResult, Slot, Unit, UnitId, Vec2};

use self::boards::Boards;
use super::Ctx;
use super::game::{Match, MatchPhase, timer_ms};
use super::outcome::match_end;
use super::placings::{OutHow, WentOut};
use super::points;
use super::statistics;
use crate::constants::FLOW_CONSTANTS;
use crate::match_flow::fault::corrupt_if_due;
use crate::match_flow::pacing::BattlePacer;
use crate::output::PresentationEvent;
use crate::view::{DamageRow, PlayMode, RoundCheck, RoundSummary, TickDigest};

mod boards;

/// One battle of a round, and its Result screen once it is over.
#[derive(Debug)]
pub(super) struct Fight {
    /// The round.
    pub(super) round: u32,
    /// The attempt: 0, or 1 for the replay (R7.12).
    pub(super) attempt: u8,
    /// R7.9: the nonces of the plans applied this round, in slot order. A
    /// replay makes its seed from the same ones.
    nonces: Vec<Nonce>,
    /// The battle state after the latest tick.
    pub(super) battle: BattleState,
    /// The working memory of the ticks.
    frame: TickFrame,
    /// The accumulator of real time (section 5.4, step 3).
    pub(super) pacer: BattlePacer,
    /// Section 6.8: where each unit stood one tick before `battle`.
    pub(super) previous: Vec<(UnitId, Vec2)>,
    /// R7.22: the players who sent `Continue` for this round and attempt.
    continued: Vec<Slot>,
    /// The Result screen, once the battle is over on this client.
    pub(super) ended: Option<Ended>,
    /// R16.6: in a round robin, the round's battles, one per board. Then
    /// `battle`, `frame` and `previous` hold nothing: the state in view is
    /// a board's ([`Fight::in_view`]). `None` in every other mode.
    pub(super) boards: Option<Boards>,
}

impl Fight {
    /// The battle state the view of the match shows, with where each of its
    /// units stood one tick before (section 6.8): the round's one battle,
    /// or in a round robin the board in view (section 16.8).
    pub(super) fn in_view(&self) -> (&BattleState, &[(UnitId, Vec2)]) {
        match self.boards.as_ref().and_then(Boards::in_view) {
            Some(board) => (&board.battle, &board.previous),
            None => (&self.battle, &self.previous),
        }
    }

    /// How many ticks of the round's battle have run: in a round robin,
    /// those of the board that ran longest (R16.7).
    pub(super) fn ticks(&self) -> u32 {
        match &self.boards {
            Some(boards) => boards.ticks(),
            None => self.battle.tick,
        }
    }
}

/// The Result screen of a battle that is over (section 10.7).
#[derive(Debug)]
pub(super) struct Ended {
    /// The round result this client computed (R8.16).
    pub(super) result: RoundResult,
    /// Each player's life points before the round and as they stand; empty
    /// in a free-for-all, where no player has any (R16.3).
    pub(super) lp: Vec<LpChange>,
    /// In a free-for-all, each player's points before the round and as they
    /// stand (R16.3); `None` in every other match.
    pub(super) points: Option<Vec<PointsChange>>,
    /// "Damage this round" (UI10), from this client's own final state.
    pub(super) damage: Vec<DamageRow>,
    /// This client's final digest.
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

impl Match {
    /// R7.9 and R8.14: creates the battle of `round` from the applied plans
    /// and the round seed, and starts it at once. Its tick-0 digest is taken
    /// (R6.28).
    pub(super) fn begin_battle(
        &mut self,
        ctx: &mut Ctx<'_>,
        round: u32,
        attempt: u8,
        nonces: Vec<Nonce>,
    ) {
        // R16.6: a round of a round robin is one battle per board.
        if self.is_round_robin() {
            self.begin_boards(ctx, round, attempt, nonces);
            return;
        }
        let seed = round_seed(&self.match_id, round, attempt, &nonces);
        let mut battle = create_battle(&self.state, seed);
        // Section 13.7: "for 0: when the battle is created", before the
        // tick-0 digest.
        if let Some(corrupt_tick) = ctx.config.corrupt_tick {
            corrupt_if_due(&mut battle, corrupt_tick);
        }
        self.record.start_attempt(attempt, &self.state);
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
        // Section 10.8: "a round that was replayed has one entry, for its
        // last attempt".
        let points = statistics::at_battle_start(&self.state, round);
        match self.statistics.last_mut() {
            Some(entry) if entry.round == round => *entry = points,
            _ => self.statistics.push(points),
        }
        let digest = battle_digest(&battle, &mut Vec::new());
        let units = count_per_player(&battle, |_| true);
        self.phase = MatchPhase::Fight(Box::new(Fight {
            round,
            attempt,
            nonces,
            battle,
            frame: TickFrame::default(),
            pacer: BattlePacer::default(),
            previous: Vec::new(),
            continued: Vec::new(),
            ended: None,
            boards: None,
        }));
        self.log(
            ctx,
            EventKind::PhaseStarted {
                phase: PhaseName::Battle,
            },
        );
        // `battle_started` carries the tick-0 digest as a field; the digest
        // itself is the first event "inside the battle", with its tick.
        self.log(
            ctx,
            EventKind::BattleStarted {
                board: 0,
                seed,
                units,
                digest,
            },
        );
        self.last_digest = Some(say_digest(
            ctx,
            self.local_slot,
            self.context(),
            0,
            0,
            false,
            digest,
        ));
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

    /// Runs at most `due` ticks of the battle, and ends it when it is over
    /// (R8.15).
    ///
    /// `shown` says the player watches these ticks, so their presentation
    /// events are passed on (R6.6). Those of a battle caught up on within
    /// one update ([`Match::out_player_follows`]) are dropped: "a slow frame
    /// never causes a burst" (section 5.4, step 3). The state, the game
    /// events (section 13.2), the digests and the result are the same either
    /// way.
    fn run_ticks(&mut self, ctx: &mut Ctx<'_>, due: u32, shown: bool) {
        let corrupt_tick = ctx.config.corrupt_tick;
        let context = self.context();
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        if fight.ended.is_some() {
            return;
        }
        // R16.6: "session steps every board once per tick".
        if fight.boards.is_some() {
            self.run_board_ticks(ctx, due, shown);
            return;
        }
        let mut final_digest = None;
        for _ in 0..due {
            fight.previous.clear();
            fight
                .previous
                .extend(fight.battle.units.iter().map(|unit| (unit.id, unit.pos)));
            let over = step(&mut fight.battle, &mut fight.frame) == BattleStatus::Over;
            // Section 13.7: "when the state's tick count becomes TICK,
            // before that tick's digest is taken".
            if let Some(corrupt_tick) = corrupt_tick {
                corrupt_if_due(&mut fight.battle, corrupt_tick);
            }
            ctx.pending.ticks_run = ctx.pending.ticks_run.saturating_add(1);
            let tick = fight.battle.tick;
            for event in &fight.frame.events {
                if shown {
                    ctx.pending
                        .presentation
                        .push(PresentationEvent::Battle(*event));
                }
                // A detail event carries the tick value after the tick it
                // happened in, as that tick's digest does.
                if let Some(kind) = detail_event(&fight.battle, event) {
                    log_at_tick(ctx, context, tick, kind);
                }
            }
            // "When the battle ends on a 30th tick, one Digest is sent for
            // that tick, with last set."
            if over || tick.is_multiple_of(DIGEST_EVERY_TICKS) {
                let digest = battle_digest(&fight.battle, &mut Vec::new());
                self.last_digest = Some(say_digest(
                    ctx,
                    self.local_slot,
                    context,
                    0,
                    tick,
                    over,
                    digest,
                ));
                if over {
                    final_digest = Some(digest);
                }
            }
            if over {
                break;
            }
        }
        self.record.set_progress(fight.battle.tick);
        if let Some(digest) = final_digest {
            self.end_battle(ctx, digest);
        }
    }

    /// R8.15 and R8.16: the battle is over on this client: its result is
    /// computed from the final state and the Result screen opens. Against
    /// the AI the result needs no confirmation (section 4.3).
    fn end_battle(&mut self, ctx: &mut Ctx<'_>, digest: StateDigest) {
        let context = self.context();
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        let free_for_all = points::scores_points(self.state.layout);
        let mut result = round_result(&fight.battle);
        if free_for_all {
            // R16.3: "R8.16's LP losses ... do not apply."
            result.lp_losses.clear();
        }
        log_at_tick(
            ctx,
            context,
            fight.battle.tick,
            EventKind::BattleEnded {
                board: 0,
                survivors: count_per_player(&fight.battle, |unit| unit.alive),
                digest,
            },
        );
        ctx.pending.game_events.push(GameEvent {
            context,
            kind: EventKind::PhaseStarted {
                phase: PhaseName::Result,
            },
        });
        if let Some(summary) = self.summaries.last_mut() {
            summary.outcome = Some(result.outcome);
            summary.winner_team = result.winner_team;
        }
        fight.ended = Some(Ended {
            result,
            damage: statistics::damage_rows(&self.state, &fight.battle),
            lp: self
                .state
                .players
                .iter()
                .filter(|_| !free_for_all)
                .map(|player| LpChange {
                    player: player.slot,
                    before: player.lp,
                    after: player.lp,
                })
                .collect(),
            points: free_for_all.then(|| points::unchanged(&self.players)),
            digest,
            status: None,
            left_ms: 0,
            done: false,
        });
        if self.mode == PlayMode::AgainstAi {
            self.settle(ctx, AttemptStatus::Verified);
        }
    }

    /// Section 7.5: the status of the round on the Result screen is final.
    /// "LP changes are applied in exactly one case: the round is verified
    /// (or, against the AI, the battle has ended)"; the statistics of a
    /// round that does not count are discarded. The screen's 10 s start now
    /// (R7.22).
    pub(super) fn settle(&mut self, ctx: &mut Ctx<'_>, status: AttemptStatus) {
        if status == AttemptStatus::NotFinished {
            return;
        }
        let context = self.context();
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        // R16.8: a round of a round robin is settled for every board at
        // once.
        if fight.boards.is_some() {
            self.settle_boards(ctx, status);
            return;
        }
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
            record_statistics(&mut self.state, &fight.battle);
            // Section 10.8: only a round that counts has its damage in the
            // match statistics; any other "shows as a gap".
            if let Some(entry) = self.statistics.last_mut() {
                entry.damage = Some(ended.damage.clone());
            }
            let free_for_all = points::scores_points(self.state.layout);
            if free_for_all {
                // R16.3: points, not life points; nobody goes out on them.
                ended.points = Some(points::count_round(&mut self.players, &fight.battle));
            } else {
                apply_round_result(&mut self.state, &ended.result);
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
            // R8.33: what a counter-picking AI knows of the last round that
            // counted.
            for player in &mut self.players {
                if player.kind == SeatKind::Ai {
                    player.last_round =
                        LastRound::of_battle(&fight.battle, &ended.result, player.team);
                }
            }
            let round = self.state.round;
            // R16.3: a free-for-all is decided on points, won or drawn.
            let (decision, draw_reason) = if free_for_all {
                (
                    points::decision(&self.players, self.state.rules.points_to_win),
                    FileEndReason::LifePoints,
                )
            } else {
                (match_decision(&self.state), FileEndReason::BothOut)
            };
            self.decided = match decision {
                MatchDecision::Undecided => None,
                MatchDecision::Won(team) => Some(match_end(
                    MatchOutcome::Won,
                    Some(team),
                    FileEndReason::LifePoints,
                    round,
                )),
                MatchDecision::Draw => {
                    Some(match_end(MatchOutcome::Draw, None, draw_reason, round))
                }
            };
        }
        self.record
            .finish_attempt(fight.battle.tick, ended.digest, status);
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
        ctx.pending.game_events.push(GameEvent {
            context,
            kind: EventKind::RoundResult {
                board: 0,
                outcome: ended.result.outcome,
                winner_team: ended.result.winner_team,
                lp: ended.lp.clone(),
                status,
                points: ended.points.clone(),
            },
        });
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
