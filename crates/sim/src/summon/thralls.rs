//! Summoning (SPECS.md rule R21.14), at the end of tick step 8.

use super::spawns::{NewSpawn, Spawning};
use crate::data::{CHAFF_BAY_PLACES, Tech, UnitKind, chaff_bay_offset, rule_constants};
use crate::num::Slot;
use crate::state::{BattleState, TickFrame};

/// R21.14, at the end of step 8, after every kill effect: for each living
/// Summoner that is not frozen, in ID order, the list being the Summoners
/// alive at this moment but for the copies this step has made (R21.16),
/// whose timers first fall in the next tick: `summon_ticks` falls by 1, and
/// at 0 it becomes the Summoner's summoning time and the Summoner summons a
/// group of 4 Thralls, one after another. The timer is 1 when a Summoner is created, so its first
/// group comes in the first tick it counts. A frozen Summoner's timer
/// stands still. The frame's grid is left holding the new units too.
pub(crate) fn summon_thralls(state: &mut BattleState, frame: &mut TickFrame) {
    let constants = rule_constants();
    // The groups of one tick are created together: no Summoner reads a
    // unit that another has summoned in it.
    let mut spawning = Spawning::begin(state);
    let mut summoned_any = false;
    for index in 0..state.units.len() {
        let summoner = &mut state.units[index];
        if !summoner.alive
            || !summoner.kind.summons()
            || summoner.is_frozen()
            || frame.copied_summoners.contains(&summoner.id)
        {
            continue;
        }
        summoner.summon_ticks = summoner.summon_ticks.saturating_sub(1);
        if summoner.summon_ticks > 0 {
            continue;
        }
        let owner = summoner.owner;
        state.units[index].summon_ticks = summoning_time(state, owner);
        let mut summoner = state.units[index].clone();
        for _ in 0..constants.summon_group {
            // Offset number `summoned` + 1 of the Chaff Bay table.
            let offset = chaff_bay_offset(u32::from(summoner.summoned) + 1);
            let thrall = NewSpawn {
                kind: UnitKind::Thrall,
                level: summoner.level,
                near: summoner.pos + offset,
                copied: false,
            };
            if spawning.add(state, frame, &summoner, thrall).is_some() {
                summoned_any = true;
            }
            // 0 to 19 and round again: it cannot overflow (A241).
            summoner.summoned = (summoner.summoned + 1) % CHAFF_BAY_PLACES;
        }
        state.units[index].summoned = summoner.summoned;
    }
    spawning.finish(state);
    if summoned_any {
        frame.grid.rebuild(state);
    }
}

/// R21.14 (A281): the ticks between two groups of a Summoner of the player
/// in `owner`, as that player's levels of Swift Summoning for the Summoner
/// stand now: 300 less 30 for each, so 300, 270, 240 or 210.
fn summoning_time(state: &BattleState, owner: Slot) -> u16 {
    let level = state.player(owner).map_or(0, |player| {
        player.techs[UnitKind::Summoner as usize].level(Tech::SwiftSummoning)
    });
    rule_constants().summoning_ticks(level)
}
