//! Keeping a position out of the blocked cells, clear of the walls and inside
//! the arena (SPECS.md rule R8.4, steps 4 to 6).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 14 fills them"
)]

use super::BattleState;
use crate::num::{Fx, Vec2};

/// R8.4 steps 4 to 6 for one position: where a unit of radius `radius` ends
/// up when its new position would be `pos`.
///
/// 4. If the point lies in a blocked cell, it is moved straight out of that
///    wall's blocked rectangle through its nearest side (on a tie left, then
///    right, then top, then bottom).
/// 5. For each wall in layout order, a centre closer to the wall than the
///    radius is moved away from the wall's nearest point until its distance
///    is the radius.
/// 6. x is clamped to [radius, arena width - radius] and y to [radius, arena
///    height - radius].
///
/// The movement step applies it to every unit (step 3 of the tick), and a
/// unit that appears during a battle is placed by it (R8.10), so it lives
/// here, where both can reach it.
pub fn confine_position(state: &BattleState, pos: Vec2, radius: Fx) -> Vec2 {
    todo!()
}
