//! The data tables of SPECS.md section 12: the single source of every game
//! number (CQ12).
//!
//! Owned by package 4, which fills in the rows behind every accessor in this
//! folder and adds the tests that compare them with section 12. Package 1
//! wrote the table types and the accessor signatures; the kinds, the techs and
//! their numbers are part of the interface and are complete.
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
