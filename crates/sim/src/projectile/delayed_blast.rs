//! Aftershock's delayed blasts (SPECS.md rule R8.8, "Delayed blasts").

use crate::attack::{Blow, deal_damage};
use crate::data::{ProjectileKind, Tech, UnitKind, rule_constants};
use crate::num::Vec2;
use crate::state::{BattleEvent, BattleState, DelayedBlast, Projectile, TickFrame};

/// R8.8: `projectile` has landed its splash around `centre`, by a hit or at
/// the end of its flight. If it is a pulse and the owner of its attacker has
/// Aftershock for the Echo, a delayed blast is added to the end of the
/// state's list: at `centre`, 30 ticks from now, with half the pulse's
/// damage and its splash radius, slow, team and attacker.
///
/// The owner is the slot in the attacker's ID, so a pulse whose Echo has
/// died still leaves one.
pub(super) fn leave_delayed_blast(state: &mut BattleState, projectile: &Projectile, centre: Vec2) {
    if projectile.kind != ProjectileKind::Pulse {
        return;
    }
    let owner = projectile.attacker.owner();
    if !state.has_tech(owner, UnitKind::Echo, Tech::Aftershock) {
        return;
    }
    let constants = rule_constants();
    state.delayed_blasts.push(DelayedBlast {
        team: projectile.team,
        attacker: projectile.attacker,
        pos: centre,
        ticks_left: constants.aftershock_ticks,
        damage: projectile.damage.scaled(constants.aftershock_damage),
        splash_radius: projectile.splash_radius,
        slows: projectile.slows,
    });
}

/// The end of step 7 (R8.8): each of the first `waiting` delayed blasts, the
/// ones that existed before this tick's step 7, in list order: its
/// `ticks_left` decreases by 1, and at 0 it goes off and is removed. The
/// blasts after them were created in this step and are left as they are.
pub(super) fn count_down_delayed_blasts(
    state: &mut BattleState,
    frame: &mut TickFrame,
    waiting: usize,
) {
    if waiting == 0 {
        return;
    }
    // The list is taken out of the state while its blasts go off: a blast
    // damages units and nothing else, so none is created meanwhile.
    let mut blasts = std::mem::take(&mut state.delayed_blasts);
    let mut in_splash = Vec::new();
    let mut place = 0;
    // `retain_mut` visits them in the list's order and keeps that order.
    blasts.retain_mut(|blast| {
        let waited = place < waiting;
        place += 1;
        if !waited {
            return true;
        }
        blast.ticks_left = blast.ticks_left.saturating_sub(1);
        if blast.ticks_left > 0 {
            return true;
        }
        go_off(state, frame, blast, &mut in_splash);
        false
    });
    state.delayed_blasts = blasts;
}

