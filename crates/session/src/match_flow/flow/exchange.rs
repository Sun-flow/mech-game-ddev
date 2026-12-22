//! Planning: commit, then reveal (SPECS.md section 7.4, rules R7.8, R7.9 and
//! R7.11), for round plans and for ban lists (R8.29).

use protocol::event::{EventKind, PhaseName, PlanInvalidReason};
use protocol::hash::{ai_nonce, plan_commitment};
use protocol::match_file::{FilePlan, OutReason};
use protocol::message::{self as wire, PhaseKind, SeatKind};
use protocol::plan::{decode_ban_list, decode_round_plan, encode_ban_list, encode_round_plan};
use protocol::{Commitment, Message, Nonce};
use sim::rules::{apply_bans, apply_plan, validate_ban_list_up_to};
use sim::{RoundPlan, Slot, UnitKind};

use super::Ctx;
use super::game::{Match, MatchPhase, ShownBans, timer_ms};
use super::vote::match_bans;
use crate::constants::FLOW_CONSTANTS;
use crate::view::{PlayMode, RevealedBan};

/// The plan exchange of one phase: the ban phase's or a build phase's.
#[derive(Debug)]
pub(super) struct Exchange {
    /// Ban or build.
    pub(super) kind: PhaseKind,
    /// The round the plans are for: 0 in the ban phase.
    pub(super) round: u32,
    /// What is left of the phase's timer, in milliseconds; `None` when the
    /// phase has no timer: the build phase against the AI (section 4.3).
    pub(super) timer_left_ms: Option<u32>,
    /// The commitments held, in the order they came.
    commitments: Vec<(Slot, Commitment)>,
    /// What this client keeps to itself until every commitment is in: the
    /// nonce and the plan's bytes of the local player and of each AI seat.
    secrets: Vec<FilePlan>,
    /// The plans revealed so far, in slot order.
    reveals: Vec<FilePlan>,
    /// Whether every commitment is in: the Reveal state of section 4.1.
    pub(super) revealing: bool,
    /// Whether the last player timer has started (R4.2).
    last_player_timer: bool,
}

/// What applying one revealed plan gave.
enum Applied {
    /// A round plan, with the player's gold after it.
    Plan {
        /// The plan as decoded.
        plan: RoundPlan,
        /// The player's gold after the round (R8.22).
        gold_after: u32,
    },
    /// A ban list.
    Bans(Vec<UnitKind>),
}

/// What going through the revealed plans of a phase gave (R7.9).
#[derive(Default)]
struct Revealed {
    /// The players whose plan is invalid (R7.11), in slot order.
    invalid: Vec<Slot>,
    /// R7.9 and R16.6: the nonce of every round plan that was applied, with
    /// its player, in slot order.
    nonces: Vec<(Slot, Nonce)>,
    /// The kinds of every valid ban list, each with the player who named
    /// it, in slot order: what the Draft/ban screen shows.
    bans: Vec<RevealedBan>,
    /// Every valid ban list, in slot order: what the vote goes over
    /// (R16.10).
    ban_lists: Vec<Vec<UnitKind>>,
}

impl Exchange {
    /// The exchange of a phase that just started, with its timer at
    /// `timer_ms`, or with no timer.
    pub(super) fn new(kind: PhaseKind, round: u32, timer_ms: Option<u32>) -> Exchange {
        Exchange {
            kind,
            round,
            timer_left_ms: timer_ms,
            commitments: Vec::new(),
            secrets: Vec::new(),
            reveals: Vec::new(),
            revealing: false,
            last_player_timer: false,
        }
    }

    /// Whether the commitment of the player in `slot` is held.
    pub(super) fn has_committed(&self, slot: Slot) -> bool {
        self.commitments.iter().any(|(held, _)| *held == slot)
    }

    /// Whether the plan of the player in `slot` was revealed.
    fn has_revealed(&self, slot: Slot) -> bool {
        self.reveals.iter().any(|reveal| reveal.slot == slot.0)
    }
}

