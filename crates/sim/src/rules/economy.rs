//! Gold, tech cost and army value (SPECS.md rules R8.20, R8.22 and R8.26).

use super::cards::economy::round_start_gold;
use super::{MatchState, OwnedTech, PlayerState};
use crate::data::{pack, rule_constants};

/// R8.20: the gold each player receives at the start of the build phase of
/// round `round` (1, 2, ...) at the gold per round a lobby starts at: 200 x
/// `round`.
#[cfg(test)]
pub(crate) fn round_gold(round: u32) -> u32 {
    rule_constants().gold_per_round.saturating_mul(round)
}

/// R8.20: starts the build phase of the next round: the round number goes up
/// by 1 and every player receives that round's gold, added to what they kept
/// (domain rule 12). The offer of the round before is gone; the new round's
/// is dealt by [`deal_offer`](super::deal_offer), which needs the seeds
/// `protocol` makes (R20.4).
///
/// R20.11: after that grant, the player's cards give theirs; "a player who
/// is out receives none of it".
pub fn begin_round(state: &mut MatchState) {
    state.offer = None;
    state.round = state.round.saturating_add(1);
    let granted = state.rules.gold_per_round.saturating_mul(state.round);
    for player in &mut state.players {
        let kept = player.gold;
        player.gold = kept.saturating_add(granted);
        if !player.out {
            let from_cards = round_start_gold(player, state.round, kept);
            player.gold = player.gold.saturating_add(from_cards);
        }
        // R20.25: "the next build phase starts without one".
        player.beacon = None;
    }
}

/// R8.22 step 4: the cost of a tech for a kind the player already owns
/// `owned_for_kind` techs for: 200 + 200 x `owned_for_kind` (domain rule 8).
pub fn tech_cost(owned_for_kind: u32) -> u32 {
    let constants = rule_constants();
    constants
        .tech_cost_step
        .saturating_mul(owned_for_kind)
        .saturating_add(constants.tech_cost_base)
}

/// R8.22 step 4: the summed cost of buying the techs `bought`, in that
/// order, for a player who owns `owned`: each is priced by how many techs
/// and tech levels the player then owns for its kind, those of `owned` and
/// those before it in `bought`, each purchase counted. `None` when the sum
/// does not fit. The plan's check reads it for a round's techs; with
/// nothing owned it is what a list of techs cost when they were bought.
pub fn techs_cost(owned: &[OwnedTech], bought: &[OwnedTech]) -> Option<u32> {
    let mut cost = 0u32;
    for (index, tech) in bought.iter().enumerate() {
        let owned_for_kind = owned
            .iter()
            .chain(bought.iter().take(index))
            .filter(|owned| owned.kind == tech.kind)
            .count();
        let owned_for_kind = u32::try_from(owned_for_kind).unwrap_or(u32::MAX);
        cost = cost.checked_add(tech_cost(owned_for_kind))?;
    }
    Some(cost)
}

/// R8.26: a player's army value: the summed cost of all their placed packs.
/// It is shown, not used by any rule.
pub fn army_value(player: &PlayerState) -> u32 {
    player
        .packs
        .iter()
        .map(|placed| pack(placed.kind).cost)
        .fold(0, u32::saturating_add)
}

#[cfg(test)]
mod tests {
    use super::{army_value, begin_round, round_gold, tech_cost};
    use crate::data::{LayoutId, UnitKind, WallLayoutId};
    use crate::rules::match_state::test_support::{fresh_player, placed_pack};
    use crate::rules::{MatchRules, new_match, new_match_with};
    use crate::testing::point;

    #[test]
    fn r8_20_round_n_grants_200_times_n_gold() {
        assert_eq!(round_gold(1), 200);
        assert_eq!(round_gold(2), 400);
        assert_eq!(round_gold(3), 600);
        assert_eq!(round_gold(10), 2_000);
    }

    #[test]
    fn r8_20_the_gold_of_a_round_number_too_large_saturates() {
        assert_eq!(round_gold(u32::MAX), u32::MAX);
    }

    #[test]
    fn r8_20_the_first_build_phase_is_round_1_and_grants_200() {
        // R17.13: at the values a lobby starts at, round 1 has 300 gold:
        // the starting 100 and the 200 granted.
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        assert_eq!(state.players[0].gold, 100);
        begin_round(&mut state);
        assert_eq!(state.round, 1);
        assert_eq!(state.players[0].gold, 300);
        assert_eq!(state.players[1].gold, 300);
    }

