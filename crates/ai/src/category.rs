//! The categories' shares and Easy's choice by them (SPECS.md rules R8.33
//! and R19.18).

use sim::data;
use sim::{Category, UnitKind};

use crate::draws::Draws;

/// The categories in the order R19.18 prefers them on a tie.
pub(crate) const CATEGORIES: [Category; 4] = [
    Category::Frontline,
    Category::Ranged,
    Category::Support,
    Category::Swarm,
];

/// A value per category, in the order of [`CATEGORIES`].
pub(crate) type PerCategory = [i64; 4];

/// R8.33: the shares: frontline 35, ranged 35, support 15, swarm 15.
pub(crate) const SHARES: PerCategory = [35, 35, 15, 15];

/// The place of `category` in [`CATEGORIES`].
pub(crate) fn category_index(category: Category) -> usize {
    match category {
        Category::Frontline => 0,
        Category::Ranged => 1,
        Category::Support => 2,
        Category::Swarm => 3,
    }
}

/// R8.33: the share of `category`.
pub(crate) fn share(category: Category) -> i64 {
    SHARES[category_index(category)]
}

/// R19.18, Easy: the category with the largest value of share x
/// `gold_at_start` (B) less 100 x the gold spent on packs of that category
/// this round; frontline, ranged, support, swarm in that order on a tie.
pub(crate) fn chosen_category(gold_at_start: u32, spent_on_packs: &PerCategory) -> Category {
    let score = |category: Category| {
        let index = category_index(category);
        SHARES[index] * i64::from(gold_at_start) - 100 * spent_on_packs[index]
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

/// R19.18, Easy: one of the `affordable` kinds at random from the chosen
/// category, or from all of them when that category has none.
pub(crate) fn pick_in_category(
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
    use super::{CATEGORIES, SHARES, category_index, chosen_category, share};
    use sim::Category;

    #[test]
    fn r19_18_the_categories_are_preferred_in_the_order_of_the_rule() {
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
    fn r8_33_the_shares_are_35_35_15_15() {
        assert_eq!(SHARES, [35, 35, 15, 15]);
        assert_eq!(share(Category::Frontline), 35);
        assert_eq!(share(Category::Ranged), 35);
        assert_eq!(share(Category::Support), 15);
        assert_eq!(share(Category::Swarm), 15);
    }

    #[test]
    fn r19_18_the_largest_value_wins_and_ties_go_frontline_ranged_support_swarm() {
        assert_eq!(chosen_category(600, &[0, 0, 0, 0]), Category::Frontline);
        assert_eq!(chosen_category(600, &[200, 0, 0, 0]), Category::Ranged);
        // 1,000, 1,000, 9,000, 9,000.
        assert_eq!(chosen_category(600, &[200, 200, 0, 0]), Category::Support);
        // 1,000, 1,000, -11,000, 9,000.
        assert_eq!(chosen_category(600, &[200, 200, 200, 0]), Category::Swarm);
        // Nothing to spend: every value is 0.
        assert_eq!(chosen_category(0, &[0, 0, 0, 0]), Category::Frontline);
    }

    #[test]
    fn r19_18_the_value_is_share_times_b_less_100_times_gold_spent() {
        // 35,000, 35,000 - 30,000 = 5,000, 15,000, 15,000.
        assert_eq!(chosen_category(1_000, &[0, 300, 0, 0]), Category::Frontline);
        // 35,000 - 30,000, 35,000 - 30,000, 15,000, 15,000 - 10,000.
        assert_eq!(
            chosen_category(1_000, &[300, 300, 0, 100]),
            Category::Support
        );
        // Every value below zero: the largest is the least negative.
        // 3,500 - 30,000, 3,500 - 30,000, 1,500 - 20,000, 1,500 - 30,000.
        assert_eq!(
            chosen_category(100, &[300, 300, 200, 300]),
            Category::Support
        );
    }
}
