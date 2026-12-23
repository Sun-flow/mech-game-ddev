//! Tick step 5: interception (SPECS.md rule R8.7).

use super::{
    Area, Blow, deal_damage, hit_enemies_around, make_counters, nearest_passing, pay_cooldown,
};
use crate::data::{ProjectileKind, Tech, UnitKind};
use crate::field::has_line_of_sight;
use crate::num::{Fx, ProjectileId, TeamId, Vec2, dist_sq, within};
use crate::state::{BattleEvent, BattleState, TickFrame, Unit};

/// What step 5 needs to know of a rocket in flight.
#[derive(Clone, Copy)]
struct Rocket {
    id: ProjectileId,
    team: TeamId,
    pos: Vec2,
    damage: Fx,
    splash_radius: Fx,
}

/// R6.25: the roll's n, of 16,777,216, for a chance of `points` in 100,
/// rounded to the nearest whole number: 13,421,773 for 80, 10,066,330 for
/// 60, 6,710,886 for 40 and 3,355,443 for 20. Interception (R8.7) and the
/// Scout's dodge (R21.8) roll it.
pub(super) fn roll_of(points: u8) -> u32 {
    ((1_u32 << 24) * u32::from(points) + 50) / 100
}

/// Step 5, interception: Interceptors shoot at rockets, and shoot them down
/// or miss (R8.7, A186). Each Interceptor that shoots, hit or miss, is noted
/// in `frame.intercepted` for step 6. Then the pending counters are made
/// (R21.5): a Flak Burst can strike a Berserker.
pub(crate) fn intercept_rockets(state: &mut BattleState, frame: &mut TickFrame) {
    shoot_at_rockets(state, frame);
    make_counters(state, frame);
}

/// Step 5 without the counters: every Interceptor's shot.
fn shoot_at_rockets(state: &mut BattleState, frame: &mut TickFrame) {
    // The rockets still in flight, in ID order. Most ticks have none.
    // A rocket that an Interceptor has missed is through: nobody shoots at
    // it again.
    let mut rockets: Vec<Rocket> = state
        .projectiles
        .iter()
        .filter(|projectile| projectile.kind == ProjectileKind::Rocket && !projectile.missed)
        .map(|projectile| Rocket {
            id: projectile.id,
            team: projectile.team,
            pos: projectile.pos,
            damage: projectile.damage,
            splash_radius: projectile.splash_radius,
        })
        .collect();
    let mut in_burst = Vec::new();

    for index in 0..state.units.len() {
        if rockets.is_empty() {
            return;
        }
        // Read afresh for each unit: a Flak Burst earlier in this step may
        // have killed it.
        let interceptor = &state.units[index];
        if !interceptor.alive
            || interceptor.kind != UnitKind::Interceptor
            || interceptor.cooldown > Fx::ZERO
            // R17.20: a frozen unit intercepts no rocket.
            || interceptor.is_frozen()
        {
            continue;
        }
        let interceptor = interceptor.clone();
        let Some(nearest) = nearest_rocket(state, &rockets, &interceptor) else {
            continue;
        };
        // Whichever way the shot goes, the rocket leaves the list: shot
        // down, or through.
        let rocket = rockets.remove(nearest);

        // It shoots: the cooldown is spent and step 6 is told, hit or miss.
        pay_cooldown(state, index);
        frame.intercepted.push(interceptor.id);

        // The chance fades with each rocket it has shot down. At 100 no
        // value is drawn from the generator.
        let points = interceptor.interception_chance();
        let hit = points >= 100 || state.rng.chance(roll_of(points));
        if !hit {
            // The rocket flies on and lands as any rocket (R8.8).
            if let Some(projectile) = state
                .projectiles
                .iter_mut()
                .find(|projectile| projectile.id == rocket.id)
            {
                projectile.missed = true;
            }
            frame.events.push(BattleEvent::InterceptionMissed {
                interceptor: interceptor.id,
                projectile: rocket.id,
                pos: rocket.pos,
            });
            continue;
        }

        // The rocket is removed at once.
        state
            .projectiles
            .retain(|projectile| projectile.id != rocket.id);
        let unit = &mut state.units[index];
        unit.intercepts = unit.intercepts.saturating_add(1);
        frame.events.push(BattleEvent::RocketIntercepted {
            interceptor: interceptor.id,
            projectile: rocket.id,
            pos: rocket.pos,
        });

        if state.unit_has_tech(&interceptor, Tech::FlakBurst) {
            flak_burst(state, frame, &interceptor, &rocket, &mut in_burst);
        }
    }
}

