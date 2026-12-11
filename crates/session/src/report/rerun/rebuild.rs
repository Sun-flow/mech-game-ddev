//! The battle of a round and attempt, built again from the match file
//! (SPECS.md sections 13.3, 7.4 and 8.8 to 8.11).
//!
//! The match file holds every input of the match, so the match state can be
//! replayed from `Start`: the ban lists, then each round's gold and plans in
//! slot order, and the result of each round that counted. A plan that is not
//! valid puts its player out (R7.11) and the battle of its round is not run.

use protocol::hash::round_seed;
use protocol::match_file::{AttemptStatus, FilePlan, FileRound};
use protocol::plan::{decode_ban_list, decode_round_plan};
use protocol::{MatchFile, Nonce};
use sim::rules::{
    MatchState, apply_bans, apply_plan, apply_round_result, begin_round, new_match, put_out,
    round_result, validate_ban_list,
};
use sim::state::create_battle;
use sim::{BattleState, LayoutId, Slot, WallLayoutId};

use super::ticks::run_to_end;

/// The battle of `round` and `attempt` of `file` as it was created (R8.14),
/// before any tick and before the fault injection. `None` when the file
/// does not give one: an unknown layout or wall layout, a round or attempt
/// the file does not hold, rounds out of order, or a plan of that round that
/// is not valid.
///
/// The battles of the earlier rounds that counted are run again to get
/// their results, with the fault injection of `corrupt_tick`, as they ran
/// on this client (section 13.7).
pub(super) fn battle_of(
    file: &MatchFile,
    round: u32,
    attempt: u8,
    corrupt_tick: Option<u32>,
) -> Option<BattleState> {
    let layout = LayoutId::from_number(file.layout)?;
    if file.walls_in_use > WallLayoutId::MAX {
        return None;
    }
    let mut state = new_match(layout, WallLayoutId(file.walls_in_use));
    apply_ban_lists(&mut state, &file.bans);
    for file_round in &file.rounds {
        begin_round(&mut state);
        if state.round != file_round.round {
            return None;
        }
        let nonces = apply_round_plans(&mut state, &file_round.plans);
        if file_round.round == round {
            file_round
                .attempts
                .iter()
                .find(|held| held.attempt == attempt)?;
            let seed = round_seed(&file.match_id, round, attempt, &nonces?);
            return Some(create_battle(&state, seed));
        }
        if let Some(nonces) = nonces {
            count_verified_attempt(&mut state, file, file_round, &nonces, corrupt_tick);
        }
    }
    None
}

/// R8.29 and R7.11: each ban list, in slot order, is validated and applied;
/// a player whose list is not valid is out.
fn apply_ban_lists(state: &mut MatchState, bans: &[FilePlan]) {
    for ban in bans {
        let slot = Slot(ban.slot);
        if !is_in(state, slot) {
            continue;
        }
        let picks = decode_ban_list(&ban.plan)
            .ok()
            .and_then(|numbers| validate_ban_list(&numbers).ok());
        match picks {
            Some(picks) => apply_bans(state, &picks),
            None => put_out(state, slot),
        }
    }
}

/// R7.9 and R7.11: each revealed plan of a round, in slot order, is decoded,
/// validated and applied; a player whose plan is not valid is out. The
/// nonces of the plans applied, in slot order, or `None` when a plan was
/// not valid and the battle was not run. A plan of a player who is not in
/// the match is not looked at.
fn apply_round_plans(state: &mut MatchState, plans: &[FilePlan]) -> Option<Vec<Nonce>> {
    let mut nonces = Vec::new();
    let mut all_valid = true;
    for revealed in plans {
        let slot = Slot(revealed.slot);
        if !is_in(state, slot) {
            continue;
        }
        let applied = decode_round_plan(&revealed.plan)
            .ok()
            .is_some_and(|plan| apply_plan(state, slot, &plan).is_ok());
        if applied {
            nonces.push(revealed.nonce);
        } else {
            all_valid = false;
            put_out(state, slot);
        }
    }
    all_valid.then_some(nonces)
}

/// Section 7.5: "LP changes are applied in exactly one case: the round is
/// verified". The verified attempt of `file_round`, if it has one, is run
/// again and its result applied (R8.16).
fn count_verified_attempt(
    state: &mut MatchState,
    file: &MatchFile,
    file_round: &FileRound,
    nonces: &[Nonce],
    corrupt_tick: Option<u32>,
) {
    let Some(verified) = file_round
        .attempts
        .iter()
        .find(|held| held.status == AttemptStatus::Verified)
    else {
        return;
    };
    let seed = round_seed(&file.match_id, file_round.round, verified.attempt, nonces);
    let battle = run_to_end(create_battle(state, seed), corrupt_tick);
    apply_round_result(state, &round_result(&battle));
}

/// Whether the player in `slot` is in the match and not out.
fn is_in(state: &MatchState, slot: Slot) -> bool {
    state.player(slot).is_some_and(|player| !player.out)
}
