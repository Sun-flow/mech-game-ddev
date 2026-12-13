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
use protocol::{MatchFile, MatchId, Nonce};
use sim::rules::{
    MatchState, apply_bans, apply_plan, apply_round_result, begin_round, new_match, put_out,
    round_result, validate_ban_list,
};
use sim::state::create_battle;
use sim::{BattleState, LayoutId, Slot, WallLayoutId};

use super::round_robin;
use super::ticks::run_to_end;
use crate::match_flow::ban_vote;
use crate::report::request::ReportRequest;

/// The battle of the request's round and attempt as it was created (R8.14),
/// before any tick and before the fault injection: in a round robin that of
/// the request's board (R16.6), in every other mode the round's one battle,
/// whose board is 0. `None` when the request does not give one: an unknown
/// layout or wall layout, a round or attempt the file does not hold, rounds
/// out of order, a plan of that round that is not valid, or a board that is
/// not the mode's.
///
/// Outside a round robin the battles of the earlier rounds that counted
/// are run again to get their results, with the request's fault injection,
/// as they ran on this client (section 13.7). A round robin's board needs
/// no earlier result (section 16.9).
pub(super) fn battle_of(request: &ReportRequest) -> Option<BattleState> {
    let file = &request.match_file;
    let (round, attempt, board) = (request.round, request.attempt, request.board);
    let corrupt_tick = request.corrupt_tick;
    let layout = LayoutId::from_number(file.layout)?;
    if file.walls_in_use > WallLayoutId::MAX {
        return None;
    }
    let mut state = new_match(layout, WallLayoutId(file.walls_in_use));
    apply_ban_lists(&mut state, &file.match_id, &file.bans);
    if layout == LayoutId::Rr8 {
        return round_robin::board_of(state, request);
    }
    if board != 0 {
        return None;
    }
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
            let seed = round_seed(&file.match_id, round, attempt, &only_nonces(&nonces?));
            return Some(create_battle(&state, seed));
        }
        if let Some(nonces) = nonces {
            count_verified_attempt(
                &mut state,
                file,
                file_round,
                &only_nonces(&nonces),
                corrupt_tick,
            );
        }
    }
    None
}

/// R8.29, R16.10 and R7.11: each ban list, in slot order, is validated; a
/// player whose list is not valid is out; the vote over the valid lists is
/// applied.
fn apply_ban_lists(state: &mut MatchState, match_id: &MatchId, bans: &[FilePlan]) {
    let mut lists = Vec::new();
    for ban in bans {
        let slot = Slot(ban.slot);
        if !is_in(state, slot) {
            continue;
        }
        let picks = decode_ban_list(&ban.plan)
            .ok()
            .and_then(|numbers| validate_ban_list(&numbers).ok());
        match picks {
            Some(picks) => lists.push(picks),
            None => put_out(state, slot),
        }
    }
    apply_bans(state, &ban_vote(match_id, &lists));
}

/// R7.9 and R7.11: each revealed plan of a round, in slot order, is decoded,
/// validated and applied; a player whose plan is not valid is out. The
/// nonces of the plans applied, each with its player, in slot order, or
/// `None` when a plan was not valid and the battle was not run. A plan of a
/// player who is not in the match is not looked at.
pub(super) fn apply_round_plans(
    state: &mut MatchState,
    plans: &[FilePlan],
) -> Option<Vec<(Slot, Nonce)>> {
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
            nonces.push((slot, revealed.nonce));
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

/// The nonces alone, in the order given: what the round seed of R7.9 is
/// made from.
fn only_nonces(nonces: &[(Slot, Nonce)]) -> Vec<Nonce> {
    nonces.iter().map(|(_, nonce)| *nonce).collect()
}

/// Whether the player in `slot` is in the match and not out.
pub(super) fn is_in(state: &MatchState, slot: Slot) -> bool {
    state.player(slot).is_some_and(|player| !player.out)
}

#[cfg(test)]
mod tests {
    use protocol::match_file::FilePlan;
    use protocol::plan::encode_ban_list;
    use protocol::{MatchId, Nonce};
    use sim::rules::new_match;
    use sim::{LayoutId, Slot, UnitKind, WallLayoutId};

    use super::apply_ban_lists;
    use crate::match_flow::ban_vote;

    fn ban(slot: u8, kinds: &[UnitKind]) -> FilePlan {
        let numbers: Vec<u8> = kinds.iter().map(|kind| *kind as u8).collect();
        FilePlan {
            slot,
            nonce: Nonce([slot; 32]),
            plan: encode_ban_list(&numbers),
        }
    }

    /// R16.10: the re-run bans what the match banned: the vote over the
    /// valid lists, not every named kind. R7.11: a player whose list is not
    /// valid is out, and their picks do not count.
    #[test]
    fn r16_10_the_rerun_applies_the_ban_vote() {
        let match_id = MatchId([0x39; 16]);
        let lists = [
            vec![UnitKind::Sniper, UnitKind::Chaff],
            vec![UnitKind::Striker, UnitKind::Dragoon],
            vec![UnitKind::Scout, UnitKind::Shield],
        ];
        let mut bans: Vec<FilePlan> = lists
            .iter()
            .zip(0..)
            .map(|(list, slot)| ban(slot, list))
            .collect();
        // Slot 3 names a kind twice: not valid.
        bans.push(ban(3, &[UnitKind::Ranger, UnitKind::Ranger]));
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        apply_ban_lists(&mut state, &match_id, &bans);

        let mut expected = ban_vote(&match_id, &lists);
        assert_eq!(expected.len(), 4);
        expected.sort();
        assert_eq!(state.banned, expected);
        assert!(state.player(Slot(3)).is_some_and(|player| player.out));
        assert!(state.player(Slot(0)).is_some_and(|player| !player.out));
    }
}
