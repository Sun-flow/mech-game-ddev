//! Buying levels (SPECS.md section 8.12, "Levels before techs"; R17.10).

use sim::UnitId;
use sim::rules::{PlayerState, can_level, level_price};

use crate::draws::Draws;

/// The levels bought in one round and what they cost.
pub(crate) struct LevelPurchases {
    /// The packs levelled, in purchase order, each by its first unit's ID.
    pub(crate) levels: Vec<UnitId>,
    /// Their summed cost.
    pub(crate) spent: u32,
}

/// Before R8.32: for each of the AI's placed packs in purchase order that
/// can level and whose level costs (R20.16) no more than its gold, the AI picks one of
/// two at random, and on the first it buys the level. A pack that cannot
/// level, or costs more than the gold left, draws no value.
pub(crate) fn buy_levels(player: &PlayerState, draws: &mut Draws) -> LevelPurchases {
    let mut bought = LevelPurchases {
        levels: Vec::new(),
        spent: 0,
    };
    for placed in &player.packs {
        let cost = level_price(player, placed.kind);
        let gold_left = player.gold.saturating_sub(bought.spent);
        if !can_level(placed) || cost > gold_left {
            continue;
        }
        if draws.pick(&[true, false]) == Some(true) {
            bought.levels.push(placed.first_unit_id);
            bought.spent = bought.spent.saturating_add(cost);
        }
    }
    bought
}
