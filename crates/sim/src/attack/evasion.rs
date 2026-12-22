//! The Scout's dodge: Evasion, Elusive's stacks and its shroud (SPECS.md
//! rules R21.7 and R21.8).

use super::interception::roll_of;
use crate::data::{Tech, UnitKind, rule_constants};
use crate::num::{ProjectileId, UnitId};
use crate::state::{BattleEvent, BattleState, TickFrame};

/// What is aimed at a unit that may dodge it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Aimed {
    /// A projectile that would hit it directly (R8.8 step 3).
    Projectile(ProjectileId),
    /// An instant shot that would hit it (R8.11 sub-step 4).
    InstantShot,
    /// A melee blow aimed at it (R8.11 sub-step 3), which only Elusive
    /// dodges.
    MeleeBlow,
}

/// R21.7: the unit at `index` makes an attack: a Scout whose owner has
/// Elusive and that is not shrouded gains a stack, and the seventh turns
/// them all into its shroud.
pub(super) fn gain_elusive(state: &mut BattleState, index: usize) {
    let unit = &state.units[index];
    if unit.kind != UnitKind::Scout || unit.shrouded || !state.unit_has_tech(unit, Tech::Elusive) {
        return;
    }
    let unit = &mut state.units[index];
    unit.elusive += 1;
    if unit.elusive >= rule_constants().elusive_stacks_to_shroud {
        unit.shrouded = true;
        unit.elusive = 0;
    }
}

/// R21.8: whether the unit `target` dodges what is `aimed` at it, with its
/// `Dodged` event when it does. Only a Scout can: a shrouded one always
/// does, which uses its shroud up, and draws nothing; any other makes one
/// roll of the points its owner's Evasion (against shots only) and its own
/// stacks of Elusive give together, and none when they give none. It is
/// asked of a unit whether alive or not: a projectile can still meet one that
/// died earlier in the tick.
pub(crate) fn dodges(
    state: &mut BattleState,
    frame: &mut TickFrame,
    target: UnitId,
    aimed: Aimed,
) -> bool {
    let Some(index) = state.unit_index(target) else {
        return false;
    };
    let unit = &state.units[index];
    if unit.kind != UnitKind::Scout {
        return false;
    }
    let dodged = if unit.shrouded {
        // Only Elusive gives the shroud, so it dodges a blow as well.
        state.units[index].shrouded = false;
        true
    } else {
        let constants = rule_constants();
        let mut points = 0;
        if aimed != Aimed::MeleeBlow && state.unit_has_tech(unit, Tech::Evasion) {
            points += constants.evasion_chance;
        }
        if state.unit_has_tech(unit, Tech::Elusive) {
            points += constants.elusive_chance_per_stack * unit.elusive;
        }
        points > 0 && state.rng.chance(roll_of(points))
    };
    if dodged {
        frame.events.push(BattleEvent::Dodged {
            unit: target,
            projectile: match aimed {
                Aimed::Projectile(id) => Some(id),
                Aimed::InstantShot | Aimed::MeleeBlow => None,
            },
        });
    }
    dodged
}

