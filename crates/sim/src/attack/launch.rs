//! Creating a projectile (SPECS.md rule R8.8, "Creation").

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 17 fills them"
)]

use crate::num::{Fx, ProjectileId, UnitId, Vec2};
use crate::state::{BattleState, TickFrame};

/// R8.8, "creation": creates the projectile of `attacker`, aimed at the
/// position `target_pos`, with the damage `damage` (x of R8.11), appends it
/// to the state's projectile list, adds a `ProjectileCreated` event and
/// returns its ID.
pub fn create_projectile(
    state: &mut BattleState,
    frame: &mut TickFrame,
    attacker: UnitId,
    target_pos: Vec2,
    damage: Fx,
) -> ProjectileId {
    todo!()
}
