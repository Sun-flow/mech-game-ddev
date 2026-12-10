//! Damage (SPECS.md rule R8.12).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 17 fills them"
)]

use crate::num::{Fx, UnitId};
use crate::state::{BattleState, TickFrame};

/// One application of R8.12: "unit v takes x damage from unit k".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Blow {
    /// v: the unit that takes the damage.
    pub victim: UnitId,
    /// k: the unit credited with the damage and, if v dies, with the kill.
    /// It may be dead.
    pub attacker: UnitId,
    /// x: the damage before armour.
    pub amount: Fx,
    /// Whether armour is ignored.
    pub ignores_armour: bool,
    /// Whether this is the damage of Death Throes; a death it causes is
    /// marked so in the death list (R8.10).
    pub death_throes: bool,
}

/// R8.12: applies one blow and returns `removed`, the HP taken. If the victim
/// is not alive nothing happens and the result is zero. Otherwise the HP and
/// both units' statistics change, a `Hit` event is added, and if the victim's
/// HP reaches 0 it dies at once: the killer's `kills` goes up, a `Died` event
/// is added and the death is appended to `frame.deaths`.
///
/// Every package that deals damage calls this one function.
pub fn deal_damage(state: &mut BattleState, frame: &mut TickFrame, blow: Blow) -> Fx {
    todo!()
}
