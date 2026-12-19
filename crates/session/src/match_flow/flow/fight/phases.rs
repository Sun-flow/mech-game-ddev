//! The host's `Phase` during and after a round's battle (SPECS.md rule
//! R7.7): which one follows from the Result screen, how it is entered when
//! it arrives, and how the client of a player who is out follows a later
//! one (treemom, 2026-12-11).

use protocol::envelope::FROM_HOST;
use protocol::match_file::AttemptStatus;
use protocol::message::{self as wire, PhaseKind};

use crate::match_flow::flow::Ctx;
use crate::match_flow::flow::game::{Match, MatchPhase};

impl Match {
    /// R7.7: the one `Phase` that follows from the match's state, if one
    /// does: the first build phase once the bans are applied and shown
    /// (R7.9), or what follows the Result screen
    /// ([`Match::phase_after_result`]). None follows from a build phase or
    /// from Game over.
    pub(in crate::match_flow::flow) fn phase_that_follows(&self) -> Option<(u32, u8, PhaseKind)> {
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
    pub(super) fn phase_after_result(&self) -> Option<(u32, u8, PhaseKind)> {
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
    pub(in crate::match_flow::flow) fn out_player_may_follow(
        &self,
        asked: (u32, u8, PhaseKind),
    ) -> bool {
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
    pub(super) fn out_player_follows(
        &mut self,
        ctx: &mut Ctx<'_>,
        asked: (u32, u8, PhaseKind),
    ) -> bool {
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
    pub(in crate::match_flow::flow) fn hear_phase(
        &mut self,
        ctx: &mut Ctx<'_>,
        said: &wire::Phase,
    ) {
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
