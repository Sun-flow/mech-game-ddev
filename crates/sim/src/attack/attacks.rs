//! Tick step 6: attacks (SPECS.md rule R8.11).

#![expect(
    unused_variables,
    reason = "the step is empty until package 17 fills it"
)]

use crate::state::{BattleState, TickFrame};

/// Step 6, attacks: the list of attackers is fixed first, then each attacks:
/// melee damage lands now, ranged attacks create projectiles (R8.11).
pub fn make_attacks(state: &mut BattleState, frame: &mut TickFrame) {}
