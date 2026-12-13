//! The battle state and the frame of the tick (SPECS.md sections 6.5 to 6.7,
//! 8.1 and 8.8).
//!
//! The structures of section 6.5 and the event list are part of the
//! interface.

mod battle;
mod confine;
mod create;
mod digest;
mod events;
mod grid;
mod stats;
mod tick;

pub use battle::{
    BattlePlayer, BattleState, DistanceField, EffectiveStats, FieldCell, Projectile, TechMask, Unit,
};
pub(crate) use confine::confine_position;
pub use create::{create_battle, pack_unit_positions};
pub use digest::{write_projectile_bytes, write_state_bytes, write_unit_bytes};
pub use events::BattleEvent;
pub(crate) use grid::UniformGrid;
pub(crate) use stats::techs_of_kind;
pub use stats::{effective_stats, stats_with_techs, tech_mask};
pub(crate) use tick::Death;
pub use tick::{BattleStatus, TickFrame, step};
