//! The battle of a round and attempt, built again from the match file
//! (SPECS.md sections 13.3, 13.4 and 16.9).
//!
//! The rules of rebuilding a match from its file are the stepper's
//! ([`crate::replay`]), which the replay in the game drives too. What is
//! here is the re-run's own part: which round, attempt and board the
//! request asks for, that the rounds before it are counted without being
//! shown, and that a round robin's board is that of the pair and the
//! players out the request holds.

use sim::LayoutId;

use crate::replay::{BattleRun, Stepper};
use crate::report::request::ReportRequest;

/// The battle of the request's round and attempt as it was created (R8.14),
/// before any tick, with the request's fault injection (section 13.7): in a
/// round robin that of the request's board (R16.6), in every other mode the
/// round's one battle, whose board is 0. `None` when the request does not
/// give one: an unknown layout or wall layout, a round or attempt the file
/// does not hold, rounds out of order, a plan of that round that is not
/// valid, or a board that is not the mode's or is in none of the request's
/// pairs.
///
/// Outside a round robin the players of the attempt's `out` in the file
/// are put out before its battle is created, and where a result shapes the
/// next round, the battles of the earlier rounds that counted are run again
/// to get their results, with the request's fault injection, as they ran on
/// this client. A free-for-all has no life points (R16.3), so there nothing
/// earlier is run.
///
/// A round robin's board needs no earlier result either (section 16.9): the
/// re-run "applies the plans of the file's rounds up to this one, in order,
/// as a replay does ..., then puts out the players it was handed and
/// creates the board of the pair it was handed". The file's own pairs and
/// the attempt's `out` are not read for it.
pub(super) fn battle_of(request: &ReportRequest) -> Option<BattleRun> {
    let file = &request.match_file;
    let mut stepper = Stepper::start(file, request.corrupt_tick)?;
    let round_robin = stepper.state().layout == LayoutId::Rr8;
    if !round_robin && request.board != 0 {
        return None;
    }
    for file_round in &file.rounds {
        let begun = stepper.build_phase(file_round)?;
        if file_round.round != request.round {
            stepper.count_round(&begun, file_round);
            continue;
        }
        let held = file_round
            .attempts
            .iter()
            .find(|held| held.attempt == request.attempt)?;
        if !round_robin {
            return stepper.battle(&begun, held);
        }
        let pair = request
            .pairs
            .iter()
            .find(|pair| pair.board == request.board)?;
        return stepper.board(&begun, request.attempt, pair, &request.out);
    }
    None
}