impl Match {
    /// The plan exchange of the phase the match is in, if it has one.
    pub(super) fn exchange(&self) -> Option<&Exchange> {
        match &self.phase {
            MatchPhase::Ban(ban) => Some(&ban.exchange),
            MatchPhase::Build(build) => Some(&build.exchange),
            MatchPhase::Fight(_) | MatchPhase::GameOver(_) => None,
        }
    }

    /// The plan exchange of the phase the match is in, for changing.
    fn exchange_mut(&mut self) -> Option<&mut Exchange> {
        match &mut self.phase {
            MatchPhase::Ban(ban) => Some(&mut ban.exchange),
            MatchPhase::Build(build) => Some(&mut build.exchange),
            MatchPhase::Fight(_) | MatchPhase::GameOver(_) => None,
        }
    }

    /// The slots of the players still in the match, in slot order.
    fn slots_in_the_match(&self) -> Vec<Slot> {
        self.players
            .iter()
            .map(|player| player.slot)
            .filter(|slot| !self.is_out(*slot))
            .collect()
    }

    /// The slots of the seats of `kind` still in the match that have not
    /// committed in `exchange`, in slot order: the people a phase waits
    /// for, or the AI seats that lock in after them (section 8.12).
    fn yet_to_commit(&self, exchange: &Exchange, kind: SeatKind) -> Vec<Slot> {
        self.players
            .iter()
            .filter(|player| {
                player.kind == kind
                    && !self.is_out(player.slot)
                    && !exchange.has_committed(player.slot)
            })
            .map(|player| player.slot)
            .collect()
    }

    /// Lets the phase's timer run down. When it ends, the local player's
    /// picks or draft plan are committed as they stand (section 4.1). No
    /// timer runs once every commitment is in.
    pub(super) fn count_exchange_timer(&mut self, ctx: &mut Ctx<'_>, elapsed_ms: u64) {
        let Some(exchange) = self.exchange_mut() else {
            return;
        };
        if exchange.revealing {
            return;
        }
        self.start_last_player_timer();
        let Some(exchange) = self.exchange_mut() else {
            return;
        };
        let Some(left) = exchange.timer_left_ms.as_mut() else {
            return;
        };
        *left = left.saturating_sub(timer_ms(elapsed_ms));
        let (ended, kind) = (*left == 0, exchange.kind);
        if ended && self.local_may_commit(kind) {
            self.lock_in(ctx);
        }
    }

    /// R4.2: with the last player timer on, once every person still in the
    /// match but one has committed in a build phase, that one has at most
    /// 60 s left from now, by this client's clock: the phase's timer is
    /// shortened to it. AI seats are not counted, as they lock in after
    /// every person (section 8.12); a person alone in the match has no last
    /// player timer.
    fn start_last_player_timer(&mut self) {
        if !self.lobby.settings.last_player_timer {
            return;
        }
        let Some(exchange) = self.exchange() else {
            return;
        };
        if exchange.kind != PhaseKind::Build || exchange.last_player_timer {
            return;
        }
        let people = self
            .players
            .iter()
            .filter(|player| player.kind == SeatKind::Person && !self.is_out(player.slot))
            .count();
        let waiting = self.yet_to_commit(exchange, SeatKind::Person).len();
        if people >= 2
            && waiting == 1
            && let Some(exchange) = self.exchange_mut()
        {
            exchange.last_player_timer = true;
            exchange.timer_left_ms = Some(
                exchange
                    .timer_left_ms
                    .map_or(wire::LAST_PLAYER_TIMER_MS, |left| {
                        left.min(wire::LAST_PLAYER_TIMER_MS)
                    }),
            );
        }
    }

