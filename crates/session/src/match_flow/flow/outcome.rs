//! How a match ends other than on life points: surrender, forfeit, a gone
//! player and leaving, and the entry into Game over (SPECS.md sections 4.1,
//! 7.6 and 8.11, rules R7.21 and R8.30).

use protocol::Message;
use protocol::event::{EventKind, MatchEndReason, PhaseName};
use protocol::match_file::{FileEndReason, MatchOutcome, OutReason};
use protocol::message as wire;
use sim::rules::{MatchDecision, match_decision, put_out};
use sim::{Slot, TeamId};

use super::Ctx;
use super::game::{Match, MatchPhase};
use super::placings::{OutHow, file_placings};
use crate::view::MatchEnd;

/// The `reason` of the `match_ended` event for the reason field 9 of the
/// match file holds (sections 13.2 and 13.3). The file has no reason for a
/// match that could not be verified; the event names it.
fn event_reason(reason: FileEndReason) -> MatchEndReason {
    match reason {
        FileEndReason::None => MatchEndReason::NotVerified,
        FileEndReason::LifePoints => MatchEndReason::Lp,
        FileEndReason::Surrender => MatchEndReason::Surrender,
        FileEndReason::Forfeit => MatchEndReason::Forfeit,
        FileEndReason::BothOut => MatchEndReason::BothOut,
        FileEndReason::BothInvalid => MatchEndReason::BothInvalid,
    }
}

/// The end of a match in `round` that names no player as out.
pub(super) fn match_end(
    outcome: MatchOutcome,
    winner_team: Option<TeamId>,
    reason: FileEndReason,
    round: u32,
) -> MatchEnd {
    MatchEnd {
        outcome,
        winner_team,
        reason,
        out_slot: None,
        out_reason: OutReason::None,
        round,
    }
}

impl Match {
    /// R7.21: a surrender takes effect: "that player is out (R8.30) and, in
    /// a duel, the match is over with the other player as winner". One for
    /// a match that is decided, or from a player who is already out, is
    /// ignored.
    pub(super) fn surrender(&mut self, ctx: &mut Ctx<'_>, slot: Slot) {
        if self.decided.is_some() || self.is_out(slot) {
            return;
        }
        self.log_in_battle(ctx, EventKind::Surrender { player: slot });
        put_out(&mut self.state, slot);
        self.picture_planning();
        self.note_who_went_out(OutHow::Surrender);
        self.decide_after_out(
            ctx,
            FileEndReason::Surrender,
            slot,
            OutReason::None,
            FileEndReason::BothOut,
        );
    }

    /// Section 4.1: the players in `slots` forfeit, in that order, for
    /// `reason`: each is out, "as after a surrender, with the reason shown
    /// and logged". Nothing happens in a match that is decided (R8.30).
    pub(super) fn forfeit(&mut self, ctx: &mut Ctx<'_>, slots: &[Slot], reason: OutReason) {
        if self.decided.is_some() {
            return;
        }
        let mut first = None;
        for slot in slots {
            if self.is_out(*slot) {
                continue;
            }
            self.log_in_battle(
                ctx,
                EventKind::Forfeit {
                    player: *slot,
                    reason,
                },
            );
            put_out(&mut self.state, *slot);
            first = first.or(Some(*slot));
        }
        self.picture_planning();
        self.note_who_went_out(OutHow::Forfeit(reason));
        let Some(first) = first else {
            return;
        };
        // R7.11: "If that leaves no team in the match (both plans of a duel
        // were invalid), the match is a draw."
        let draw = if reason == OutReason::InvalidPlan {
            FileEndReason::BothInvalid
        } else {
            FileEndReason::BothOut
        };
        self.decide_after_out(ctx, FileEndReason::Forfeit, first, reason, draw);
    }

    /// R8.30: after a player was put out, asks whether the match is
    /// decided, and ends it if so: won by the one team left for `reason`,
    /// with the player who went out named; or, with no team left, a draw
    /// for `draw_reason` that names nobody.
    fn decide_after_out(
        &mut self,
        ctx: &mut Ctx<'_>,
        reason: FileEndReason,
        out_slot: Slot,
        out_reason: OutReason,
        draw_reason: FileEndReason,
    ) {
        let round = self.state.round;
        match match_decision(&self.state) {
            MatchDecision::Undecided => {}
            MatchDecision::Won(team) => self.end_match(
                ctx,
                MatchEnd {
                    out_slot: Some(out_slot),
                    out_reason,
                    ..match_end(MatchOutcome::Won, Some(team), reason, round)
                },
            ),
            MatchDecision::Draw => {
                self.end_match(ctx, match_end(MatchOutcome::Draw, None, draw_reason, round))
            }
        }
    }

    /// Section 7.6: every player who is gone and still in the match
    /// forfeits, in slot order, each for the reason they are gone.
    pub(super) fn gone_players_forfeit(&mut self, ctx: &mut Ctx<'_>) {
        let gone: Vec<Slot> = self.players.iter().map(|player| player.slot).collect();
        self.forfeit_gone(ctx, &gone);
    }

