//! The counter-picking builder (SPECS.md rule R8.33).

use sim::data;
use sim::{Category, UnitKind};

use crate::army::LastRound;
use crate::draws::Draws;

/// The categories in the order R8.33 prefers them on a tie.
pub(crate) const CATEGORIES: [Category; 4] = [
    Category::Frontline,
    Category::Ranged,
    Category::Support,
    Category::Swarm,
];

/// A value per category, in the order of [`CATEGORIES`].
pub(crate) type PerCategory = [i64; 4];

/// The place of `category` in [`CATEGORIES`].
pub(crate) fn category_index(category: Category) -> usize {
    match category {
        Category::Frontline => 0,
        Category::Ranged => 1,
        Category::Support => 2,
        Category::Swarm => 3,
    }
}

/// R8.33: the target shares, adjusted when another team won the last round
/// that counted.
pub(crate) fn target_shares(last_round: &LastRound) -> PerCategory {
    let mut shares = TARGET_SHARES;
    if !last_round.won_by_another_team {
        return shares;
    }
    let army = &last_round.opposing_army;
    for (heavy, change) in ADJUSTMENTS {
        if is_more_than_two_fifths(army.of(heavy), army.total()) {
            for (share, step) in shares.iter_mut().zip(change) {
                *share += step;
            }
        }
    }
    shares
}

/// R8.33: frontline 35, ranged 35, support 15, swarm 15.
const TARGET_SHARES: PerCategory = [35, 35, 15, 15];

/// R8.33: the change to the shares, in the order of [`CATEGORIES`], when
/// more than two fifths of the opposing army is of a category.
const ADJUSTMENTS: [(Category, PerCategory); 3] = [
    (Category::Ranged, [-10, -15, 15, 10]),
    (Category::Frontline, [-15, 15, 0, 0]),
    (Category::Swarm, [10, 5, 0, -15]),
];

/// R8.33: whether `units` x 5 > `all_units` x 2.
fn is_more_than_two_fifths(units: u32, all_units: u32) -> bool {
    u64::from(units) * 5 > u64::from(all_units) * 2
}

/// R8.33: the category with the largest share x `gold_after_techs` - 100 x
/// the gold spent on packs of that category this round; frontline, ranged,
/// support, swarm in that order on a tie.
pub(crate) fn chosen_category(
    shares: &PerCategory,
    gold_after_techs: u32,
    spent_on_packs: &PerCategory,
) -> Category {
    let score = |category: Category| {
        let index = category_index(category);
        shares[index] * i64::from(gold_after_techs) - 100 * spent_on_packs[index]
    };
    // The first of the largest: `max_by_key` would keep the last.
    CATEGORIES
        .into_iter()
        .reduce(|best, next| {
            if score(next) > score(best) {
                next
            } else {
                best
            }
        })
        .unwrap_or(Category::Frontline)
}

/// R8.33: one of the `affordable` kinds at random from the chosen category,
/// or from all of them when that category has none.
pub(crate) fn counter_pick(
    affordable: &[UnitKind],
    category: Category,
    draws: &mut Draws,
) -> Option<UnitKind> {
    let in_category: Vec<UnitKind> = affordable
        .iter()
        .copied()
        .filter(|&kind| data::category(kind) == category)
        .collect();
    if in_category.is_empty() {
        draws.pick(affordable)
    } else {
        draws.pick(&in_category)
    }
}

#[cfg(test)]
mod tests {
    use super::{CATEGORIES, category_index, chosen_category, target_shares};
    use crate::army::{CategoryCounts, LastRound};
    use sim::Category;

    fn lost_to(frontline: u32, ranged: u32, support: u32, swarm: u32) -> LastRound {
        LastRound {
            won_by_another_team: true,
            opposing_army: CategoryCounts {
                frontline,
                ranged,
                support,
                swarm,
            },
        }
    }

    #[test]
    fn r8_33_the_categories_are_preferred_in_the_order_of_the_rule() {
        assert_eq!(
            CATEGORIES,
            [
                Category::Frontline,
                Category::Ranged,
                Category::Support,
                Category::Swarm
            ]
        );
        for (index, category) in CATEGORIES.into_iter().enumerate() {
            assert_eq!(category_index(category), index);
        }
    }

    #[test]
    fn r8_33_the_target_shares_are_35_35_15_15() {
        assert_eq!(target_shares(&LastRound::default()), [35, 35, 15, 15]);
    }

    #[test]
    fn r8_33_the_shares_are_not_adjusted_unless_another_team_won() {
        let mut last = lost_to(0, 10, 0, 0);
        last.won_by_another_team = false;
        assert_eq!(target_shares(&last), [35, 35, 15, 15]);
    }

