//! The data tables of SPECS.md section 12: the single source of every game
//! number (CQ12).
//!
//! The tests of this folder compare every row with section 12. The kinds,
//! the techs and their numbers are part of the interface.
//!
//! Player-facing names and texts are not here: they live in the interface's
//! text table (section 5.5). The names in this folder are the fixed ones of
//! logs and files (section 13.2).

mod categories;
mod constants;
mod kinds;
mod layouts;
mod packs;
mod scavenge;
mod techs;
mod units;

pub use categories::{Category, category};
pub use constants::{RuleConstants, rule_constants};
pub use kinds::{ProjectileKind, UnitKind};
pub use layouts::{
    Direction, LayoutId, LayoutRow, SeatRow, Wall, WallLayoutId, WallLayoutRow, layout, wall_layout,
};
pub use packs::{PackRow, pack, packs};
pub use scavenge::scavenge_offsets;
pub use techs::{Stat, StatChange, Tech, TechRow, TechType, tech_row, techs_for};
pub use units::{UnitStats, unit_stats};

use crate::num::{Fx, Ratio};

/// The whole number `n`, short for the tables of this folder.
const fn whole(n: i32) -> Fx {
    Fx::from_int(n)
}

/// The fraction `n`/`d`, short for the tables of this folder.
const fn ratio(n: i64, d: i64) -> Ratio {
    Ratio { n, d }
}
