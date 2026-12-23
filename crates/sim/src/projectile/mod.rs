//! Tick steps 7 and 8: projectiles in flight, barriers, delayed blasts and
//! kill effects (SPECS.md sections 8.6 and 8.7).

mod delayed_blast;
mod flight;
mod kill_effects;
mod status;

pub(crate) use flight::absorb;
pub(crate) use flight::fly_projectiles;
pub(crate) use flight::nearest_barrier_touched;
pub(crate) use kill_effects::Lookup;
pub(crate) use kill_effects::process_kill_effects;
