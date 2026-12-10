//! Tick step 3: movement, separation, walls, bounds and holding position
//! (SPECS.md rules R8.4 to R8.6).

#![expect(
    unused_variables,
    reason = "the step is empty until package 16 fills it"
)]

use crate::state::{BattleState, TickFrame};

/// Step 3, movement: every living unit's new position is computed from one
/// snapshot of all positions (its own move, the pushes of separation, then
/// blocked cells, walls and bounds), and then the holding counter is updated
/// (R8.4 to R8.6). `frame.grid` holds the snapshot's positions. Steps 4 to 6
/// of R8.4 are [`crate::state::confine_position`].
pub fn move_units(state: &mut BattleState, frame: &mut TickFrame) {}
