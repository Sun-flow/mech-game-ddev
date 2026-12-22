//! Retribution's counterattacks (SPECS.md rule R21.5).

use super::Blow;
use super::attacks::melee_attack;
use crate::data::rule_constants;
use crate::field::has_line_of_sight;
use crate::num::within;
use crate::state::{BattleEvent, BattleState, TickFrame};

/// R21.5, at the end of step 5, 6 or 7: the pending counters are gone
/// through in the order they were added, and the list is emptied. For a pair
/// (b, k): if both are alive, b is neither frozen nor reviving, k is not
/// intangible, k is within b's attack range of b and b has line of sight to
/// k, the roll is made, one value of the generator for each such pair, and
/// on success b counterattacks k: one melee blow with b's damage stat, its
/// splash and Lifesteal as for any blow, and an `Attacked` event. b's
/// cooldown and target stay as they are.
///
/// A counterattack does not strike (R21.2), so the list cannot grow while
/// it is gone through.
pub(crate) fn make_counters(state: &mut BattleState, frame: &mut TickFrame) {
    if frame.counters.is_empty() {
        return;
    }
    // Taken out of the frame while they are made, and given back empty so
    // that the memory is reused.
    let mut pairs = std::mem::take(&mut frame.counters);
    let mut nearby = Vec::new();
    for &(berserker, attacker) in &pairs {
        let (Some(index), Some(k)) = (state.unit_index(berserker), state.unit(attacker)) else {
            continue;
        };
        let b = &state.units[index];
        // A reviving unit is frozen.
        if !b.alive || b.is_frozen() || !k.can_be_reached() {
            continue;
        }
        let stats = state.stats_of(b);
        if !within(b.pos, k.pos, stats.attack_range)
            || !has_line_of_sight(&state.walls, b.pos, k.pos)
        {
            continue;
        }
        let damage = stats.damage;
        let target = k.clone();
        if !state.rng.chance(rule_constants().retribution_chance) {
            continue;
        }
        frame.events.push(BattleEvent::Attacked {
            attacker: berserker,
            target: attacker,
        });
        melee_attack(state, frame, index, &target, damage, Blow::new, &mut nearby);
    }
    pairs.clear();
    // Nothing was added meanwhile: a counter's blows do not strike.
    debug_assert!(frame.counters.is_empty(), "a counter caused a counter");
    frame.counters = pairs;
}