    #[test]
    fn r8_33_an_empty_opposing_army_adjusts_nothing() {
        assert_eq!(target_shares(&lost_to(0, 0, 0, 0)), [35, 35, 15, 15]);
    }

    #[test]
    fn r8_33_many_ranged_units_move_15_to_support_and_10_to_swarm() {
        // 5 of 10: 25 > 20. Support + 15, swarm + 10, ranged - 15,
        // frontline - 10.
        assert_eq!(target_shares(&lost_to(2, 5, 1, 2)), [25, 20, 30, 25]);
    }

    #[test]
    fn r8_33_many_frontline_units_move_15_to_ranged() {
        // 3 of 5: 15 > 10. Ranged + 15, frontline - 15.
        assert_eq!(target_shares(&lost_to(3, 1, 1, 0)), [20, 50, 15, 15]);
    }

    #[test]
    fn r8_33_many_swarm_units_move_10_to_frontline_and_5_to_ranged() {
        // 3 of 5: frontline + 10, ranged + 5, swarm - 15.
        assert_eq!(target_shares(&lost_to(1, 1, 0, 3)), [45, 40, 15, 0]);
    }

    #[test]
    fn r8_33_exactly_two_fifths_is_not_more_than_two_fifths() {
        // 2 of 5 of each of ranged and frontline: 10 is not more than 10.
        assert_eq!(target_shares(&lost_to(2, 2, 1, 0)), [35, 35, 15, 15]);
        assert_eq!(target_shares(&lost_to(0, 2, 1, 2)), [35, 35, 15, 15]);
        // 3 of 7: 15 > 14.
        assert_eq!(target_shares(&lost_to(0, 3, 4, 0)), [25, 20, 30, 25]);
    }

    #[test]
    fn r8_33_adjustments_apply_independently() {
        // 9 ranged and 9 frontline of 20: 45 > 40 for both.
        // Frontline 35 - 10 - 15, ranged 35 - 15 + 15, support 15 + 15,
        // swarm 15 + 10.
        assert_eq!(target_shares(&lost_to(9, 9, 0, 2)), [10, 35, 30, 25]);
        // Ranged and swarm: frontline 35 - 10 + 10, ranged 35 - 15 + 5,
        // support 30, swarm 15 + 10 - 15.
        assert_eq!(target_shares(&lost_to(2, 9, 0, 9)), [35, 25, 30, 10]);
        // Frontline and swarm: frontline 35 - 15 + 10, ranged 35 + 15 + 5,
        // support 15, swarm 15 - 15.
        assert_eq!(target_shares(&lost_to(9, 2, 0, 9)), [30, 55, 15, 0]);
    }

    #[test]
    fn r8_33_the_largest_score_wins_and_ties_go_frontline_ranged_support_swarm() {
        let shares = [35, 35, 15, 15];
        assert_eq!(
            chosen_category(&shares, 600, &[0, 0, 0, 0]),
            Category::Frontline
        );
        assert_eq!(
            chosen_category(&shares, 600, &[200, 0, 0, 0]),
            Category::Ranged
        );
        // 1,000, 1,000, 9,000, 9,000.
        assert_eq!(
            chosen_category(&shares, 600, &[200, 200, 0, 0]),
            Category::Support
        );
        // 1,000, 1,000, -11,000, 9,000.
        assert_eq!(
            chosen_category(&shares, 600, &[200, 200, 200, 0]),
            Category::Swarm
        );
        // Nothing to spend: every score is 0.
        assert_eq!(
            chosen_category(&shares, 0, &[0, 0, 0, 0]),
            Category::Frontline
        );
    }

    #[test]
    fn r8_33_the_score_is_share_times_b_less_100_times_gold_spent() {
        let shares = [10, 35, 30, 25];
        // 10,000, 35,000 - 30,000 = 5,000, 30,000, 25,000.
        assert_eq!(
            chosen_category(&shares, 1_000, &[0, 300, 0, 0]),
            Category::Support
        );
        // 10,000, 35,000, 30,000, 25,000.
        assert_eq!(
            chosen_category(&shares, 1_000, &[0, 0, 0, 0]),
            Category::Ranged
        );
        // Every score below zero: the largest is the least negative.
        // 1,000 - 30,000, 3,500 - 30,000, 3,000 - 20,000, 2,500 - 30,000.
        assert_eq!(
            chosen_category(&shares, 100, &[300, 300, 200, 300]),
            Category::Support
        );
    }
}
