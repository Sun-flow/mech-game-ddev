//! The Summoner (SPECS.md rules R21.12 to R21.15 and R21.19): summoning at
//! the end of step 8, creating a spawn, and the count of living spawns that
//! Soul Link reads.
//!
//! A spawn's stats, with the link's share, are read where every unit's are:
//! [`crate::state::BattleState::stats_of`].

mod spawns;
mod thralls;

pub(crate) use spawns::spawn_died;
pub(crate) use thralls::summon_thralls;

#[cfg(test)]
mod card_tests;
#[cfg(test)]
mod data_tests;
#[cfg(test)]
mod soul_link_tests;
#[cfg(test)]
mod summoning_tests;
#[cfg(test)]
mod thrall_tests;
