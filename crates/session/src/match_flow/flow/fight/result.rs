//! The Result screen of a round (SPECS.md sections 7.5, 7.6 and 10.7,
//! rules R7.12 and R7.22): its 10 s, the players' `Continue`, and what its
//! end leads to.

use protocol::match_file::{FileEndReason, MatchOutcome};
use protocol::message::{self as wire, SeatKind};
use sim::Slot;

use super::Fight;
use crate::match_flow::flow::Ctx;
use crate::match_flow::flow::game::{Match, MatchPhase, timer_ms};
use crate::match_flow::flow::outcome::match_end;

impl Match {
    /// Lets the Result screen's 10 s run down, once the status is final.
    pub(in crate::match_flow::flow) fn count_result_clock(&mut self, elapsed_ms: u64) {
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
    pub(in crate::match_flow::flow) fn local_may_continue(&self) -> Option<(u32, u8)> {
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
    pub(in crate::match_flow::flow) fn hear_continue(&mut self, said: &wire::Continue) {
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
    pub(super) fn all_continued(&self, fight: &Fight) -> bool {
        self.players
            .iter()
            .filter(|player| player.kind == SeatKind::Person && player.gone.is_none())
            .all(|player| fight.continued.contains(&player.slot))
    }

    /// One step of what follows from the Result screen as it stands; `true`
    /// when something moved.
    pub(in crate::match_flow::flow) fn result_step(&mut self, ctx: &mut Ctx<'_>) -> bool {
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
            && let Some(next) = self.phase_after_result()
        {
            self.say_phase(ctx, next);
            return true;
        }
        false
    }

    /// R7.22 and section 7.6: the Result screen is done. A round that
    /// settled the match leads to Game over; otherwise a player who is gone
    /// forfeits now; and if the match goes on, the match file is handed
    /// over ("after every Result screen") and the host's `Phase` is
    /// awaited.
    pub(in crate::match_flow::flow) fn finish_result(&mut self, ctx: &mut Ctx<'_>) {
        let MatchPhase::Fight(fight) = &mut self.phase else {
            return;
        };
        let Some(ended) = &mut fight.ended else {
            return;
        };
        ended.done = true;
        let not_verified_again = self.not_verified_again();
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
}
