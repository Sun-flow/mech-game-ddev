//! Tick step 2: choosing targets (SPECS.md rule R8.3).

#![expect(
    unused_variables,
    reason = "the step is empty until package 16 fills it"
)]

use crate::state::{BattleState, TickFrame};

/// Step 2, targets: every living unit chooses its target (R8.3), reading
/// positions as they are at the start of the step. The search uses
/// `frame.grid`, which holds those positions.
pub fn choose_targets(state: &mut BattleState, frame: &mut TickFrame) {}
