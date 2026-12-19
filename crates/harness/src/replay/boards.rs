//! Replaying a round of a round robin (SPECS.md sections 16.3 and 16.9):
//! its pairs, each attempt's boards, and the round's digest.
//!
//! "A round robin's pairs are those of the round's `pairs`; a replay works
//! none out", and it creates each board by R16.6, with the function
//! `session` runs a match with, as the re-run of a mismatch report does. The boards are
//! independent states (R16.6), so each is run on its own, one after another
//! in board order.

use ai::LastRound;
use protocol::event::PairingBoard;
use protocol::hash::{round_digest, to_hex};
use protocol::match_file::{AttemptStatus, FileAttempt, FileRound};
use protocol::message::SeatKind;
use protocol::{Nonce, StateDigest};
use session::match_flow::{board_result, counted_units, create_board};
use sim::rules::{RoundResult, apply_round_result, record_experience};
use sim::{BattleState, Slot};

use super::{Fought, Replaying};

/// A board whose battle is over: who fought on it, its final state and its
/// result (R16.8).
type EndedBoard = (PairingBoard, BattleState, RoundResult);

impl Replaying<'_> {
    /// Section 16.9: one line `pairs ROUND BOARD SEAT0 SEAT1 KIND` per
    /// board, in board order: "the slots of board seats 0 and 1, and KIND
    /// `pair`, or `copy` when board seat 1 is a copy of that player".
    pub(super) fn pairs_lines(&mut self, round: u32, pairs: &[PairingBoard]) {
        for pair in pairs {
            let kind = if pair.copy { "copy" } else { "pair" };
            self.out.lines.push_str(&format!(
                "pairs {round} {} {} {} {kind}\n",
                pair.board, pair.seat0.0, pair.seat1.0
            ));
        }
    }

    /// The attempts of a round of a round robin whose plans were all valid.
    pub(super) fn boards_round(
        &mut self,
        file_round: &FileRound,
        pairs: &[PairingBoard],
        nonces: &[(Slot, Nonce)],
    ) {
        for attempt in &file_round.attempts {
            self.boards_attempt(file_round.round, attempt, pairs, nonces);
        }
    }

    /// One attempt of a round: every board in board order, its digest
    /// lines and, unless the attempt never finished, its result line; then
    /// the `round` line and the comparison with the file.
    fn boards_attempt(
        &mut self,
        round: u32,
        attempt: &FileAttempt,
        pairs: &[PairingBoard],
        nonces: &[(Slot, Nonce)],
    ) {
        // "An attempt with `status` 4 has every board run to the tick the
        // file records, or to its end if that comes first, and gets
        // `digest` lines and no `result` or `round` line."
        let unfinished = attempt.status == AttemptStatus::NotFinished;
        let stop_at = unfinished.then_some(attempt.final_tick);
        self.put_out_all(&attempt.out);
        let mut ended: Vec<EndedBoard> = Vec::new();
        let mut digests: Vec<StateDigest> = Vec::new();
        for pair in pairs {
            let (_, battle) = create_board(
                &self.state,
                &self.file.match_id,
                attempt.attempt,
                pair,
                nonces,
            );
            let Fought {
                battle,
                final_digest,
                over,
            } = self.fight(battle, round, attempt.attempt, Some(pair.board), stop_at);
            if unfinished || !over {
                continue;
            }
            let result = board_result(pair, &battle);
            let (outcome, winner) = crate::outcome_and_winner(&result);
            self.out.lines.push_str(&format!(
                "result {round} {} {outcome} {winner} {}\n",
                attempt.attempt, pair.board
            ));
            digests.push(final_digest);
            ended.push((*pair, battle, result));
        }
        if unfinished {
            return;
        }
        // Section 16.9: the attempt holds "the tick on which its last board
        // ended" and the digest of every board's final digest.
        let tick = ended
            .iter()
            .map(|(_, battle, _)| battle.tick)
            .max()
            .unwrap_or(0);
        let digest = round_digest(&digests);
        if tick != attempt.final_tick || digest != attempt.digest {
            self.differ(format!(
                "round {round} attempt {}: the replay ends at tick {tick} with digest {}, the file has tick {} with digest {}",
                attempt.attempt,
                to_hex(&digest.0),
                attempt.final_tick,
                to_hex(&attempt.digest.0),
            ));
        }
        // R16.8: "LP changes are applied, all at once, only when the round
        // is verified." Each player is a real player of one board.
        if attempt.status == AttemptStatus::Verified {
            for (_, _, result) in &ended {
                apply_round_result(&mut self.state, result);
            }
            // R17.9, R16.5: experience goes into the packs of the boards'
            // real players, with the statistics; a copy's counts for
            // nobody.
            let counted = counted_units(ended.iter().map(|(pair, battle, _)| (pair, battle)));
            record_experience(&mut self.state, &counted);
            self.remember_boards_for_the_ai(&ended);
        }
        let mut players: Vec<(Slot, i32)> = self
            .state
            .players
            .iter()
            .map(|player| (player.slot, player.lp))
            .collect();
        players.sort_by_key(|(slot, _)| *slot);
        let lp: String = players.iter().map(|(_, lp)| format!(" {lp}")).collect();
        self.out.lines.push_str(&format!(
            "round {round} {} {tick} {}{lp}\n",
            attempt.attempt,
            to_hex(&digest.0)
        ));
    }

    /// Section 16.3: after a round that counted, the counter-picking
    /// builder of an AI seat "counts as the opposing army the units it
    /// fought in the last battle that counted, a copy's included": those of
    /// the board it was a real player of.
    fn remember_boards_for_the_ai(&mut self, ended: &[EndedBoard]) {
        for seat in &self.file.seats {
            if seat.kind != SeatKind::Ai {
                continue;
            }
            let slot = Slot(seat.slot);
            let Some(player) = self.state.player(slot) else {
                continue;
            };
            let own = ended
                .iter()
                .find(|(pair, _, _)| pair.seat0 == slot || (pair.seat1 == slot && !pair.copy));
            let Some((_, battle, result)) = own else {
                continue;
            };
            let known = LastRound::of_battle(battle, result, player.team);
            match self.last_rounds.iter_mut().find(|(held, _)| *held == slot) {
                Some((_, last)) => *last = known,
                None => self.last_rounds.push((slot, known)),
            }
        }
    }
}
