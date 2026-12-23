//! Spawns and their count (SPECS.md rule R21.19): a spawn is created and
//! dies through here, so that the header's `spawns` and the HP of its
//! owner's other spawns follow.

use crate::data::{Tech, UnitKind};
use crate::num::{Fx, Slot, UnitId, Vec2};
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

/// Creates one spawn for the owner of `parent` (R21.16: the Summoner that
/// makes a copy): a [`Spawning`] of one. The unit is in the list when this
/// returns, so the next kill effect of the same step 8 finds it. Returns
/// the new unit's ID, or `None` when the owner is no player of the battle.
pub(crate) fn create_spawn(
    state: &mut BattleState,
    frame: &mut TickFrame,
    parent: &Unit,
    new: NewSpawn,
) -> Option<UnitId> {
    let mut spawning = Spawning::begin(state);
    let id = spawning.add(state, frame, parent, new);
    spawning.finish(state);
    id
}

/// Spawns that are created one after another with nothing between them that
/// reads a unit (R21.14: the groups that the Summoners summon at the end of
/// step 8). Each is created as [`Spawning::add`] says, and
/// [`Spawning::finish`] leaves the battle as creating them one at a time
/// would, bit for bit, at the cost of one walk over the units and not one
/// for each spawn.
///
/// What makes that so: a spawn's maximum HP is a function of its row and of
/// the count of R21.19 alone, and it never falls as the count rises (R6.10
/// cuts towards zero). So the HP that each new spawn adds to another, what
/// that one's maximum HP rose by, sum to the rise from the first count to
/// the last; and between the first and the last no HP is read or changed by
/// anything else.
pub(crate) struct Spawning {
    /// The new units in the order they were created, each with the count of
    /// R21.19 it was created at, itself included.
    new: Vec<(Unit, u16)>,
    /// `spawns` as it was at the start.
    spawns_before: [u16; Slot::COUNT],
}

impl Spawning {
    /// Nothing created yet.
    pub(crate) fn begin(state: &BattleState) -> Spawning {
        Spawning {
            new: Vec::new(),
            spawns_before: state.spawns,
        }
    }

