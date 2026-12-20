//! Applying poison and burn (SPECS.md rule R8.8 step 3, "Poison and Burn";
//! A152).

use crate::data::rule_constants;
use crate::num::UnitId;
use crate::state::{BattleState, Projectile};

/// R8.8 step 3, after a hit's damage and slow: if the unit hit is still
/// alive, a projectile that poisons makes Toxin's roll, and on success the
/// unit gains a stack of poison (at most 5) whose time starts again; then a
/// projectile that burns makes the roll of Incendiary Rounds, and on success
/// the unit's burn starts again. The projectile's attacker is credited with
/// what the poison or the burn does from then on (R8.11).
///
/// A unit the hit killed gets no roll, so no value of the generator is
/// used; neither is one for a projectile that does neither. Splash and
/// bursts do not come here.
pub(super) fn roll_statuses(state: &mut BattleState, projectile: &Projectile, victim: UnitId) {
    if !projectile.poisons && !projectile.burns {
        return;
    }
    let Some(index) = state.unit_index(victim) else {
        return;
    };
    if !state.units[index].alive {
        return;
    }
    let constants = rule_constants();
    if projectile.poisons && state.rng.chance(constants.toxin_chance) {
        let unit = &mut state.units[index];
        unit.poison_stacks = unit
            .poison_stacks
            .saturating_add(1)
            .min(constants.poison_max_stacks);
        unit.poison_ticks = constants.poison_ticks;
        unit.poison_by = projectile.attacker;
    }
    if projectile.burns && state.rng.chance(constants.incendiary_chance) {
        let unit = &mut state.units[index];
        unit.burn_ticks = constants.burn_ticks;
        unit.burn_by = projectile.attacker;
    }
}

#[cfg(test)]
mod tests {
    use super::super::flight::fly_projectiles;
    use super::super::flight::testing::{battle, shot, unit};
    use crate::attack::{count_down_timers, create_projectile};
    use crate::data::{ProjectileKind, Tech, UnitKind};
    use crate::num::{Fx, Rng, UnitId};
    use crate::state::{BattleEvent, BattleState, Projectile, TickFrame, Unit};
    use crate::testing::{SLOT_1, frame_of, give_techs, of, point, raw_of, whole};

    /// The unit of player 0 that fires, far from every scene.
    const GUN: u32 = 1;
    /// A second unit of player 0.
    const OTHER_GUN: u32 = 2;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    /// A Ranger and a Skirmisher of player 0 far from the scene, plus
    /// `more` units, with the generator seeded with `seed`.
    fn scene(seed: u64, more: Vec<Unit>) -> BattleState {
        let mut units = vec![
            unit(GUN, UnitKind::Ranger, point(100, 500)),
            unit(OTHER_GUN, UnitKind::Skirmisher, point(100, 540)),
        ];
        units.extend(more);
        let mut state = battle(Vec::new(), units);
        state.rng = Rng::from_seed(seed);
        state
    }

