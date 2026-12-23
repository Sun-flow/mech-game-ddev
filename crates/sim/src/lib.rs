//! The deterministic simulation (SPECS.md sections 6, 8 and 12).
//!
//! Given the same match inputs this crate produces the same state, bit for
//! bit, on every supported platform (HR1, HR2). Its ground rules (section 6.1)
//! hold for every line in it:
//!
//! - **R5.1** no dependencies and no input or output;
//! - **R6.1** no floats, in any type, constant or intermediate value;
//! - **R6.2** no clock, file, network, environment variable, global, thread or
//!   interior mutability: every function works only on its arguments;
//! - **R6.3** no `HashMap` or `HashSet`: state lives in vectors sorted by ID;
//! - **R6.5** one order: ascending ID, and the lower ID wins a tie.
//!
//! # Modules
//!
//! The modules follow the layout of section 15.6 ("One package, one place").
//! A module calls only into the modules its package needs: the Needs column
//! of the table in section 15.6. An interface changes only in a pull request
//! of its own.
//!
//! | Module | Holds |
//! | --- | --- |
//! | [`num`] | `Fx`, geometry, the generator, the identifiers (6.2 to 6.4) |
//! | [`data`] | The data tables of section 12 |
//! | [`field`] | Distance fields and line of sight (8.2, 8.3) |
//! | [`state`] | The battle state, effective stats, creating a battle, canonical bytes, the uniform grid, keeping a position inside the arena, the frame of the tick (6.5 to 6.7, 8.1, 8.4, 8.8) |
//! | [`rules`] | The match state, economy, plan validation, bans, round result, match end (8.8 to 8.11) |
//! | [`movement`] | Tick steps 2 and 3: targets, movement, separation, walls, holding; the first targets (8.3, 8.4, R17.16) |
//! | [`attack`] | Tick steps 4 to 6: timers, interception, attacks, damage, creating a projectile (8.5) |
//! | [`projectile`] | Tick steps 7 and 8: projectiles in flight, barriers, kill effects (8.6, 8.7) |
//! | [`scenario`] | The fixed scenarios (9.3, 13.8) |
//!
//! This file belongs to the interface: it only lists the modules and
//! re-exports their types.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![deny(clippy::disallowed_types)]
#![warn(missing_docs)]

pub(crate) mod attack;
pub mod data;
pub mod field;
pub(crate) mod ground;
pub(crate) mod movement;
pub mod num;
pub(crate) mod projectile;
pub mod rules;
pub mod scenario;
pub mod state;
pub(crate) mod summon;
#[cfg(test)]
pub(crate) mod testing;

pub use data::Card;
pub use data::CardCategory;
pub use data::Category;
pub use data::Direction;
pub use data::LayoutId;
pub use data::ProjectileKind;
pub use data::SeatRow;
pub use data::Tech;
pub use data::UnitKind;
pub use data::UnitStats;
pub use data::Wall;
pub use data::WallLayoutId;
pub use movement::FirstTarget;
pub use movement::first_targets;
pub use movement::first_targets_on_board;
pub use num::Fx;
pub use num::PackId;
pub use num::ProjectileId;
pub use num::Rect;
pub use num::Rng;
pub use num::Slot;
pub use num::TeamId;
pub use num::UnitId;
pub use num::Vec2;
pub use rules::BeaconFault;
pub use rules::GoldSpent;
pub use rules::HeldCard;
pub use rules::LevelFault;
pub use rules::LpLoss;
pub use rules::MatchRules;
pub use rules::MatchState;
pub use rules::MoveFault;
pub use rules::Offer;
pub use rules::OfferedCard;
pub use rules::OwnedTech;
pub use rules::PackTotals;
pub use rules::PlacedPack;
pub use rules::PlacementFault;
pub use rules::PlanFault;
pub use rules::PlannedBeacon;
pub use rules::PlannedDrop;
pub use rules::PlannedMove;
pub use rules::PlannedPack;
pub use rules::PlannedTech;
pub use rules::PlayerState;
pub use rules::RoundOutcome;
pub use rules::RoundPlan;
pub use rules::RoundResult;
pub use rules::SellFault;
pub use rules::StatTotals;
pub use rules::TechFault;
pub use scenario::Scenario;
pub use state::BattleCard;
pub use state::BattleEvent;
pub use state::BattlePlayer;
pub use state::BattleState;
pub use state::DelayedBlast;
pub use state::DistanceField;
pub use state::EffectiveStats;
pub use state::FieldCell;
pub use state::Ground;
pub use state::LevelledStats;
pub use state::Projectile;
pub use state::TechLevels;
pub use state::Unit;