    /// R7.8: the local player locks in: the picks or the draft plan as they
    /// stand are encoded, and their commitment is sent.
    pub(super) fn lock_in(&mut self, ctx: &mut Ctx<'_>) {
        let bytes = match &self.phase {
            MatchPhase::Ban(ban) => {
                let numbers: Vec<u8> = ban.picks.iter().map(|kind| *kind as u8).collect();
                encode_ban_list(&numbers)
            }
            MatchPhase::Build(build) => encode_round_plan(build.draft.plan()),
            MatchPhase::Fight(_) | MatchPhase::GameOver(_) => return,
        };
        self.commit(ctx, self.local_slot, bytes);
    }

    /// R7.8 for one seat of this client, the local player's or an AI's
    /// (section 4.3): draws the nonce, keeps it with the plan's bytes, and
    /// hands the `Commit` in as every commitment is handed in. Only a
    /// person's is said: nobody listens to an AI seat's.
    ///
    /// R16.9: the nonce of an AI seat of an online match is not drawn: it
    /// follows from the match, the round and the seat, so that every client
    /// works out the same one. Plans are committed in attempt 0 (a replay
    /// exchanges nothing again), so that is the attempt of the nonce; the
    /// ban phase is round 0.
    fn commit(&mut self, ctx: &mut Ctx<'_>, slot: Slot, plan: Vec<u8>) {
        let Some(exchange) = self.exchange() else {
            return;
        };
        let (kind, round) = (exchange.kind, exchange.round);
        let ai_seat_online = self.mode == PlayMode::Online
            && self
                .player(slot)
                .is_some_and(|player| player.kind == SeatKind::Ai);
        let nonce = if ai_seat_online {
            ai_nonce(&self.match_id, round, 0, slot.0)
        } else {
            let mut nonce = Nonce([0; 32]);
            ctx.random.fill(&mut nonce.0);
            nonce
        };
        let commitment = plan_commitment(&self.match_id, round, 0, kind, slot.0, &nonce, &plan);
        if let Some(exchange) = self.exchange_mut() {
            exchange.secrets.push(FilePlan {
                slot: slot.0,
                nonce,
                plan,
            });
        }
        self.seat_says(
            ctx,
            slot,
            Message::Commit(wire::Commit {
                from: slot.0,
                round,
                attempt: 0,
                phase: kind,
                commitment,
            }),
        );
    }

    /// A message of the plan exchange from the seat in `slot` of this
    /// client, the local player's or an AI's: it is handed in as every such
    /// message is when it arrives, and said to the other clients if a
    /// person sits there. An AI seat's is only handed in: nobody listens to
    /// it (section 4.3).
    fn seat_says(&mut self, ctx: &mut Ctx<'_>, slot: Slot, message: Message) {
        let said = self
            .player(slot)
            .is_some_and(|player| player.kind == SeatKind::Person);
        if said {
            ctx.outgoing.push(message.clone());
        }
        self.hear(ctx, &message);
    }

    /// R7.8: a `Commit` arrived. The first one of a player stands: "after
    /// this the plan cannot change".
    pub(super) fn hear_commit(&mut self, ctx: &mut Ctx<'_>, commit: &wire::Commit) {
        let slot = Slot(commit.from);
        if self.is_out(slot) {
            return;
        }
        let Some(exchange) = self.exchange_mut() else {
            return;
        };
        let expected = (exchange.round, 0, exchange.kind);
        if (commit.round, commit.attempt, commit.phase) != expected
            || exchange.revealing
            || exchange.has_committed(slot)
        {
            return;
        }
        exchange.commitments.push((slot, commit.commitment));
        self.log(
            ctx,
            EventKind::PlanCommitted {
                player: slot,
                commitment: commit.commitment,
            },
        );
    }

