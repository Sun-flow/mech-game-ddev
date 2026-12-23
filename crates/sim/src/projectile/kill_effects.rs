//! Tick step 8: kill effects (SPECS.md rule R8.10).

use crate::attack::{Area, Blow, deal_damage, hit_enemies_around};
use crate::data::{
    Tech, UnitKind, chaff_bay_offset, rule_constants, scavenge_offsets, tier_of, unit_stats,
};
use crate::ground::leave_toxic_pool;
use crate::num::{Fx, UnitId, Vec2};
use crate::state::{
    BattleEvent, BattleState, Death, EffectiveStats, TickFrame, Unit, confine_position,
};
use crate::summon::{Necromancers, acidic_retort, healing_spawns};

/// The neighbour lookups of step 8. Scavenge, Chaff Bay and Necromancy add
/// units, which the grid does not hold until it is told of them, so they
/// are handed to the grid before the first lookup that follows a spawn. No
/// unit moves in step 8, so the grid answers for the others as it did.
#[derive(Default)]
pub(crate) struct Lookup {
    /// The units added since the grid last held every living unit, in the
    /// order they were created.
    pub(crate) new_units: Vec<UnitId>,
    /// Whether a unit was added in this step: the grid is rebuilt at its
    /// end.
    any_new: bool,
    /// The result of the last lookup: places in `state.units`, in ascending
    /// ID order.
    pub(crate) found: Vec<usize>,
}

impl Lookup {
    /// Fills `found` with the living units within `radius` of `centre`,
    /// those spawned earlier in this step included.
    pub(crate) fn units_within(
        &mut self,
        state: &BattleState,
        frame: &mut TickFrame,
        centre: Vec2,
        radius: Fx,
    ) {
        self.refresh(state, frame);
        frame
            .grid
            .units_within(state, centre, radius, &mut self.found);
    }

    /// Hands the grid the units added since it last held every living
    /// unit. The grid reads its added units one by one at every lookup, so
    /// it is rebuilt instead once they are more than [`MOST_ADDED`]: either
    /// way it then finds the same units.
    pub(crate) fn refresh(&mut self, state: &BattleState, frame: &mut TickFrame) {
        if self.new_units.is_empty() {
            return;
        }
        self.any_new = true;
        if frame.grid.added() + self.new_units.len() > MOST_ADDED {
            frame.grid.rebuild(state);
        } else {
            for unit in self.new_units.iter().filter_map(|id| state.unit(*id)) {
                // A dead unit is in no lookup, as after a rebuild.
                if unit.alive {
                    frame.grid.add(unit);
                }
            }
        }
        self.new_units.clear();
    }

    /// The end of step 8: the frame's grid is left as a rebuild leaves it,
    /// holding every living unit, if a unit was added in this step.
    fn settle(&mut self, state: &BattleState, frame: &mut TickFrame) {
        if self.any_new || !self.new_units.is_empty() {
            frame.grid.rebuild(state);
            self.new_units.clear();
            self.any_new = false;
        }
    }
}

/// The most units the grid holds beside its cells before step 8 rebuilds
/// it: an implementation value that changes no result, as the cell size.
const MOST_ADDED: usize = 48;

/// Step 8, kill effects: `frame.deaths` is processed in the order the deaths
/// happened, a fall under Undying as a death, though its victim is alive
/// (R21.6); effects that kill append to it, and the loop continues until the
/// list is exhausted (R8.10: Death Throes, Expendable, Scavenge, Chaff Bay,
/// Toxic Swarm, Acidic Retort, Healing Spawns, Necromancy).
/// A spawned unit is placed with [`crate::state::confine_position`].
pub(crate) fn process_kill_effects(state: &mut BattleState, frame: &mut TickFrame) {
    if frame.deaths.is_empty() {
        return;
    }
    let mut lookup = Lookup::default();
    let mut necromancers = Necromancers::of(state);
    let mut next = 0;
    // The list grows while it is read: Death Throes and Acidic Retort append
    // their kills.
    while let Some(&death) = frame.deaths.get(next) {
        next += 1;
        // Every death in the list is of a unit of the battle (R8.12).
        let Some(victim) = state.unit(death.victim).cloned() else {
            continue;
        };
        let explodes = victim.kind == UnitKind::Berserker
            && !death.by_death_throes
            && state.unit_has_tech(&victim, Tech::DeathThroes);
        let rallies =
            victim.kind == UnitKind::Chaff && state.unit_has_tech(&victim, Tech::Expendable);

        // 1. Death Throes.
        if explodes {
            death_throes(state, frame, &victim, &mut lookup);
        }
        // 2. Expendable.
        if rallies {
            expendable(state, frame, &victim, &mut lookup);
        }
        // 3. Scavenge.
        scavenge(state, frame, &victim, &death, &mut lookup);
        // 4. Chaff Bay.
        chaff_bay(state, frame, &victim, &death, &mut lookup);
        // 5. Toxic Swarm.
        leave_toxic_pool(state, &victim);
        // 6. Acidic Retort.
        acidic_retort(state, frame, &victim, &mut lookup);
        // 7. Healing Spawns.
        healing_spawns(state, frame, &victim, &death, &mut lookup);
        // 8. Necromancy.
        necromancers.gather(state, frame, &victim, &mut lookup.new_units);
    }
    // The frame's grid is left holding every living unit, the new ones too.
    lookup.settle(state, frame);
}

/// R8.10, Death Throes: every living enemy of `victim` within 60 of its
/// position takes 250 from it, armour applying, in ID order. A death this
/// causes is marked, so that it starts no Death Throes and no Scavenge.
fn death_throes(
    state: &mut BattleState,
    frame: &mut TickFrame,
    victim: &Unit,
    lookup: &mut Lookup,
) {
    let constants = rule_constants();
    let area = Area {
        team: victim.team,
        centre: victim.pos,
        radius: constants.death_throes_radius,
    };
    // The units spawned earlier in this step are in reach too.
    lookup.refresh(state, frame);
    let found = &mut lookup.found;
    hit_enemies_around(state, frame, area, None, found, |state, frame, other| {
        let blow = Blow {
            death_throes: true,
            ..Blow::new(other, victim.id, constants.death_throes_damage, false)
        };
        deal_damage(state, frame, blow);
    });
}

