//! The instant shot (SPECS.md rule R8.11, sub-step 4, "Instant shot").

use super::{Aimed, Blow, Reached, deal_damage, dodges, give_variant_status};
use crate::data::Tech;
use crate::num::Fx;
use crate::projectile::{absorb, nearest_barrier_touched};
use crate::state::{BattleEvent, BattleState, TickFrame, Unit};

/// R8.11, sub-step 4, for an attacker whose projectile is "instant": no
/// projectile is created. Along the segment from `shooter` to its living
/// `target`, the nearest enemy barrier absorbs the shot; else a Scout
/// may dodge it (R21.8); else the target takes `damage` (x of R8.11), without
/// armour if the shooter's owner has Armour Pierce for its kind. Units in
/// between are not touched, and no wall is tested: the attack needed line of
/// sight. A `Shot` event comes first, ending at the target or at the centre
/// of the unit whose barrier absorbed it.
pub(crate) fn shoot_instantly(
    state: &mut BattleState,
    frame: &mut TickFrame,
    shooter: &Unit,
    target: &Unit,
    damage: Fx,
) {
    let (from, to) = (shooter.pos, target.pos);

    // 1. Barrier, the target's own included. Few units have one, and a
    // shot is rare, so every unit is looked at.
    let barrier = nearest_barrier_touched(state, shooter.team, from, to, 0..state.units.len());
    if let Some((index, at)) = barrier {
        frame.events.push(BattleEvent::Shot {
            attacker: shooter.id,
            end: state.units[index].pos,
        });
        absorb(state, frame, shooter.id, damage, index, at);
        return;
    }
    frame.events.push(BattleEvent::Shot {
        attacker: shooter.id,
        end: to,
    });

    // 2. The Scout's dodge.
    if dodges(state, frame, target.id, Aimed::InstantShot) {
        return;
    }

    // 3. Hit.
    let ignores_armour = state.unit_has_tech(shooter, Tech::ArmourPierce);
    let blow = Blow::strike(target.id, shooter.id, damage, ignores_armour);
    deal_damage(state, frame, blow);
    give_variant_status(state, shooter.id, target.id, Reached::ByHit);
}