    /// A shot of 25 of the gun, 15 short of (600, 500) and flying right at
    /// 10 a tick: it reaches a unit standing there in its first tick.
    fn shot_at_600(id: u32, poisons: bool, burns: bool) -> Projectile {
        Projectile {
            poisons,
            burns,
            ..shot(id, GUN, point(585, 500), point(10, 0), 1_000, 25)
        }
    }

    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        fly_projectiles(state, &mut frame);
        frame
    }

    /// The generator of `seed` after `draws` values.
    fn rng_after(seed: u64, draws: u32) -> Rng {
        let mut rng = Rng::from_seed(seed);
        for _ in 0..draws {
            rng.next_u64();
        }
        rng
    }

    /// (`poison_stacks`, `poison_ticks`, `poison_by`) of a unit.
    fn poison(state: &BattleState, id: u32) -> (u8, u16, u32) {
        let unit = of(state, id);
        (unit.poison_stacks, unit.poison_ticks, unit.poison_by.0)
    }

    /// (`burn_ticks`, `burn_by`) of a unit.
    fn burn(state: &BattleState, id: u32) -> (u16, u32) {
        let unit = of(state, id);
        (unit.burn_ticks, unit.burn_by.0)
    }

    #[test]
    fn r8_8_a_rangers_projectile_poisons_with_toxin_and_a_skirmishers_burns_with_incendiary_rounds()
    {
        let flags = |kind: UnitKind, bought: &[Tech]| {
            let mut state = battle(Vec::new(), vec![unit(GUN, kind, point(100, 500))]);
            give_techs(&mut state, 0, kind, bought);
            let mut frame = frame_of(&state);
            create_projectile(
                &mut state,
                &mut frame,
                UnitId(GUN),
                point(300, 500),
                whole(10),
            );
            (state.projectiles[0].poisons, state.projectiles[0].burns)
        };
        assert_eq!(flags(UnitKind::Ranger, &[]), (false, false));
        assert_eq!(flags(UnitKind::Ranger, &[Tech::Toxin]), (true, false));
        assert_eq!(
            flags(UnitKind::Ranger, &[Tech::Pierce, Tech::Toxin]),
            (true, false)
        );
        assert_eq!(flags(UnitKind::Skirmisher, &[]), (false, false));
        assert_eq!(
            flags(UnitKind::Skirmisher, &[Tech::IncendiaryRounds]),
            (false, true)
        );
        // The tech is the owner's for the attacker's kind: another kind's
        // projectile has neither.
        let mut state = battle(
            Vec::new(),
            vec![unit(GUN, UnitKind::Striker, point(100, 500))],
        );
        give_techs(&mut state, 0, UnitKind::Ranger, &[Tech::Toxin]);
        give_techs(
            &mut state,
            0,
            UnitKind::Skirmisher,
            &[Tech::IncendiaryRounds],
        );
        let mut frame = frame_of(&state);
        create_projectile(
            &mut state,
            &mut frame,
            UnitId(GUN),
            point(300, 500),
            whole(10),
        );
        assert!(!state.projectiles[0].poisons);
        assert!(!state.projectiles[0].burns);
    }

    #[test]
    fn example_21_with_seed_1_the_first_three_hits_with_toxin_are_no_stack_no_stack_a_stack() {
        // A Sentinel (2,200 HP, armour 60): each shot of 25 removes 1.
        let mut state = scene(1, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);

        // 13,616,592 and 12,534,337 are not below 8,388,608.
        for (id, draws) in [(1, 1), (2, 2)] {
            state.projectiles.push(shot_at_600(id, true, false));
            run(&mut state);
            assert_eq!(poison(&state, FOE), (0, 0, 0));
            assert_eq!(state.rng, rng_after(1, draws));
        }
        // 1,680,253 is.
        state.projectiles.push(shot_at_600(3, true, false));
        run(&mut state);
        assert_eq!(poison(&state, FOE), (1, 120, GUN));
        assert_eq!(burn(&state, FOE), (0, 0));
        assert_eq!(state.rng, rng_after(1, 3));
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 3));
    }

    #[test]
    fn example_21_with_seed_1_the_first_three_hits_with_incendiary_rounds_are_nothing_nothing_burning()
     {
        let mut state = scene(1, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        for (id, draws) in [(1, 1), (2, 2)] {
            state.projectiles.push(shot_at_600(id, false, true));
            run(&mut state);
            assert_eq!(burn(&state, FOE), (0, 0));
            assert_eq!(state.rng, rng_after(1, draws));
        }
        // 1,680,253 is below 5,033,165.
        state.projectiles.push(shot_at_600(3, false, true));
        run(&mut state);
        assert_eq!(burn(&state, FOE), (90, GUN));
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(state.rng, rng_after(1, 3));
    }

    #[test]
    fn ac92_a_hit_with_toxin_poisons_on_a_passed_roll_and_the_stack_does_its_damage_in_step_4() {
        // The first value of seed 3 passes Toxin's roll and that of seed 1
        // fails it.
        for (seed, stacks) in [(3, 1), (1, 0)] {
            let mut state = scene(seed, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
            state.projectiles.push(shot_at_600(1, true, false));
            run(&mut state);
            assert_eq!(of(&state, FOE).poison_stacks, stacks);
            assert_eq!(of(&state, FOE).hp, whole(2_199));

            // Fourteen ticks on nothing has happened; on the fifteenth the
            // Sentinel loses 1% of its 2,200 HP for the stack, or nothing.
            for _ in 0..14 {
                count_down_timers(&mut state, &mut TickFrame::default());
            }
            assert_eq!(of(&state, FOE).hp, whole(2_199));
            count_down_timers(&mut state, &mut TickFrame::default());
            let lost = 22 * i32::from(stacks);
            assert_eq!(of(&state, FOE).hp, whole(2_199 - lost));
            assert_eq!(of(&state, GUN).damage_dealt, raw_of(1 + lost));
        }
    }

    #[test]
    fn r6_25_toxin_passes_below_8_388_608_and_incendiary_rounds_below_5_033_165() {
        // The fifth value of seed 2 is 8,236,445: a stack, and no burn.
        let mut poisoned = scene(2, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        poisoned.rng = rng_after(2, 4);
        poisoned.projectiles.push(shot_at_600(1, true, false));
        run(&mut poisoned);
        assert_eq!(poison(&poisoned, FOE), (1, 120, GUN));

        let mut not_burning = scene(2, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        not_burning.rng = rng_after(2, 4);
        not_burning.projectiles.push(shot_at_600(1, false, true));
        run(&mut not_burning);
        assert_eq!(burn(&not_burning, FOE), (0, 0));
        assert_eq!(not_burning.rng, rng_after(2, 5));

        // The fourth is 4,927,973: burning.
        let mut burning = scene(2, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        burning.rng = rng_after(2, 3);
        burning.projectiles.push(shot_at_600(1, false, true));
        run(&mut burning);
        assert_eq!(burn(&burning, FOE), (90, GUN));
    }

    #[test]
    fn r8_8_a_projectile_that_neither_poisons_nor_burns_makes_no_roll() {
        let mut state = scene(3, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        state.projectiles.push(shot_at_600(1, false, false));
        run(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(2_199));
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(burn(&state, FOE), (0, 0));
        assert_eq!(state.rng, Rng::from_seed(3));
    }

    #[test]
    fn r8_8_the_poison_roll_is_made_before_the_burn_roll() {
        // No kind has both techs; the rule still orders the two rolls. The
        // values of seed 2: 12,838,517, 9,012,094, 10,926,859, 4,927,973,
        // 8,236,445, 12,948,400.
        let mut state = scene(2, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);

        // Hit 1: poison fails on the first, burn on the second.
        state.projectiles.push(shot_at_600(1, true, true));
        run(&mut state);
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(burn(&state, FOE), (0, 0));
        assert_eq!(state.rng, rng_after(2, 2));

        // Hit 2: poison fails on the third (10,926,859); burn passes on the
        // fourth (4,927,973). The other order would have poisoned instead.
        state.projectiles.push(shot_at_600(2, true, true));
        run(&mut state);
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(burn(&state, FOE), (90, GUN));
        assert_eq!(state.rng, rng_after(2, 4));

        // Hit 3: poison passes on the fifth (8,236,445), which a burn roll
        // would fail; burn fails on the sixth.
        state.units[2].burn_ticks = 0;
        state.units[2].burn_by = UnitId::NONE;
        state.projectiles.push(shot_at_600(3, true, true));
        run(&mut state);
        assert_eq!(poison(&state, FOE), (1, 120, GUN));
        assert_eq!(burn(&state, FOE), (0, 0));
        assert_eq!(state.rng, rng_after(2, 6));
    }

    #[test]
    fn example_21_with_seed_2_the_rolls_come_after_the_evasion_roll() {
        let mut state = scene(2, vec![unit(FOE, UnitKind::Scout, point(600, 500))]);
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Evasion]);

        // Shot 1: not dodged (12,838,517), no stack (9,012,094).
        state.projectiles.push(shot_at_600(1, true, false));
        let frame = run(&mut state);
        assert!(matches!(frame.events[..], [BattleEvent::Hit { .. }]));
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(state.rng, rng_after(2, 2));

        // Shot 2: not dodged (10,926,859), a stack (4,927,973, which is not
        // below Evasion's 4,194,304).
        state.projectiles.push(shot_at_600(2, true, false));
        let frame = run(&mut state);
        assert!(matches!(frame.events[..], [BattleEvent::Hit { .. }]));
        assert_eq!(poison(&state, FOE), (1, 120, GUN));
        assert_eq!(state.rng, rng_after(2, 4));
        assert_eq!(of(&state, FOE).hp, whole(340 - 50));
    }

    #[test]
    fn r8_8_a_unit_that_dodges_gets_no_roll() {
        // Seed 1: 13,616,592, 12,534,337, 1,680,253, 12,519,441, 3,098,392.
        let mut state = scene(1, vec![unit(FOE, UnitKind::Scout, point(600, 500))]);
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Evasion]);

        // Shot 1: not dodged, no stack.
        state.projectiles.push(shot_at_600(1, true, false));
        run(&mut state);
        assert_eq!(state.rng, rng_after(1, 2));
        // Shot 2: dodged on the third value, and no roll for poison follows.
        state.projectiles.push(shot_at_600(2, true, false));
        let frame = run(&mut state);
        assert!(matches!(frame.events[..], [BattleEvent::Dodged { .. }]));
        assert_eq!(state.rng, rng_after(1, 3));
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        // Shot 3: not dodged on the fourth, a stack on the fifth.
        state.projectiles.push(shot_at_600(3, true, false));
        run(&mut state);
        assert_eq!(state.rng, rng_after(1, 5));
        assert_eq!(poison(&state, FOE), (1, 120, GUN));
        assert_eq!(of(&state, FOE).hp, whole(340 - 50));
    }

    #[test]
    fn r8_8_a_unit_the_hit_kills_gets_no_roll() {
        // A Chaff (110 HP) hit for 185; the first value of seed 3 would
        // pass both rolls.
        let mut state = scene(3, vec![unit(FOE, UnitKind::Chaff, point(600, 500))]);
        let mut deadly = shot_at_600(1, true, true);
        deadly.damage = whole(185);
        state.projectiles.push(deadly);
        run(&mut state);
        assert!(!of(&state, FOE).alive);
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(burn(&state, FOE), (0, 0));
        assert_eq!(state.rng, Rng::from_seed(3));
    }

    #[test]
    fn r8_8_a_passing_shot_rolls_for_each_unit_it_hits_in_the_order_it_hits_them() {
        // Seed 3: 863,211 passes, 10,870,252 fails, 14,546,082 fails. A
        // shot that passes through one unit hits two Sentinels in one tick:
        // the first roll is the nearer one's.
        let mut state = scene(
            3,
            vec![
                // The farther one has the lower ID.
                unit(FOE, UnitKind::Sentinel, point(700, 500)),
                unit(FOE + 1, UnitKind::Sentinel, point(640, 500)),
                unit(FOE + 2, UnitKind::Sentinel, point(760, 500)),
            ],
        );
        let mut beam = shot_at_600(1, true, false);
        beam.step = point(200, 0);
        beam.pierce_left = 1;
        state.projectiles.push(beam);

        let frame = run(&mut state);

        assert_eq!(frame.events.len(), 2);
        assert_eq!(poison(&state, FOE + 1), (1, 120, GUN));
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        // The third is not hit and gets no roll.
        assert_eq!(poison(&state, FOE + 2), (0, 0, 0));
        assert_eq!(of(&state, FOE + 2).hp, whole(2_200));
        assert_eq!(state.rng, rng_after(3, 2));
    }

    #[test]
    fn r8_8_a_stack_is_added_up_to_five_and_each_starts_the_time_again() {
        // The first value of seed 3 passes.
        let after_a_hit = |stacks: u8, ticks: u16, by: u32| {
            let mut state = scene(3, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
            state.units[2].poison_stacks = stacks;
            state.units[2].poison_ticks = ticks;
            state.units[2].poison_by = UnitId(by);
            state.projectiles.push(shot_at_600(1, true, false));
            run(&mut state);
            poison(&state, FOE)
        };
        assert_eq!(after_a_hit(0, 0, 0), (1, 120, GUN));
        assert_eq!(after_a_hit(2, 50, OTHER_GUN), (3, 120, GUN));
        assert_eq!(after_a_hit(4, 119, GUN), (5, 120, GUN));
        assert_eq!(after_a_hit(5, 7, OTHER_GUN), (5, 120, GUN));

        // A failed roll (the first of seed 1) leaves all three as they were.
        let mut state = scene(1, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        state.units[2].poison_stacks = 2;
        state.units[2].poison_ticks = 50;
        state.units[2].poison_by = UnitId(OTHER_GUN);
        state.projectiles.push(shot_at_600(1, true, false));
        run(&mut state);
        assert_eq!(poison(&state, FOE), (2, 50, OTHER_GUN));
    }

    #[test]
    fn r8_8_a_new_burn_starts_the_time_again_and_does_not_stack() {
        let mut state = scene(3, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        state.units[2].burn_ticks = 40;
        state.units[2].burn_by = UnitId(OTHER_GUN);
        let mut round = shot_at_600(1, false, true);
        round.attacker = UnitId(GUN);
        state.projectiles.push(round);
        run(&mut state);
        assert_eq!(burn(&state, FOE), (90, GUN));

        // A failed roll leaves the burn as it was.
        let mut state = scene(1, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        state.units[2].burn_ticks = 40;
        state.units[2].burn_by = UnitId(OTHER_GUN);
        state.projectiles.push(shot_at_600(1, false, true));
        run(&mut state);
        assert_eq!(burn(&state, FOE), (40, OTHER_GUN));
    }

    #[test]
    fn r8_8_a_dead_attackers_shot_still_poisons_in_its_name() {
        let mut state = scene(3, vec![unit(FOE, UnitKind::Sentinel, point(600, 500))]);
        state.units[0].alive = false;
        state.units[0].hp = Fx::ZERO;
        state.projectiles.push(shot_at_600(1, true, false));
        run(&mut state);
        assert_eq!(poison(&state, FOE), (1, 120, GUN));
    }

    #[test]
    fn r8_8_splash_applies_neither_and_makes_no_roll() {
        // No kind's shot both splashes and poisons; the rule still says the
        // splash of one that did would apply nothing. Every value of seed 3
        // used here would pass: 863,211 for poison; the second, 10,870,252,
        // fails the burn roll of the unit hit.
        let mut state = scene(
            3,
            vec![
                unit(FOE, UnitKind::Sentinel, point(600, 500)),
                unit(FOE + 1, UnitKind::Sentinel, point(600, 550)),
                unit(FOE + 2, UnitKind::Sentinel, point(600, 450)),
            ],
        );
        let mut shell = shot_at_600(1, true, true);
        shell.kind = ProjectileKind::Rocket;
        shell.splash_radius = whole(100);
        shell.damage = whole(100);
        state.projectiles.push(shell);

        run(&mut state);

        // All three took the damage (100 less armour 60).
        for id in [FOE, FOE + 1, FOE + 2] {
            assert_eq!(of(&state, id).hp, whole(2_160));
        }
        assert_eq!(poison(&state, FOE), (1, 120, GUN));
        for id in [FOE + 1, FOE + 2] {
            assert_eq!(poison(&state, id), (0, 0, 0));
            assert_eq!(burn(&state, id), (0, 0));
        }
        // Two rolls, both for the unit that was hit.
        assert_eq!(state.rng, rng_after(3, 2));
    }

    #[test]
    fn r8_8_a_burst_at_the_end_of_the_flight_applies_neither_and_makes_no_roll() {
        let mut state = scene(3, vec![unit(FOE, UnitKind::Sentinel, point(600, 560))]);
        let mut shell = shot_at_600(1, true, true);
        shell.kind = ProjectileKind::Rocket;
        shell.splash_radius = whole(100);
        shell.damage = whole(100);
        // It flies 10 and its flight is over, short of every hit disc.
        shell.travel_left = whole(10);
        state.projectiles.push(shell);

        run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(2_160));
        assert_eq!(poison(&state, FOE), (0, 0, 0));
        assert_eq!(burn(&state, FOE), (0, 0));
        assert_eq!(state.rng, Rng::from_seed(3));
    }
}
