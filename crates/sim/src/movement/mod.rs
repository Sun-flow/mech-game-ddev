//! Tick steps 2 and 3: targeting, movement, separation, walls and holding
//! position (SPECS.md sections 8.3 and 8.4), and the first targets the Build
//! screen shows (R17.16).

mod first_targets;
mod targeting;
mod walk;

pub use first_targets::FirstTarget;
pub use first_targets::first_targets;
pub use first_targets::first_targets_on_board;
pub(crate) use targeting::choose_targets;
pub(crate) use walk::move_units;
