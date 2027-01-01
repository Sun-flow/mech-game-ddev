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

pub use battle::BattleCard;
pub use battle::BattlePlayer;
pub use battle::BattleState;
pub use battle::DelayedBlast;
pub use battle::DistanceField;
pub use battle::EffectiveStats;
pub use battle::FieldCell;
pub use battle::Ground;
pub use battle::LevelledStats;
pub use battle::Projectile;
pub(crate) use battle::TeamsLeft;
pub use battle::TechLevels;
pub use battle::Unit;
pub(crate) use battle::teams_left;
pub(crate) use confine::confine_position;
pub(crate) use confine::inside_arena;
pub use create::create_battle;
pub use create::create_battle_without_fields;
pub use create::follows_beacon;
pub use create::pack_unit_positions;
pub use create::unit_level;
pub use digest::write_delayed_blast_bytes;
pub use digest::write_ground_bytes;
pub use digest::write_projectile_bytes;
pub use digest::write_state_bytes;
pub use digest::write_unit_bytes;
pub use events::BattleEvent;
pub(crate) use grid::UniformGrid;
pub use stats::effective_stats;
pub use stats::effective_stats_at_level;
pub use stats::player_effective_stats;
pub use stats::player_stats;
pub use stats::stats_at_level;
pub use stats::stats_with_techs;
pub use stats::tech_levels;
pub use stats::techs_of_kind;
pub use tick::BattleStatus;
pub(crate) use tick::Death;
pub use tick::TickFrame;
pub use tick::TickPart;
pub(crate) use tick::fields_step;
pub use tick::step;
pub use tick::step_with;

#[cfg(test)]
mod card_stats_tests;
