//! The attack rate and the attack interval (SPECS.md section 8.5).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 17 fills them"
)]

use crate::num::Fx;
use crate::state::{BattleState, Unit};

/// R8.6: the Entrench stack count of a unit: `min(still_ticks / 30, 4)`.
pub fn entrench_stacks(unit: &Unit) -> u32 {
    todo!()
}

/// Section 8.5, "attack rate": a unit's attacks per second at the moment it
/// attacks: its stat, changed by Berserker rage, Entrench and Expendable, in
/// that order.
pub fn attacks_per_second(state: &BattleState, unit: &Unit) -> Fx {
    todo!()
}

/// Section 8.5: the attack interval for a rate: `(30 << 32) / raw rate` in
/// `i64`, truncated; a raw `Fx` number of ticks. The rate is above zero.
pub fn attack_interval(attacks_per_second: Fx) -> Fx {
    todo!()
}
