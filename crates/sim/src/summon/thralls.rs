//! Summoning (SPECS.md rule R21.14), at the end of tick step 8.

use super::spawns::{NewSpawn, create_spawn};
use crate::data::{UnitKind, chaff_bay_offset, rule_constants};
use crate::num::UnitId;
use crate::state::{BattleState, TickFrame};

/// R21.14, at the end of step 8, after every kill effect: for each living
/// Summoner that is not frozen, in ID order, the list being the Summoners
/// alive at this moment but for the copies this step has made (R21.16),
/// whose timers first fall in the next tick: `summon_ticks` falls by 1, and
/// at 0 it becomes 210 and the Summoner summons a group of 4 Thralls, one
/// after another. The timer is 1 when a Summoner is created, so its first
/// group comes in the first tick it counts. A frozen Summoner's timer
/// stands still. The frame's grid is left holding the new units too.
pub(crate) fn summon_thralls(state: &mut BattleState, frame: &mut TickFrame) {
    let summoners: Vec<UnitId> = state
        .units
        .iter()
        .filter(|unit| unit.alive && unit.kind.summons())
        .map(|unit| unit.id)
        .filter(|id| !frame.copied_summoners.contains(id))
        .collect();
    let mut summoned_any = false;
    for id in summoners {
        // A Thrall added for an earlier Summoner moves the places.
        let Some(index) = state.unit_index(id) else {
            continue;
        };
        let summoner = &mut state.units[index];
        if summoner.is_frozen() {
            continue;
        }
        summoner.summon_ticks = summoner.summon_ticks.saturating_sub(1);
        if summoner.summon_ticks > 0 {
            continue;
        }
        let constants = rule_constants();
        summoner.summon_ticks = constants.summon_ticks;
        let mut summoner = summoner.clone();
        for _ in 0..constants.summon_group {
            // Offset number (`summoned` mod 20) + 1 of the Chaff Bay table.
            let offset = chaff_bay_offset(u32::from(summoner.summoned) + 1);
            let thrall = NewSpawn {
                kind: UnitKind::Thrall,
                level: summoner.level,
                near: summoner.pos + offset,
                copied: false,
            };
            if create_spawn(state, frame, &summoner, thrall).is_some() {
                summoned_any = true;
            }
            // It stays at 65,535 once there.
            summoner.summoned = summoner.summoned.saturating_add(1);
        }
        let summoned = summoner.summoned;
        if let Some(summoner) = state.unit_mut(id) {
            summoner.summoned = summoned;
        }
    }
    if summoned_any {
        frame.grid.rebuild(state);
    }
}
