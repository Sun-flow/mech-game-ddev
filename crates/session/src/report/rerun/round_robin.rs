//! One board of a round robin, built again from the match file (SPECS.md
//! sections 16.3 and 16.9).
//!
//! A round of a round robin is fought as one battle per pair, and who is
//! paired with whom follows from the rounds before (R16.4). So the pairing
//! is replayed with the match state, by the rules the match itself uses
//! ([`crate::match_flow::PairingHistory`], [`crate::match_flow::create_board`]).
//!
//! "The file does not say when a player went out, so a replay, and the
//! re-run of section 13.4, work out each round's pairs taking a player who
//! is in the match and has no plan in that round's list as out from the
//! start of its build phase; the pairs of a round in which a player went
//! out during the build phase are therefore not always found again"
//! (section 16.9).

use protocol::MatchFile;
use protocol::event::PairingBoard;
use protocol::match_file::{AttemptStatus, FilePlan};
use protocol::{MatchId, Nonce};
use sim::rules::{MatchState, apply_round_result, begin_round, put_out};
use sim::{BattleState, RoundResult, Slot};

use super::rebuild::{apply_round_plans, is_in};
use super::ticks::run_to_end;
use crate::match_flow::{PairingHistory, board_result, create_board};

/// The battle of the board numbered `board` of `round` and `attempt` of
/// `file`, a round robin whose match state after the ban phase is `state`,
/// as it was created (R16.6), before any tick and before the fault
/// injection. `None` when the file does not give one: a round, attempt or
/// board it does not hold, rounds out of order, or a plan of that round
/// that is not valid.
///
/// The boards of the earlier rounds that counted are run again to get
/// their results, with the fault injection of `corrupt_tick`, as they ran
/// on this client (section 13.7).
pub(super) fn board_of(
    mut state: MatchState,
    file: &MatchFile,
    round: u32,
    attempt: u8,
    board: u8,
    corrupt_tick: Option<u32>,
) -> Option<BattleState> {
    let mut history = PairingHistory::default();
    for file_round in &file.rounds {
        begin_round(&mut state);
        if state.round != file_round.round {
            return None;
        }
        put_out_the_planless(&mut state, &file_round.plans);
        // R16.4: "at the start of each build phase n".
        let pairs = history.pair(&file.match_id, &state);
        let nonces = apply_round_plans(&mut state, &file_round.plans);
        if let Some(nonces) = &nonces {
            // R16.4: "a battle is fought when its round's boards were
            // created": they are when every plan was valid (R7.11).
            history.fought(&state, &pairs);
            if file_round.round != round {
                let verified = file_round
                    .attempts
                    .iter()
                    .find(|held| held.status == AttemptStatus::Verified);
                if let Some(verified) = verified {
                    let results = board_results(
                        &state,
                        &file.match_id,
                        verified.attempt,
                        &pairs,
                        nonces,
                        corrupt_tick,
                    );
                    // R16.8: "LP changes are applied, all at once, only
                    // when the round is verified".
                    for result in &results {
                        apply_round_result(&mut state, result);
                    }
                }
            }
        }
        if file_round.round == round {
            file_round
                .attempts
                .iter()
                .find(|held| held.attempt == attempt)?;
            let pair = pairs.iter().find(|pair| pair.board == board)?;
            let (_, battle) = create_board(&state, &file.match_id, attempt, pair, &nonces?);
            return Some(battle);
        }
    }
    None
}

/// Section 16.9: "a player who is in the match and has no plan in that
/// round's list [is taken] as out from the start of its build phase".
fn put_out_the_planless(state: &mut MatchState, plans: &[FilePlan]) {
    let planless: Vec<Slot> = state
        .players
        .iter()
        .map(|player| player.slot)
        .filter(|slot| is_in(state, *slot) && !plans.iter().any(|plan| plan.slot == slot.0))
        .collect();
    for slot in planless {
        put_out(state, slot);
    }
}

/// R16.6 to R16.8: every board of a round that counted, run again to its
/// end, and the result of each (R16.5, R8.16), in board order.
fn board_results(
    state: &MatchState,
    match_id: &MatchId,
    attempt: u8,
    pairs: &[PairingBoard],
    nonces: &[(Slot, Nonce)],
    corrupt_tick: Option<u32>,
) -> Vec<RoundResult> {
    pairs
        .iter()
        .map(|pair| {
            let (_, battle) = create_board(state, match_id, attempt, pair, nonces);
            board_result(pair, &run_to_end(battle, corrupt_tick))
        })
        .collect()
}
