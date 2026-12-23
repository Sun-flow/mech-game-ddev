//! Standing on ground: slow, fire, frost and poison in step 4, and ground
//! damage to one's own side (SPECS.md rules R17.19 to R17.21, R20.29 and
//! R21.17).

use crate::attack::{Blow, deal_damage};
use crate::data::rule_constants;
use crate::num::{TeamId, UnitId};
use crate::state::{BattleState, TickFrame};

/// What the grounds that lie and hold one unit do to it this tick: G of
/// R17.19, read once for the whole of step 4.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct OnGround {
    /// Whether a ground of G slows.
    slows: bool,
    /// The `attacker` and `team` of the first ground of G that burns, in
    /// list order.
    fire: Option<(UnitId, TeamId)>,
    /// Whether a ground of G freezes.
    freezes: bool,
    /// The `attacker` of the first toxic ground of G, in list order.
    toxic: Option<UnitId>,
    /// Whether a ground of G is acid (R21.17).
    acid: bool,
}

impl OnGround {
    /// No ground holds the unit.
    const NONE: OnGround = OnGround {
        slows: false,
        fire: None,
        freezes: false,
        toxic: None,
        acid: false,
    };
}

/// The start of step 4: fills `frame.on_ground` with G of R17.19 for every
/// unit, by its place in `state.units`: the grounds that lie and hold it,
/// whichever team it is on. The list stays empty when no ground lies. A
/// ground holds every living unit whose centre is within its `radius` of its
/// `pos`; the units are found through the grid, so the cost follows the
/// units on the grounds and not every unit (HR4). No unit moves during step
/// 4, so the marks hold for the whole step.
pub(crate) fn mark_units_on_grounds(state: &BattleState, frame: &mut TickFrame) {
    frame.on_ground.clear();
    if !state.grounds.iter().any(|ground| ground.lies()) {
        return;
    }
    frame.on_ground.resize(state.units.len(), OnGround::NONE);
    let TickFrame {
        grid, on_ground, ..
    } = frame;
    // In list order, so the first burning ground that holds a unit is the
    // one whose unit its fire is credited to, and the first toxic one that
    // whose unit its poison is.
    for ground in state.grounds.iter().filter(|ground| ground.lies()) {
        grid.for_each_within(state, ground.pos, ground.radius, |place| {
            let Some(mark) = on_ground.get_mut(place) else {
                return;
            };
            mark.slows |= ground.slows;
            if ground.burns && mark.fire.is_none() {
                mark.fire = Some((ground.attacker, ground.team));
            }
            mark.freezes |= ground.freezes;
            mark.acid |= ground.acid;
            if ground.toxic && mark.toxic.is_none() {
                mark.toxic = Some(ground.attacker);
            }
        });
    }
}

/// R17.19, for the unit at `index`, after its damage over time and only if
/// it is still alive: the grounds it stands on slow it, burn it, freeze it
/// and poison it (R20.29), and its freeze counts down.
pub(crate) fn stand_on_grounds(state: &mut BattleState, frame: &mut TickFrame, index: usize) {
    let mut on_ground = frame
        .on_ground
        .get(index)
        .copied()
        .unwrap_or(OnGround::NONE);
    let constants = rule_constants();
    let unit = &mut state.units[index];
    if !unit.alive {
        return;
    }
    // R21.1: no ground holds an intangible unit, so G is empty for it.
    if unit.is_intangible() {
        on_ground = OnGround::NONE;
    }
    if on_ground == OnGround::NONE
        && unit.fire_ticks == 0
        && unit.frost_ticks == 0
        && unit.frozen_ticks == 0
        && unit.toxic_stand == 0
    {
        // Nothing to do, and nothing to count: every unit off the grounds.
        return;
    }

    // 1. Slow.
    if on_ground.slows {
        unit.slow_ticks = unit.slow_ticks.max(constants.ground_slow_ticks);
    }

    // 2. Fire.
    match on_ground.fire {
        Some((attacker, team)) => {
            if stands_a_tick(&mut unit.fire_ticks, constants.ground_fire_ticks) {
                burn(state, frame, index, attacker, team);
            }
        }
        None => unit.fire_ticks = 0,
    }

    // A unit that the fire has made intangible, or felled, is no longer
    // held (R21.1).
    let unit = &mut state.units[index];
    if !unit.alive {
        return;
    }
    if unit.is_intangible() {
        on_ground = OnGround::NONE;
    }

    // 3. Frost.
    if unit.frozen_ticks > 0 {
        unit.frozen_ticks -= 1;
    } else if on_ground.freezes {
        if stands_a_tick(&mut unit.frost_ticks, constants.ground_frost_ticks) {
            unit.frozen_ticks = constants.ground_frozen_ticks;
        }
    } else {
        unit.frost_ticks = 0;
    }

    // 4. Poison: a stack as Toxin gives one, credited to the unit whose
    // ground it is, also on that unit's own side.
    match on_ground.toxic {
        Some(attacker) => {
            if stands_a_tick(&mut unit.toxic_stand, constants.toxic_ground_ticks) {
                unit.gain_poison_stack(attacker);
            }
        }
        None => unit.toxic_stand = 0,
    }
}