    /// R7.9: a `Reveal` arrived. It is of use only once every commitment is
    /// in, from a player whose commitment is held, once, and only while that
    /// player is in the match: one heard after its sender is out is ignored
    /// (Q316), so every client, hearing the host's messages in one order,
    /// goes through the same plans.
    pub(super) fn hear_reveal(&mut self, reveal: &wire::Reveal) {
        let slot = Slot(reveal.from);
        if self.is_out(slot) {
            return;
        }
        let Some(exchange) = self.exchange_mut() else {
            return;
        };
        let expected = (exchange.round, 0, exchange.kind);
        if (reveal.round, reveal.attempt, reveal.phase) != expected
            || !exchange.revealing
            || !exchange.has_committed(slot)
            || exchange.has_revealed(slot)
        {
            return;
        }
        let place = exchange
            .reveals
            .partition_point(|held| held.slot < reveal.from);
        exchange.reveals.insert(
            place,
            FilePlan {
                slot: reveal.from,
                nonce: reveal.nonce,
                plan: reveal.plan.clone(),
            },
        );
    }

    /// One step of what follows from the exchange as it stands; `true` when
    /// something moved.
    pub(super) fn exchange_step(&mut self, ctx: &mut Ctx<'_>) -> bool {
        // R7.9: after the ban phase the host waits 2 s and then sends
        // `Phase` (1, 0, build).
        if let MatchPhase::Ban(ban) = &self.phase
            && let Some(shown) = &ban.shown
        {
            if shown.left_ms > 0 || !self.paces() {
                return false;
            }
            self.say_phase(ctx, (1, 0, PhaseKind::Build));
            return true;
        }
        let Some(exchange) = self.exchange() else {
            return false;
        };
        let in_the_match = self.slots_in_the_match();
        if !exchange.revealing {
            if self.ai_seats_commit(ctx) {
                return true;
            }
            let Some(exchange) = self.exchange() else {
                return false;
            };
            if in_the_match
                .iter()
                .all(|slot| exchange.has_committed(*slot))
            {
                self.start_reveal(ctx);
                return true;
            }
            return false;
        }
        if in_the_match.iter().all(|slot| exchange.has_revealed(*slot)) {
            self.resolve(ctx);
            return true;
        }
        false
    }

    /// Section 8.12: an AI seat "locks in as soon as every human player has
    /// locked in", with its level's plan for the round, and never bans.
    /// The seats commit in slot order, so their nonces are drawn in slot
    /// order (section 13.5). `true` when a seat committed.
    fn ai_seats_commit(&mut self, ctx: &mut Ctx<'_>) -> bool {
        let Some(exchange) = self.exchange() else {
            return false;
        };
        let kind = exchange.kind;
        let waiting_for_a_person = !self.yet_to_commit(exchange, SeatKind::Person).is_empty();
        if waiting_for_a_person {
            return false;
        }
        let to_commit = self.yet_to_commit(exchange, SeatKind::Ai);
        for slot in &to_commit {
            let plan = match kind {
                PhaseKind::Build => {
                    let Some(player) = self.player(*slot) else {
                        continue;
                    };
                    let opponent = self.opponent_read_by(*slot);
                    encode_round_plan(&ai::plan_round(
                        &self.state,
                        &self.match_id,
                        *slot,
                        player.level,
                        &opponent,
                    ))
                }
                PhaseKind::Ban | PhaseKind::Replay => encode_ban_list(&[]),
            };
            self.commit(ctx, *slot, plan);
        }
        !to_commit.is_empty()
    }

    /// R7.9: every commitment of the players still in the match is held:
    /// the Reveal state begins, and this client reveals what it kept.
    fn start_reveal(&mut self, ctx: &mut Ctx<'_>) {
        let Some(exchange) = self.exchange_mut() else {
            return;
        };
        exchange.revealing = true;
        let (kind, round) = (exchange.kind, exchange.round);
        let mut secrets = std::mem::take(&mut exchange.secrets);
        secrets.sort_by_key(|secret| secret.slot);
        // Reveal is a state of a round (section 4.1): the ban phase has
        // none, its Draft/ban screen only goes from "confirmed" to
        // "revealed".
        if kind == PhaseKind::Build {
            self.log(
                ctx,
                EventKind::PhaseStarted {
                    phase: PhaseName::Reveal,
                },
            );
        }
        for secret in secrets {
            let slot = Slot(secret.slot);
            // R7.9: "the client of a player who is out sends neither".
            if self.is_out(slot) {
                continue;
            }
            self.seat_says(
                ctx,
                slot,
                Message::Reveal(wire::Reveal {
                    from: secret.slot,
                    round,
                    attempt: 0,
                    phase: kind,
                    nonce: secret.nonce,
                    plan: secret.plan,
                }),
            );
        }
    }

