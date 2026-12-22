//! Tick steps 4 to 6: timers, interception, attacks and damage, creating a
//! projectile and the instant shot (SPECS.md section 8.5 and rule R8.8,
//! "Creation").

mod area;
mod attacks;
mod counters;
mod damage;
mod evasion;
mod experience;
mod instant;
mod interception;
mod launch;
mod nearest;
mod rate;
mod regeneration;
mod timers;

pub(crate) use area::Area;
pub(crate) use area::hit_enemies_around;
pub(crate) use attacks::make_attacks;
pub(crate) use counters::make_counters;
pub(crate) use damage::Blow;
pub(crate) use damage::deal_blow;
pub(crate) use damage::deal_damage;
pub(crate) use damage::roll_toxic_skin;
pub(crate) use evasion::{Aimed, dodges};
pub(crate) use instant::shoot_instantly;
pub(crate) use interception::intercept_rockets;
pub(crate) use launch::create_projectile;
pub(crate) use nearest::nearest_passing;
pub(crate) use rate::pay_cooldown;
pub(crate) use timers::count_down_timers;

#[cfg(test)]
mod army_card_tests;
#[cfg(test)]
mod new_techs_tests;