/// R21.17, the last of step 4 for the unit at `index`, only if it is still
/// alive: its `acid_ticks` falls by 1 while it is above 0, and then becomes
/// at least 2 if an acid ground holds the unit. No ground holds an
/// intangible unit (R21.1); one whose intangible time has just run out is
/// held (P77.5).
pub(crate) fn stand_on_acid(state: &mut BattleState, frame: &TickFrame, index: usize) {
    let on_acid = frame.on_ground.get(index).is_some_and(|on| on.acid);
    let unit = &mut state.units[index];
    if !unit.alive {
        return;
    }
    unit.acid_ticks = unit.acid_ticks.saturating_sub(1);
    if on_acid && !unit.is_intangible() {
        unit.acid_ticks = unit.acid_ticks.max(rule_constants().ground_acid_ticks);
    }
}

/// R17.19: one more tick on a ground that burns, freezes or poisons: `ticks`
/// goes up by 1, and when it reaches `full` it starts again at 0 and the
/// ground acts now: the answer is true.
fn stands_a_tick(ticks: &mut u16, full: u16) -> bool {
    *ticks = ticks.saturating_add(1);
    if *ticks < full {
        return false;
    }
    *ticks = 0;
    true
}

/// R17.19 and R17.21: the unit at `index` takes the damage of a burning
/// ground of `team`, from its Seeder `attacker`, ignoring armour. To an
/// enemy it counts as any damage does (R8.12); to a unit of the Seeder's own
/// team, the Seeder included, it counts for the victim's `damage_soaked`
/// only.
fn burn(
    state: &mut BattleState,
    frame: &mut TickFrame,
    index: usize,
    attacker: UnitId,
    team: TeamId,
) {
    let amount = rule_constants().ground_fire_damage;
    let unit = &state.units[index];
    // R17.21: to the Seeder's own side, nothing for its `damage_dealt` and
    // `kills`, no entry in the victim's `damagers`, and no experience for
    // anyone. A death still joins the list, for the victim's own Death
    // Throes and Expendable (R8.10); Scavenge needs an enemy's kill.
    let blow = Blow {
        credited: unit.team != team,
        ..Blow::new(unit.id, attacker, amount, true)
    };
    deal_damage(state, frame, blow);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attack::{count_down_timers, intercept_rockets, make_attacks};
    use crate::data::{Tech, UnitKind};
    use crate::field::build_fields;
    use crate::ground::count_down_grounds;
    use crate::movement::move_units;
    use crate::num::{Fx, Vec2};
    use crate::state::{BattleEvent, BattleStatus, Death, Ground, Unit, step};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, of, point, raw_of, unit, whole};

    /// The Seeder of player 0, far from every scene.
    const SEEDER: u32 = 1;
    /// A second Seeder of player 0.
    const SEEDER_2: u32 = 2;
    /// A unit of player 0 that stands on the ground.
    const ALLY: u32 = 3;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    /// A ground of player 0's Seeder that lies at (500, 500), 40 wide.
    fn ground(ticks_left: u16, burns: bool, freezes: bool) -> Ground {
        Ground {
            team: TeamId(0),
            attacker: UnitId(SEEDER),
            pos: point(500, 500),
            radius: whole(40),
            delay: 0,
            ticks_left,
            burns,
            freezes,
            toxic: false,
            slows: true,
            acid: false,
        }
    }

    /// Two Seeders of player 0 at the edge of the arena, and `more` units.
    fn scene(more: Vec<Unit>, grounds: Vec<Ground>) -> BattleState {
        let mut units = vec![
            unit(SEEDER, UnitKind::Seeder, point(100, 1_500)),
            unit(SEEDER_2, UnitKind::Seeder, point(200, 1_500)),
        ];
        units.extend(more);
        units.sort_by_key(|unit| unit.id);
        let mut state = battle(Vec::new(), units);
        state.grounds = grounds;
        state
    }

    /// Step 4 on its own, with the grid of the positions as they are.
    fn step_4(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
        frame
    }

    /// Step 4, then the grounds' count-down of step 7: what a tick does to a
    /// unit that stands still.
    fn tick(state: &mut BattleState) -> TickFrame {
        let frame = step_4(state);
        count_down_grounds(state);
        frame
    }

    fn sentinel(id: u32, pos: Vec2) -> Unit {
        unit(id, UnitKind::Sentinel, pos)
    }

    // ---- Who stands on a ground ----

    #[test]
    fn r17_18_a_ground_holds_every_living_unit_within_its_radius_of_either_team() {
        let mut state = scene(
            vec![
                // Its owner's unit, at its centre.
                sentinel(ALLY, point(500, 500)),
                // Exactly 40 away, and a raw step beyond.
                sentinel(FOE, point(540, 500)),
                Unit {
                    pos: Vec2 {
                        x: whole(460) - Fx::from_raw(1),
                        y: whole(500),
                    },
                    ..sentinel(FOE + 1, point(0, 0))
                },
                // Dead, at its centre.
                Unit {
                    alive: false,
                    ..sentinel(FOE + 2, point(500, 500))
                },
            ],
            vec![ground(60, false, false)],
        );

        step_4(&mut state);

        assert_eq!(of(&state, ALLY).slow_ticks, 2);
        assert_eq!(of(&state, FOE).slow_ticks, 2);
        assert_eq!(of(&state, FOE + 1).slow_ticks, 0);
        assert_eq!(of(&state, FOE + 2).slow_ticks, 0);
        assert_eq!(of(&state, SEEDER).slow_ticks, 0);
    }

    #[test]
    fn r17_18_a_canister_still_in_flight_does_nothing() {
        let mut flying = ground(60, true, true);
        flying.delay = 1;
        let mut state = scene(vec![sentinel(FOE, point(500, 500))], vec![flying]);
        let mut expected = state.clone();
        for _ in 0..50 {
            step_4(&mut state);
        }
        for unit in &mut expected.units {
            // R20.21: the ticks without damage are counted for every unit.
            unit.unhit_ticks = 50;
        }
        assert_eq!(state, expected);
    }

    // ---- Slow ----

    #[test]
    fn r17_19_a_ground_raises_the_slow_to_2_and_leaves_a_longer_slow_alone() {
        let mut state = scene(
            vec![
                Unit {
                    slow_ticks: 1,
                    ..sentinel(ALLY, point(500, 500))
                },
                Unit {
                    slow_ticks: 60,
                    ..sentinel(FOE, point(500, 520))
                },
            ],
            vec![ground(60, false, false)],
        );
        step_4(&mut state);
        assert_eq!(of(&state, ALLY).slow_ticks, 2);
        assert_eq!(of(&state, FOE).slow_ticks, 60);
        // A plain ground neither burns nor freezes.
        for id in [ALLY, FOE] {
            let unit = of(&state, id);
            assert_eq!(
                (unit.fire_ticks, unit.frost_ticks, unit.frozen_ticks),
                (0, 0, 0)
            );
            assert_eq!(unit.hp, whole(2_200));
        }
    }

    #[test]
    fn ac97_a_unit_of_either_team_standing_in_it_moves_at_half_speed_and_for_a_tick_after() {
        // A Striker of each player walks along y = 500 towards an enemy
        // Sentinel far off; a Striker moves raw 305,834 a tick. The ground
        // covers both for its two ticks.
        let wide = Ground {
            radius: whole(300),
            ..ground(2, false, false)
        };
        let mut state = scene(
            vec![
                Unit {
                    target: UnitId(FOE + 1),
                    ..unit(ALLY, UnitKind::Striker, point(400, 500))
                },
                Unit {
                    target: UnitId(4),
                    ..unit(FOE, UnitKind::Striker, point(600, 700))
                },
                Unit {
                    target: UnitId(FOE),
                    ..sentinel(4, point(100, 700))
                },
                Unit {
                    target: UnitId(ALLY),
                    ..sentinel(FOE + 1, point(900, 500))
                },
            ],
            vec![wide],
        );
        build_fields(&mut state);
        let mut frame = TickFrame::default();
        let mut steps = Vec::new();
        for _ in 0..5 {
            let before = (of(&state, ALLY).pos.x, of(&state, FOE).pos.x);
            assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
            let after = (of(&state, ALLY).pos.x, of(&state, FOE).pos.x);
            steps.push(((after.0 - before.0).raw(), (before.1 - after.1).raw()));
        }
        // Tick 1 moves before step 4 has seen the ground; ticks 2 and 3 are
        // the two ticks it lies; tick 4 is the tick after; then full speed.
        let (full, half) = (305_834, 152_917);
        assert_eq!(
            steps,
            [
                (full, full),
                (half, half),
                (half, half),
                (half, half),
                (full, full)
            ]
        );
        assert!(state.grounds.is_empty());
    }

    // ---- Fire ----

    #[test]
    fn ac97_on_burning_ground_a_unit_loses_20_each_15_ticks_ignoring_armour() {
        // A Sentinel has 2,200 HP and 60 armour.
        let mut state = scene(
            vec![sentinel(FOE, point(520, 500))],
            vec![ground(1_000, true, false)],
        );
        let mut hp = Vec::new();
        for _ in 0..45 {
            step_4(&mut state);
            hp.push(of(&state, FOE).hp);
        }
        assert_eq!(hp[13], whole(2_200));
        assert_eq!(hp[14], whole(2_180));
        assert_eq!(hp[28], whole(2_180));
        assert_eq!(hp[29], whole(2_160));
        assert_eq!(hp[44], whole(2_140));
        assert_eq!(of(&state, FOE).fire_ticks, 0);
    }

    #[test]
    fn ac97_two_burning_discs_are_the_same_as_one() {
        let second = Ground {
            attacker: UnitId(SEEDER_2),
            pos: point(520, 500),
            ..ground(1_000, true, false)
        };
        let mut state = scene(
            vec![sentinel(FOE, point(510, 500))],
            vec![ground(1_000, true, false), second],
        );
        for _ in 0..30 {
            step_4(&mut state);
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 40));
        // The first such ground's Seeder has all the credit.
        assert_eq!(of(&state, SEEDER).damage_dealt, raw_of(40));
        assert_eq!(of(&state, SEEDER_2).damage_dealt, 0);
        assert_eq!(of(&state, FOE).damagers, [UnitId(SEEDER)]);
    }

    #[test]
    fn r17_19_the_fire_is_credited_to_the_first_burning_ground_in_list_order() {
        // The first ground that holds the unit does not burn; the second
        // and the third do.
        let second = Ground {
            attacker: UnitId(SEEDER_2),
            ..ground(1_000, true, false)
        };
        let third = ground(1_000, true, false);
        let mut state = scene(
            vec![sentinel(FOE, point(510, 500))],
            vec![ground(1_000, false, false), second, third],
        );
        for _ in 0..15 {
            step_4(&mut state);
        }
        assert_eq!(of(&state, SEEDER_2).damage_dealt, raw_of(20));
        assert_eq!(of(&state, SEEDER).damage_dealt, 0);
    }

    #[test]
    fn ac97_a_burning_ground_of_60_ticks_takes_80_the_last_20_on_its_last_tick() {
        let mut state = scene(
            vec![sentinel(FOE, point(520, 500))],
            vec![ground(60, true, false)],
        );
        for _ in 0..59 {
            tick(&mut state);
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 60));
        assert_eq!(state.grounds.len(), 1);
        let frame = tick(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 80));
        assert!(state.grounds.is_empty());
        assert_eq!(
            frame.events,
            [BattleEvent::Hit {
                victim: UnitId(FOE),
                attacker: UnitId(SEEDER),
                removed: whole(20),
                pos: point(520, 500),
            }]
        );
        // Nothing more once it is gone.
        for _ in 0..30 {
            tick(&mut state);
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 80));
    }

    #[test]
    fn r17_19_leaving_the_fire_starts_its_count_again() {
        let mut state = scene(
            vec![sentinel(FOE, point(520, 500))],
            vec![ground(1_000, true, false)],
        );
        for _ in 0..14 {
            step_4(&mut state);
        }
        assert_eq!(of(&state, FOE).fire_ticks, 14);
        // One tick off the ground.
        state.unit_mut(UnitId(FOE)).unwrap().pos = point(600, 500);
        step_4(&mut state);
        assert_eq!(of(&state, FOE).fire_ticks, 0);
        state.unit_mut(UnitId(FOE)).unwrap().pos = point(520, 500);
        for _ in 0..14 {
            step_4(&mut state);
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200));
        step_4(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(2_180));
    }

    #[test]
    fn r21_11_the_grounds_act_before_regeneration_and_a_unit_they_kill_stays_dead() {
        for (hp, after) in [(20, 0), (21, 1 + 22)] {
            let mut state = scene(
                vec![sentinel(FOE, point(520, 500))],
                vec![ground(1_000, true, false)],
            );
            give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::Regeneration]);
            let foe = state.unit_mut(UnitId(FOE)).unwrap();
            foe.hp = whole(hp);
            // The fire's 20 are due in this tick, and so is the healing.
            foe.fire_ticks = 14;
            state.tick = 15;
            step_4(&mut state);
            assert_eq!(of(&state, FOE).hp, whole(after));
            assert_eq!(of(&state, FOE).alive, after > 0);
        }
    }

    #[test]
    fn r17_19_a_ground_fire_and_a_burn_are_two_effects_and_a_unit_takes_both() {
        // Burning from Incendiary Rounds (10 each 15 ticks, R8.11) and on
        // burning ground (20 each 15 ticks).
        let mut state = scene(
            vec![
                unit(ALLY, UnitKind::Skirmisher, point(100, 100)),
                Unit {
                    burn_ticks: 90,
                    burn_by: UnitId(ALLY),
                    ..sentinel(FOE, point(520, 500))
                },
            ],
            vec![ground(1_000, true, false)],
        );
        for _ in 0..15 {
            step_4(&mut state);
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 10 - 20));
        assert_eq!(of(&state, ALLY).damage_dealt, raw_of(10));
        assert_eq!(of(&state, SEEDER).damage_dealt, raw_of(20));
        assert_eq!(of(&state, FOE).burn_ticks, 75);
        assert_eq!(of(&state, FOE).damagers, [UnitId(SEEDER), UnitId(ALLY)]);
    }

    #[test]
    fn r17_19_a_unit_that_its_poison_kills_is_not_acted_on_by_the_ground() {
        let mut state = scene(
            vec![
                unit(ALLY, UnitKind::Ranger, point(100, 100)),
                Unit {
                    hp: whole(1),
                    poison_stacks: 1,
                    poison_ticks: 16,
                    poison_by: UnitId(ALLY),
                    fire_ticks: 14,
                    frost_ticks: 44,
                    ..sentinel(FOE, point(520, 500))
                },
            ],
            vec![ground(1_000, true, true)],
        );
        let frame = step_4(&mut state);
        let dead = of(&state, FOE);
        assert!(!dead.alive);
        assert_eq!(
            (dead.fire_ticks, dead.frost_ticks, dead.frozen_ticks),
            (14, 44, 0)
        );
        assert_eq!(dead.slow_ticks, 0);
        assert_eq!(frame.deaths.len(), 1);
        assert_eq!(of(&state, SEEDER).damage_dealt, 0);
    }

    // ---- Credit ----

    #[test]
    fn r17_21_ground_damage_to_an_enemy_counts_as_any_damage_does() {
        // A Chaff gives 20 experience (360 for its pack of 18).
        let mut state = scene(
            vec![Unit {
                hp: whole(20),
                fire_ticks: 14,
                ..unit(FOE, UnitKind::Chaff, point(520, 500))
            }],
            vec![ground(1_000, true, false)],
        );

        let frame = step_4(&mut state);

        let chaff = of(&state, FOE);
        assert!(!chaff.alive);
        assert_eq!(chaff.damage_soaked, raw_of(20));
        assert_eq!(chaff.damagers, [UnitId(SEEDER)]);
        let seeder = of(&state, SEEDER);
        assert_eq!(seeder.damage_dealt, raw_of(20));
        assert_eq!(seeder.kills, 1);
        assert_eq!(seeder.xp_earned, 20);
        assert_eq!(
            frame.deaths,
            [Death {
                victim: UnitId(FOE),
                killer: UnitId(SEEDER),
                by_death_throes: false,
                fall: false,
                max_hp: Fx::from_int(110),
            }]
        );
    }

    #[test]
    fn r17_21_a_dead_seeder_still_has_the_credit_of_its_ground() {
        let mut state = scene(
            vec![Unit {
                fire_ticks: 14,
                ..sentinel(FOE, point(520, 500))
            }],
            vec![ground(1_000, true, false)],
        );
        state.unit_mut(UnitId(SEEDER)).unwrap().alive = false;
        step_4(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(2_180));
        assert_eq!(of(&state, SEEDER).damage_dealt, raw_of(20));
    }

    #[test]
    fn ac97_the_seeder_earns_nothing_from_its_own_teams_units() {
        // An ally that an enemy has damaged before, about to die on its own
        // side's burning ground.
        let mut state = scene(
            vec![
                Unit {
                    hp: whole(20),
                    fire_ticks: 14,
                    damage_soaked: raw_of(90),
                    damagers: vec![UnitId(FOE)],
                    ..unit(ALLY, UnitKind::Chaff, point(520, 500))
                },
                Unit {
                    damage_dealt: raw_of(90),
                    ..sentinel(FOE, point(900, 900))
                },
            ],
            vec![ground(1_000, true, false)],
        );

        let frame = step_4(&mut state);

        let chaff = of(&state, ALLY);
        assert!(!chaff.alive);
        assert_eq!(chaff.hp, Fx::ZERO);
        // The victim's `damage_soaked` only.
        assert_eq!(chaff.damage_soaked, raw_of(110));
        assert_eq!(chaff.damagers, [UnitId(FOE)]);
        let seeder = of(&state, SEEDER);
        assert_eq!(seeder.damage_dealt, 0);
        assert_eq!(seeder.kills, 0);
        assert_eq!(seeder.xp_earned, 0);
        // No experience to anyone: not to the enemy that damaged it either.
        let foe = of(&state, FOE);
        assert_eq!((foe.kills, foe.xp_earned), (0, 0));
        assert_eq!(foe.damage_dealt, raw_of(90));
        // The death is shown and joins the death list.
        assert_eq!(
            frame.events,
            [
                BattleEvent::Hit {
                    victim: UnitId(ALLY),
                    attacker: UnitId(SEEDER),
                    removed: whole(20),
                    pos: point(520, 500),
                },
                BattleEvent::Died {
                    victim: UnitId(ALLY),
                    killer: UnitId(SEEDER),
                    pos: point(520, 500),
                },
            ]
        );
        assert_eq!(
            frame.deaths,
            [Death {
                victim: UnitId(ALLY),
                killer: UnitId(SEEDER),
                by_death_throes: false,
                fall: false,
                max_hp: Fx::from_int(110),
            }]
        );
    }

    #[test]
    fn r17_21_own_side_damage_that_does_not_kill_counts_for_damage_soaked_only() {
        let mut state = scene(
            vec![Unit {
                fire_ticks: 14,
                ..sentinel(ALLY, point(520, 500))
            }],
            vec![ground(1_000, true, false)],
        );
        step_4(&mut state);
        let ally = of(&state, ALLY);
        assert_eq!(ally.hp, whole(2_180));
        assert_eq!(ally.damage_soaked, raw_of(20));
        assert!(ally.damagers.is_empty());
        assert_eq!(of(&state, SEEDER).damage_dealt, 0);
    }

    #[test]
    fn r17_21_a_seeder_on_its_own_ground_burns_as_its_own_side_does() {
        let mut state = scene(Vec::new(), vec![ground(1_000, true, false)]);
        {
            let seeder = state.unit_mut(UnitId(SEEDER)).unwrap();
            seeder.pos = point(500, 500);
            seeder.fire_ticks = 14;
        }
        step_4(&mut state);
        let seeder = of(&state, SEEDER);
        assert_eq!(seeder.hp, whole(900 - 20));
        assert_eq!(seeder.damage_soaked, raw_of(20));
        assert_eq!(seeder.damage_dealt, 0);
        assert!(seeder.damagers.is_empty());
    }

    #[test]
    fn r17_21_a_scavenger_gets_no_chaff_from_a_death_on_its_own_sides_ground() {
        // The dead unit's killer is the Seeder, which is no Chaff, and the
        // death is no enemy's kill: step 8 spawns nothing.
        let mut state = scene(
            vec![Unit {
                hp: whole(20),
                fire_ticks: 14,
                ..unit(ALLY, UnitKind::Chaff, point(520, 500))
            }],
            vec![ground(1_000, true, false)],
        );
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Scavenge]);
        give_techs(&mut state, 1, UnitKind::Chaff, &[Tech::Scavenge]);
        let units = state.units.len();
        let mut frame = step_4(&mut state);
        crate::projectile::process_kill_effects(&mut state, &mut frame);
        assert_eq!(state.units.len(), units);
        assert_eq!(state.spawn_count, [0; 8]);
    }

    // ---- Frost ----

    #[test]
    fn ac97_on_freezing_ground_a_unit_is_frozen_for_22_ticks_after_each_45_ticks() {
        let mut state = scene(
            vec![sentinel(FOE, point(520, 500))],
            vec![ground(1_000, false, true)],
        );
        // For each tick: whether the unit is frozen after its step 4.
        let mut frozen = Vec::new();
        for _ in 0..135 {
            step_4(&mut state);
            frozen.push(of(&state, FOE).is_frozen());
        }
        // Ticks 1 to 44 count; the 45th freezes it. `frozen_ticks` is 22
        // then and reaches 0 in the 22nd step 4 after, so it is above 0
        // after 22 steps: ticks 45 to 66. The step that brings it to 0, in
        // tick 67, does not count for the frost ("if `frozen_ticks` is above
        // 0 it decreases by 1; otherwise..."), so the count runs again from
        // tick 68 and its 45th tick is tick 112.
        let first = 44..66;
        let second = 111..133;
        for (tick, frozen) in frozen.into_iter().enumerate() {
            assert_eq!(
                frozen,
                first.contains(&tick) || second.contains(&tick),
                "after tick {}",
                tick + 1
            );
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200));
    }

    #[test]
    fn r17_19_the_45th_tick_sets_frozen_ticks_to_22_and_the_count_to_0() {
        let mut state = scene(
            vec![Unit {
                frost_ticks: 44,
                ..sentinel(FOE, point(520, 500))
            }],
            vec![ground(1_000, false, true)],
        );
        step_4(&mut state);
        let unit = of(&state, FOE);
        assert_eq!((unit.frost_ticks, unit.frozen_ticks), (0, 22));
        // While frozen the count does not run.
        step_4(&mut state);
        let unit = of(&state, FOE);
        assert_eq!((unit.frost_ticks, unit.frozen_ticks), (0, 21));
    }

    #[test]
    fn r17_19_leaving_the_frost_starts_its_count_again() {
        let mut state = scene(
            vec![Unit {
                frost_ticks: 44,
                ..sentinel(FOE, point(600, 500))
            }],
            vec![ground(1_000, false, true)],
        );
        step_4(&mut state);
        let unit = of(&state, FOE);
        assert_eq!((unit.frost_ticks, unit.frozen_ticks), (0, 0));
    }

    #[test]
    fn ac97_a_freeze_that_begins_on_the_grounds_last_tick_runs_its_full_22_ticks() {
        // The ground lies 45 ticks; the unit stands on it from the first.
        let mut state = scene(
            vec![sentinel(FOE, point(520, 500))],
            vec![ground(45, false, true)],
        );
        for _ in 0..44 {
            tick(&mut state);
        }
        assert!(!of(&state, FOE).is_frozen());
        assert_eq!(state.grounds.len(), 1);
        tick(&mut state);
        assert!(state.grounds.is_empty());
        assert_eq!(of(&state, FOE).frozen_ticks, 22);
        // The count-down does not need the ground.
        for left in (0..22).rev() {
            assert!(of(&state, FOE).is_frozen());
            tick(&mut state);
            assert_eq!(of(&state, FOE).frozen_ticks, left);
        }
        assert!(!of(&state, FOE).is_frozen());
    }

    #[test]
    fn r17_19_a_ground_can_burn_and_freeze_at_once() {
        let mut state = scene(
            vec![sentinel(FOE, point(520, 500))],
            vec![ground(1_000, true, true)],
        );
        for _ in 0..45 {
            step_4(&mut state);
        }
        let unit = of(&state, FOE);
        assert_eq!(unit.hp, whole(2_200 - 60));
        assert_eq!(unit.frozen_ticks, 22);
        // A frozen unit on burning ground goes on burning.
        for _ in 0..15 {
            step_4(&mut state);
        }
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 80));
    }

    // ---- Frozen ----

    /// A Striker of player 0 at (500, 500) aiming at a Sentinel of player 1,
    /// `distance` to its right.
    fn striker_and_target(distance: i32, frozen_ticks: u16) -> BattleState {
        let mut state = battle(
            Vec::new(),
            vec![
                Unit {
                    target: UnitId(FOE),
                    frozen_ticks,
                    ..unit(ALLY, UnitKind::Striker, point(500, 500))
                },
                sentinel(FOE, point(500 + distance, 500)),
            ],
        );
        build_fields(&mut state);
        state
    }

    #[test]
    fn ac97_a_frozen_unit_does_not_move() {
        let mut moving = striker_and_target(400, 0);
        let mut frame = frame_of(&moving);
        move_units(&mut moving, &mut frame);
        assert_ne!(of(&moving, ALLY).pos, point(500, 500));

        let mut frozen = striker_and_target(400, 5);
        frozen.unit_mut(UnitId(ALLY)).unwrap().slow_ticks = 3;
        let mut frame = frame_of(&frozen);
        move_units(&mut frozen, &mut frame);
        assert_eq!(of(&frozen, ALLY).pos, point(500, 500));
        // Its timers run: the slow counts down, and step 3 leaves the
        // freeze to step 4.
        assert_eq!(of(&frozen, ALLY).slow_ticks, 2);
        assert_eq!(of(&frozen, ALLY).frozen_ticks, 5);
    }

    #[test]
    fn r17_20_separation_still_moves_a_frozen_unit() {
        // A Sentinel of its own side stands 5 from it: the two push apart.
        let mut state = battle(
            Vec::new(),
            vec![
                Unit {
                    frozen_ticks: 5,
                    ..unit(ALLY, UnitKind::Striker, point(500, 500))
                },
                sentinel(ALLY + 1, point(505, 500)),
            ],
        );
        build_fields(&mut state);
        let mut frame = frame_of(&state);
        move_units(&mut state, &mut frame);
        assert!(of(&state, ALLY).pos.x < whole(500));
        assert_eq!(of(&state, ALLY).pos.y, whole(500));
    }

    #[test]
    fn r17_20_a_frozen_berserker_with_unstoppable_does_not_move_either() {
        let mut state = battle(
            Vec::new(),
            vec![
                Unit {
                    target: UnitId(FOE),
                    frozen_ticks: 5,
                    hp: whole(100),
                    ..unit(ALLY, UnitKind::Berserker, point(500, 500))
                },
                sentinel(FOE, point(900, 500)),
            ],
        );
        give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Unstoppable]);
        build_fields(&mut state);
        let mut frame = frame_of(&state);
        move_units(&mut state, &mut frame);
        assert_eq!(of(&state, ALLY).pos, point(500, 500));
    }

    #[test]
    fn ac97_a_frozen_unit_does_not_attack_and_its_timers_run() {
        let mut state = striker_and_target(100, 3);
        state.unit_mut(UnitId(ALLY)).unwrap().cooldown = whole(2);
        let mut attacked_in = Vec::new();
        for tick in 1..=6 {
            let mut frame = frame_of(&state);
            count_down_timers(&mut state, &mut frame);
            make_attacks(&mut state, &mut frame);
            if !frame.events.is_empty() {
                attacked_in.push(tick);
            }
        }
        // The cooldown is spent after tick 2; the freeze of 3 ends in the
        // step 4 of tick 3, so it fires in tick 3, and again 24 ticks on.
        assert_eq!(attacked_in, [3]);

        // Frozen for longer than its cooldown, it waits for the thaw.
        let mut state = striker_and_target(100, 5);
        let mut frame = frame_of(&state);
        make_attacks(&mut state, &mut frame);
        assert!(frame.events.is_empty());
        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, ALLY).cooldown, Fx::ZERO);
    }

    #[test]
    fn r17_20_a_frozen_interceptor_intercepts_no_rocket() {
        use crate::data::ProjectileKind;
        use crate::num::ProjectileId;
        use crate::state::Projectile;
        let rocket = Projectile {
            id: ProjectileId(1),
            team: TeamId(1),
            attacker: UnitId(FOE),
            kind: ProjectileKind::Rocket,
            pos: point(600, 500),
            step: Vec2::ZERO,
            travel_left: whole(100),
            damage: whole(450),
            splash_radius: whole(45),
            armour_pierce: false,
            slows: false,
            pierce_left: 0,
            tested: Vec::new(),
            poisons: false,
            burns: false,
            missed: false,
        };
        for (frozen_ticks, intercepted) in [(0, true), (1, false)] {
            let mut state = battle(
                Vec::new(),
                vec![
                    Unit {
                        frozen_ticks,
                        ..unit(ALLY, UnitKind::Interceptor, point(500, 500))
                    },
                    unit(FOE, UnitKind::Artillery, point(900, 500)),
                ],
            );
            state.projectiles.push(rocket.clone());
            let mut frame = frame_of(&state);
            intercept_rockets(&mut state, &mut frame);
            assert_eq!(state.projectiles.is_empty(), intercepted);
            assert_eq!(!frame.intercepted.is_empty(), intercepted);
        }
    }

    #[test]
    fn r17_20_a_frozen_unit_can_be_damaged() {
        let mut state = striker_and_target(100, 0);
        state.unit_mut(UnitId(FOE)).unwrap().frozen_ticks = 10;
        let mut frame = frame_of(&state);
        let blow = Blow {
            victim: UnitId(FOE),
            attacker: UnitId(ALLY),
            amount: whole(210),
            ignores_armour: false,
            death_throes: false,
            strikes: false,
            credited: true,
        };
        assert_eq!(deal_damage(&mut state, &mut frame, blow), whole(150));
    }

    // ---- Whole ticks ----

    #[test]
    fn ac97_a_canister_lands_where_its_target_stood_and_lays_ground_for_60_or_120_ticks() {
        for (bought, lasts) in [(&[][..], 60), (&[Tech::LingeringGround][..], 120)] {
            // A Seeder and a Shield that cannot reach it (Fortress Mode
            // would hold it still; here it simply walks, slowly).
            let mut state = battle(
                Vec::new(),
                vec![
                    unit(SEEDER, UnitKind::Seeder, point(400, 500)),
                    unit(FOE, UnitKind::Shield, point(600, 500)),
                ],
            );
            give_techs(&mut state, 0, UnitKind::Seeder, bought);
            build_fields(&mut state);
            let mut frame = TickFrame::default();

            // Tick 1: the launch, at the place the Shield has after its
            // move of this tick.
            assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
            assert_eq!(state.grounds.len(), 1);
            let landing = of(&state, FOE).pos;
            assert_eq!(state.grounds[0].pos, landing);
            assert_eq!(state.grounds[0].radius, whole(40));
            assert_eq!(state.grounds[0].ticks_left, lasts);
            // No second launch while this one is watched.
            state.unit_mut(UnitId(SEEDER)).unwrap().cooldown = whole(10_000);

            let mut flew = 1;
            while !state.grounds[0].lies() {
                step(&mut state, &mut frame);
                flew += 1;
                // It stays where its target stood when it was fired.
                assert_eq!(state.grounds[0].pos, landing);
            }
            // About 198 at 8 1/3 a tick.
            assert_eq!(flew, 24);
            let mut lay = 0;
            while !state.grounds.is_empty() {
                step(&mut state, &mut frame);
                lay += 1;
            }
            assert_eq!(lay, lasts);
        }
    }

    #[test]
    fn r8_15_a_ground_does_not_keep_a_battle_from_ending() {
        let mut state = scene(Vec::new(), vec![ground(60, true, true)]);
        build_fields(&mut state);
        let mut frame = TickFrame::default();
        // One team only: the battle is over after its first tick, with the
        // ground still lying.
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);
        assert_eq!(state.grounds.len(), 1);
        assert_eq!(state.grounds[0].ticks_left, 59);
    }
}
