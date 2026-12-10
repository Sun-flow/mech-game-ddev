//! Tick step 4: timers (SPECS.md rule R8.11).

#![expect(
    unused_variables,
    reason = "the step is empty until package 17 fills it"
)]

use crate::state::BattleState;

/// Step 4, timers: every living unit's cooldown and Expendable timer count
/// down (R8.11).
pub fn count_down_timers(state: &mut BattleState) {}