/// R8.10, Expendable: every living Chaff of the owner of `victim` within 40
/// of its position gains a stack, up to 3, and its stacks last 90 ticks from
/// now.
fn expendable(state: &mut BattleState, frame: &mut TickFrame, victim: &Unit, lookup: &mut Lookup) {
    let constants = rule_constants();
    lookup.units_within(state, frame, victim.pos, constants.expendable_radius);
    for &index in &lookup.found {
        let other = &mut state.units[index];
        if other.kind != UnitKind::Chaff || other.owner != victim.owner {
            continue;
        }
        other.expendable_stacks = other
            .expendable_stacks
            .saturating_add(1)
            .min(constants.expendable_max_stacks);
        other.expendable_ticks = constants.expendable_ticks;
    }
}

/// R8.10, Scavenge: if the killer is a Chaff whose owner has Scavenge, alive
/// or not, and `victim` was its enemy and was not killed by Death Throes, as
/// many new Chaff as the tier of the victim's kind appear around the victim's
/// position for the killer's owner.
fn scavenge(
    state: &mut BattleState,
    frame: &mut TickFrame,
    victim: &Unit,
    death: &Death,
    lookup: &mut Lookup,
) {
    if death.by_death_throes {
        return;
    }
    let Some(killer) = state.unit(death.killer).cloned() else {
        return;
    };
    if killer.kind != UnitKind::Chaff
        || killer.team == victim.team
        || !state.unit_has_tech(&killer, Tech::Scavenge)
    {
        return;
    }

    // The killer is a Chaff, so these are its owner's effective Chaff
    // stats; a spawned Chaff has level 1, whatever the killer's (R17.7).
    let Some(stats) = state
        .player(killer.owner)
        .map(|owner| *owner.stats_at(UnitKind::Chaff, 1))
    else {
        return;
    };
    for &offset in scavenge_offsets(tier_of(victim.kind)) {
        if !spawn_chaff(state, frame, lookup, &killer, victim.pos + offset, &stats) {
            return;
        }
    }
}

/// R8.10, Chaff Bay (A194): if `victim` is a Sentinel whose owner has Chaff
/// Bay, whatever killed it, new Chaff appear around its position for its
/// owner: 5 at the maximum HP of the Sentinel's row of section 12.1, and in
/// proportion to the victim's own maximum HP, the remainder dropped.
fn chaff_bay(
    state: &mut BattleState,
    frame: &mut TickFrame,
    victim: &Unit,
    death: &Death,
    lookup: &mut Lookup,
) {
    if victim.kind != UnitKind::Sentinel || !state.unit_has_tech(victim, Tech::ChaffBay) {
        return;
    }
    let Some(owner) = state.player(victim.owner) else {
        return;
    };
    // The owner's effective Chaff stats; a spawned Chaff has level 1,
    // whatever the Sentinel's (R17.7).
    let stats = *owner.stats_at(UnitKind::Chaff, 1);
    // The Sentinel's own maximum HP, with its owner's techs and its level
    // (and a copy's Soul Link, R21.19), as it was when it was killed
    // (P77.4), against the HP of its kind's row: raw values, the remainder
    // dropped.
    let max_hp = i64::from(death.max_hp.raw());
    let row_hp = i64::from(unit_stats(UnitKind::Sentinel).hp.raw());
    let count = max_hp * i64::from(rule_constants().chaff_bay_count) / row_hp;
    // A count beyond `u32` is far beyond any HP an `Fx` holds.
    let count = u32::try_from(count).unwrap_or(0);
    for i in 1..=count {
        let pos = victim.pos + chaff_bay_offset(i);
        if !spawn_chaff(state, frame, lookup, victim, pos, &stats) {
            return;
        }
    }
}

/// Creates one new Chaff for the owner of `parent` (R8.10: the killer for
/// Scavenge, the fallen Sentinel for Chaff Bay), with the parent's `owner`,
/// `team` and `pack_id`, the next spawn ID of that owner (R6.19) and `stats`,
/// the owner's effective Chaff stats; `near` is moved as steps 4 to 6 of
/// R8.4 move a new position. Returns whether the owner has a spawn count,
/// as every slot of a battle does.
fn spawn_chaff(
    state: &mut BattleState,
    frame: &mut TickFrame,
    lookup: &mut Lookup,
    parent: &Unit,
    near: Vec2,
    stats: &EffectiveStats,
) -> bool {
    let Some(spawned) = state.spawn_count.get_mut(usize::from(parent.owner.0)) else {
        return false;
    };
    *spawned = spawned.saturating_add(1);
    let id = UnitId::spawned(parent.owner, *spawned);
    // Moved as steps 4 to 6 of R8.4 move a new position.
    let pos = confine_position(state, near, stats.radius);
    // A spawned Chaff has no barrier, whatever its owner's stats say.
    let chaff = Unit {
        barrier_hp: Fx::ZERO,
        ..Unit::at_full_strength(
            id,
            parent.owner,
            parent.team,
            UnitKind::Chaff,
            parent.pack_id,
            pos,
            stats,
        )
    };
    // The unit list stays in ID order.
    let place = state.units.partition_point(|unit| unit.id < id);
    state.units.insert(place, chaff);
    lookup.new_units.push(id);
    frame.events.push(BattleEvent::Spawned { unit: id, pos });
    true
}

#[cfg(test)]
mod chaff_bay_tests;

#[cfg(test)]
mod tests {
    use super::super::flight::testing::{battle, dead, died, hit, unit};
    use super::*;
    use crate::num::{PackId, Slot, TeamId};
    use crate::state::{BattleStatus, step};
    use crate::testing::{
        RAW_1, SLOT_1, frame_of, give_techs, of, player, point, raw_of, wall, whole,
    };

    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;
    /// The first and second units spawned for player 0.
    const SPAWN_1: u32 = 0x0080_0001;
    const SPAWN_2: u32 = 0x0080_0002;

    fn death(victim: u32, killer: u32) -> Death {
        Death {
            victim: UnitId(victim),
            killer: UnitId(killer),
            by_death_throes: false,
            fall: false,
            max_hp: Fx::ZERO,
        }
    }

    /// A death that Death Throes caused, of a unit whose maximum HP was
    /// `max_hp`.
    fn by_death_throes(victim: u32, killer: u32, max_hp: i32) -> Death {
        Death {
            by_death_throes: true,
            fall: false,
            max_hp: whole(max_hp),
            ..death(victim, killer)
        }
    }