/// R8.7: the place in `rockets` of the nearest rocket of another team that is
/// within the Interceptor's attack range and in its line of sight; the lower
/// ID on a tie, which is the earlier one in the list.
fn nearest_rocket(state: &BattleState, rockets: &[Rocket], interceptor: &Unit) -> Option<usize> {
    let range = state.stats_of(interceptor).attack_range;
    let in_range = rockets.iter().enumerate().filter(|(_, rocket)| {
        rocket.team != interceptor.team && within(interceptor.pos, rocket.pos, range)
    });
    nearest_passing(
        in_range,
        |(_, rocket)| dist_sq(interceptor.pos, rocket.pos),
        // The wall test last: it is the costly one.
        |(_, rocket)| has_line_of_sight(&state.walls, interceptor.pos, rocket.pos).then_some(()),
    )
    .map(|((place, _), ())| place)
}

/// R8.7, Flak Burst: every living enemy of the Interceptor within the
/// rocket's splash radius of the rocket's position takes the rocket's damage
/// from the Interceptor, in ID order, with armour applying. The rocket's own
/// Slow Shells and Armour Pierce do not apply.
fn flak_burst(
    state: &mut BattleState,
    frame: &mut TickFrame,
    interceptor: &Unit,
    rocket: &Rocket,
    in_burst: &mut Vec<usize>,
) {
    let area = Area {
        team: interceptor.team,
        centre: rocket.pos,
        radius: rocket.splash_radius,
    };
    hit_enemies_around(
        state,
        frame,
        area,
        None,
        in_burst,
        |state, frame, victim| {
            let blow = Blow::strike(victim, interceptor.id, rocket.damage, false);
            deal_damage(state, frame, blow);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::super::damage::testing::rocket;
    use super::*;
    use crate::data::{ProjectileKind, Tech, UnitKind};
    use crate::num::{Fx, ProjectileId, Rng, TeamId, UnitId, Vec2};
    use crate::state::{BattleEvent, Death, Unit};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, point, unit, wall};

    /// The first Interceptor of player 0, at (500, 500).
    const GUARD: u32 = 1;
    /// An Artillery of player 1, far away: the rockets are its.
    const GUN: u32 = SLOT_1 | 1;
    /// The interval of an Interceptor: 30 ticks / 1.2 (example 18).
    const INTERVAL: Fx = Fx::from_raw(1_638_404);

    fn guard() -> Unit {
        unit(GUARD, UnitKind::Interceptor, point(500, 500))
    }

    fn gun() -> Unit {
        unit(GUN, UnitKind::Artillery, point(900, 1_500))
    }

    /// The guard and the gun, plus `more` units, with a rocket of the gun at
    /// each of `rockets` (IDs from 1).
    fn scene(more: Vec<Unit>, rockets: &[Vec2]) -> BattleState {
        let mut units = vec![guard(), gun()];
        units.extend(more);
        units.sort_by_key(|unit| unit.id);
        let mut state = battle(Vec::new(), units);
        for (pos, id) in rockets.iter().zip(1..) {
            state.projectiles.push(rocket(id, GUN, *pos));
        }
        state.next_projectile_id = 1 + rockets.len() as u32;
        state
    }

    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        intercept_rockets(state, &mut frame);
        frame
    }

    fn rocket_ids(state: &BattleState) -> Vec<u32> {
        state.projectiles.iter().map(|p| p.id.0).collect()
    }

    fn cooldown(state: &BattleState, id: u32) -> Fx {
        state.unit(UnitId(id)).unwrap().cooldown
    }

    #[test]
    fn r8_7_an_interceptor_shoots_down_an_enemy_rocket_in_range() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(cooldown(&state, GUARD), INTERVAL);
        assert_eq!(frame.intercepted, vec![UnitId(GUARD)]);
        assert_eq!(
            frame.events,
            vec![BattleEvent::RocketIntercepted {
                interceptor: UnitId(GUARD),
                projectile: ProjectileId(1),
                pos: point(600, 500),
            }]
        );
        // The rocket is gone, not replaced: the next ID is unchanged.
        assert_eq!(state.next_projectile_id, 2);
    }

    #[test]
    fn r8_7_the_interval_is_added_to_a_cooldown_below_zero() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.units[0].cooldown = Fx::from_raw(-30_000);

        run(&mut state);

        assert_eq!(cooldown(&state, GUARD), Fx::from_raw(1_638_404 - 30_000));
    }

    #[test]
    fn r8_7_an_interceptor_on_cooldown_shoots_nothing_down() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.units[0].cooldown = Fx::from_raw(1);
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.intercepted.is_empty());
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_7_only_interceptors_intercept() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.units[0].kind = UnitKind::Striker;
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.intercepted.is_empty());
    }

    #[test]
    fn r8_7_a_dead_interceptor_shoots_nothing_down() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.units[0].alive = false;
        let before = state.clone();

        run(&mut state);

        assert_eq!(state, before);
    }

    #[test]
    fn r8_7_only_rockets_of_another_team_are_shot_down() {
        let mut state = scene(Vec::new(), &[point(600, 500), point(610, 500)]);
        // The first is the guard's own team's rocket; the second is an enemy
        // bullet, the third an enemy laser.
        state.projectiles[0].team = TeamId(0);
        state.projectiles[1].kind = ProjectileKind::Bullet;
        let mut beam = rocket(3, GUN, point(620, 500));
        beam.kind = ProjectileKind::Laser;
        state.projectiles.push(beam);
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.intercepted.is_empty());
    }

    #[test]
    fn ac88_an_interceptor_in_range_does_not_shoot_a_pulse_down() {
        // An enemy pulse well inside the guard's range, in plain sight, and
        // the guard free to fire: the pulse is not a rocket.
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.projectiles[0].kind = ProjectileKind::Pulse;
        state.projectiles[0].splash_radius = Fx::from_int(15);
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert_eq!(rocket_ids(&state), vec![1]);
        assert!(frame.intercepted.is_empty());
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_7_a_rocket_at_exactly_the_attack_range_is_in_range_and_one_beyond_is_not() {
        // An Interceptor's range is 250.
        let mut at_range = scene(Vec::new(), &[point(750, 500)]);
        run(&mut at_range);
        assert!(at_range.projectiles.is_empty());

        let mut beyond = scene(Vec::new(), &[point(750, 500)]);
        beyond.projectiles[0].pos.x += Fx::from_raw(1);
        run(&mut beyond);
        assert_eq!(rocket_ids(&beyond), vec![1]);
        assert_eq!(cooldown(&beyond, GUARD), Fx::ZERO);
    }

    #[test]
    fn r8_7_the_range_is_the_effective_one() {
        let mut state = scene(Vec::new(), &[point(790, 500)]);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::RangeBoost]);

        run(&mut state);

        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_7_a_rocket_behind_a_wall_is_not_shot_down() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.walls.push(wall(point(550, 500), 5, 40));
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.intercepted.is_empty());
    }

    #[test]
    fn r8_7_a_wall_grown_by_3_hides_a_rocket() {
        // The wall's top edge is at y = 502; the line of sight runs along
        // y = 500, inside the 3 the wall is grown by.
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.walls.push(wall(point(550, 542), 5, 40));
        run(&mut state);
        assert_eq!(rocket_ids(&state), vec![1]);

        // With the top edge at y = 504 the line is clear.
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        state.walls.push(wall(point(550, 544), 5, 40));
        run(&mut state);
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn r8_7_the_nearest_rocket_in_sight_is_shot_down() {
        // Rocket 1 is 200 away, rocket 2 is 100 away, rocket 3 is 50 away
        // but behind a wall.
        let mut state = scene(
            Vec::new(),
            &[point(700, 500), point(500, 400), point(500, 550)],
        );
        state.walls.push(wall(point(500, 525), 40, 5));

        let frame = run(&mut state);

        assert_eq!(rocket_ids(&state), vec![1, 3]);
        assert_eq!(
            frame.events,
            vec![BattleEvent::RocketIntercepted {
                interceptor: UnitId(GUARD),
                projectile: ProjectileId(2),
                pos: point(500, 400),
            }]
        );
    }

    #[test]
    fn r8_7_of_two_rockets_equally_near_the_lower_id_is_shot_down() {
        let mut state = scene(Vec::new(), &[point(600, 500), point(400, 500)]);
        run(&mut state);
        assert_eq!(rocket_ids(&state), vec![2]);

        // The same with the nearer pair listed after a farther rocket.
        let mut state = scene(
            Vec::new(),
            &[point(700, 500), point(500, 600), point(500, 400)],
        );
        run(&mut state);
        assert_eq!(rocket_ids(&state), vec![1, 3]);
    }

    #[test]
    fn r8_7_interceptors_act_in_id_order_and_a_rocket_is_shot_down_once() {
        // Both guards can reach the one rocket; the lower ID takes it.
        let second = unit(2, UnitKind::Interceptor, point(650, 500));
        let mut state = scene(vec![second], &[point(600, 500)]);

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(frame.intercepted, vec![UnitId(GUARD)]);
        assert_eq!(cooldown(&state, GUARD), INTERVAL);
        assert_eq!(cooldown(&state, 2), Fx::ZERO);
    }

    #[test]
    fn r8_7_each_interceptor_shoots_down_one_rocket_a_tick() {
        // Rocket 1 is nearest to both guards; guard 1 takes it and guard 2
        // takes rocket 2. Rocket 3 flies on.
        let second = unit(2, UnitKind::Interceptor, point(650, 500));
        let mut state = scene(
            vec![second],
            &[point(600, 500), point(600, 540), point(600, 580)],
        );

        let frame = run(&mut state);

        assert_eq!(rocket_ids(&state), vec![3]);
        assert_eq!(frame.intercepted, vec![UnitId(GUARD), UnitId(2)]);
        assert_eq!(cooldown(&state, GUARD), INTERVAL);
        assert_eq!(cooldown(&state, 2), INTERVAL);
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::RocketIntercepted {
                    interceptor: UnitId(GUARD),
                    projectile: ProjectileId(1),
                    pos: point(600, 500),
                },
                BattleEvent::RocketIntercepted {
                    interceptor: UnitId(2),
                    projectile: ProjectileId(2),
                    pos: point(600, 540),
                },
            ]
        );
    }

    #[test]
    fn r8_7_without_flak_burst_nothing_is_damaged() {
        let bystander = unit(SLOT_1 | 2, UnitKind::Chaff, point(610, 500));
        let mut state = scene(vec![bystander], &[point(600, 500)]);

        let frame = run(&mut state);

        assert_eq!(
            state.unit(UnitId(SLOT_1 | 2)).unwrap().hp,
            Fx::from_int(110)
        );
        assert!(frame.deaths.is_empty());
        assert_eq!(frame.events.len(), 1);
    }

    #[test]
    fn r8_7_flak_burst_damages_the_interceptors_enemies_inside_the_rockets_splash() {
        // The shell: 450 damage, splash 45, at (600, 500).
        let units = vec![
            // An ally of the guard beside the rocket: untouched.
            unit(2, UnitKind::Striker, point(600, 510)),
            // Enemies of the guard: a Sentinel (armour 60) 45 away, inside;
            // a Chaff 30 away, inside; a Striker 46 away, outside.
            unit(SLOT_1 | 2, UnitKind::Sentinel, point(645, 500)),
            unit(SLOT_1 | 3, UnitKind::Chaff, point(600, 470)),
            unit(SLOT_1 | 4, UnitKind::Striker, point(554, 500)),
        ];
        let mut state = scene(units, &[point(600, 500)]);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);
        // The rocket's own techs do not apply to the burst.
        state.projectiles[0].armour_pierce = true;
        state.projectiles[0].slows = true;

        let frame = run(&mut state);

        let of = |id: u32| state.unit(UnitId(id)).unwrap().clone();
        assert_eq!(of(2).hp, Fx::from_int(600));
        assert_eq!(of(SLOT_1 | 2).hp, Fx::from_int(2_200 - 390));
        assert_eq!(of(SLOT_1 | 2).slow_ticks, 0);
        assert!(!of(SLOT_1 | 3).alive);
        assert_eq!(of(SLOT_1 | 4).hp, Fx::from_int(600));
        // The credit goes to the Interceptor, not to the gun.
        assert_eq!(
            of(GUARD).damage_dealt,
            i64::from(Fx::from_int(390 + 110).raw())
        );
        assert_eq!(of(GUARD).kills, 1);
        assert_eq!(of(GUN).damage_dealt, 0);
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(SLOT_1 | 3),
                killer: UnitId(GUARD),
                by_death_throes: false,
                fall: false,
                max_hp: Fx::from_int(110),
            }]
        );
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::RocketIntercepted {
                    interceptor: UnitId(GUARD),
                    projectile: ProjectileId(1),
                    pos: point(600, 500),
                },
                BattleEvent::Splash {
                    pos: point(600, 500),
                    radius: Fx::from_int(45),
                },
                BattleEvent::Hit {
                    victim: UnitId(SLOT_1 | 2),
                    attacker: UnitId(GUARD),
                    removed: Fx::from_int(390),
                    pos: point(645, 500),
                },
                BattleEvent::Hit {
                    victim: UnitId(SLOT_1 | 3),
                    attacker: UnitId(GUARD),
                    removed: Fx::from_int(110),
                    pos: point(600, 470),
                },
                BattleEvent::Died {
                    victim: UnitId(SLOT_1 | 3),
                    killer: UnitId(GUARD),
                    pos: point(600, 470),
                },
            ]
        );
    }

    #[test]
    fn r8_7_a_flak_burst_that_reaches_nobody_is_still_shown() {
        let mut state = scene(Vec::new(), &[point(600, 500)]);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);

        let frame = run(&mut state);

        assert_eq!(
            frame.events[1..],
            [BattleEvent::Splash {
                pos: point(600, 500),
                radius: Fx::from_int(45),
            }]
        );
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_7_flak_burst_does_not_touch_a_unit_that_is_already_dead() {
        let mut corpse = unit(SLOT_1 | 2, UnitKind::Chaff, point(610, 500));
        corpse.alive = false;
        let mut state = scene(vec![corpse], &[point(600, 500)]);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);

        let frame = run(&mut state);

        assert_eq!(
            state.unit(UnitId(SLOT_1 | 2)).unwrap().hp,
            Fx::from_int(110)
        );
        assert_eq!(frame.events.len(), 2);
    }

    #[test]
    fn r8_7_flak_burst_uses_the_rockets_own_damage_and_splash_radius() {
        let near = unit(SLOT_1 | 2, UnitKind::Striker, point(680, 500));
        let mut state = scene(vec![near], &[point(600, 500)]);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);
        state.projectiles[0].damage = Fx::from_int(50);
        state.projectiles[0].splash_radius = Fx::from_int(85);

        run(&mut state);

        assert_eq!(
            state.unit(UnitId(SLOT_1 | 2)).unwrap().hp,
            Fx::from_int(550)
        );
    }

    #[test]
    fn r8_7_an_interceptor_killed_by_a_flak_burst_earlier_in_the_step_does_not_intercept() {
        // Player 1's Interceptor stands beside its own side's rocket 1, which
        // the guard bursts. Rocket 2 is player 0's and in its reach.
        let mut victim = unit(SLOT_1 | 2, UnitKind::Interceptor, point(610, 500));
        victim.hp = Fx::from_int(100);
        let mut state = scene(vec![victim], &[point(600, 500), point(700, 500)]);
        state.projectiles[1].team = TeamId(0);
        state.projectiles[1].attacker = UnitId(GUARD);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);

        let frame = run(&mut state);

        assert!(!state.unit(UnitId(SLOT_1 | 2)).unwrap().alive);
        assert_eq!(rocket_ids(&state), vec![2]);
        assert_eq!(frame.intercepted, vec![UnitId(GUARD)]);
        assert_eq!(cooldown(&state, SLOT_1 | 2), Fx::ZERO);
    }

    /// The generator after `draws` values from `seed`.
    fn rng_after(seed: u64, draws: u32) -> Rng {
        let mut rng = Rng::from_seed(seed);
        for _ in 0..draws {
            rng.next_u64();
        }
        rng
    }

    /// Seed 1's first value has the top 24 bits 13,616,592 (section 6.4),
    /// which fails a roll of 80%; seed 2's has 12,838,517, which passes it.
    const MISSES_AT_80: u64 = 1;
    const HITS_AT_80: u64 = 2;

    /// The scene with the guard having shot down `count` rockets already and
    /// the generator seeded with `seed`.
    fn faded(more: Vec<Unit>, rockets: &[Vec2], count: u16, seed: u64) -> BattleState {
        let mut state = scene(more, rockets);
        state.units[0].intercepts = count;
        state.rng = Rng::from_seed(seed);
        state
    }

    #[test]
    fn r8_7_the_chance_is_100_less_20_for_each_rocket_shot_down_and_never_under_20() {
        let chance = |count: u16| {
            let mut guard = guard();
            guard.intercepts = count;
            guard.interception_chance()
        };

        assert_eq!([0, 1, 2, 3, 4, 5].map(chance), [100, 80, 60, 40, 20, 20]);
        assert_eq!(chance(6), 20);
        assert_eq!(chance(u16::MAX), 20);
    }

    #[test]
    fn r8_7_the_rolls_are_the_chances_as_parts_of_two_to_the_24th_to_the_nearest() {
        // 16,777,216 x 80 / 100 = 13,421,772.8, and so on.
        assert_eq!(roll_of(80), 13_421_773);
        assert_eq!(roll_of(60), 10_066_330);
        assert_eq!(roll_of(40), 6_710_886);
        assert_eq!(roll_of(20), 3_355_443);
    }

    #[test]
    fn r8_7_at_100_no_value_is_drawn_from_the_generator() {
        let mut state = faded(Vec::new(), &[point(600, 500)], 0, MISSES_AT_80);

        run(&mut state);

        // It cannot miss, and the generator is where it was.
        assert!(state.projectiles.is_empty());
        assert_eq!(state.rng, rng_after(MISSES_AT_80, 0));
    }

    #[test]
    fn r8_7_below_100_each_shot_draws_one_value() {
        for seed in [MISSES_AT_80, HITS_AT_80] {
            let mut state = faded(Vec::new(), &[point(600, 500)], 1, seed);

            run(&mut state);

            assert_eq!(state.rng, rng_after(seed, 1));
        }
    }

    #[test]
    fn r8_7_a_rocket_shot_down_raises_the_interceptors_count_by_one() {
        let mut fresh = scene(Vec::new(), &[point(600, 500)]);
        run(&mut fresh);
        assert_eq!(fresh.units[0].intercepts, 1);
        assert_eq!(fresh.units[0].interception_chance(), 80);

        let mut state = faded(Vec::new(), &[point(600, 500)], 1, HITS_AT_80);
        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(state.units[0].intercepts, 2);
        assert_eq!(
            frame.events,
            vec![BattleEvent::RocketIntercepted {
                interceptor: UnitId(GUARD),
                projectile: ProjectileId(1),
                pos: point(600, 500),
            }]
        );
    }

    #[test]
    fn r8_7_the_count_stops_at_its_largest_value() {
        // Seed 1's third value has the top 24 bits 1,680,253: it passes a
        // roll of 20%.
        let mut state = faded(Vec::new(), &[point(600, 500)], u16::MAX, 1);
        state.rng = rng_after(1, 2);

        run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(state.units[0].intercepts, u16::MAX);
    }

    #[test]
    fn r8_7_a_miss_spends_the_cooldown_and_marks_the_rocket() {
        let mut state = faded(Vec::new(), &[point(600, 500)], 1, MISSES_AT_80);
        let mut expected = state.projectiles[0].clone();
        expected.missed = true;

        let frame = run(&mut state);

        // The rocket is as it was, but for the mark.
        assert_eq!(state.projectiles, vec![expected]);
        // It fired and missed: the cooldown is spent, and step 6 is told.
        assert_eq!(cooldown(&state, GUARD), INTERVAL);
        assert_eq!(frame.intercepted, vec![UnitId(GUARD)]);
        // A miss is not a rocket shot down.
        assert_eq!(state.units[0].intercepts, 1);
        assert_eq!(
            frame.events,
            vec![BattleEvent::InterceptionMissed {
                interceptor: UnitId(GUARD),
                projectile: ProjectileId(1),
                pos: point(600, 500),
            }]
        );
    }

    #[test]
    fn r8_7_a_missed_rocket_is_not_tried_again_by_a_second_interceptor() {
        // The guard misses; the second Interceptor, fresh and free, could
        // reach the rocket and leaves it alone.
        let second = unit(2, UnitKind::Interceptor, point(650, 500));
        let mut state = faded(vec![second], &[point(600, 500)], 1, MISSES_AT_80);

        let frame = run(&mut state);

        assert_eq!(rocket_ids(&state), vec![1]);
        assert!(state.projectiles[0].missed);
        assert_eq!(frame.intercepted, vec![UnitId(GUARD)]);
        assert_eq!(cooldown(&state, 2), Fx::ZERO);
        assert_eq!(state.unit(UnitId(2)).unwrap().intercepts, 0);
        assert_eq!(state.rng, rng_after(MISSES_AT_80, 1));
    }

    #[test]
    fn r8_7_a_missed_rocket_is_not_tried_again_in_a_later_tick() {
        // A marked rocket in reach of two free Interceptors, one of them the
        // one that missed it.
        let second = unit(2, UnitKind::Interceptor, point(650, 500));
        let mut state = faded(vec![second], &[point(600, 500)], 1, MISSES_AT_80);
        state.projectiles[0].missed = true;
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.intercepted.is_empty());
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_7_an_interceptor_shoots_at_the_nearest_rocket_that_was_not_missed() {
        // Rocket 1 is nearer and through; rocket 2 is shot down.
        let mut state = scene(Vec::new(), &[point(550, 500), point(700, 500)]);
        state.projectiles[0].missed = true;

        run(&mut state);

        assert_eq!(rocket_ids(&state), vec![1]);
    }

    #[test]
    fn r8_7_a_missed_rocket_flies_on_and_lands() {
        // The rocket flies at a Striker of the guard's side, 40 away, 10 a
        // tick. The guard misses it in the first tick; a second, fresh
        // Interceptor stands beside its path all the way.
        let second = unit(2, UnitKind::Interceptor, point(580, 540));
        let victim = unit(3, UnitKind::Striker, point(560, 500));
        let mut state = faded(vec![second, victim], &[point(600, 500)], 1, MISSES_AT_80);
        state.projectiles[0].step = point(-10, 0);
        let mut frame = frame_of(&state);
        let mut events = Vec::new();

        for _ in 0..6 {
            crate::state::step(&mut state, &mut frame);
            events.extend(frame.events.iter().copied());
        }

        assert!(state.projectiles.is_empty());
        assert!(
            state.unit(UnitId(3)).unwrap().hp < Fx::from_int(600),
            "the rocket landed on the Striker"
        );
        let missed = events
            .iter()
            .filter(|event| matches!(event, BattleEvent::InterceptionMissed { .. }))
            .count();
        assert_eq!(missed, 1);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, BattleEvent::RocketIntercepted { .. }))
        );
        assert_eq!(state.unit(UnitId(2)).unwrap().intercepts, 0);
    }

    #[test]
    fn r8_7_each_interceptor_has_its_own_count() {
        // The guard has shot down four rockets and shoots at 20%; the second
        // Interceptor has shot down none and cannot miss. The guard takes
        // rocket 1 and misses (seed 1's first value fails 20% too); the
        // second takes rocket 2.
        let second = unit(2, UnitKind::Interceptor, point(650, 500));
        let mut state = faded(
            vec![second],
            &[point(600, 500), point(600, 540)],
            4,
            MISSES_AT_80,
        );

        run(&mut state);

        assert_eq!(rocket_ids(&state), vec![1]);
        assert_eq!(state.unit(UnitId(GUARD)).unwrap().intercepts, 4);
        assert_eq!(state.unit(UnitId(2)).unwrap().intercepts, 1);
        // Only the guard rolled.
        assert_eq!(state.rng, rng_after(MISSES_AT_80, 1));
    }

    #[test]
    fn r8_7_only_a_rocket_shot_down_bursts_with_flak_burst() {
        let bystander = unit(SLOT_1 | 2, UnitKind::Chaff, point(610, 500));
        let mut state = faded(vec![bystander], &[point(600, 500)], 1, MISSES_AT_80);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);

        let frame = run(&mut state);

        // A miss: the rocket is whole, nobody is hurt and nothing bursts.
        assert_eq!(rocket_ids(&state), vec![1]);
        assert_eq!(
            state.unit(UnitId(SLOT_1 | 2)).unwrap().hp,
            Fx::from_int(110)
        );
        assert!(frame.deaths.is_empty());
        assert_eq!(frame.events.len(), 1);
        assert!(matches!(
            frame.events[0],
            BattleEvent::InterceptionMissed { .. }
        ));

        // The same scene with a roll that passes: it bursts.
        let bystander = unit(SLOT_1 | 2, UnitKind::Chaff, point(610, 500));
        let mut state = faded(vec![bystander], &[point(600, 500)], 1, HITS_AT_80);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert!(!state.unit(UnitId(SLOT_1 | 2)).unwrap().alive);
        assert!(
            frame
                .events
                .iter()
                .any(|event| matches!(event, BattleEvent::Splash { .. }))
        );
    }

    #[test]
    fn r8_7_with_no_rocket_in_reach_nothing_changes() {
        let mut state = scene(Vec::new(), &[]);
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.intercepted.is_empty());
        assert!(frame.events.is_empty());
    }
}
