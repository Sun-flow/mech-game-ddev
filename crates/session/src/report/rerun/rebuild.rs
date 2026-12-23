//! The battle of a round and attempt, built again from the match file
//! (SPECS.md sections 13.3, 13.4 and 16.9).
//!
//! The rules of rebuilding a match from its file are the stepper's
//! ([`crate::replay`]), which the replay in the game drives too. What is
//! here is the re-run's own part: which round, attempt and board the
//! request asks for, that the rounds before it are counted without being
//! shown, and that a round robin's board is that of the pair and the
//! players out the request holds.

use crate::replay::{BattleRun, Stepper};
use crate::report::request::ReportRequest;

/// The battle of the request's round and attempt as it was created (R8.14),
/// before any tick, with the request's fault injection (section 13.7): in a
/// round robin that of the request's board (R16.6), in every other mode the
/// round's one battle, whose board is 0. `None` when the request does not
/// give one: an unknown layout or wall layout, a round or attempt the file
/// does not hold, rounds out of order, a plan of that round that is not
/// valid and ended the match (R7.11), or a board that is not the mode's or
/// is in none of the request's pairs.
///
/// Section 16.9: "in every mode the verified attempt of each earlier round
/// is run again first and counted, in a round robin on the boards of that
/// round's `pairs` in the file, with the fault injection (13.7), as they ran
/// on this client", because a later plan may spend the gold of cards and
/// buy the levels those battles gave.
///
/// Outside a round robin the players of the attempt's `out` in the file are
/// put out before its battle is created. A round robin's re-run "puts out
/// the players it was handed and creates the board of the pair it was
/// handed": of the round asked for, the file's own pairs and the attempt's
/// `out` are not read.
pub(super) fn battle_of(request: &ReportRequest) -> Option<BattleRun> {
    let file = &request.match_file;
    let mut stepper = Stepper::start(file, request.corrupt_tick)?;
    let round_robin = stepper.is_round_robin();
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
