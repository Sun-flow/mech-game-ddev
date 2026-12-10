//! Tick steps 2 and 3: targeting, movement, separation, walls and holding
//! position (SPECS.md sections 8.3 and 8.4).
//!
//! Owned by package 16, which fills in every body in this folder. Until it
//! does, both steps do nothing, so that a battle with no units can already
//! run (section 15.6).

mod targeting;
mod walk;

pub use targeting::choose_targets;
pub use walk::move_units;