    /// The players of `slots` who are gone and still in the match forfeit,
    /// in that order, each for the reason they are gone: at the end of a
    /// Result screen all of them (section 7.6), and in Battle, with three
    /// or more players, those gone before their `last` digest arrived
    /// (R7.13). The battle goes on with their units in it, as after a
    /// surrender (R7.21). `true` when a player went out with it.
    pub(super) fn forfeit_gone(&mut self, ctx: &mut Ctx<'_>, slots: &[Slot]) -> bool {
        let mut went_out = false;
        for slot in slots {
            let gone = self.player(*slot).and_then(|player| player.gone);
            if let Some(reason) = gone
                && !self.is_out(*slot)
            {
                self.forfeit(ctx, &[*slot], reason);
                went_out |= self.is_out(*slot);
            }
        }
        went_out
    }

    /// Game over (section 4.1): the match ends as `end` says, on "the first
    /// match-ending event" this client handles (R7.21); later ones change
    /// nothing. The match file is handed over with its outcome.
    pub(super) fn end_match(&mut self, ctx: &mut Ctx<'_>, end: MatchEnd) {
        if self.is_over() {
            return;
        }
        // Section 13.3: an attempt whose status never became final keeps
        // "the tick it had reached".
        if let MatchPhase::Fight(fight) = &self.phase {
            self.record.set_progress(fight.ticks());
        }
        self.decided = Some(end);
        self.phase = MatchPhase::GameOver(end);
        // Section 10.10: the escape menu closes on Game over, and nothing
        // is left that could be paused.
        self.paused = false;
        // R16.11 and section 16.7: every player's place, in `match_ended`
        // and in the match file.
        let placings = self.placings(end.winner_team);
        self.record
            .set_outcome(&end, file_placings(&placings), &self.state);
        self.placings.clone_from(&placings);
        self.log(
            ctx,
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver,
            },
        );
        // "rounds (how many were played)": the rounds that reached a
        // battle.
        let rounds = u32::try_from(self.summaries.len()).unwrap_or(u32::MAX);
        self.log(
            ctx,
            EventKind::MatchEnded {
                outcome: end.outcome,
                winner_team: end.winner_team,
                reason: event_reason(end.reason),
                rounds,
                placings,
            },
        );
        ctx.pending.match_files.push(self.record.file());
    }

    /// Section 7.6: a player is gone. In Ban, Build and Reveal they forfeit
    /// at once; in Battle R7.13 applies: the battle finishes, and with
    /// three or more players the network side, which holds the digests,
    /// has them forfeit at once unless their `last` digest arrived
    /// ([`Match::forfeit_gone`]); in Result they forfeit when the screen
    /// ends, unless the round already settled the match; on Game over only
    /// the rematch is lost. A client told that
    /// it is gone itself forfeits at once, wherever it is.
    ///
    /// A Result screen that is done, and only waits for the host's `Phase`
    /// (R7.22), has no end left to wait for: a player found gone then
    /// forfeits at once.
    pub(super) fn gone(&mut self, ctx: &mut Ctx<'_>, slot: Slot, reason: OutReason) {
        let Some(player) = self.player_mut(slot) else {
            return;
        };
        if player.gone.is_some() {
            return;
        }
        player.gone = Some(reason);
        // "In Result: if the round already settled the match (it is verified
        // and decided it, or it is not verified on attempt 1), nothing
        // changes."
        if self.decided.is_some() || self.is_out(slot) || self.not_verified_again() {
            return;
        }
        let at_once = match &self.phase {
            MatchPhase::Ban(_) | MatchPhase::Build(_) => true,
            MatchPhase::Fight(fight) => {
                slot == self.local_slot || fight.ended.as_ref().is_some_and(|ended| ended.done)
            }
            MatchPhase::GameOver(_) => false,
        };
        if at_once {
            self.forfeit(ctx, &[slot], reason);
        }
    }

    /// R7.21: "Leave match" in a match, and "Main menu" on Game over: what
    /// the match records before the session leaves it.
    ///
    /// - On Game over, and in a match with no person in it, nothing.
    /// - When the round on the Result screen already settled the match, the
    ///   match ends as that round decided it; a round not verified on
    ///   attempt 1 ends it with no winner (R7.12).
    /// - When the other player of a duel is gone, the match is settled:
    ///   that player forfeits.
    /// - On the Result screen, "where there is no surrender, ... the rules
    ///   for a gone player apply": the local player forfeits, having left.
    ///   Against the AI this is read the same way.
    /// - Otherwise it is "a surrender followed by leaving".
    pub(super) fn leave(&mut self, ctx: &mut Ctx<'_>) {
        if self.is_over() || !self.local_is_person() {
            return;
        }
        if let Some(end) = self.decided {
            self.end_match(ctx, end);
            return;
        }
        // Section 7.6 counts a round "not verified on attempt 1" as one
        // that settled the match too: it ends with no winner (R7.12),
        // whoever leaves first.
        if self.not_verified_again() {
            self.finish_result(ctx);
            return;
        }
        if self.others_are_gone() {
            self.gone_players_forfeit(ctx);
            return;
        }
        let on_result = matches!(&self.phase, MatchPhase::Fight(fight) if fight.ended.is_some());
        if on_result {
            self.forfeit(ctx, &[self.local_slot], OutReason::Left);
            return;
        }
        let surrender = Message::Surrender(wire::Surrender {
            from: self.local_slot.0,
        });
        self.say_and_hear(ctx, surrender);
    }
}