    /// R7.9: every plan is revealed. The players are gone through in slot
    /// order: commitment, decoding, validation, applying. Then R7.11
    /// applies to the plans that are invalid, and the battle is created or
    /// the bans are shown.
    fn resolve(&mut self, ctx: &mut Ctx<'_>) {
        let Some(exchange) = self.exchange() else {
            return;
        };
        let (kind, round) = (exchange.kind, exchange.round);
        let reveals = exchange.reveals.clone();
        let commitments = exchange.commitments.clone();
        // Section 13.3: the file holds what was revealed, valid or not.
        match kind {
            PhaseKind::Build => {
                let out_at_build = self.out_at_build.clone();
                self.record
                    .add_round(round, reveals.clone(), &self.robin.pairs, out_at_build);
            }
            PhaseKind::Ban | PhaseKind::Replay => self.record.set_bans(reveals.clone()),
        }
        let revealed = self.apply_reveals(ctx, kind, round, &reveals, &commitments);

        // R16.10: the vote over every valid list decides the banned set; in
        // a duel that is every named kind (R8.29).
        if kind != PhaseKind::Build {
            let banned = match_bans(
                &self.match_id,
                &revealed.ban_lists,
                self.state.players.len(),
            );
            apply_bans(&mut self.state, &banned);
        }

        // R7.11: "every player whose plan is invalid forfeits". If that
        // decides the match, as it always does in a duel, "the battle is
        // not run".
        if !revealed.invalid.is_empty() {
            self.forfeit(ctx, &revealed.invalid, OutReason::InvalidPlan);
            if self.is_over() {
                return;
            }
        }
        match kind {
            // With two or more teams left "the round goes on without the
            // players who forfeited" (A176): they are out, so the battle
            // has no units of theirs (R8.14), and its seeds are made from
            // the nonces of the plans that passed.
            PhaseKind::Build => self.begin_battle(ctx, round, 0, revealed.nonces),
            PhaseKind::Ban | PhaseKind::Replay => self.show_bans(ctx, revealed.bans),
        }
    }

    /// R7.9: goes through the revealed plans of a phase, in slot order:
    /// each is checked against its player's commitment, decoded, validated
    /// and applied ([`Match::check_and_apply`]), and written to the log as
    /// `plan_revealed` or `plan_invalid`. A ban list is only gathered: the
    /// vote applies them (R16.10).
    fn apply_reveals(
        &mut self,
        ctx: &mut Ctx<'_>,
        kind: PhaseKind,
        round: u32,
        reveals: &[FilePlan],
        commitments: &[(Slot, Commitment)],
    ) -> Revealed {
        let mut revealed = Revealed::default();
        // Section 13.2: `card_offered`, "before the first plan is applied".
        let offer = match kind {
            PhaseKind::Build => self.state.offer.clone(),
            PhaseKind::Ban | PhaseKind::Replay => None,
        };
        if let Some(offer) = &offer {
            self.log(
                ctx,
                EventKind::CardOffered {
                    cards: offer.cards.clone(),
                },
            );
        }
        for reveal in reveals {
            let slot = Slot(reveal.slot);
            let commitment = commitments
                .iter()
                .find(|(held, _)| *held == slot)
                .map(|(_, commitment)| *commitment);
            match self.check_and_apply(kind, round, commitment, reveal) {
                Ok(Applied::Plan { plan, gold_after }) => {
                    revealed.nonces.push((slot, reveal.nonce));
                    let taken = offer.as_ref().map(|_| self.card_taken(slot, &plan));
                    self.log(
                        ctx,
                        EventKind::PlanRevealed {
                            player: slot,
                            plan,
                            gold_after,
                        },
                    );
                    // Section 13.2: `card_taken`, in a round with an offer.
                    if let Some(taken) = taken {
                        self.log(ctx, taken);
                    }
                }
                Ok(Applied::Bans(kinds)) => {
                    revealed
                        .bans
                        .extend(kinds.iter().map(|kind| RevealedBan { slot, kind: *kind }));
                    revealed.ban_lists.push(kinds);
                }
                Err((reason, index)) => {
                    revealed.invalid.push(slot);
                    self.log(
                        ctx,
                        EventKind::PlanInvalid {
                            player: slot,
                            reason,
                            index,
                        },
                    );
                }
            }
        }
        revealed
    }

