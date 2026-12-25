//! The numbers of the cards that work outside a battle: gold, prices, free
//! copies, levels and experience (SPECS.md section 12.17, rules R20.11 and
//! R20.16 to R20.18). What a card does with its number is in the file of its
//! category under `rules/cards/`.

use super::{Tech, ratio};
use crate::num::Ratio;

/// R20.11, Supply Line: "+40, from the round after it was taken".
pub(crate) const SUPPLY_LINE_GOLD: u32 = 40;

/// R20.11, War Chest: "+100, from the round after it was taken".
pub(crate) const WAR_CHEST_GOLD: u32 = 100;

/// R20.11, Investment: "+300 once".
pub(crate) const INVESTMENT_GOLD: u32 = 300;

/// R20.11, Investment: paid "at the start of the round three after the one
/// it was taken in" (A255).
pub(crate) const INVESTMENT_ROUNDS: u32 = 3;

/// R20.11, Interest: "a tenth, rounded down, of the gold the player held
/// when the round before ended".
pub(crate) const INTEREST_SHARE: Ratio = ratio(1, 10);

/// R20.11, Interest: "at most 50".
pub(crate) const INTEREST_MOST: u32 = 50;

/// R20.11, Salvage Rights: "`salvage` / 10, rounded down".
pub(crate) const SALVAGE_SHARE: Ratio = ratio(1, 10);

/// R20.11, Salvage Rights: "at most 75".
pub(crate) const SALVAGE_MOST: u32 = 75;

/// R20.11, Consolation Fund: "+50".
pub(crate) const CONSOLATION_GOLD: u32 = 50;

/// R20.16, Surplus Stock: "less 25 ... for a tier 1 pack".
pub(crate) const SURPLUS_STOCK_LESS: u32 = 25;

/// R20.16, Mass-Produced: "less 100 ... for its kind".
pub(crate) const MASS_PRODUCED_LESS: u32 = 100;

/// R20.16, Elite: "then x 7/4 with Elite for its kind" (A254).
pub(crate) const ELITE_PRICE: Ratio = ratio(7, 4);

/// R20.18, Elite: "sets the `level` of a pack to 2 when it is bought".
pub(crate) const ELITE_LEVEL: u32 = 2;

/// R20.16, Standardized Manufacturing: "200 + 100 x that number".
pub(crate) const STANDARDIZED_TECH_STEP: u32 = 100;

/// R20.16, Research Grant: "less 75".
pub(crate) const RESEARCH_GRANT_LESS: u32 = 75;

/// R20.16, Field Research: "less 100 with an unused Field Research".
pub(crate) const FIELD_RESEARCH_LESS: u32 = 100;

/// R20.16, a tech: "never below 100".
pub(crate) const LEAST_TECH_PRICE: u32 = 100;

/// R20.16, Field Academy: a level's price is "halved".
pub(crate) const FIELD_ACADEMY_PRICE: Ratio = ratio(1, 2);

/// R20.17, Bulk Order: "each time the count reaches a multiple of 3".
pub(crate) const BULK_ORDER_EVERY: u32 = 3;

/// R20.18, Drill: "adds half of the chosen pack's next threshold".
pub(crate) const DRILL_SHARE: Ratio = ratio(1, 2);

/// R20.18, War College: "adds 360 to every pack the player owns".
pub(crate) const WAR_COLLEGE_XP: u32 = 360;

/// R20.18, Drilled Crews: "by 5/4, rounded down".
pub(crate) const DRILLED_CREWS_XP: Ratio = ratio(5, 4);

/// Section 12.17, Battlefield Promotion: "one tier 1 or tier 2 pack".
pub(crate) const PROMOTION_HIGHEST_TIER: u32 = 2;

/// R20.14 and R20.18, Heavy Drop's tech and Prototype's: a tech "whose
/// price for the player ... is 400 or less".
pub(crate) const FREE_TECH_MOST: u32 = 400;

/// R20.18, Cross-Training: the techs it can open to a kind: "one of Range
/// (ranged kinds only), Armour, Hardened Frame, Overdrive and
/// High-Caliber".
pub(crate) const CROSS_TRAINING_TECHS: [Tech; 5] = [
    Tech::RangeBoost,
    Tech::ArmourBoost,
    Tech::HardenedFrame,
    Tech::Overdrive,
    Tech::HighCaliber,
];
