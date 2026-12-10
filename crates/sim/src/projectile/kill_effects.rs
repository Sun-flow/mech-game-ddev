//! Tick step 8: kill effects (SPECS.md rule R8.10).

#![expect(
    unused_variables,
    reason = "the step is empty until package 18 fills it"
)]

use crate::state::{BattleState, TickFrame};

/// Step 8, kill effects: `frame.deaths` is processed in the order the deaths
/// happened; effects that kill append to it, and the loop continues until the
/// list is exhausted (R8.10: Death Throes, Expendable, Scavenge). A spawned
/// unit is placed with [`crate::state::confine_position`].
pub fn process_kill_effects(state: &mut BattleState, frame: &mut TickFrame) {}
