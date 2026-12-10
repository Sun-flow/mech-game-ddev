//! Tick step 7: projectiles in flight and barriers (SPECS.md rules R8.8 and
//! R8.9).

#![expect(
    unused_variables,
    reason = "the step is empty and the bodies are placeholders until package 18 fills them"
)]

use crate::state::{BattleState, TickFrame, Unit};

/// Step 7, projectiles: every projectile, including those created in step 6,
/// moves and is tested against walls, barriers and units (R8.8, R8.9).
pub fn fly_projectiles(state: &mut BattleState, frame: &mut TickFrame) {}

/// Section 8.1: whether a unit has a barrier: it is alive and its
/// `barrier_hp` is above 0.
pub fn has_barrier(unit: &Unit) -> bool {
    todo!()
}