    /// Step 8 with `deaths` as the tick's death list.
    fn run(state: &mut BattleState, deaths: Vec<Death>) -> TickFrame {
        let mut frame = frame_of(state);
        frame.deaths = deaths;
        process_kill_effects(state, &mut frame);
        frame
    }

    fn unit_ids(state: &BattleState) -> Vec<u32> {
        state.units.iter().map(|unit| unit.id.0).collect()
    }

    fn splash(pos: Vec2) -> BattleEvent {
        BattleEvent::Splash {
            pos,
            radius: whole(60),
        }
    }

    fn spawned(id: u32, pos: Vec2) -> BattleEvent {
        BattleEvent::Spawned {
            unit: UnitId(id),
            pos,
        }
    }

    // ---- The lookups ----

    /// R8.10, "from the moment they appear they are living units like any
    /// other": a lookup of step 8 finds every living unit within its radius,
    /// those added since the grid was rebuilt too, whether the grid was
    /// handed them one by one or, past [`MOST_ADDED`], rebuilt; and the step
    /// leaves the grid as a rebuild does.
    #[test]
    fn r8_10_a_lookup_finds_the_units_added_earlier_in_the_step() {
        let parent = unit(1, UnitKind::Sentinel, point(500, 500));
        let mut state = battle(
            Vec::new(),
            vec![parent.clone(), unit(FOE, UnitKind::Chaff, point(520, 500))],
        );
        let mut frame = frame_of(&state);
        let mut lookup = Lookup::default();
        let stats = *state.players[0].stats_at(UnitKind::Chaff, 1);
        let centre = point(500, 500);
        let within_60 = |state: &BattleState| -> Vec<usize> {
            (0..state.units.len())
                .filter(|&index| {
                    let unit = &state.units[index];
                    unit.alive && crate::num::within(unit.pos, centre, whole(60))
                })
                .collect()
        };
        let mut rebuilds = 0;
        for n in 0..3 * MOST_ADDED as u32 {
            // Chaff in rows across the circle of radius 60, some outside it.
            let near = point(
                430 + 7 * (n % 20).cast_signed(),
                450 + 10 * (n / 20).cast_signed(),
            );
            assert!(spawn_chaff(
                &mut state,
                &mut frame,
                &mut lookup,
                &parent,
                near,
                &stats
            ));
            // Every fourth Chaff dies before the next lookup.
            if n % 4 == 3 {
                state.unit_mut(UnitId(SPAWN_1 + n)).unwrap().alive = false;
            }
            // A lookup after every second one, so that two are handed over
            // at a time.
            if n % 2 == 1 {
                let before = frame.grid.added();
                lookup.units_within(&state, &mut frame, centre, whole(60));
                assert_eq!(lookup.found, within_60(&state), "after {n}");
                assert!(frame.grid.added() <= MOST_ADDED);
                rebuilds += u32::from(frame.grid.added() < before);
            }
        }
        // It was rebuilt on the way, and held added units in between.
        assert!(rebuilds >= 2);
        assert!(frame.grid.added() > 0);
        assert!(within_60(&state).len() > MOST_ADDED);
        lookup.settle(&state, &mut frame);
        assert_eq!(frame.grid.added(), 0);
        lookup.units_within(&state, &mut frame, centre, whole(60));
        assert_eq!(lookup.found, within_60(&state));
    }

    // ---- Death Throes ----