    #[test]
    fn r17_13_each_player_starts_with_the_matchs_starting_gold() {
        for starting_gold in [0, 100, 200] {
            let rules = MatchRules {
                starting_gold,
                ..MatchRules::standard()
            };
            let mut state = new_match_with(LayoutId::Duel, WallLayoutId::NONE, rules);
            assert_eq!(state.players[0].gold, starting_gold);
            assert_eq!(state.players[1].gold, starting_gold);
            // Later rounds grant 200, 400, 600 as before.
            begin_round(&mut state);
            assert_eq!(state.players[0].gold, starting_gold + 200);
            begin_round(&mut state);
            assert_eq!(state.players[1].gold, starting_gold + 600);
        }
        assert_eq!(MatchRules::standard().starting_gold, 100);
    }

    #[test]
    fn r8_20_gold_is_added_to_what_the_player_kept() {
        // Section 12.8, player 1: 100 kept after round 2, 600 granted in
        // round 3.
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        state.round = 2;
        state.players[0].gold = 0;
        state.players[1].gold = 100;
        begin_round(&mut state);
        assert_eq!(state.round, 3);
        assert_eq!(state.players[0].gold, 600);
        assert_eq!(state.players[1].gold, 700);
    }

    #[test]
    fn r8_20_gold_at_the_top_of_its_range_saturates() {
        // A state made by hand: no match reaches this much gold.
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        state.players[0].gold = u32::MAX - 100;
        begin_round(&mut state);
        assert_eq!(state.players[0].gold, u32::MAX);
        assert_eq!(state.players[1].gold, 300);
    }

    #[test]
    fn r8_20_a_new_round_changes_only_the_round_number_and_the_gold() {
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        state.players[5].lp = 12;
        state.players[6].out = true;
        begin_round(&mut state);
        begin_round(&mut state);
        let mut expected = new_match(LayoutId::Test8, WallLayoutId::NONE);
        expected.round = 2;
        expected.players[5].lp = 12;
        expected.players[6].out = true;
        for player in &mut expected.players {
            // The starting 100, 200 for round 1 and 400 for round 2.
            player.gold = 700;
        }
        assert_eq!(state, expected);
    }

    #[test]
    fn example_14_tech_prices() {
        // The first tech for a kind costs 200, the second 400, the third 600.
        assert_eq!(tech_cost(0), 200);
        assert_eq!(tech_cost(1), 400);
        assert_eq!(tech_cost(2), 600);
        assert_eq!(tech_cost(5), 1_200);
    }

    #[test]
    fn r8_22_the_cost_of_a_tech_never_overflows() {
        assert_eq!(tech_cost(u32::MAX), u32::MAX);
    }

    #[test]
    fn r8_26_army_value_is_the_summed_cost_of_the_placed_packs() {
        let mut player = fresh_player(0, 0);
        assert_eq!(army_value(&player), 0);
        // Section 12.8: three packs of 200 are 600.
        player.packs = vec![
            placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1),
            placed_pack(UnitKind::Sentinel, 0, 4, point(400, 300), 2),
            placed_pack(UnitKind::Ranger, 0, 6, point(400, 600), 3),
        ];
        assert_eq!(army_value(&player), 600);
    }

    #[test]
    fn r8_26_army_value_reads_each_packs_cost_from_the_pack_table() {
        // Section 12.8, player 1: Chaff 100, Scouts 100, Artillery 300,
        // Shields 300, Dragoons 200 and Sniper 100 are 1,100.
        let mut player = fresh_player(1, 1);
        player.packs = vec![
            placed_pack(UnitKind::Chaff, 1, 1, point(700, 100), 1),
            placed_pack(UnitKind::Scout, 1, 19, point(700, 200), 1),
            placed_pack(UnitKind::Artillery, 1, 25, point(700, 300), 2),
            placed_pack(UnitKind::Shield, 1, 27, point(700, 400), 3),
            placed_pack(UnitKind::Dragoon, 1, 29, point(700, 500), 3),
            placed_pack(UnitKind::Sniper, 1, 33, point(700, 600), 3),
        ];
        assert_eq!(army_value(&player), 1_100);
    }

    #[test]
    fn r8_26_army_value_does_not_depend_on_gold_or_techs() {
        let mut player = fresh_player(0, 0);
        player.packs = vec![placed_pack(UnitKind::Artillery, 0, 1, point(400, 480), 1)];
        player.gold = 900;
        assert_eq!(army_value(&player), 300);
    }
}
