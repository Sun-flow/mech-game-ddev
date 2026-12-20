//! The lines only a round robin has in the output of `run` (SPECS.md
//! section 16.9): a round's pairs, each board's result, and the round's
//! digest and life points.
//!
//! "A round robin's pairs are those of the round's `pairs`; a replay works
//! none out". The boards are independent states (R16.6), so each is run on
//! its own, one after another in board order, by the code that runs the one
//! battle of every other mode (`Replaying::attempt`).

use protocol::StateDigest;
use protocol::event::PairingBoard;
use protocol::hash::to_hex;
use sim::rules::RoundResult;

use super::Replaying;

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

    /// Section 16.9: `result ROUND ATTEMPT OUTCOME WINNER_TEAM BOARD`, the
    /// result of the board of `pair`, which is over (R16.8).
    pub(super) fn board_result_line(
        &mut self,
        round: u32,
        attempt: u8,
        pair: &PairingBoard,
        result: &RoundResult,
    ) {
        let (outcome, winner) = crate::outcome_and_winner(result);
        self.out.lines.push_str(&format!(
            "result {round} {attempt} {outcome} {winner} {}\n",
            pair.board
        ));
    }

    /// Section 16.9: `round ROUND ATTEMPT TICK HEX LP...`, after the boards
    /// of an attempt that finished: the tick on which its last board ended,
    /// the digest of every board's final digest, and every player's life
    /// points after the round in slot order.
    pub(super) fn round_line(&mut self, round: u32, attempt: u8, tick: u32, digest: &StateDigest) {
        let lp = self.life_points_words();
        self.out.lines.push_str(&format!(
            "round {round} {attempt} {tick} {}{lp}\n",
            to_hex(&digest.0)
        ));
    }
}
