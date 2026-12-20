//! The Evasion roll (SPECS.md rule R8.8 step 3).

use crate::data::{Tech, UnitKind, rule_constants};
use crate::state::{BattleState, Unit};

/// R8.8: whether `target` dodges a shot that would hit it: a Scout whose
/// owner has Evasion makes the roll. A value of the battle's generator is
/// drawn for such a Scout only, alive or not. A projectile that touches a
/// unit and an instant shot both ask here.
pub(crate) fn evades(state: &mut BattleState, target: &Unit) -> bool {
    target.kind == UnitKind::Scout
        && state.unit_has_tech(target, Tech::Evasion)
        && state.rng.chance(rule_constants().evasion_chance)
}