#[cfg(test)]
mod tests {
    use super::super::damage::testing::unit_aiming;
    use super::super::make_attacks;
    use crate::data::{Tech, UnitKind};
    use crate::num::{Fx, Rng, Slot, TeamId, UnitId, Vec2};
    use crate::state::{BattleEvent, BattleState, TickFrame, Unit};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, of, point, raw_of, unit, whole};

    /// The Sniper of player 0.
    const SNIPER: u32 = 2;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        make_attacks(state, &mut frame);
        frame
    }

    /// A Sniper of player 0 at (500, 500) aiming at a unit of player 1 of
    /// `kind` 300 to its right, at (800, 500), plus `more` units.
    fn sniper_at(kind: UnitKind, more: Vec<Unit>) -> BattleState {
        let mut units = vec![
            unit_aiming(SNIPER, UnitKind::Sniper, point(500, 500), FOE),
            unit(FOE, kind, point(800, 500)),
        ];
        units.extend(more);
        units.sort_by_key(|unit| unit.id);
        battle(Vec::new(), units)
    }

    /// A unit with the barrier its kind starts with (a Shield's: 3,500).
    fn with_barrier(id: u32, kind: UnitKind, pos: Vec2) -> Unit {
        let mut shielding = unit(id, kind, pos);
        shielding.barrier_hp = crate::state::effective_stats(kind, &[]).barrier_hp;
        shielding
    }

    fn shot(end: Vec2) -> BattleEvent {
        BattleEvent::Shot {
            attacker: UnitId(SNIPER),
            end,
        }
    }

    fn attacked() -> BattleEvent {
        BattleEvent::Attacked {
            attacker: UnitId(SNIPER),
            target: UnitId(FOE),
        }
    }

    #[test]
    fn example_20_an_instant_shot_lands_in_the_same_tick_and_creates_no_projectile() {
        // A Sentinel (armour 60) takes 800 - 60.
        let mut state = sniper_at(UnitKind::Sentinel, Vec::new());

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(2_200 - 740));
        assert_eq!(of(&state, SNIPER).damage_dealt, raw_of(740));
        assert!(state.projectiles.is_empty());
        assert_eq!(state.next_projectile_id, 1);
        // The cooldown is spent: 0.15 attacks per second.
        assert_eq!(of(&state, SNIPER).cooldown, Fx::from_raw(13_107_733));
        assert_eq!(
            frame.events,
            vec![
                attacked(),
                shot(point(800, 500)),
                BattleEvent::Hit {
                    victim: UnitId(FOE),
                    attacker: UnitId(SNIPER),
                    removed: whole(740),
                    pos: point(800, 500),
                },
            ]
        );
    }

    #[test]
    fn r8_11_an_instant_shot_ignores_armour_with_armour_pierce() {
        let mut state = sniper_at(UnitKind::Sentinel, Vec::new());
        give_techs(&mut state, 0, UnitKind::Sniper, &[Tech::ArmourPierce]);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(2_200 - 800));

        // Armour Pierce bought for the Striker does not count.
        let mut other_kind = sniper_at(UnitKind::Sentinel, Vec::new());
        give_techs(&mut other_kind, 0, UnitKind::Striker, &[Tech::ArmourPierce]);
        run(&mut other_kind);
        assert_eq!(of(&other_kind, FOE).hp, whole(2_200 - 740));
    }

    #[test]
    fn r8_11_units_between_the_sniper_and_its_target_are_not_touched() {
        let mut state = sniper_at(
            UnitKind::Sentinel,
            vec![unit(FOE + 1, UnitKind::Chaff, point(650, 500))],
        );

        run(&mut state);

        assert_eq!(of(&state, FOE + 1).hp, whole(110));
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 740));
    }

    #[test]
    fn example_20_a_barrier_on_the_way_absorbs_the_shot() {
        // A Shield of the Sentinel's owner stands between them: its barrier
        // (radius 80) takes all 800, armour aside, and the Sentinel nothing.
        let mut state = sniper_at(
            UnitKind::Sentinel,
            vec![with_barrier(FOE + 1, UnitKind::Shield, point(650, 520))],
        );

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(2_200));
        let shield = of(&state, FOE + 1);
        assert_eq!(shield.barrier_hp, whole(2_700));
        assert_eq!(shield.hp, whole(1_300));
        assert_eq!(shield.damage_soaked, raw_of(800));
        assert_eq!(of(&state, SNIPER).damage_dealt, 0);
        assert!(state.projectiles.is_empty());
        // The line ends at the Shield's centre; the barrier is hit at the
        // point of the segment nearest to it.
        assert_eq!(
            frame.events,
            vec![
                attacked(),
                shot(point(650, 520)),
                BattleEvent::BarrierHit {
                    unit: UnitId(FOE + 1),
                    absorbed: whole(800),
                    pos: point(650, 500),
                },
            ]
        );
    }

    #[test]
    fn r8_11_the_targets_own_barrier_absorbs_the_shot() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(SNIPER, UnitKind::Sniper, point(500, 500), FOE),
                with_barrier(FOE, UnitKind::Shield, point(800, 500)),
            ],
        );

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(1_300));
        assert_eq!(of(&state, FOE).barrier_hp, whole(2_700));
        assert_eq!(frame.events[1], shot(point(800, 500)));
        // The segment ends at the Shield's centre, so that is its point
        // nearest to it.
        assert_eq!(
            frame.events[2],
            BattleEvent::BarrierHit {
                unit: UnitId(FOE),
                absorbed: whole(800),
                pos: point(800, 500),
            }
        );
    }

    #[test]
    fn r8_11_of_two_barriers_on_the_way_the_one_whose_unit_is_nearest_to_the_sniper_absorbs() {
        let mut state = sniper_at(
            UnitKind::Sentinel,
            vec![
                with_barrier(FOE + 1, UnitKind::Shield, point(700, 500)),
                with_barrier(FOE + 2, UnitKind::Shield, point(620, 540)),
            ],
        );

        run(&mut state);

        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(3_500));
        assert_eq!(of(&state, FOE + 2).barrier_hp, whole(2_700));
    }

    #[test]
    fn r8_11_a_barrier_that_the_segment_does_not_touch_or_that_is_not_an_enemys_absorbs_nothing() {
        let mut state = sniper_at(
            UnitKind::Sentinel,
            vec![
                // Its own side's Shield right on the line.
                with_barrier(3, UnitKind::Shield, point(600, 500)),
                // An enemy Shield whose disc stops a raw unit short of the
                // line: 80 from it and more.
                with_barrier(FOE + 1, UnitKind::Shield, point(650, 581)),
            ],
        );

        run(&mut state);

        assert_eq!(of(&state, 3).barrier_hp, whole(3_500));
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(3_500));
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 740));
    }

    #[test]
    fn r8_9_reflective_barrier_returns_3_20_of_an_instant_shot_ignoring_armour() {
        let mut state = sniper_at(
            UnitKind::Sentinel,
            vec![with_barrier(FOE + 1, UnitKind::Shield, point(650, 500))],
        );
        give_techs(&mut state, 1, UnitKind::Shield, &[Tech::ReflectiveBarrier]);

        run(&mut state);

        // 800 x 3/20 = 120.
        assert_eq!(of(&state, SNIPER).hp, whole(650 - 120));
        assert_eq!(of(&state, FOE + 1).damage_dealt, raw_of(120));
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(2_700));
    }

    #[test]
    fn r8_11_an_evading_scout_can_dodge_an_instant_shot() {
        // The third value of seed 1 is a dodge (example 12): draw two first.
        let mut state = sniper_at(UnitKind::Scout, Vec::new());
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Evasion]);
        state.rng.next_u64();
        state.rng.next_u64();

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(340));
        assert_eq!(
            frame.events,
            vec![
                attacked(),
                shot(point(800, 500)),
                BattleEvent::Dodged {
                    unit: UnitId(FOE),
                    projectile: None,
                },
            ]
        );

        // The first value is a hit: the roll is made, and the Scout dies.
        let mut hit = sniper_at(UnitKind::Scout, Vec::new());
        give_techs(&mut hit, 1, UnitKind::Scout, &[Tech::Evasion]);
        run(&mut hit);
        assert!(!of(&hit, FOE).alive);
        let mut once = Rng::from_seed(1);
        once.next_u64();
        assert_eq!(hit.rng, once);

        // Without Evasion nothing is drawn.
        let mut plain = sniper_at(UnitKind::Scout, Vec::new());
        run(&mut plain);
        assert!(!of(&plain, FOE).alive);
        assert_eq!(plain.rng, Rng::from_seed(1));
    }

    #[test]
    fn r8_11_a_barrier_comes_before_evasion() {
        // An evading Scout behind a barrier: the barrier absorbs the shot
        // and no value is drawn.
        let mut state = sniper_at(
            UnitKind::Scout,
            vec![with_barrier(FOE + 1, UnitKind::Shield, point(650, 500))],
        );
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Evasion]);
        state.units[1].shrouded = true;

        run(&mut state);

        assert_eq!(state.rng, Rng::from_seed(1));
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(2_700));
        assert_eq!(of(&state, FOE).hp, whole(340));
        assert!(of(&state, FOE).shrouded, "the shroud waits for a hit");
    }

    #[test]
    fn r21_8_a_shrouded_scout_dodges_an_instant_shot_without_a_roll() {
        let mut state = sniper_at(UnitKind::Scout, Vec::new());
        give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Elusive]);
        state.units[1].shrouded = true;

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(340));
        assert!(!of(&state, FOE).shrouded);
        assert_eq!(state.rng, Rng::from_seed(1));
    }

    #[test]
    fn r8_11_an_instant_shot_at_a_target_that_died_earlier_in_the_step_does_nothing_more() {
        // A Chaff of player 0 with the lower ID kills the target first.
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(780, 500), FOE),
                unit_aiming(SNIPER, UnitKind::Sniper, point(500, 500), FOE),
                with_barrier(FOE, UnitKind::Striker, point(800, 500)),
                with_barrier(FOE + 1, UnitKind::Shield, point(650, 500)),
            ],
        );
        state.units[2].hp = whole(10);

        let frame = run(&mut state);

        assert!(!of(&state, FOE).alive);
        // The Sniper attacked and spent its cooldown, but drew no line and
        // the barrier on the way lost nothing.
        assert_eq!(of(&state, SNIPER).cooldown, Fx::from_raw(13_107_733));
        assert!(frame.events.contains(&attacked()));
        assert!(
            !frame
                .events
                .iter()
                .any(|event| matches!(event, BattleEvent::Shot { .. }))
        );
        assert_eq!(of(&state, FOE + 1).barrier_hp, whole(3_500));
        assert_eq!(of(&state, SNIPER).damage_dealt, 0);
    }

    #[test]
    fn r8_11_a_sniper_killed_earlier_in_the_step_still_shoots() {
        // An enemy Chaff with ID 1, lower than the Sniper's, kills the
        // Sniper first; the Sniper is in the list, and its shot lands,
        // credited to it.
        let mut killer = unit_aiming(1, UnitKind::Chaff, point(510, 500), SNIPER);
        killer.owner = Slot(1);
        killer.team = TeamId(1);
        let mut sniper = unit_aiming(SNIPER, UnitKind::Sniper, point(500, 500), FOE);
        sniper.hp = whole(10);
        let mut state = battle(
            Vec::new(),
            vec![
                killer,
                sniper,
                unit(FOE, UnitKind::Sentinel, point(800, 500)),
            ],
        );

        run(&mut state);

        assert!(!of(&state, SNIPER).alive);
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 740));
        assert_eq!(of(&state, SNIPER).damage_dealt, raw_of(740));
    }
}
