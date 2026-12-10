//! Tick steps 4 to 6: timers, interception, attacks and damage, and creating
//! a projectile (SPECS.md section 8.5 and rule R8.8, "Creation").
//!
//! Owned by package 17, which fills in every body in this folder. Until it
//! does, the three steps do nothing, so that a battle with no units can
//! already run (section 15.6).

mod attacks;
mod damage;
mod interception;
mod launch;
mod rate;
mod timers;

pub use attacks::make_attacks;
pub use damage::{Blow, deal_damage};
pub use interception::intercept_rockets;
pub use launch::create_projectile;
pub use rate::{attack_interval, attacks_per_second, entrench_stacks};
pub use timers::count_down_timers;
