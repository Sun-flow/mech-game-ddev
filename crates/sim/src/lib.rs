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
//! # Modules and the packages that own them
//!
//! Section 15.6 gives each work package its own modules, so that two packages
//! never edit the same file. Package 1 wrote every public type and signature;
//! each later package fills in the bodies of its own module and changes
//! nothing outside it. An interface changes only in a pull request of its own.
//!
//! | Module | Holds | Package |
//! | --- | --- | --- |
//! | [`num`] | `Fx`, geometry, the generator, the identifiers (6.2 to 6.4) | 3 |
//! | [`data`] | The data tables of section 12 | 4 |
//! | [`field`] | Distance fields and line of sight (8.2, 8.3) | 13 |
//! | [`state`] | The battle state, effective stats, creating a battle, canonical bytes, the uniform grid, keeping a position inside the arena, the frame of the tick (6.5 to 6.7, 8.1, 8.4, 8.8) | 14 |
//! | [`rules`] | The match state, economy, plan validation, bans, round result, match end (8.8 to 8.11) | 15 |
//! | [`movement`] | Tick steps 2 and 3: targets, movement, separation, walls, holding (8.3, 8.4) | 16 |
//! | [`attack`] | Tick steps 4 to 6: timers, interception, attacks, damage, creating a projectile (8.5) | 17 |
//! | [`projectile`] | Tick steps 7 and 8: projectiles in flight, barriers, kill effects (8.6, 8.7) | 18 |
//! | [`scenario`] | The fixed scenarios (9.3, 13.8) | 19 |
//!
//! A package calls only into the modules of the packages it needs (the
//! table of section 15.6), because the others may not be filled in yet.
//!
//! This file belongs to the interface: it only lists the modules and
//! re-exports their types.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![deny(clippy::disallowed_types)]
#![warn(missing_docs)]

pub mod attack;
pub mod data;
pub mod field;
pub mod movement;
pub mod num;
pub mod projectile;
pub mod rules;
pub mod scenario;
pub mod state;
#[cfg(test)]
pub(crate) mod testing;

pub use attack::Blow;
pub use data::{
    Category, Direction, LayoutId, LayoutRow, PackRow, ProjectileKind, RuleConstants, SeatRow,
    Stat, StatChange, Tech, TechRow, TechType, UnitKind, UnitStats, Wall, WallLayoutId,
    WallLayoutRow,
};
pub use field::{CellIndex, FieldSize};
pub use num::{Fx, PackId, ProjectileId, Ratio, Rect, Rng, Slot, TeamId, UnitId, Vec2};
pub use rules::{
    LpLoss, MatchDecision, MatchState, OwnedTech, PackTotals, PlacedPack, PlacementFault,
    PlanError, PlanFault, PlannedPack, PlannedTech, PlayerState, RoundOutcome, RoundPlan,
    RoundResult, StatTotals, TechFault,
};
pub use scenario::Scenario;
pub use state::{
    BattleEvent, BattlePlayer, BattleState, BattleStatus, Death, DistanceField, EffectiveStats,
    FieldCell, Projectile, TechMask, TickFrame, UniformGrid, Unit,
};
