//! Spawns and their count (SPECS.md rule R21.19): a spawn is created and
//! dies through here, so that the header's `spawns` and the HP of its
//! owner's other spawns follow.

use crate::data::{Tech, UnitKind};
use crate::num::{Fx, UnitId, Vec2};
use crate::state::{BattleEvent, BattleState, TickFrame, Unit, confine_position};

/// What a new spawn is, beside the unit it comes from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct NewSpawn {
    /// Its kind: the Thrall for a summon, any kind for a copy.
    pub kind: UnitKind,
    /// Its level (R21.13, R21.16).
    pub level: u8,
    /// Where it appears, before it is moved out of walls and into the
    /// bounds.
    pub near: Vec2,
    /// Whether it is a copy of R21.16.
    pub copied: bool,
}

/// Creates one spawn for the owner of `parent` (R21.14: the Summoner), as
/// Scavenge creates a unit: the next spawn ID of that owner (R6.19), the
/// parent's `owner`, `team` and `pack_id`, its position moved as steps 4 to
/// 6 of R8.4 move a new position, full HP at the count of R21.19 that
/// includes it, its barrier HP, and zero in every other field. The owner's
/// `spawns` rises by 1, and each of the owner's other living spawns gains
/// the HP its maximum HP rose by. The unit list stays in ID order and a
/// `Spawned` event is produced. Returns the new unit's ID, or `None` when
/// the owner is no player of the battle.
pub(crate) fn create_spawn(
    state: &mut BattleState,
    frame: &mut TickFrame,
    parent: &Unit,
    new: NewSpawn,
) -> Option<UnitId> {
    let slot = usize::from(parent.owner.0);
    let stats = *state.player(parent.owner)?.stats_at(new.kind, new.level);
    let spawned = state.spawn_count.get_mut(slot)?;
    *spawned = spawned.saturating_add(1);
    let id = UnitId::spawned(parent.owner, *spawned);
    let pos = confine_position(state, new.near, stats.radius);

    let before = linked_max_hp(state, parent);
    let living = state.spawns.get_mut(slot)?;
    *living = living.saturating_add(1);
    // n rose by one for each of the owner's other living spawns: its HP
    // rises by what its maximum HP rose by; a reviving one's is that of its
    // rise at the new maximum HP (A240).
    for (index, was) in before {
        let now = state.stats_of(&state.units[index]).max_hp;
        let unit = &mut state.units[index];
        unit.hp = if unit.is_reviving() {
            unit.revived_hp(now)
        } else {
            unit.hp + (now - was).max(Fx::ZERO)
        };
    }

    let mut unit = Unit {
        level: new.level,
        copied: new.copied,
        ..Unit::at_full_strength(
            id,
            parent.owner,
            parent.team,
            new.kind,
            parent.pack_id,
            pos,
            &stats,
        )
    };
    // Full HP at the count that includes it.
    unit.hp = state.stats_of(&unit).max_hp;
    let place = state.units.partition_point(|other| other.id < id);
    state.units.insert(place, unit);
    frame.events.push(BattleEvent::Spawned { unit: id, pos });
    Some(id)
}

/// R21.19: the unit `victim` has just died (`alive` is already 0). If it
/// was a spawn its owner's `spawns` falls by 1, and each of the owner's
/// living spawns whose HP is above its new maximum HP is brought down to
/// it, and a reviving one's to its rise at that maximum (A240). Every place that ends a unit's life calls this once.
///
/// A unit that falls under Undying (R21.6) does not die and does not come
/// here (R21.19, "still a living spawn").
pub(crate) fn spawn_died(state: &mut BattleState, victim: UnitId) {
    let Some(dead) = state.unit(victim) else {
        return;
    };
    if !dead.is_spawn() {
        return;
    }
    let owner = dead.owner;
    let Some(living) = state.spawns.get_mut(usize::from(owner.0)) else {
        return;
    };
    *living = living.saturating_sub(1);
    if !state.has_tech(owner, UnitKind::Summoner, Tech::SoulLink) {
        return;
    }
    for index in 0..state.units.len() {
        let unit = &state.units[index];
        if unit.alive && unit.owner == owner && unit.is_spawn() {
            let max_hp = state.stats_of(unit).max_hp;
            let unit = &mut state.units[index];
            unit.hp = if unit.is_reviving() {
                unit.revived_hp(max_hp)
            } else {
                unit.hp.min(max_hp)
            };
        }
    }
}

/// The places and the maximum HP, as they are now, of the living spawns of
/// the owner of `parent`, whose HP the count moves, in ID order; none when
/// the owner has no Soul Link, since no maximum HP then moves with the
/// count.
fn linked_max_hp(state: &BattleState, parent: &Unit) -> Vec<(usize, Fx)> {
    if !state.has_tech(parent.owner, UnitKind::Summoner, Tech::SoulLink) {
        return Vec::new();
    }
    state
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| unit.alive && unit.owner == parent.owner && unit.is_spawn())
        .map(|(index, unit)| (index, state.stats_of(unit).max_hp))
        .collect()
}