    /// Creates one spawn for the owner of `parent` (R21.14: the Summoner),
    /// as Scavenge creates a unit: the next spawn ID of that owner (R6.19),
    /// the parent's `owner`, `team` and `pack_id`, its position moved as
    /// steps 4 to 6 of R8.4 move a new position, its barrier HP, and zero in
    /// every other field. The owner's `spawns` rises by 1 and a `Spawned`
    /// event is produced. Its HP, and the unit's place in the list, are
    /// [`Spawning::finish`]'s to give. Returns the new unit's ID, or `None`
    /// when the owner is no player of the battle.
    pub(crate) fn add(
        &mut self,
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
        let living = state.spawns.get_mut(slot)?;
        *living = living.saturating_add(1);
        let unit = Unit {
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
        self.new.push((unit, *living));
        frame.events.push(BattleEvent::Spawned { unit: id, pos });
        Some(id)
    }

    /// Gives the spawns their HP and puts the new ones in the list: each of
    /// an owner's living spawns that was there before gains what its maximum
    /// HP rose by from the first count to the last, but a reviving one,
    /// whose HP is that of its rise (R21.6) at the new maximum HP (A240); each new one has full HP at the
    /// count that included it when it was created, and gains what its
    /// maximum HP rose by since. The unit list stays in ID order.
    pub(crate) fn finish(mut self, state: &mut BattleState) {
        if self.new.is_empty() {
            return;
        }
        // The owners of the new spawns that have Soul Link: no maximum HP
        // moves with the count without it.
        let mut linked = [false; Slot::COUNT];
        for (unit, _) in &self.new {
            linked[usize::from(unit.owner.0)] =
                state.has_tech(unit.owner, UnitKind::Summoner, Tech::SoulLink);
        }
        if linked.contains(&true) {
            let mut rises = Rises::default();
            for index in 0..state.units.len() {
                let unit = &state.units[index];
                let slot = usize::from(unit.owner.0);
                if !unit.alive
                    || !unit.is_spawn()
                    || !linked.get(slot).is_some_and(|linked| *linked)
                {
                    continue;
                }
                if unit.is_reviving() {
                    // Its HP is that of its rise at the new maximum HP
                    // (A240).
                    let max_hp = state.linked_max_hp(unit, state.spawns[slot]);
                    state.units[index].hp = unit.revived_hp(max_hp);
                    continue;
                }
                let before = self.spawns_before[slot];
                let rise = rises.of(state, unit, before, state.spawns[slot]);
                state.units[index].hp += rise;
            }
        }
        for (unit, count) in &mut self.new {
            let slot = usize::from(unit.owner.0);
            if linked[slot] {
                // Full HP at the count that includes it, then the rises
                // since.
                let rise = Rises::default().of(state, unit, *count, state.spawns[slot]);
                unit.hp = state.linked_max_hp(unit, *count) + rise;
            }
        }
        let new = self.new.into_iter().map(|(unit, _)| unit).collect();
        insert_in_id_order(&mut state.units, new);
    }
}

/// What the maximum HP of a linked spawn rises by between two counts of
/// R21.19, kept for the last kind, level and owner asked about: an owner's
/// Thralls stand together in the unit list, and nearly all have one level.
#[derive(Default)]
struct Rises {
    /// The owner, kind and level of the last answer, and the answer.
    last: Option<(Slot, UnitKind, u8, Fx)>,
}

impl Rises {
    /// What the maximum HP of `unit` rises by when its owner's `spawns`
    /// goes from `before` to `after`, one spawn at a time: the sum of the
    /// rises, none of them below 0, which is the rise from the first count
    /// to the last since a maximum HP never falls as the count rises.
    fn of(&mut self, state: &BattleState, unit: &Unit, before: u16, after: u16) -> Fx {
        let key = (unit.owner, unit.kind, unit.level);
        if let Some((owner, kind, level, rise)) = self.last
            && (owner, kind, level) == key
        {
            return rise;
        }
        let rise = state.linked_max_hp(unit, after) - state.linked_max_hp(unit, before);
        let rise = rise.max(Fx::ZERO);
        self.last = Some((key.0, key.1, key.2, rise));
        rise
    }
}

/// Puts the units of `new` in `units`, each where inserting them one after
/// another at the first place whose ID is not below its own would put it.
/// `new` is in the order its units were created; when that is rising ID
/// order, as it is while the spawn counters have not wrapped (R6.19), the
/// two lists are merged from the back, in place, so that each unit moves
/// once and not once for every new unit before it.
fn insert_in_id_order(units: &mut Vec<Unit>, mut new: Vec<Unit>) {
    if new.len() == 1 || !new.is_sorted_by(|a, b| a.id < b.id) {
        for unit in new {
            let place = units.partition_point(|other| other.id < unit.id);
            units.insert(place, unit);
        }
        return;
    }
    // Room at the end for the new units; what fills it is written over.
    let mut old = units.len();
    units.extend(new.iter().cloned());
    let mut free = units.len();
    while let Some(unit) = new.pop() {
        // Every old unit whose ID is not below the new unit's stands after
        // it.
        while old > 0 && units[old - 1].id >= unit.id {
            old -= 1;
            free -= 1;
            units.swap(old, free);
        }
        free -= 1;
        units[free] = unit;
    }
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
    let spawns = *living;
    if !state.has_tech(owner, UnitKind::Summoner, Tech::SoulLink) {
        return;
    }
    // The new maximum HP is the same for every spawn of one kind and level,
    // and an owner's Thralls stand together in the list: it is worked out
    // when the kind or the level changes, not for every unit.
    let mut last: Option<(UnitKind, u8, Fx)> = None;
    for index in 0..state.units.len() {
        let unit = &state.units[index];
        if !unit.alive || unit.owner != owner || !unit.is_spawn() {
            continue;
        }
        let max_hp = match last {
            Some((kind, level, max_hp)) if (kind, level) == (unit.kind, unit.level) => max_hp,
            _ => {
                let max_hp = state.linked_max_hp(unit, spawns);
                last = Some((unit.kind, unit.level, max_hp));
                max_hp
            }
        };
        let unit = &mut state.units[index];
        // A reviving one's HP is that of its rise at the new maximum HP
        // (A240).
        unit.hp = if unit.is_reviving() {
            unit.revived_hp(max_hp)
        } else {
            unit.hp.min(max_hp)
        };
    }
}