    /// A dead Berserker of player 0, whose owner has Death Throes, at (500,
    /// 500), plus `more` units.
    fn fallen_berserker(more: Vec<Unit>) -> BattleState {
        let mut units = vec![dead(1, UnitKind::Berserker, point(500, 500))];
        units.extend(more);
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::DeathThroes]);
        state
    }

    #[test]
    fn r8_10_death_throes_deals_250_to_every_living_enemy_within_60() {
        let mut state = fallen_berserker(vec![
            // An ally beside it: untouched.
            unit(2, UnitKind::Striker, point(510, 500)),
            // Enemies: a Striker exactly 60 away; a Sentinel (armour 60);
            // a Striker raw 1 beyond 60; a dead Chaff.
            unit(FOE, UnitKind::Striker, point(560, 500)),
            unit(FOE + 1, UnitKind::Sentinel, point(500, 440)),
            unit(FOE + 2, UnitKind::Striker, point(500, 560)),
            dead(FOE + 3, UnitKind::Chaff, point(490, 500)),
        ]);
        state.units[4].pos.y += RAW_1;
        let corpse = of(&state, FOE + 3);

        let frame = run(&mut state, vec![death(1, FOE)]);

        assert_eq!(of(&state, 2).hp, whole(600));
        assert_eq!(of(&state, FOE).hp, whole(350));
        assert_eq!(of(&state, FOE + 1).hp, whole(2_200 - 190));
        assert_eq!(of(&state, FOE + 2).hp, whole(600));
        assert_eq!(of(&state, FOE + 3), corpse);
        // The damage is the dead Berserker's.
        let berserker = of(&state, 1);
        assert_eq!(berserker.damage_dealt, raw_of(440));
        assert_eq!(berserker.kills, 0);
        assert!(!berserker.alive);
        assert_eq!(
            frame.events,
            vec![
                splash(point(500, 500)),
                hit(FOE, 1, 250, point(560, 500)),
                hit(FOE + 1, 1, 190, point(500, 440)),
            ]
        );
        assert_eq!(frame.deaths, vec![death(1, FOE)]);
    }

    #[test]
    fn r8_10_a_death_throes_kill_is_the_berserkers_and_is_marked_in_the_list() {
        let mut state = fallen_berserker(vec![
            unit(FOE, UnitKind::Striker, point(900, 500)),
            unit(FOE + 1, UnitKind::Chaff, point(520, 500)),
        ]);

        let frame = run(&mut state, vec![death(1, FOE)]);

        assert!(!of(&state, FOE + 1).alive);
        assert_eq!(of(&state, 1).kills, 1);
        assert_eq!(of(&state, 1).damage_dealt, raw_of(110));
        assert_eq!(
            frame.deaths,
            vec![death(1, FOE), by_death_throes(FOE + 1, 1, 110)]
        );
        assert_eq!(
            frame.events,
            vec![
                splash(point(500, 500)),
                hit(FOE + 1, 1, 110, point(520, 500)),
                died(FOE + 1, 1, point(520, 500)),
            ]
        );
    }

    #[test]
    fn r8_10_death_throes_that_reaches_nobody_is_still_shown() {
        let mut state = fallen_berserker(vec![unit(FOE, UnitKind::Striker, point(900, 500))]);
        let before = state.clone();

        let frame = run(&mut state, vec![death(1, FOE)]);

        assert_eq!(state, before);
        assert_eq!(frame.events, vec![splash(point(500, 500))]);
    }

    #[test]
    fn r8_10_only_a_berserker_whose_owner_has_death_throes_explodes() {
        let near = || unit(FOE, UnitKind::Striker, point(520, 500));

        // No tech.
        let mut plain = fallen_berserker(vec![near()]);
        give_techs(&mut plain, 0, UnitKind::Berserker, &[]);
        let before = plain.clone();
        let frame = run(&mut plain, vec![death(1, FOE)]);
        assert_eq!(plain, before);
        assert!(frame.events.is_empty());

        // The tech is the killer's side's, not the victim's.
        let mut theirs = fallen_berserker(vec![near()]);
        give_techs(&mut theirs, 0, UnitKind::Berserker, &[]);
        give_techs(&mut theirs, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
        let frame = run(&mut theirs, vec![death(1, FOE)]);
        assert_eq!(of(&theirs, FOE).hp, whole(600));
        assert!(frame.events.is_empty());

        // Another kind of the same owner does not explode.
        let mut other_kind = fallen_berserker(vec![near()]);
        other_kind.units[0].kind = UnitKind::Bruiser;
        let frame = run(&mut other_kind, vec![death(1, FOE)]);
        assert_eq!(of(&other_kind, FOE).hp, whole(600));
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_10_a_berserker_killed_by_death_throes_does_not_explode() {
        // Both sides have the tech. The enemy Berserker, down to 100 HP,
        // stands 20 from the fallen one; a Striker of player 0 stands 10
        // from it.
        let scene = || {
            let mut state = fallen_berserker(vec![
                unit(2, UnitKind::Striker, point(530, 500)),
                unit(FOE, UnitKind::Berserker, point(520, 500)),
            ]);
            give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
            state.units[2].hp = whole(100);
            state
        };

        // The first Berserker's Death Throes kills the second (250 less its
        // armour of 15); the second, killed by Death Throes, does nothing.
        let mut state = scene();
        let frame = run(&mut state, vec![death(1, FOE)]);
        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, 2).hp, whole(600));
        assert_eq!(
            frame.events,
            vec![
                splash(point(500, 500)),
                hit(FOE, 1, 100, point(520, 500)),
                died(FOE, 1, point(520, 500)),
            ]
        );
        assert_eq!(
            frame.deaths,
            vec![death(1, FOE), by_death_throes(FOE, 1, 1_000)]
        );

        // Killed any other way, the second explodes: the Striker takes 250.
        let mut state = scene();
        state.units[2].alive = false;
        state.units[2].hp = Fx::ZERO;
        let frame = run(&mut state, vec![death(FOE, 2)]);
        assert_eq!(of(&state, 2).hp, whole(350));
        assert_eq!(frame.events[0], splash(point(520, 500)));
    }

    #[test]
    fn r8_10_an_effect_that_kills_appends_to_the_list_and_the_loop_goes_on() {
        // The fallen Berserker's Death Throes kills an enemy Chaff 40 away;
        // that Chaff's owner has Expendable, so its death, processed next,
        // gives the Chaff 25 further on (out of the Berserker's reach) a
        // stack.
        let mut state = fallen_berserker(vec![
            unit(FOE, UnitKind::Chaff, point(540, 500)),
            unit(FOE + 1, UnitKind::Chaff, point(565, 500)),
        ]);
        give_techs(&mut state, 1, UnitKind::Chaff, &[Tech::Expendable]);

        let frame = run(&mut state, vec![death(1, FOE + 1)]);

        assert!(!of(&state, FOE).alive);
        let survivor = of(&state, FOE + 1);
        assert!(survivor.alive);
        assert_eq!(survivor.hp, whole(110));
        assert_eq!(survivor.expendable_stacks, 1);
        assert_eq!(survivor.expendable_ticks, 90);
        assert_eq!(
            frame.deaths,
            vec![death(1, FOE + 1), by_death_throes(FOE, 1, 110)]
        );
    }

    #[test]
    fn r8_10_deaths_are_processed_in_the_order_they_happened() {
        // Two Berserkers that killed each other, both with the tech, 100
        // apart; each has an enemy Chaff beside it.
        let mut state = fallen_berserker(vec![
            unit(2, UnitKind::Chaff, point(610, 500)),
            dead(FOE, UnitKind::Berserker, point(600, 500)),
            unit(FOE + 1, UnitKind::Chaff, point(510, 500)),
        ]);
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);

        // The second in ID order died first.
        let frame = run(&mut state, vec![death(FOE, 1), death(1, FOE)]);

        assert_eq!(
            frame.events,
            vec![
                splash(point(600, 500)),
                hit(2, FOE, 110, point(610, 500)),
                died(2, FOE, point(610, 500)),
                splash(point(500, 500)),
                hit(FOE + 1, 1, 110, point(510, 500)),
                died(FOE + 1, 1, point(510, 500)),
            ]
        );
        assert_eq!(
            frame.deaths,
            vec![
                death(FOE, 1),
                death(1, FOE),
                by_death_throes(2, FOE, 110),
                by_death_throes(FOE + 1, 1, 110),
            ]
        );
    }

    // ---- Expendable ----

    /// A dead Chaff of player 0, whose owner has Expendable, at (500, 500),
    /// plus `more` units.
    fn fallen_chaff(more: Vec<Unit>) -> BattleState {
        let mut units = vec![dead(1, UnitKind::Chaff, point(500, 500))];
        units.extend(more);
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Expendable]);
        state
    }

    fn stacks(state: &BattleState, id: u32) -> (u8, u16) {
        let unit = of(state, id);
        (unit.expendable_stacks, unit.expendable_ticks)
    }

    #[test]
    fn r8_10_expendable_gives_the_owners_living_chaff_within_40_a_stack_for_90_ticks() {
        let mut state = fallen_chaff(vec![
            // Exactly 40 away: gains a stack.
            unit(2, UnitKind::Chaff, point(540, 500)),
            // Raw 1 beyond 40.
            unit(3, UnitKind::Chaff, point(500, 540)),
            // Not a Chaff.
            unit(4, UnitKind::Striker, point(510, 500)),
            // Dead.
            dead(5, UnitKind::Chaff, point(505, 500)),
            // An enemy's Chaff.
            unit(FOE, UnitKind::Chaff, point(495, 500)),
        ]);
        state.units[2].pos.y += RAW_1;
        let mut expected = state.clone();
        expected.units[1].expendable_stacks = 1;
        expected.units[1].expendable_ticks = 90;

        let frame = run(&mut state, vec![death(1, FOE)]);

        assert_eq!(state, expected);
        // The dead Chaff itself gains nothing.
        assert_eq!(stacks(&state, 1), (0, 0));
        assert!(frame.events.is_empty());
        assert_eq!(frame.deaths.len(), 1);
    }

    #[test]
    fn r8_10_expendable_stacks_stop_at_3_and_their_time_starts_again() {
        let mut state = fallen_chaff(vec![
            unit(2, UnitKind::Chaff, point(510, 500)),
            unit(3, UnitKind::Chaff, point(490, 500)),
        ]);
        state.units[1].expendable_stacks = 2;
        state.units[1].expendable_ticks = 5;
        state.units[2].expendable_stacks = 3;
        state.units[2].expendable_ticks = 10;

        run(&mut state, vec![death(1, FOE)]);

        assert_eq!(stacks(&state, 2), (3, 90));
        assert_eq!(stacks(&state, 3), (3, 90));
    }

    #[test]
    fn r8_10_each_death_gives_its_own_stack() {
        let mut state = fallen_chaff(vec![
            dead(2, UnitKind::Chaff, point(520, 500)),
            unit(3, UnitKind::Chaff, point(510, 500)),
            // Only within 40 of the second death.
            unit(4, UnitKind::Chaff, point(550, 500)),
        ]);

        run(&mut state, vec![death(1, FOE), death(2, FOE)]);

        assert_eq!(stacks(&state, 3), (2, 90));
        assert_eq!(stacks(&state, 4), (1, 90));
    }

    #[test]
    fn r8_10_expendable_is_for_chaff_of_the_same_owner_not_of_the_same_team() {
        // Player 2 is on player 0's team and has the tech too.
        let ally = 0x0200_0001;
        let mut state = fallen_chaff(vec![unit(ally, UnitKind::Chaff, point(510, 500))]);
        state.players.push(player(2, 0));
        state.units[1].team = TeamId(0);
        give_techs(&mut state, 2, UnitKind::Chaff, &[Tech::Expendable]);

        run(&mut state, vec![death(1, FOE)]);

        assert_eq!(stacks(&state, ally), (0, 0));
    }

    #[test]
    fn r8_10_only_a_chaff_whose_owner_has_expendable_gives_stacks() {
        let near = || unit(2, UnitKind::Chaff, point(510, 500));

        let mut plain = fallen_chaff(vec![near()]);
        give_techs(&mut plain, 0, UnitKind::Chaff, &[]);
        run(&mut plain, vec![death(1, FOE)]);
        assert_eq!(stacks(&plain, 2), (0, 0));

        // The death of another kind gives nothing.
        let mut other_kind = fallen_chaff(vec![near()]);
        other_kind.units[0].kind = UnitKind::Striker;
        run(&mut other_kind, vec![death(1, FOE)]);
        assert_eq!(stacks(&other_kind, 2), (0, 0));

        // The death of an enemy's Chaff gives nothing to this side.
        let mut enemy = fallen_chaff(vec![near(), dead(FOE, UnitKind::Chaff, point(505, 500))]);
        run(&mut enemy, vec![death(FOE, 2)]);
        assert_eq!(stacks(&enemy, 2), (0, 0));
    }

    // ---- Scavenge ----

    /// The scavenger: a Chaff of player 0 from the pack 3.
    const SCAVENGER: u32 = 5;

    /// A Chaff of player 0, whose owner has Scavenge, at (300, 500), and a
    /// dead `victim` kind of player 1 at (500, 500), plus `more` units.
    fn scavenged(victim: UnitKind, more: Vec<Unit>) -> BattleState {
        let mut scavenger = unit(SCAVENGER, UnitKind::Chaff, point(300, 500));
        scavenger.pack_id = PackId(3);
        let mut units = vec![scavenger, dead(FOE, victim, point(500, 500))];
        units.extend(more);
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Scavenge]);
        state
    }

    #[test]
    fn r17_7_a_spawned_chaff_has_level_1_whatever_its_packs_level() {
        let mut state = scavenged(UnitKind::Striker, Vec::new());
        // The Chaff pack is at level 3: 330 HP a unit.
        let scavenger = crate::testing::at(&state, SCAVENGER);
        state.units[scavenger].level = 3;
        state.players[0].levelled = vec![crate::state::LevelledStats {
            kind: UnitKind::Chaff,
            level: 3,
            stats: crate::state::effective_stats_at_level(UnitKind::Chaff, &[Tech::Scavenge], 3),
        }];
        assert_eq!(state.stats_of(&state.units[scavenger]).max_hp, whole(330));

        run(&mut state, vec![death(FOE, SCAVENGER)]);

        for spawned in [SPAWN_1, SPAWN_2] {
            let chaff = of(&state, spawned);
            assert_eq!((chaff.level, chaff.hp), (1, whole(110)));
            assert_eq!(chaff.pack_id, PackId(3));
            assert_eq!(state.stats_of(&chaff).max_hp, whole(110));
        }
    }

    #[test]
    fn r8_10_scavenge_makes_new_chaff_for_the_killers_owner_at_the_victims_position() {
        // A Striker's pack is tier 2: two Chaff, 10 to its right and left.
        let mut state = scavenged(UnitKind::Striker, Vec::new());
        let before = state.clone();

        let frame = run(&mut state, vec![death(FOE, SCAVENGER)]);

        // Inserted so the list stays in ID order: after player 0's units.
        assert_eq!(unit_ids(&state), vec![SCAVENGER, SPAWN_1, SPAWN_2, FOE]);
        assert_eq!(state.spawn_count, [2, 0, 0, 0, 0, 0, 0, 0]);
        let chaff_at = |id: u32, pos: Vec2| Unit {
            id: UnitId(id),
            owner: Slot(0),
            team: TeamId(0),
            kind: UnitKind::Chaff,
            pack_id: PackId(3),
            alive: true,
            pos,
            start_pos: pos,
            hp: whole(110),
            barrier_hp: Fx::ZERO,
            target: UnitId::NONE,
            cooldown: Fx::ZERO,
            slow_ticks: 0,
            still_ticks: 0,
            anchor: pos,
            expendable_stacks: 0,
            expendable_ticks: 0,
            charge_used: false,
            damage_dealt: 0,
            damage_soaked: 0,
            kills: 0,
            level: 1,
            xp_earned: 0,
            damagers: Vec::new(),
            poison_stacks: 0,
            poison_ticks: 0,
            poison_by: UnitId::NONE,
            burn_ticks: 0,
            burn_by: UnitId::NONE,
            fire_ticks: 0,
            frost_ticks: 0,
            frozen_ticks: 0,
            intercepts: 0,
            intangible_ticks: 0,
            final_stand_used: false,
            undying_used: false,
            revive_ticks: 0,
            haste_ticks: 0,
            bulk_used: false,
            bulk_ticks: 0,
            elusive: 0,
            shrouded: false,
            attacked: false,
            shield_hp: Fx::ZERO,
            unhit_ticks: 0,
            armour_lost: Fx::ZERO,
            mark_ticks: 0,
            mark_pct: 0,
            chill: 0,
            chill_ticks: 0,
            chill_immune: 0,
            toxic_stand: 0,
            blows: 0,
            route_left: 0,
            route_offset: Vec2::ZERO,
            summon_ticks: 0,
            summoned: 0,
            essence: 0,
            acid_ticks: 0,
            copied: false,
        };
        assert_eq!(of(&state, SPAWN_1), chaff_at(SPAWN_1, point(510, 500)));
        assert_eq!(of(&state, SPAWN_2), chaff_at(SPAWN_2, point(490, 500)));
        assert_eq!(
            frame.events,
            vec![
                spawned(SPAWN_1, point(510, 500)),
                spawned(SPAWN_2, point(490, 500)),
            ]
        );
        // Nothing else changes.
        assert_eq!(of(&state, SCAVENGER), of(&before, SCAVENGER));
        assert_eq!(of(&state, FOE), of(&before, FOE));
        assert_eq!(state.rng, before.rng);
        assert_eq!(state.next_projectile_id, before.next_projectile_id);
        assert_eq!(frame.deaths.len(), 1);
    }

    #[test]
    fn r8_10_the_number_of_new_chaff_is_the_tier_of_the_victims_kind() {
        let positions = |victim: UnitKind| {
            let mut state = scavenged(victim, Vec::new());
            run(&mut state, vec![death(FOE, SCAVENGER)]);
            state
                .units
                .iter()
                .filter(|unit| unit.id.is_spawned())
                .map(|unit| unit.pos)
                .collect::<Vec<_>>()
        };
        let offset = |x: i32, y: i32| {
            point(500, 500)
                + Vec2 {
                    x: Fx::from_raw(x),
                    y: Fx::from_raw(y),
                }
        };

        // Tier 1: one, at the first offset of section 12.7.
        for kind in [
            UnitKind::Chaff,
            UnitKind::Skirmisher,
            UnitKind::Scout,
            UnitKind::Sniper,
        ] {
            assert_eq!(positions(kind), vec![offset(655_360, 0)], "{kind:?}");
        }
        // Tier 2: two.
        for kind in [
            UnitKind::Striker,
            UnitKind::Bruiser,
            UnitKind::Sentinel,
            UnitKind::Ranger,
            UnitKind::Dragoon,
            UnitKind::Berserker,
            UnitKind::Interceptor,
        ] {
            assert_eq!(
                positions(kind),
                vec![offset(655_360, 0), offset(-655_360, 0)],
                "{kind:?}"
            );
        }
        // Tier 3: three, at 0, 120 and 240 degrees.
        for kind in [UnitKind::Artillery, UnitKind::Shield] {
            assert_eq!(
                positions(kind),
                vec![
                    offset(655_360, 0),
                    offset(-327_680, 567_558),
                    offset(-327_680, -567_558),
                ],
                "{kind:?}"
            );
        }
    }

    #[test]
    fn r8_10_the_new_chaff_have_the_owners_effective_chaff_stats() {
        // With Hardened Frame a Chaff has 132 HP.
        let mut state = scavenged(UnitKind::Sniper, Vec::new());
        give_techs(
            &mut state,
            0,
            UnitKind::Chaff,
            &[Tech::Scavenge, Tech::HardenedFrame],
        );

        run(&mut state, vec![death(FOE, SCAVENGER)]);

        assert_eq!(of(&state, SPAWN_1).hp, whole(132));
    }

    #[test]
    fn r8_10_a_dead_killer_still_scavenges() {
        let mut state = scavenged(UnitKind::Sniper, Vec::new());
        state.units[0].alive = false;
        state.units[0].hp = Fx::ZERO;

        run(&mut state, vec![death(FOE, SCAVENGER)]);

        let chaff = of(&state, SPAWN_1);
        assert!(chaff.alive);
        assert_eq!(chaff.pack_id, PackId(3));
        assert_eq!(chaff.pos, point(510, 500));
    }

    #[test]
    fn r8_10_scavenge_needs_a_chaff_killer_whose_owner_has_it_and_an_enemy_victim() {
        let nothing_spawns = |mut state: BattleState, deaths: Vec<Death>| {
            let before = state.clone();
            let frame = run(&mut state, deaths);
            assert_eq!(state, before);
            assert!(frame.events.is_empty());
        };
        let kill = || vec![death(FOE, SCAVENGER)];

        // The owner does not have the tech.
        let mut plain = scavenged(UnitKind::Striker, Vec::new());
        give_techs(&mut plain, 0, UnitKind::Chaff, &[]);
        nothing_spawns(plain, kill());

        // The victim's owner has it, not the killer's.
        let mut theirs = scavenged(UnitKind::Striker, Vec::new());
        give_techs(&mut theirs, 0, UnitKind::Chaff, &[]);
        give_techs(&mut theirs, 1, UnitKind::Chaff, &[Tech::Scavenge]);
        nothing_spawns(theirs, kill());

        // The killer is not a Chaff.
        let mut other_kind = scavenged(UnitKind::Striker, Vec::new());
        other_kind.units[0].kind = UnitKind::Skirmisher;
        nothing_spawns(other_kind, kill());

        // The victim was not the killer's enemy.
        let mut same_team = scavenged(UnitKind::Striker, Vec::new());
        same_team.units[1].team = TeamId(0);
        nothing_spawns(same_team, kill());

        // The victim was killed by Death Throes.
        let by_throes = scavenged(UnitKind::Striker, Vec::new());
        nothing_spawns(by_throes, vec![by_death_throes(FOE, SCAVENGER, 110)]);

        // The killer is not a unit of the battle.
        let unknown = scavenged(UnitKind::Striker, Vec::new());
        nothing_spawns(unknown, vec![death(FOE, 77)]);
    }

    #[test]
    fn r6_19_each_owner_counts_its_own_spawns_and_the_count_carries_on() {
        // Player 0 has spawned 5 before. Player 1 scavenges too: its Chaff
        // killed player 0's Sniper.
        let mut state = scavenged(
            UnitKind::Striker,
            vec![
                dead(2, UnitKind::Sniper, point(700, 300)),
                unit(FOE + 1, UnitKind::Chaff, point(720, 300)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Chaff, &[Tech::Scavenge]);
        state.spawn_count[0] = 5;

        run(&mut state, vec![death(FOE, SCAVENGER), death(2, FOE + 1)]);

        assert_eq!(
            unit_ids(&state),
            vec![
                2,
                SCAVENGER,
                0x0080_0006,
                0x0080_0007,
                FOE,
                FOE + 1,
                0x0180_0001,
            ]
        );
        assert_eq!(state.spawn_count, [7, 1, 0, 0, 0, 0, 0, 0]);
        let theirs = of(&state, 0x0180_0001);
        assert_eq!(theirs.owner, Slot(1));
        assert_eq!(theirs.team, TeamId(1));
        assert_eq!(theirs.pack_id, PackId(FOE + 1));
        assert_eq!(theirs.pos, point(710, 300));
    }

    #[test]
    fn r8_10_the_new_chaff_take_the_team_and_pack_of_the_chaff_that_killed() {
        // The killer is itself a spawned Chaff, of a pack it was spawned
        // for, and its team is not its slot's number.
        let mut state = scavenged(UnitKind::Sniper, Vec::new());
        state.players[0].team = TeamId(4);
        state.units[0].id = UnitId(SPAWN_1);
        state.units[0].team = TeamId(4);
        state.spawn_count[0] = 1;

        run(&mut state, vec![death(FOE, SPAWN_1)]);

        let chaff = of(&state, SPAWN_2);
        assert_eq!(chaff.owner, Slot(0));
        assert_eq!(chaff.team, TeamId(4));
        assert_eq!(chaff.pack_id, PackId(3));
    }

    #[test]
    fn r8_10_a_new_chaff_is_moved_out_of_a_blocked_cell() {
        // The wall is x 820 to 860, y 380 to 580; grown by 15 it blocks the
        // cells from x = 800. The victim stood at (795, 480), so its Chaff
        // would appear at (805, 480), inside a blocked cell: it leaves by
        // the nearest side, to raw 1 left of x = 800.
        let mut state = scavenged(UnitKind::Sniper, Vec::new());
        state.walls.push(wall(point(840, 480), 20, 100));
        state.units[1].pos = point(795, 480);

        let frame = run(&mut state, vec![death(FOE, SCAVENGER)]);

        let expected = Vec2 {
            x: whole(800) - RAW_1,
            y: whole(480),
        };
        let chaff = of(&state, SPAWN_1);
        assert_eq!(chaff.pos, expected);
        assert_eq!(chaff.start_pos, expected);
        assert_eq!(chaff.anchor, expected);
        assert_eq!(frame.events, vec![spawned(SPAWN_1, expected)]);
    }

    #[test]
    fn r8_10_a_new_chaff_is_kept_inside_the_arena_by_its_radius() {
        // The arena is 960 along x by 1,680 along y and a Chaff's radius is
        // 5, so its centre stays within x = 955 and y = 1,675. A tier 3
        // victim in the corner at (950, 1,670), nearer the edges than its
        // own radius lets it stand, so that both limits are met: its three
        // Chaff would appear at x = 960 and y = 1,670; x = 945 and y =
        // 1,678.66; x = 945 and y = 1,661.34.
        let mut state = scavenged(UnitKind::Artillery, Vec::new());
        state.units[1].pos = point(950, 1_670);

        run(&mut state, vec![death(FOE, SCAVENGER)]);

        assert_eq!(of(&state, SPAWN_1).pos, point(955, 1_670));
        assert_eq!(of(&state, SPAWN_2).pos, point(945, 1_675));
        assert_eq!(
            of(&state, 0x0080_0003).pos,
            Vec2 {
                x: whole(945),
                y: whole(1_670) - Fx::from_raw(567_558),
            }
        );

        // A Sniper at the right edge (x = 950): its Chaff would appear at
        // x = 960 and is brought back to 955.
        let mut state = scavenged(UnitKind::Sniper, Vec::new());
        state.units[1].pos = point(950, 480);
        run(&mut state, vec![death(FOE, SCAVENGER)]);
        assert_eq!(of(&state, SPAWN_1).pos, point(955, 480));
    }

    // ---- Spawned units and the deaths after them ----

    #[test]
    fn r8_10_a_later_death_throes_in_the_same_step_damages_the_new_chaff() {
        // The scavenger killed a Striker at (500, 500); then an enemy
        // Berserker with Death Throes, which died 20 below it, is processed.
        let mut state = scavenged(
            UnitKind::Striker,
            vec![
                unit(2, UnitKind::Striker, point(300, 600)),
                dead(FOE + 1, UnitKind::Berserker, point(500, 520)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);

        let frame = run(&mut state, vec![death(FOE, SCAVENGER), death(FOE + 1, 2)]);

        // Both new Chaff are 22.4 from the Berserker: 250 kills them.
        assert!(!of(&state, SPAWN_1).alive);
        assert!(!of(&state, SPAWN_2).alive);
        assert_eq!(of(&state, SPAWN_1).damage_soaked, raw_of(110));
        assert_eq!(of(&state, FOE + 1).kills, 2);
        assert_eq!(
            frame.deaths[2..],
            [
                by_death_throes(SPAWN_1, FOE + 1, 110),
                by_death_throes(SPAWN_2, FOE + 1, 110),
            ]
        );
        assert_eq!(
            frame.events,
            vec![
                spawned(SPAWN_1, point(510, 500)),
                spawned(SPAWN_2, point(490, 500)),
                splash(point(500, 520)),
                hit(SPAWN_1, FOE + 1, 110, point(510, 500)),
                died(SPAWN_1, FOE + 1, point(510, 500)),
                hit(SPAWN_2, FOE + 1, 110, point(490, 500)),
                died(SPAWN_2, FOE + 1, point(490, 500)),
            ]
        );
    }

    #[test]
    fn r8_10_a_later_expendable_in_the_same_step_gives_the_new_chaff_a_stack() {
        // The scavenger killed a Striker at (500, 500); then a Chaff of its
        // own owner, which died 10 below that, is processed.
        let mut state = scavenged(
            UnitKind::Striker,
            vec![
                dead(6, UnitKind::Chaff, point(500, 510)),
                unit(FOE + 1, UnitKind::Striker, point(900, 500)),
            ],
        );
        give_techs(
            &mut state,
            0,
            UnitKind::Chaff,
            &[Tech::Scavenge, Tech::Expendable],
        );

        run(&mut state, vec![death(FOE, SCAVENGER), death(6, FOE + 1)]);

        assert_eq!(stacks(&state, SPAWN_1), (1, 90));
        assert_eq!(stacks(&state, SPAWN_2), (1, 90));
        // The scavenger itself is 200 away.
        assert_eq!(stacks(&state, SCAVENGER), (0, 0));
    }

    #[test]
    fn r8_10_an_earlier_death_in_the_same_step_does_not_reach_chaff_that_appear_later() {
        // The same two deaths the other way round: the Chaff's death is
        // processed before the new Chaff exist.
        let mut state = scavenged(
            UnitKind::Striker,
            vec![
                dead(6, UnitKind::Chaff, point(500, 510)),
                unit(FOE + 1, UnitKind::Striker, point(900, 500)),
            ],
        );
        give_techs(
            &mut state,
            0,
            UnitKind::Chaff,
            &[Tech::Scavenge, Tech::Expendable],
        );

        run(&mut state, vec![death(6, FOE + 1), death(FOE, SCAVENGER)]);

        assert_eq!(stacks(&state, SPAWN_1), (0, 0));
        assert_eq!(stacks(&state, SPAWN_2), (0, 0));
    }

    #[test]
    fn r8_10_death_throes_comes_before_scavenge_for_the_same_death() {
        // A Berserker with Death Throes was killed by a scavenging Chaff
        // that stands 5 from it. Its Death Throes kills the Chaff first;
        // then the dead Chaff's Scavenge makes two Chaff (a Berserker's pack
        // is tier 2), which appear after the blast and are unharmed.
        let mut state = scavenged(UnitKind::Berserker, Vec::new());
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
        state.units[0].pos = point(505, 500);

        let frame = run(&mut state, vec![death(FOE, SCAVENGER)]);

        assert!(!of(&state, SCAVENGER).alive);
        assert_eq!(of(&state, SPAWN_1).hp, whole(110));
        assert_eq!(of(&state, SPAWN_2).hp, whole(110));
        assert_eq!(
            frame.events,
            vec![
                splash(point(500, 500)),
                hit(SCAVENGER, FOE, 110, point(505, 500)),
                died(SCAVENGER, FOE, point(505, 500)),
                spawned(SPAWN_1, point(510, 500)),
                spawned(SPAWN_2, point(490, 500)),
            ]
        );
        assert_eq!(
            frame.deaths,
            vec![death(FOE, SCAVENGER), by_death_throes(SCAVENGER, FOE, 110)]
        );
    }

    #[test]
    fn r8_4_the_grid_holds_the_new_chaff_when_the_step_is_done() {
        let mut state = scavenged(UnitKind::Striker, Vec::new());

        let frame = run(&mut state, vec![death(FOE, SCAVENGER)]);

        let mut found = Vec::new();
        frame
            .grid
            .units_within(&state, point(500, 500), whole(10), &mut found);
        let ids: Vec<u32> = found.iter().map(|&index| state.units[index].id.0).collect();
        assert_eq!(ids, vec![SPAWN_1, SPAWN_2]);
    }

    // ---- The list ----

    #[test]
    fn step_8_changes_nothing_when_nobody_died_or_no_effect_applies() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Chaff, point(500, 500)),
                dead(2, UnitKind::Berserker, point(510, 500)),
                dead(FOE, UnitKind::Chaff, point(520, 500)),
                unit(FOE + 1, UnitKind::Berserker, point(530, 500)),
            ],
        );
        let before = state.clone();

        let frame = run(&mut state, Vec::new());
        assert_eq!(state, before);
        assert!(frame.events.is_empty());

        // Deaths, but nobody has a tech.
        let deaths = vec![death(2, FOE + 1), death(FOE, 1)];
        let frame = run(&mut state, deaths.clone());
        assert_eq!(state, before);
        assert!(frame.events.is_empty());
        assert_eq!(frame.deaths, deaths);
    }

    #[test]
    fn a_death_of_a_unit_that_does_not_exist_is_passed_over() {
        let mut state = fallen_berserker(vec![unit(FOE, UnitKind::Chaff, point(520, 500))]);

        let frame = run(&mut state, vec![death(77, FOE), death(1, FOE)]);

        // The second death is still processed.
        assert!(!of(&state, FOE).alive);
        assert_eq!(frame.deaths.len(), 3);
    }

    // ---- The whole tick ----

    #[test]
    fn step_8_a_kill_of_step_6_is_processed_in_the_same_tick() {
        // A scavenging Chaff (30 damage, range 30) strikes an enemy Chaff 20
        // away that has 30 HP left: it dies in step 6 and one new Chaff
        // appears 10 to its right in step 8.
        let mut scavenger = unit(1, UnitKind::Chaff, point(500, 500));
        scavenger.target = UnitId(FOE);
        let mut prey = unit(FOE, UnitKind::Chaff, point(520, 500));
        prey.hp = whole(30);
        let mut state = battle(Vec::new(), vec![scavenger, prey]);
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Scavenge]);
        crate::field::build_fields(&mut state);
        let mut frame = TickFrame::default();

        let status = step(&mut state, &mut frame);

        assert_eq!(status, BattleStatus::Over);
        assert!(!of(&state, FOE).alive);
        let chaff = of(&state, SPAWN_1);
        assert!(chaff.alive);
        assert_eq!(chaff.pos, point(530, 500));
        assert_eq!(chaff.cooldown, Fx::ZERO);
        assert!(frame.events.contains(&spawned(SPAWN_1, point(530, 500))));
        assert_eq!(state.spawn_count[0], 1);
    }
}
