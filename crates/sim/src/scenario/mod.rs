//! The fixed scenarios (SPECS.md sections 9.3 and 13.8).
//!
//! Owned by package 19, which fills in every body in this folder. Scenarios
//! are built directly as battle states, so the benchmark, the harness and
//! the game's bench scene all use the same ones.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 19 fills them"
)]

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
    todo!()
}

/// Builds the scenario called `name`, or `None` for an unknown name.
pub fn build(name: &str) -> Option<Scenario> {
    todo!()
}