    /// R7.9: the bans are applied, and the ban phase shows every player's
    /// for 2 s before the first build phase.
    fn show_bans(&mut self, ctx: &mut Ctx<'_>, bans: Vec<RevealedBan>) {
        // "bans_revealed ... the ban phase ends": written when the bans are
        // applied; the 2 s of showing them follow.
        self.log(
            ctx,
            EventKind::BansRevealed {
                banned: self.state.banned.clone(),
            },
        );
        if let MatchPhase::Ban(ban) = &mut self.phase {
            ban.shown = Some(ShownBans {
                bans,
                left_ms: FLOW_CONSTANTS.show_bans_ms,
            });
        }
    }

    /// Section 13.2: the `card_taken` of the player in `slot`, whose `plan`
    /// was just applied in a round with an offer: the card the plan took,
    /// which is the last the player holds, with the kind it records
    /// (R20.7), or a skip (R20.6).
    fn card_taken(&self, slot: Slot, plan: &RoundPlan) -> EventKind {
        let held = (plan.card != RoundPlan::NO_CARD)
            .then(|| self.state.player(slot)?.cards.last().copied())
            .flatten();
        EventKind::CardTaken {
            player: slot,
            card: held.map(|held| held.card),
            kind: held.and_then(|held| held.kind),
        }
    }

    /// R7.9 for one revealed plan: "it recomputes the commitment from the
    /// received N and P and compares, decodes P, and validates and applies
    /// it (R8.22, or R8.29 for bans)"; a ban list is only validated here,
    /// and applied by the vote (R16.10). The error is the reason the plan is
    /// invalid (R7.11) and the index of the failing entry.
    fn check_and_apply(
        &mut self,
        kind: PhaseKind,
        round: u32,
        commitment: Option<Commitment>,
        reveal: &FilePlan,
    ) -> Result<Applied, (PlanInvalidReason, Option<u32>)> {
        let slot = Slot(reveal.slot);
        let recomputed = plan_commitment(
            &self.match_id,
            round,
            0,
            kind,
            reveal.slot,
            &reveal.nonce,
            &reveal.plan,
        );
        if commitment != Some(recomputed) {
            return Err((PlanInvalidReason::Commitment, None));
        }
        match kind {
            PhaseKind::Build => {
                let plan = decode_round_plan(&reveal.plan).map_err(|error| (error.into(), None))?;
                let gold_after = apply_plan(&mut self.state, slot, &plan)
                    .map_err(|error| (error.fault.into(), error.index))?;
                Ok(Applied::Plan { plan, gold_after })
            }
            PhaseKind::Ban | PhaseKind::Replay => {
                let numbers =
                    decode_ban_list(&reveal.plan).map_err(|error| (error.into(), None))?;
                // The list only names kinds: the vote over every list
                // bans them (R16.10).
                let picks = validate_ban_list_up_to(&numbers, self.state.rules.bans_per_player)
                    .map_err(|error| (error.fault.into(), error.index))?;
                Ok(Applied::Bans(picks))
            }
        }
    }
}