/// R8.8: a delayed blast goes off: every living enemy of its team within its
/// splash radius of its position takes its damage from its attacker (R8.12),
/// in ID order, with armour applying, and is slowed if the blast slows
/// (R8.5): whoever stands there now, whether or not the pulse hit them.
fn go_off(
    state: &mut BattleState,
    frame: &mut TickFrame,
    blast: &DelayedBlast,
    in_splash: &mut Vec<usize>,
) {
    frame.events.push(BattleEvent::Splash {
        pos: blast.pos,
        radius: blast.splash_radius,
    });
    // The grid holds the positions after this tick's move, which nothing
    // has changed since, and leaves out a unit that has died (R8.4).
    frame
        .grid
        .units_within(state, blast.pos, blast.splash_radius, in_splash);
    for &index in in_splash.iter() {
        let unit = &state.units[index];
        if unit.team == blast.team {
            continue;
        }
        let victim = unit.id;
        let blow = Blow {
            victim,
            attacker: blast.attacker,
            amount: blast.damage,
            ignores_armour: false,
            death_throes: false,
        };
        deal_damage(state, frame, blow);
        if !blast.slows {
            continue;
        }
        // As for a hit: also when nothing was removed, but not if it died.
        if let Some(unit) = state.unit_mut(victim).filter(|unit| unit.alive) {
            unit.slow_ticks = rule_constants().slow_ticks;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::flight::fly_projectiles;
    use super::super::flight::testing::{battle, shot, unit};
    use super::*;
    use crate::data::Tech;
    use crate::num::{Fx, TeamId, UnitId};
    use crate::state::{BattleStatus, Death, Unit, step};
    use crate::testing::{SLOT_1, frame_of, give_techs, of, point, raw_of, wall, whole};

    /// The Echo of player 0 that fires, far from every scene.
    const GUN: u32 = 1;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    /// An Echo of player 0 at (100, 500), plus `more` units; player 0 has
    /// `bought` for the Echo.
    fn scene(bought: &[Tech], more: Vec<Unit>) -> BattleState {
        let mut units = vec![unit(GUN, UnitKind::Echo, point(100, 500))];
        units.extend(more);
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Echo, bought);
        state
    }

    /// An Echo's pulse without stat techs (160, splash 15) of the gun at
    /// (`x`, 500), flying right at 20 a tick, which may travel `travel`.
    fn pulse(id: u32, x: i32, travel: i32) -> Projectile {
        Projectile {
            kind: ProjectileKind::Pulse,
            splash_radius: whole(15),
            ..shot(id, GUN, point(x, 500), point(20, 0), travel, 160)
        }
    }

    /// Step 7 on its own, with the grid of the positions as they are.
    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        fly_projectiles(state, &mut frame);
        frame
    }

    fn hit(victim: u32, removed: i32, pos: Vec2) -> BattleEvent {
        BattleEvent::Hit {
            victim: UnitId(victim),
            attacker: UnitId(GUN),
            removed: whole(removed),
            pos,
        }
    }

    /// The blast a pulse of [`pulse`] leaves at (600, 500).
    fn blast_at_600() -> DelayedBlast {
        DelayedBlast {
            team: TeamId(0),
            attacker: UnitId(GUN),
            pos: point(600, 500),
            ticks_left: 30,
            damage: whole(80),
            splash_radius: whole(15),
            slows: false,
        }
    }

    /// A group of player 1's Strikers (600 HP, no armour) around (600, 500):
    /// one on the pulse's path, one exactly 15 from it, one 16 from it; and
    /// a Striker of player 0 among them.
    fn group() -> Vec<Unit> {
        vec![
            unit(2, UnitKind::Striker, point(600, 490)),
            unit(FOE, UnitKind::Striker, point(600, 500)),
            unit(FOE + 1, UnitKind::Striker, point(600, 515)),
            unit(FOE + 2, UnitKind::Striker, point(600, 484)),
        ]
    }

    // ---- The pulse ----

    #[test]
    fn ac88_a_pulse_that_hits_one_of_a_group_damages_every_enemy_within_15_and_no_other() {
        let mut state = scene(&[], group());
        state.projectiles.push(pulse(1, 590, 1_000));

        let frame = run(&mut state);

        // It hit the first unit its path touched and is used up.
        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(600 - 160));
        assert_eq!(of(&state, FOE + 1).hp, whole(600 - 160));
        assert_eq!(of(&state, FOE + 2).hp, whole(600));
        assert_eq!(of(&state, 2).hp, whole(600));
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(320));
        // The unit hit is damaged once; the splash is around the point of
        // the hit.
        assert_eq!(
            frame.events,
            vec![
                hit(FOE, 160, point(600, 500)),
                BattleEvent::Splash {
                    pos: point(600, 500),
                    radius: whole(15),
                },
                hit(FOE + 1, 160, point(600, 515)),
            ]
        );
        // Without Aftershock there is no second blast.
        assert!(state.delayed_blasts.is_empty());
    }

    #[test]
    fn r8_8_a_pulse_that_ends_its_flight_without_a_hit_bursts_where_it_ends() {
        // It may travel 10 more, to (600, 500). The Striker 14 to the side
        // of that point is outside the pulse's path (its hit disc is 13).
        let mut state = scene(
            &[],
            vec![
                unit(FOE, UnitKind::Striker, point(600, 514)),
                unit(FOE + 1, UnitKind::Striker, point(600, 484)),
            ],
        );
        state.projectiles.push(pulse(1, 590, 10));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(600 - 160));
        assert_eq!(of(&state, FOE + 1).hp, whole(600));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Splash {
                    pos: point(600, 500),
                    radius: whole(15),
                },
                hit(FOE, 160, point(600, 514)),
            ]
        );
        assert!(state.delayed_blasts.is_empty());
    }

    #[test]
    fn r8_8_a_pulse_still_in_flight_does_not_burst() {
        let mut state = scene(
            &[Tech::Aftershock],
            vec![unit(FOE, UnitKind::Striker, point(610, 514))],
        );
        state.projectiles.push(pulse(1, 590, 100));

        let frame = run(&mut state);

        assert_eq!(state.projectiles.len(), 1);
        assert!(frame.events.is_empty());
        assert!(state.delayed_blasts.is_empty());
    }

    // ---- Aftershock: creating the blast ----

    #[test]
    fn r8_8_with_aftershock_a_pulse_that_hits_leaves_a_blast_at_the_point_of_the_hit() {
        let mut state = scene(&[Tech::Aftershock], group());
        state.projectiles.push(pulse(1, 590, 1_000));

        run(&mut state);

        // Half the pulse's damage, its radius, team and attacker, 30 ticks.
        assert_eq!(state.delayed_blasts, vec![blast_at_600()]);
        // The first blast is the pulse's own, at full damage.
        assert_eq!(of(&state, FOE).hp, whole(600 - 160));
        assert_eq!(of(&state, FOE + 1).hp, whole(600 - 160));
    }

    #[test]
    fn r8_8_with_aftershock_a_pulse_that_bursts_at_the_end_of_its_flight_leaves_a_blast_there() {
        let mut state = scene(&[Tech::Aftershock], Vec::new());
        state.projectiles.push(pulse(1, 590, 10));

        run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(state.delayed_blasts, vec![blast_at_600()]);
    }

    #[test]
    fn r8_8_a_pulse_removed_by_a_wall_creates_no_blast() {
        // Its flight would end inside the wall, with a Striker 10 away.
        let mut state = scene(
            &[Tech::Aftershock],
            vec![unit(FOE, UnitKind::Striker, point(580, 514))],
        );
        state.walls.push(wall(point(600, 500), 10, 50));
        state.projectiles.push(pulse(1, 570, 20));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert!(state.delayed_blasts.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(600));
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_8_a_pulse_absorbed_by_a_barrier_creates_no_blast() {
        // A Shield of player 1 at (600, 500): barrier radius 80, 3,500 HP.
        let mut state = scene(
            &[Tech::Aftershock],
            vec![
                unit(FOE, UnitKind::Shield, point(600, 500)),
                unit(FOE + 1, UnitKind::Striker, point(525, 510)),
            ],
        );
        state.projectiles.push(pulse(1, 500, 20));

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert!(state.delayed_blasts.is_empty());
        assert_eq!(of(&state, FOE).barrier_hp, whole(3_500 - 160));
        assert_eq!(of(&state, FOE + 1).hp, whole(600));
        assert_eq!(frame.events.len(), 1);
    }

    #[test]
    fn r8_8_only_a_pulse_leaves_a_blast_and_only_with_aftershock_for_the_echo() {
        // A splashing rocket of the same owner leaves none.
        let mut state = scene(&[Tech::Aftershock], Vec::new());
        let mut rocket = pulse(1, 590, 10);
        rocket.kind = ProjectileKind::Rocket;
        state.projectiles.push(rocket);
        run(&mut state);
        assert!(state.delayed_blasts.is_empty());

        // Aftershock in the mask of another kind, or of the other player,
        // does not count.
        let mut state = scene(&[], Vec::new());
        give_techs(&mut state, 0, UnitKind::Artillery, &[Tech::Aftershock]);
        give_techs(&mut state, 1, UnitKind::Echo, &[Tech::Aftershock]);
        state.projectiles.push(pulse(1, 590, 10));
        run(&mut state);
        assert!(state.delayed_blasts.is_empty());
    }

    #[test]
    fn r8_8_a_pulse_whose_echo_has_died_still_leaves_a_blast() {
        let mut state = scene(&[Tech::Aftershock], Vec::new());
        state.units[0].alive = false;
        state.units[0].hp = Fx::ZERO;
        state.projectiles.push(pulse(1, 590, 10));

        run(&mut state);

        assert_eq!(state.delayed_blasts, vec![blast_at_600()]);
    }

    #[test]
    fn r8_8_the_blast_has_half_the_pulses_damage_and_its_radius_and_slow() {
        // High-Caliber: 160 x 23/20 = 184, so the blast deals 92.
        let mut state = scene(&[Tech::Aftershock, Tech::SlowShells], Vec::new());
        let mut shot = pulse(1, 590, 10);
        shot.damage = whole(184);
        shot.slows = true;
        state.projectiles.push(shot);

        run(&mut state);

        assert_eq!(
            state.delayed_blasts,
            vec![DelayedBlast {
                damage: whole(92),
                slows: true,
                ..blast_at_600()
            }]
        );
    }

    #[test]
    fn r6_10_half_of_an_odd_raw_damage_is_cut() {
        let mut state = scene(&[Tech::Aftershock], Vec::new());
        let mut shot = pulse(1, 590, 10);
        shot.damage = Fx::from_raw(7);
        state.projectiles.push(shot);

        run(&mut state);

        assert_eq!(state.delayed_blasts[0].damage, Fx::from_raw(3));
    }

    #[test]
    fn r8_8_blasts_are_listed_in_the_order_they_were_created() {
        // Pulse 1 ends its flight at (600, 500), pulse 2 at (300, 500).
        let mut state = scene(&[Tech::Aftershock], Vec::new());
        state.projectiles.push(pulse(1, 590, 10));
        state.projectiles.push(pulse(2, 290, 10));
        state.delayed_blasts.push(DelayedBlast {
            ticks_left: 7,
            pos: point(800, 800),
            ..blast_at_600()
        });

        run(&mut state);

        let places: Vec<(Vec2, u16)> = state
            .delayed_blasts
            .iter()
            .map(|blast| (blast.pos, blast.ticks_left))
            .collect();
        // The one that was waiting counted down; the new ones did not.
        assert_eq!(
            places,
            vec![
                (point(800, 800), 6),
                (point(600, 500), 30),
                (point(300, 500), 30),
            ]
        );
    }

    // ---- Aftershock: the count and the second blast ----

    #[test]
    fn ac88_the_units_still_within_the_radius_30_ticks_later_take_half_the_damage() {
        let mut state = scene(&[Tech::Aftershock], group());
        state.projectiles.push(pulse(1, 590, 1_000));
        // The tick that creates the blast does not count it down.
        run(&mut state);
        assert_eq!(state.delayed_blasts[0].ticks_left, 30);

        // Ticks 1 to 29 after it: it waits, and damages nobody.
        for waited in 1..=29 {
            let frame = run(&mut state);
            assert_eq!(state.delayed_blasts[0].ticks_left, 30 - waited);
            assert!(frame.events.is_empty());
        }
        assert_eq!(of(&state, FOE).hp, whole(440));

        // The 30th tick after the one that created it: it goes off.
        let frame = run(&mut state);

        assert!(state.delayed_blasts.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(440 - 80));
        assert_eq!(of(&state, FOE + 1).hp, whole(440 - 80));
        assert_eq!(of(&state, FOE + 2).hp, whole(600));
        assert_eq!(of(&state, 2).hp, whole(600));
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(320 + 160));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Splash {
                    pos: point(600, 500),
                    radius: whole(15),
                },
                hit(FOE, 80, point(600, 500)),
                hit(FOE + 1, 80, point(600, 515)),
            ]
        );
    }

    /// A state with one blast at (600, 500) that goes off in the next step 7.
    fn about_to_go_off(more: Vec<Unit>) -> BattleState {
        let mut state = scene(&[Tech::Aftershock], more);
        state.delayed_blasts.push(DelayedBlast {
            ticks_left: 1,
            ..blast_at_600()
        });
        state
    }

    #[test]
    fn r8_8_the_second_blast_hits_whoever_is_within_its_radius_when_it_goes_off() {
        // Between the pulse and the blast one unit left and another came.
        let mut state = scene(&[Tech::Aftershock], group());
        state.projectiles.push(pulse(1, 590, 1_000));
        run(&mut state);
        for _ in 1..=29 {
            run(&mut state);
        }
        let leaver = state.unit_mut(UnitId(FOE + 1)).unwrap();
        leaver.pos = point(600, 516);
        let comer = state.unit_mut(UnitId(FOE + 2)).unwrap();
        comer.pos = point(600, 485);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(440 - 80));
        assert_eq!(of(&state, FOE + 1).hp, whole(440));
        assert_eq!(of(&state, FOE + 2).hp, whole(600 - 80));
    }

    #[test]
    fn r8_8_the_second_blast_spares_allies_and_the_dead_and_armour_applies() {
        let mut dead = unit(FOE + 2, UnitKind::Striker, point(600, 505));
        dead.alive = false;
        dead.hp = Fx::ZERO;
        let mut state = about_to_go_off(vec![
            unit(2, UnitKind::Striker, point(600, 495)),
            // A Sentinel has 60 armour: 80 - 60 = 20.
            unit(FOE, UnitKind::Sentinel, point(610, 500)),
            // A Dragoon has 35: 45.
            unit(FOE + 1, UnitKind::Dragoon, point(590, 500)),
            dead,
        ]);

        let frame = run(&mut state);

        assert_eq!(of(&state, 2).hp, whole(600));
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 20));
        assert_eq!(of(&state, FOE + 1).hp, whole(900 - 45));
        assert_eq!(of(&state, FOE + 2).hp, Fx::ZERO);
        // In ID order.
        assert_eq!(
            frame.events[1..],
            [
                hit(FOE, 20, point(610, 500)),
                hit(FOE + 1, 45, point(590, 500)),
            ]
        );
    }

    #[test]
    fn r8_8_a_blast_that_reaches_nobody_is_still_shown_and_removed() {
        let mut state = about_to_go_off(Vec::new());

        let frame = run(&mut state);

        assert!(state.delayed_blasts.is_empty());
        assert_eq!(
            frame.events,
            vec![BattleEvent::Splash {
                pos: point(600, 500),
                radius: whole(15),
            }]
        );
    }

    #[test]
    fn r8_5_a_slowing_blast_slows_the_units_it_damages_but_not_one_it_kills() {
        let mut weak = unit(FOE + 1, UnitKind::Striker, point(600, 510));
        weak.hp = whole(80);
        let mut state = about_to_go_off(vec![
            unit(FOE, UnitKind::Striker, point(600, 500)),
            weak,
            unit(FOE + 2, UnitKind::Striker, point(600, 520)),
        ]);
        state.delayed_blasts[0].slows = true;
        state.units[1].slow_ticks = 12;

        run(&mut state);

        // Set to 60, not added to; the dead and the untouched are not slowed.
        assert_eq!(of(&state, FOE).slow_ticks, 60);
        assert!(!of(&state, FOE + 1).alive);
        assert_eq!(of(&state, FOE + 1).slow_ticks, 0);
        assert_eq!(of(&state, FOE + 2).slow_ticks, 0);

        // A blast that does not slow leaves the slow as it is.
        let mut state = about_to_go_off(vec![unit(FOE, UnitKind::Striker, point(600, 500))]);
        run(&mut state);
        assert_eq!(of(&state, FOE).slow_ticks, 0);
    }

    #[test]
    fn r8_10_a_blasts_kill_joins_the_death_list_and_its_dead_attacker_has_the_credit() {
        // A Chaff has 110 HP; this one has 80 left.
        let mut state = about_to_go_off(vec![unit(FOE, UnitKind::Chaff, point(600, 500))]);
        state.units[1].hp = whole(80);
        state.units[0].alive = false;
        state.units[0].hp = Fx::ZERO;

        let frame = run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, GUN).kills, 1);
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(80));
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(FOE),
                killer: UnitId(GUN),
                by_death_throes: false,
            }]
        );
    }

    #[test]
    fn r8_8_blasts_go_off_in_list_order_and_the_others_keep_their_places() {
        // Two blasts over one Striker go off together; one between them in
        // the list waits on.
        let mut state = about_to_go_off(vec![unit(FOE, UnitKind::Striker, point(600, 500))]);
        state.delayed_blasts.push(DelayedBlast {
            ticks_left: 9,
            ..blast_at_600()
        });
        state.delayed_blasts.push(DelayedBlast {
            ticks_left: 1,
            damage: whole(50),
            ..blast_at_600()
        });

        let frame = run(&mut state);

        assert_eq!(
            state.delayed_blasts,
            vec![DelayedBlast {
                ticks_left: 8,
                ..blast_at_600()
            }]
        );
        assert_eq!(of(&state, FOE).hp, whole(600 - 80 - 50));
        let removed: Vec<Fx> = frame
            .events
            .iter()
            .filter_map(|event| match event {
                BattleEvent::Hit { removed, .. } => Some(*removed),
                _ => None,
            })
            .collect();
        assert_eq!(removed, [whole(80), whole(50)]);
    }

    #[test]
    fn step_7_changes_nothing_when_no_projectile_and_no_blast_exists() {
        let mut state = scene(&[Tech::Aftershock], group());
        let before = state.clone();

        let frame = run(&mut state);

        assert_eq!(state, before);
        assert!(frame.events.is_empty());
    }

    // ---- In a whole tick ----

    #[test]
    fn section_6_6_an_echo_fires_a_pulse_and_its_blast_counts_down_from_the_next_tick() {
        // An Echo 30 from a Striker: its pulse covers 8.33 a tick and the
        // target's hit disc starts 17 away, so it hits in its third tick.
        let mut echo = unit(GUN, UnitKind::Echo, point(500, 500));
        echo.target = UnitId(FOE);
        let mut state = battle(
            Vec::new(),
            vec![echo, unit(FOE, UnitKind::Striker, point(530, 500))],
        );
        give_techs(&mut state, 0, UnitKind::Echo, &[Tech::Aftershock]);
        // The Striker never fires back in this test.
        state.unit_mut(UnitId(FOE)).unwrap().cooldown = whole(1_000);
        crate::field::build_fields(&mut state);
        let mut frame = TickFrame::default();

        assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
        assert_eq!(state.projectiles.len(), 1);
        assert_eq!(state.projectiles[0].kind, ProjectileKind::Pulse);
        assert_eq!(state.projectiles[0].splash_radius, whole(15));
        assert_eq!(state.projectiles[0].damage, whole(160));
        assert!(frame.events.contains(&BattleEvent::ProjectileCreated {
            projectile: state.projectiles[0].id,
            attacker: UnitId(GUN),
            kind: ProjectileKind::Pulse,
            pos: point(500, 500),
        }));

        let mut ticks = 1;
        while state.delayed_blasts.is_empty() {
            assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
            ticks += 1;
            assert!(ticks < 10, "the pulse never hit");
        }
        // The tick whose step 7 created the blast left it at 30.
        assert_eq!(state.delayed_blasts.len(), 1);
        assert_eq!(state.delayed_blasts[0].ticks_left, 30);
        assert_eq!(state.delayed_blasts[0].damage, whole(80));
        let hp_after_pulse = of(&state, FOE).hp;
        assert_eq!(hp_after_pulse, whole(600 - 160));

        // The next tick counts it down by one.
        step(&mut state, &mut frame);
        assert_eq!(state.delayed_blasts[0].ticks_left, 29);
    }
}
