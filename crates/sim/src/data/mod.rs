//! The data tables of SPECS.md section 12: the single source of every game
//! number (CQ12).
//!
//! The tests of this folder compare every row with section 12. The kinds,
//! the techs and their numbers are part of the interface.
//!
//! Player-facing names and texts are not here: they live in the interface's
//! text table (section 5.5). The names in this folder are the fixed ones of
//! logs and files (section 13.2).

pub(crate) mod card_economy;
mod card_effects;
mod card_worth;
mod cards;
mod categories;
mod chaff_bay;
mod constants;
mod kinds;
mod layouts;
mod packs;
mod per_kind;
mod roles;
mod scavenge;
mod tech_levels;
mod tech_worth;
mod techs;
mod units;

pub(crate) use card_effects::CardEffect;
pub(crate) use card_effects::card_effect;
pub use card_worth::CardWorth;
pub use card_worth::WORTH_ARMY_GOLD_PER_ROUND;
pub use card_worth::WORTH_KIND_GOLD_PER_ROUND;
pub use card_worth::WORTH_LAST_ROUND;
pub use card_worth::WORTH_MOST_KINDS;
pub use card_worth::WORTH_OF_PRICE;
pub use card_worth::card_worth;
pub use cards::Asks;
pub use cards::Card;
pub use cards::CardCategory;
pub use cards::CardCost;
pub use cards::CardRow;
pub use cards::FIRST_OFFER_ROUND;
pub use cards::OFFER_SIZE;
pub use cards::OpenTo;
pub use cards::SKIP_GOLD;
pub use cards::card_row;
pub use cards::cards;
pub use categories::Category;
pub use categories::category;
pub(crate) use chaff_bay::{CHAFF_BAY_PLACES, chaff_bay_offset};
pub use constants::rule_constants;
pub use kinds::ProjectileKind;
pub use kinds::UnitKind;
pub use layouts::Direction;
pub use layouts::LayoutId;
pub use layouts::SeatRow;
pub use layouts::Wall;
pub use layouts::WallLayoutId;
pub use layouts::layout;
pub use layouts::wall_layout;
pub use packs::pack;
pub use packs::packs;
pub use packs::tier_of;
pub use packs::unit_value_of;
pub use per_kind::PerKind;
pub use roles::Role;
pub use roles::counter;
pub use roles::is_fast;
pub use roles::is_long_range;
pub use roles::role;
pub use roles::row_depth;
pub(crate) use scavenge::scavenge_offsets;
pub(crate) use tech_levels::changes_at_level;
pub use tech_worth::TECH_WORTH_DIVISOR;
pub use tech_worth::tech_worth;
pub(crate) use techs::Stat;
pub(crate) use techs::StatChange;
pub use techs::Tech;
#[cfg(test)]
pub(crate) use techs::TechType;
pub(crate) use techs::shot_with;
pub(crate) use techs::tech_row;
pub use techs::techs_for;
pub use units::UnitStats;
pub use units::unit_stats;

use crate::num::{Fx, Ratio};

/// The whole number `n`, short for the tables of this folder.
const fn whole(n: i32) -> Fx {
    Fx::from_int(n)
}

/// The fraction `n`/`d`, short for the tables of this folder.
const fn ratio(n: i64, d: i64) -> Ratio {
    Ratio { n, d }
}
