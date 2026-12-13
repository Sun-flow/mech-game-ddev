//! Tick steps 7 and 8: projectiles in flight, barriers and kill effects
//! (SPECS.md sections 8.6 and 8.7).

mod flight;
mod kill_effects;

pub(crate) use flight::fly_projectiles;
pub(crate) use kill_effects::process_kill_effects;
