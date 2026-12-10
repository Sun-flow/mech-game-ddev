//! Tick steps 7 and 8: projectiles in flight, barriers and kill effects
//! (SPECS.md sections 8.6 and 8.7).
//!
//! Owned by package 18, which fills in every body in this folder. Until it
//! does, both steps do nothing, so that a battle with no units can already
//! run (section 15.6).

mod flight;
mod kill_effects;

pub use flight::{fly_projectiles, has_barrier};
pub use kill_effects::process_kill_effects;
