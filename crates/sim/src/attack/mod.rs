//! Tick steps 4 to 6: timers, interception, attacks and damage, and creating
//! a projectile (SPECS.md section 8.5 and rule R8.8, "Creation").

mod attacks;
mod damage;
mod interception;
mod launch;
mod rate;
mod timers;

pub(crate) use attacks::make_attacks;
pub(crate) use damage::Blow;
pub(crate) use damage::deal_damage;
pub(crate) use interception::intercept_rockets;
pub(crate) use launch::create_projectile;
pub(crate) use rate::attack_interval;
pub(crate) use rate::attacks_per_second;
pub(crate) use timers::count_down_timers;
