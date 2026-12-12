//! Tick steps 2 and 3: targeting, movement, separation, walls and holding
//! position (SPECS.md sections 8.3 and 8.4).

mod targeting;
mod walk;

pub use targeting::choose_targets;
pub use walk::move_units;