#[cfg(test)]
mod tests {
    use super::super::{make_attacks, make_counters};
    use super::*;
    use crate::num::{Fx, Rng};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, of, point, unit, whole};

    /// The Scout, of player 0.
    const SCOUT: u32 = 1;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    const SHOT: Aimed = Aimed::InstantShot;
    const BLOW: Aimed = Aimed::MeleeBlow;

    /// A Scout of player 0 whose owner has `techs` and that has `stacks` of
    /// Elusive, and a unit of player 1 of kind `foe`, 40 from it.
    fn scene(techs: &[Tech], stacks: u8, foe: UnitKind) -> BattleState {
        let mut scout = unit(SCOUT, UnitKind::Scout, point(500, 500));
        scout.elusive = stacks;
        let foe = unit(FOE, foe, point(540, 500));
        let mut state = battle(Vec::new(), vec![scout, foe]);
        give_techs(&mut state, 0, UnitKind::Scout, techs);
        state
    }

    /// The generator seeded with `seed` after `drawn` values.
    fn rng_after(seed: u64, drawn: u32) -> Rng {
        let mut rng = Rng::from_seed(seed);
        for _ in 0..drawn {
            rng.next_u64();
        }
        rng
    }

    /// Whether the Scout of `state` dodges when the generator stands at the
    /// value after `drawn` values of `seed`, and how many values that drew:
    /// 0 or 1.
    fn asked(state: &mut BattleState, aimed: Aimed, seed: u64, drawn: u32) -> (bool, u32) {
        state.rng = rng_after(seed, drawn);
        let mut frame = frame_of(state);
        let dodged = dodges(state, &mut frame, UnitId(SCOUT), aimed);
        assert_eq!(frame.events.len(), usize::from(dodged));
        let used = (0..=1)
            .find(|&more| state.rng == rng_after(seed, drawn + more))
            .expect("at most one value is drawn");
        (dodged, used)
    }

    /// Step 6 with every cooldown at 0; a unit without a target does not
    /// attack.
    fn step_6(state: &mut BattleState) -> TickFrame {
        for unit in &mut state.units {
            unit.cooldown = Fx::ZERO;
        }
        let mut frame = frame_of(state);
        make_attacks(state, &mut frame);
        frame
    }

    // ---- R21.7: stacks ----

    #[test]
    fn r21_7_six_attacks_give_a_stack_each_and_the_seventh_the_shroud() {
        let mut state = scene(&[Tech::Elusive], 0, UnitKind::Sentinel);
        state.units[0].target = UnitId(FOE);
        let mut seen = Vec::new();
        for _ in 0..9 {
            step_6(&mut state);
            seen.push((of(&state, SCOUT).elusive, of(&state, SCOUT).shrouded));
        }
        assert_eq!(
            seen,
            [
                (1, false),
                (2, false),
                (3, false),
                (4, false),
                (5, false),
                (6, false),
                (0, true),
                // No stack while shrouded.
                (0, true),
                (0, true),
            ]
        );

        // The next blow uses the shroud up, and the stacks start again.
        assert_eq!(asked(&mut state, BLOW, 1, 0), (true, 0));
        assert_eq!(of(&state, SCOUT).elusive, 0);
        assert!(!of(&state, SCOUT).shrouded);
        step_6(&mut state);
        assert_eq!(of(&state, SCOUT).elusive, 1);
    }

    #[test]
    fn r21_7_only_a_scout_whose_owner_has_elusive_gains_stacks() {
        let mut without = scene(&[Tech::Evasion], 0, UnitKind::Sentinel);
        without.units[0].target = UnitId(FOE);
        step_6(&mut without);
        assert_eq!(of(&without, SCOUT).elusive, 0);

        // Its owner having the tech does nothing for another kind.
        let mut striker = scene(&[Tech::Elusive], 0, UnitKind::Sentinel);
        striker.units[0] = unit(SCOUT, UnitKind::Striker, point(500, 500));
        striker.units[0].target = UnitId(FOE);
        step_6(&mut striker);
        assert!(of(&striker, SCOUT).cooldown > Fx::ZERO, "it attacked");
        assert_eq!(of(&striker, SCOUT).elusive, 0);
    }

    // ---- R21.8: the dodge ----

    #[test]
    fn r21_8_the_rolls_are_the_points_as_parts_of_two_to_the_24th_to_the_nearest() {
        // 16,777,216 x 2 / 100 = 335,544.32, and so on, by hand.
        let elusive = [2, 4, 6, 8, 10, 12].map(roll_of);
        assert_eq!(
            elusive,
            [335_544, 671_089, 1_006_633, 1_342_177, 1_677_722, 2_013_266]
        );
        assert_eq!(roll_of(25), 4_194_304);
        let with_evasion = [27, 29, 31, 33, 35, 37].map(roll_of);
        assert_eq!(
            with_evasion,
            [
                4_529_848, 4_865_393, 5_200_937, 5_536_481, 5_872_026, 6_207_570
            ]
        );
    }

    #[test]
    fn r21_8_each_stack_adds_two_points_for_shots_and_blows() {
        // The third value of seed 1 is 1,680,253: just above 10% (1,677,722)
        // and below 12% (2,013,266).
        for aimed in [SHOT, BLOW, Aimed::Projectile(ProjectileId(7))] {
            for stacks in 1..=5 {
                let mut state = scene(&[Tech::Elusive], stacks, UnitKind::Sentinel);
                assert_eq!(asked(&mut state, aimed, 1, 2), (false, 1), "{stacks}");
            }
            let mut state = scene(&[Tech::Elusive], 6, UnitKind::Sentinel);
            assert_eq!(asked(&mut state, aimed, 1, 2), (true, 1));
            // A dodge by a roll leaves the stacks.
            assert_eq!(of(&state, SCOUT).elusive, 6);
        }
    }

    #[test]
    fn r21_8_evasions_25_points_add_for_a_shot_and_not_for_a_blow() {
        // The fourth value of seed 2 is 4,927,973: above 29% (4,865,393) and
        // below 31% (5,200,937).
        let both = [Tech::Evasion, Tech::Elusive];
        for (stacks, dodged) in [(0, false), (1, false), (2, false), (3, true), (6, true)] {
            let mut state = scene(&both, stacks, UnitKind::Sentinel);
            assert_eq!(asked(&mut state, SHOT, 2, 3), (dodged, 1), "{stacks}");
        }
        // The third value of seed 1, 1,680,253, is below 25% and above 10%.
        let mut state = scene(&both, 5, UnitKind::Sentinel);
        assert_eq!(asked(&mut state, SHOT, 1, 2), (true, 1));
        assert_eq!(asked(&mut state, BLOW, 1, 2), (false, 1));
    }

    #[test]
    fn r21_8_no_points_draw_no_value() {
        // Elusive with no stack; Evasion against a blow; no tech at all.
        let mut fresh = scene(&[Tech::Elusive], 0, UnitKind::Sentinel);
        assert_eq!(asked(&mut fresh, SHOT, 1, 2), (false, 0));
        assert_eq!(asked(&mut fresh, BLOW, 1, 2), (false, 0));
        let mut evasion = scene(&[Tech::Evasion], 0, UnitKind::Sentinel);
        assert_eq!(asked(&mut evasion, BLOW, 1, 2), (false, 0));
        let mut plain = scene(&[], 0, UnitKind::Sentinel);
        assert_eq!(asked(&mut plain, SHOT, 1, 2), (false, 0));
    }

    #[test]
    fn r21_8_a_shroud_dodges_without_a_roll_and_once() {
        for aimed in [SHOT, BLOW] {
            let mut state = scene(&[Tech::Evasion, Tech::Elusive], 0, UnitKind::Sentinel);
            state.units[0].shrouded = true;
            assert_eq!(asked(&mut state, aimed, 1, 0), (true, 0));
            assert!(!of(&state, SCOUT).shrouded);
        }
        // The next blow finds neither shroud nor stacks.
        let mut state = scene(&[Tech::Elusive], 0, UnitKind::Sentinel);
        state.units[0].shrouded = true;
        assert_eq!(asked(&mut state, BLOW, 1, 2), (true, 0));
        assert_eq!(asked(&mut state, BLOW, 1, 2), (false, 0));
    }

    #[test]
    fn r21_8_the_event_names_the_projectile_and_none_for_a_blow() {
        for (aimed, projectile) in [
            (Aimed::Projectile(ProjectileId(7)), Some(ProjectileId(7))),
            (SHOT, None),
            (BLOW, None),
        ] {
            let mut state = scene(&[Tech::Elusive], 0, UnitKind::Sentinel);
            state.units[0].shrouded = true;
            let mut frame = frame_of(&state);
            assert!(dodges(&mut state, &mut frame, UnitId(SCOUT), aimed));
            let unit = UnitId(SCOUT);
            assert_eq!(frame.events, [BattleEvent::Dodged { unit, projectile }]);
        }
    }

    /// A shrouded Scout of player 0 with a Chaff of its own beside it, and a
    /// Berserker of player 1 at half HP with the Splash and Lifesteal techs
    /// that is about to strike the Scout.
    fn berserker_at_a_scout(shrouded: bool) -> BattleState {
        let mut scout = unit(SCOUT, UnitKind::Scout, point(500, 500));
        scout.shrouded = shrouded;
        // Its own cooldown keeps it out of the list of attackers.
        scout.cooldown = whole(20);
        let beside = unit(2, UnitKind::Chaff, point(500, 505));
        let mut berserker = unit(FOE, UnitKind::Berserker, point(520, 500));
        berserker.hp = whole(300);
        berserker.target = UnitId(SCOUT);
        let mut state = battle(Vec::new(), vec![scout, beside, berserker]);
        give_techs(&mut state, 0, UnitKind::Scout, &[Tech::Elusive]);
        let techs = [Tech::SplashBoost, Tech::Lifesteal];
        give_techs(&mut state, 1, UnitKind::Berserker, &techs);
        state
    }

    #[test]
    fn r21_8_a_dodged_blow_does_no_damage_no_splash_and_no_lifesteal() {
        let mut state = berserker_at_a_scout(true);
        let before = state.clone();
        let mut frame = frame_of(&state);
        make_attacks(&mut state, &mut frame);

        assert_eq!(of(&state, SCOUT).hp, of(&before, SCOUT).hp);
        assert_eq!(of(&state, 2).hp, of(&before, 2).hp);
        assert_eq!(of(&state, FOE).hp, whole(300));
        // The attack was made: its cooldown is spent.
        assert!(of(&state, FOE).cooldown > Fx::ZERO);
        assert_eq!(
            frame.events,
            [
                BattleEvent::Attacked {
                    attacker: UnitId(FOE),
                    target: UnitId(SCOUT),
                },
                BattleEvent::Dodged {
                    unit: UnitId(SCOUT),
                    projectile: None,
                },
            ]
        );
        assert_eq!(state.rng, before.rng);

        // The same blow on a Scout with nothing to dodge with does all
        // three.
        let mut hit = berserker_at_a_scout(false);
        let mut frame = frame_of(&hit);
        make_attacks(&mut hit, &mut frame);
        assert!(of(&hit, SCOUT).hp < of(&before, SCOUT).hp);
        assert!(of(&hit, 2).hp < of(&before, 2).hp);
        assert!(of(&hit, FOE).hp > whole(300));
    }

    #[test]
    fn r21_8_a_scout_can_dodge_a_counterattack() {
        // The third value of seed 1 is 1,680,253, below Retribution's
        // 5,033,165, so the counter is made.
        for (shrouded, stacks, drawn) in [(true, 0, 3), (false, 6, 4)] {
            let mut state = berserker_at_a_scout(shrouded);
            state.units[0].elusive = stacks;
            state.rng = rng_after(1, 2);
            let mut frame = frame_of(&state);
            frame.counters.push((UnitId(FOE), UnitId(SCOUT)));
            make_counters(&mut state, &mut frame);

            let countered = BattleEvent::Attacked {
                attacker: UnitId(FOE),
                target: UnitId(SCOUT),
            };
            assert_eq!(frame.events[0], countered);
            // The shroud draws nothing more; six stacks roll once.
            assert_eq!(state.rng, rng_after(1, drawn));
            if shrouded {
                let dodged = BattleEvent::Dodged {
                    unit: UnitId(SCOUT),
                    projectile: None,
                };
                assert_eq!(frame.events, [countered, dodged]);
                assert_eq!(of(&state, SCOUT).hp, whole(340));
                assert!(!of(&state, SCOUT).shrouded);
            }
        }
    }

    #[test]
    fn r21_8_a_melee_splash_beside_a_shrouded_scout_is_not_dodged() {
        let mut state = berserker_at_a_scout(true);
        state.units[2].target = UnitId(2);
        let mut frame = frame_of(&state);
        make_attacks(&mut state, &mut frame);
        assert!(of(&state, SCOUT).hp < whole(340));
        assert!(of(&state, SCOUT).shrouded, "the shroud waits for a hit");
    }
}
