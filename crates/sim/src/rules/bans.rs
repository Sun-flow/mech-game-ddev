//! Draft and ban (SPECS.md rule R8.29).

use super::{MatchState, PlanError, PlanFault};
use crate::data::{UnitKind, rule_constants};

/// R8.29: checks one player's revealed pick list, given as kind numbers,
/// at the bans per player a lobby starts at (2); see
/// [`validate_ban_list_up_to`].
pub fn validate_ban_list(picks: &[u8]) -> Result<Vec<UnitKind>, PlanError> {
    validate_ban_list_up_to(picks, rule_constants().bans_per_player)
}

/// R8.29: checks one player's revealed pick list, given as kind numbers. A
/// list with more entries than the match's bans per player `most_picks`
/// (section 4.4), a repeated kind or an unknown kind is an invalid plan
/// (R7.11): the error's fault is `BanList`.
pub fn validate_ban_list_up_to(picks: &[u8], most_picks: u32) -> Result<Vec<UnitKind>, PlanError> {
    if u32::try_from(picks.len()).map_or(true, |count| count > most_picks) {
        return Err(PlanError::of_whole_plan(PlanFault::BanList));
    }
    let mut kinds = Vec::with_capacity(picks.len());
    for (index, &number) in picks.iter().enumerate() {
        let kind = UnitKind::from_number(number)
            .filter(|kind| !kinds.contains(kind))
            .ok_or_else(|| PlanError::at_entry(PlanFault::BanList, index))?;
        kinds.push(kind);
    }
    Ok(kinds)
}

/// R8.29: adds one player's valid picks to the banned set of the match, which
/// is the union of all players' picks.
pub fn apply_bans(state: &mut MatchState, picks: &[UnitKind]) {
    for pick in picks {
        if let Err(place) = state.banned.binary_search(pick) {
            state.banned.insert(place, *pick);
        }
    }
}

/// Whether `kind` is banned in this match: it cannot be bought by anyone and
/// is absent from every shop (domain rule 16).
pub fn is_banned(state: &MatchState, kind: UnitKind) -> bool {
    state.banned.contains(&kind)
}

#[cfg(test)]
mod tests {
    use super::{apply_bans, is_banned, validate_ban_list};
    use crate::data::{LayoutId, UnitKind, WallLayoutId, rule_constants};
    use crate::rules::{PlanError, PlanFault, new_match};

    fn ban_list_error(index: Option<u32>) -> PlanError {
        PlanError {
            fault: PlanFault::BanList,
            index,
        }
    }

    #[test]
    fn r8_29_a_player_may_pick_no_kind_one_kind_or_two_different_kinds() {
        assert_eq!(validate_ban_list(&[]), Ok(Vec::new()));
        assert_eq!(validate_ban_list(&[6]), Ok(vec![UnitKind::Chaff]));
        assert_eq!(
            validate_ban_list(&[6, 0]),
            Ok(vec![UnitKind::Chaff, UnitKind::Striker])
        );
        assert_eq!(
            validate_ban_list(&[0, 12]),
            Ok(vec![UnitKind::Striker, UnitKind::Interceptor])
        );
    }

    #[test]
    fn r8_29_a_list_with_more_than_2_entries_is_an_invalid_plan() {
        assert_eq!(rule_constants().bans_per_player, 2);
        assert_eq!(validate_ban_list(&[0, 1, 2]), Err(ban_list_error(None)));
        assert_eq!(
            validate_ban_list(&[4, 5, 6, 7, 8]),
            Err(ban_list_error(None))
        );
    }

    #[test]
    fn r8_29_a_repeated_kind_is_an_invalid_plan_at_the_repeat() {
        assert_eq!(validate_ban_list(&[3, 3]), Err(ban_list_error(Some(1))));
    }

    #[test]
    fn r8_29_an_unknown_kind_is_an_invalid_plan_at_its_entry() {
        // 15, the Summoner, is the last kind that can be banned; 16 is the
        // Thrall, which no one buys (R21.12).
        assert_eq!(validate_ban_list(&[15]), Ok(vec![UnitKind::Summoner]));
        assert_eq!(validate_ban_list(&[16]), Err(ban_list_error(Some(0))));
        assert_eq!(validate_ban_list(&[0, 200]), Err(ban_list_error(Some(1))));
        assert_eq!(validate_ban_list(&[255, 255]), Err(ban_list_error(Some(0))));
    }

    #[test]
    fn r8_29_the_length_is_checked_before_the_entries() {
        assert_eq!(validate_ban_list(&[99, 99, 99]), Err(ban_list_error(None)));
    }

    #[test]
    fn r8_29_nothing_is_banned_before_the_picks_are_applied() {
        let state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        for kind in UnitKind::ALL {
            assert!(!is_banned(&state, kind));
        }
    }

    #[test]
    fn r8_29_the_banned_set_is_the_union_of_all_players_picks() {
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        apply_bans(&mut state, &[UnitKind::Chaff, UnitKind::Striker]);
        apply_bans(&mut state, &[UnitKind::Striker, UnitKind::Sniper]);
        // Ascending by kind number, each once: Striker 0, Chaff 6, Sniper 7.
        assert_eq!(
            state.banned,
            vec![UnitKind::Striker, UnitKind::Chaff, UnitKind::Sniper]
        );
        for kind in UnitKind::ALL {
            let picked = matches!(kind, UnitKind::Striker | UnitKind::Chaff | UnitKind::Sniper);
            assert_eq!(is_banned(&state, kind), picked, "{kind:?}");
        }
    }

    #[test]
    fn r8_29_an_empty_pick_list_bans_nothing() {
        // The AI's pick list is always empty.
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        apply_bans(&mut state, &[UnitKind::Dragoon]);
        apply_bans(&mut state, &[]);
        assert_eq!(state.banned, vec![UnitKind::Dragoon]);
    }

    #[test]
    fn r8_29_applying_bans_changes_only_the_banned_set() {
        let mut state = new_match(LayoutId::Duel, WallLayoutId(2));
        apply_bans(&mut state, &[UnitKind::Shield, UnitKind::Scout]);
        let mut expected = new_match(LayoutId::Duel, WallLayoutId(2));
        expected.banned = vec![UnitKind::Scout, UnitKind::Shield];
        assert_eq!(state, expected);
    }
}
