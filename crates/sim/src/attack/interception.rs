//! Tick step 5: interception (SPECS.md rule R8.7).

use super::{Blow, attack_interval, attacks_per_second, deal_damage};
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

/// Step 5, interception: Interceptors shoot down rockets (R8.7). Each
/// Interceptor that does is noted in `frame.intercepted` for step 6.
pub(crate) fn intercept_rockets(state: &mut BattleState, frame: &mut TickFrame) {
    // The rockets still in flight, in ID order. Most ticks have none.
    let mut rockets: Vec<Rocket> = state
        .projectiles
        .iter()
        .filter(|projectile| projectile.kind == ProjectileKind::Rocket)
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
        let rocket = rockets.remove(nearest);

        // The rocket is removed at once.
        state
            .projectiles
            .retain(|projectile| projectile.id != rocket.id);
        let interval = attack_interval(attacks_per_second(state, &interceptor));
        state.units[index].cooldown += interval;
        frame.intercepted.push(interceptor.id);
        frame.events.push(BattleEvent::RocketIntercepted {
            interceptor: interceptor.id,
            projectile: rocket.id,
            pos: rocket.pos,
        });

        if state.has_tech(interceptor.owner, interceptor.kind, Tech::FlakBurst) {
            flak_burst(state, frame, &interceptor, &rocket, &mut in_burst);
        }
    }
}

/// R8.7: the place in `rockets` of the nearest rocket of another team that is
/// within the Interceptor's attack range and in its line of sight; the lower
/// ID on a tie, which is the earlier one in the list.
fn nearest_rocket(state: &BattleState, rockets: &[Rocket], interceptor: &Unit) -> Option<usize> {
    let range = state.stats_of(interceptor).attack_range;
    let mut nearest: Option<(usize, i64)> = None;
    for (place, rocket) in rockets.iter().enumerate() {
        if rocket.team == interceptor.team || !within(interceptor.pos, rocket.pos, range) {
            continue;
        }
        let distance = dist_sq(interceptor.pos, rocket.pos);
        if nearest.is_some_and(|(_, best)| distance >= best) {
            continue;
        }
        // The wall test last: it is the costly one.
        if has_line_of_sight(&state.walls, interceptor.pos, rocket.pos) {
            nearest = Some((place, distance));
        }
    }
    nearest.map(|(place, _)| place)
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
    frame.events.push(BattleEvent::Splash {
        pos: rocket.pos,
        radius: rocket.splash_radius,
    });
    frame
        .grid
        .units_within(state, rocket.pos, rocket.splash_radius, in_burst);
    for &index in in_burst.iter() {
        let victim = &state.units[index];
        if victim.team == interceptor.team {
            continue;
        }
        let blow = Blow {
            victim: victim.id,
            attacker: interceptor.id,
            amount: rocket.damage,
            ignores_armour: false,
            death_throes: false,
        };
        deal_damage(state, frame, blow);
    }
}

#[cfg(test)]
mod tests {
    use super::super::damage::testing::rocket;
    use super::*;
    use crate::data::{ProjectileKind, Tech, UnitKind};
    use crate::num::{Fx, ProjectileId, TeamId, UnitId, Vec2};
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
