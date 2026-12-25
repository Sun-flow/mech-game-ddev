//! The fixed scenarios (SPECS.md sections 9.3 and 13.8).
//!
//! Scenarios are built directly as battle states, so the benchmark, the
//! harness and the game's bench scene all use the same ones.
//!
//! Two of them are those of section 9.3, `duel-2000` and `ffa-5000`
//! ([`benchmark`]). The rest are the golden set of section 13.8, whose
//! contents section 13.8 leaves to the build ([`golden`]):
//!
//! - `kinds-A-vs-B`: each kind against each of the three kinds that follow it
//!   in the table of section 12.1 (wrapping round), 600 gold of packs each;
//! - `techs-KIND`: every tech of one kind in use against a mixed army;
//! - `walls-N`: one pack of every kind on each side of wall layout N;
//! - `ffa-8`: eight teams on `test-8`, run to the end (TC4);
//! - `cards-1`: the kind upgrades and army-wide cards in battle;
//! - `tech-NAME`: one of the techs of section 21 at work ([`new_techs`]).
//!
//! Section 16.9 adds two benchmarks for the second milestone, `ffa4-3000`
//! and `rr8-4000`, and the golden scenario `ffa4-1`; section 13.8 adds
//! `variants-1`, every variant card in one battle, after it. The two benchmarks are
//! built by name ([`build`], [`build_boards`]) and are not in [`names`]:
//! the harness lists them after these, with `rr8-1`, which it builds itself
//! from the rules of `session` (section 16.9).

mod armies;
mod benchmark;
mod golden;
mod new_techs;

pub use armies::place_pack;

use crate::state::BattleState;

/// One fixed scenario: a battle state built exactly as section 9.3 or the
/// golden-digest set of section 13.8 describes it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Scenario {
    /// Its name, as `mech-harness scenario --list` prints it: `duel-2000`,
    /// `ffa-5000`, and the golden scenarios.
    pub name: &'static str,
    /// How many ticks a run of it lasts, unless the battle ends first.
    pub ticks: u32,
    /// The state at tick 0.
    pub state: BattleState,
}

/// The names of every scenario, in the order `mech-harness scenario --list`
/// prints them.
pub fn names() -> Vec<&'static str> {
    let mut names = vec![benchmark::DUEL_2000, benchmark::FFA_5000];
    names.extend(golden::names());
    names.extend(new_techs::names());
    names
}

/// Builds the scenario called `name`, or `None` for an unknown name.
pub fn build(name: &str) -> Option<Scenario> {
    match name {
        benchmark::DUEL_2000 => Some(benchmark::duel_2000()),
        benchmark::FFA_5000 => Some(benchmark::ffa_5000()),
        benchmark::FFA4_3000 => Some(benchmark::ffa4_3000()),
        benchmark::SUMMONERS_200 => Some(benchmark::summoners_200()),
        _ => golden::build(name).or_else(|| new_techs::build(name)),
    }
}

/// Builds the scenario called `name` that is several battles at once, one
/// [`Scenario`] per board in board order, each with the scenario's name; or
/// `None` for any other name. There is one: `rr8-4000` (section 16.9), the
/// four boards of a round-robin round, which a run steps once each per tick
/// (R16.6).
pub fn build_boards(name: &str) -> Option<Vec<Scenario>> {
    match name {
        benchmark::RR8_4000 => Some(benchmark::rr8_4000()),
        _ => None,
    }
}
