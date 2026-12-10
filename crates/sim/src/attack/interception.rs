//! Tick step 5: interception (SPECS.md rule R8.7).

#![expect(
    unused_variables,
    reason = "the step is empty until package 17 fills it"
)]

use crate::state::{BattleState, TickFrame};

/// Step 5, interception: Interceptors shoot down rockets (R8.7). Each
/// Interceptor that does is noted in `frame.intercepted` for step 6.
pub fn intercept_rockets(state: &mut BattleState, frame: &mut TickFrame) {}
