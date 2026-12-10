//! Tick step 7: projectiles in flight and barriers (SPECS.md rules R8.8 and
//! R8.9).

#![expect(
    unused_variables,
    reason = "the step is empty and the bodies are placeholders until package 18 fills them"
)]

use crate::state::{BattleState, TickFrame};

/// Step 7, projectiles: every projectile, including those created in step 6,
/// moves and is tested against walls, barriers and units (R8.8, R8.9).
pub fn fly_projectiles(state: &mut BattleState, frame: &mut TickFrame) {}
