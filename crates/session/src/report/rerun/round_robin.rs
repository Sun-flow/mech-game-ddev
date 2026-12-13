//! One board of a round robin, built again from the match file and what
//! the client held of the round (SPECS.md sections 16.3 and 16.9).
//!
//! "The re-run of a round robin's board is handed, besides the match file
//! and the digests, two things the client holds, which the match file
//! records too: the round's pairs (R16.4, R16.5) and the players who were
//! out when that attempt's boards were created (R16.6) ... It applies the plans of the
//! file's rounds up to this one, in order, as a replay does (a player whose
//! plan is not valid is out, R7.11), then puts out the players it was
//! handed and creates the board of the pair it was handed, by R16.6. Gold
//! does not depend on any result (R8.20), so no earlier round's pairs are
//! worked out and no earlier board is run" (section 16.9).

use sim::BattleState;
use sim::rules::{MatchState, begin_round, put_out};

use super::rebuild::apply_round_plans;
use crate::match_flow::create_board;
use crate::report::request::ReportRequest;

/// The battle of the request's board, round and attempt, a round robin
/// whose match state after the ban phase is `state`, as it was created
/// (R16.6), before any tick and before the fault injection. `None` when
/// the request does not give one: a round or attempt the file does not
/// hold, rounds out of order, a plan of that round that is not valid, or a
/// board that is in none of the request's pairs.
pub(super) fn board_of(mut state: MatchState, request: &ReportRequest) -> Option<BattleState> {
    let file = &request.match_file;
    for file_round in &file.rounds {
        begin_round(&mut state);
        if state.round != file_round.round {
            return None;
        }
        // The nonce of every plan applied this round: "a player with no
        // plan applied this round adds no N" (R16.6).
        let nonces = apply_round_plans(&mut state, &file_round.plans);
        if file_round.round != request.round {
            continue;
        }
        file_round
            .attempts
            .iter()
            .find(|held| held.attempt == request.attempt)?;
        let nonces = nonces?;
        let pair = request
            .pairs
            .iter()
            .find(|pair| pair.board == request.board)?;
        // R16.6: "a player who goes out after [the pairs] were worked out
        // has no units on their board, which is fought all the same, and a
        // copy of such a player is still their army as it stood": the
        // plans stay applied.
        for slot in &request.out {
            put_out(&mut state, *slot);
        }
        let (_, battle) = create_board(&state, &file.match_id, request.attempt, pair, &nonces);
        return Some(battle);
    }
    None
}
