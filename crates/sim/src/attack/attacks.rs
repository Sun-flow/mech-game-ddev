//! Tick step 6: attacks (SPECS.md rule R8.11).

use super::evasion::gain_elusive;
use super::variants::count_blow;
use super::{
    Aimed, Area, Blow, Reached, create_projectile, deal_damage, dodges, give_variant_status,
    hit_enemies_around, make_counters, pay_cooldown, shoot_instantly,
};
use crate::data::{Card, Tech, UnitKind, rule_constants};
use crate::field::has_line_of_sight;
use crate::ground::{launch_canisters, units_to_pick_from};
use crate::num::{Fx, UnitId, closer_than, within};
use crate::state::{BattleEvent, BattleState, TickFrame, Unit};

/// One entry of the attacker list of step 6.
#[derive(Clone, Copy)]
struct Attacker {
    /// The unit's place in `state.units`; no unit is added during step 6.
    index: usize,
    /// Whether sub-step 1 applies. It does not for a Dual Weapon Interceptor
    /// whose interception in step 5 already spent the cooldown.
    pays_cooldown: bool,
    /// For a Seeder, its list C of R17.17: where it starts and ends in the
    /// list of picks that is made with the attackers. Empty for every other
    /// kind.
    picks: (usize, usize),
}

/// Step 6, attacks: the list of attackers is fixed first, then each attacks:
/// melee damage lands now, ranged attacks create projectiles (R8.11). Then
/// the pending counters are made (R21.5).
pub(crate) fn make_attacks(state: &mut BattleState, frame: &mut TickFrame) {
    let mut nearby = Vec::new();
    let mut picks = Vec::new();
    let attackers = list_attackers(state, frame, &mut nearby, &mut picks);
    for attacker in attackers {
        if state.units[attacker.index].kind.launches_canisters() {
            launch(state, frame, attacker, &picks);
        } else {
            attack(state, frame, attacker, &mut nearby);
        }
    }
    make_counters(state, frame);
}

/// R8.11: the attackers of this tick, in ID order, fixed before the first
/// attack. `frame.intercepted` is step 5's note, in ascending ID order. A
/// frozen unit is not in the list (R17.20). A Seeder is in it when its
/// cooldown is 0 or below and its list C is not empty (R17.17); C is made
/// here, with the list, and appended to `picks`.
fn list_attackers(
    state: &BattleState,
    frame: &TickFrame,
    nearby: &mut Vec<usize>,
    picks: &mut Vec<usize>,
) -> Vec<Attacker> {
    let intercepted = &frame.intercepted;
    let mut attackers = Vec::new();
    for (index, unit) in state.units.iter().enumerate() {
        // A Summoner attacks nothing: it is never in the list (R21.12).
        if !unit.alive || unit.is_frozen() || unit.kind.summons() {
            continue;
        }
        if unit.kind.launches_canisters() {
            if unit.cooldown > Fx::ZERO {
                continue;
            }
            let from = picks.len();
            units_to_pick_from(state, &frame.grid, unit, nearby, picks);
            if picks.len() > from {
                attackers.push(Attacker {
                    index,
                    pays_cooldown: true,
                    picks: (from, picks.len()),
                });
            }
            continue;
        }
        let has_intercepted =
            unit.kind == UnitKind::Interceptor && intercepted.binary_search(&unit.id).is_ok();
        let pays_cooldown = if has_intercepted {
            // Only Dual Weapon lets it attack in the same tick, and then
            // whatever its cooldown.
            if !state.unit_has_tech(unit, Tech::DualWeapon) {
                continue;
            }
            false
        } else {
            if unit.cooldown > Fx::ZERO {
                continue;
            }
            true
        };
        if can_attack_its_target(state, unit) {
            attackers.push(Attacker {
                index,
                pays_cooldown,
                picks: (0, 0),
            });
        }
    }
    attackers
}

/// R8.11: whether `unit` has a living target at a distance from its minimum
/// range to its attack range, both included, and in its line of sight. An
/// intangible target is no living target (R21.1).
fn can_attack_its_target(state: &BattleState, unit: &Unit) -> bool {
    let Some(target) = state
        .unit(unit.target)
        .filter(|target| target.can_be_reached())
    else {
        return false;
    };
    !closer_than(unit.pos, target.pos, state.min_range_of(unit))
        && within(unit.pos, target.pos, state.attack_range_of(unit))
        && has_line_of_sight(&state.walls, unit.pos, target.pos)
}

/// R17.17: the launch of a Seeder of the list, alive or not: sub-step 1 of
/// R8.11, then its canisters. Sub-steps 2 to 4 do not apply to it.
fn launch(state: &mut BattleState, frame: &mut TickFrame, attacker: Attacker, picks: &[usize]) {
    let index = attacker.index;
    pay_cooldown(state, index);
    let (from, to) = attacker.picks;
    launch_canisters(state, frame, index, &picks[from..to]);
}

/// R8.11, sub-steps 1 to 4, for one attacker of the list, alive or not; but
/// a Berserker that has fallen since the list was made makes no attack, and
/// its cooldown is not spent (R21.6).
fn attack(
    state: &mut BattleState,
    frame: &mut TickFrame,
    attacker: Attacker,
    nearby: &mut Vec<usize>,
) {
    let index = attacker.index;
    if state.units[index].is_reviving() {
        return;
    }
    // 1. The cooldown, at the rate the unit has now.
    if attacker.pays_cooldown {
        pay_cooldown(state, index);
    }
    count_blow(state, index);
    gain_elusive(state, index);
    // 2. The damage.
    let damage = attack_damage(state, frame, index, nearby);

    let unit = state.units[index].clone();
    frame.events.push(BattleEvent::Attacked {
        attacker: unit.id,
        target: unit.target,
    });
    // The target was alive when the list was made, so it is in the list.
    let Some(target) = state.unit(unit.target).cloned() else {
        return;
    };
    if state.projectile_of(&unit).is_none() {
        // 3. If the target died earlier in this step, or became intangible
        // (R21.1), nothing further happens.
        if target.can_be_reached() {
            melee_attack(state, frame, index, &target, damage, Blow::strike, nearby);
        }
    } else if unit.kind.shoots_instantly() {
        // 4. An instant shot: if the target died earlier in this step, or
        // became intangible, nothing further happens either.
        if target.can_be_reached() {
            shoot_instantly(state, frame, &unit, &target, damage);
        }
    } else {
        // 4. Aimed at the target's position as it is now, also if the target
        // died earlier in this step.
        create_projectile(state, frame, unit.id, target.pos, damage);
    }
}

/// R8.11, sub-step 2: the damage x of the attack of the unit at `index`: its
/// damage stat, raised by Overwhelm and by Bulk Up (R21.10), doubled by
/// Charge, then raised by the cards Opening Volley and Attrition Doctrine
/// (R20.21). This spends Charge and the unit's first attack.
fn attack_damage(
    state: &mut BattleState,
    frame: &TickFrame,
    index: usize,
    nearby: &mut Vec<usize>,
) -> Fx {
    let constants = rule_constants();
    let unit = state.units[index].clone();
    let mut damage = state.damage_of(&unit);

    if unit.kind == UnitKind::Chaff && state.unit_has_tech(&unit, Tech::Overwhelm) {
        frame
            .grid
            .units_within(state, unit.pos, constants.overwhelm_radius, nearby);
        let others = nearby
            .iter()
            .map(|&other| &state.units[other])
            .filter(|other| {
                other.id != unit.id && other.kind == UnitKind::Chaff && other.owner == unit.owner
            })
            .take(constants.overwhelm_max_counted as usize)
            .count();
        damage += constants.overwhelm_damage.ratio(others as i64, 1);
    }

    // R21.10: before Charge doubles it.
    if unit.is_bulked_up() {
        damage += constants.bulk_up_damage;
    }

    if unit.kind == UnitKind::Bruiser
        && state.unit_has_tech(&unit, Tech::Charge)
        && !unit.charge_used
        && !closer_than(unit.pos, unit.start_pos, constants.charge_distance)
    {
        damage = damage.scaled(constants.charge_damage);
        state.units[index].charge_used = true;
    }

    // R20.21: the cards come after every other change, Opening Volley first.
    if !unit.attacked {
        if state.holds_card(unit.owner, Card::OpeningVolley) {
            damage = damage.scaled(constants.opening_volley_damage);
        }
        state.units[index].attacked = true;
    }
    if state.tick >= constants.attrition_from_tick
        && state.holds_card(unit.owner, Card::AttritionDoctrine)
    {
        damage = damage.scaled(constants.attrition_damage);
    }
    damage
}

/// How a melee attack makes its blows: [`Blow::strike`] for an attack of
/// step 6, [`Blow::new`] for a counterattack, which does not strike (R21.5).
pub(super) type MakeBlow = fn(UnitId, UnitId, Fx, bool) -> Blow;

/// R8.11, sub-step 3: the melee attack of the unit at `index` on its living
/// target: a Scout with Elusive may dodge it all (R21.8); else the blow, the
/// splash around the target's position, what the unit's variant card gives
/// with them, and Lifesteal. An attack of step 6 and a counterattack (R21.5)
/// both come here.
pub(super) fn melee_attack(
    state: &mut BattleState,
    frame: &mut TickFrame,
    index: usize,
    target: &Unit,
    damage: Fx,
    make_blow: MakeBlow,
    nearby: &mut Vec<usize>,
) {
    if dodges(state, frame, target.id, Aimed::MeleeBlow) {
        return;
    }
    let unit = state.units[index].clone();
    let splash_radius = state.splash_radius_of(&unit);
    // Read before the blow, as every stat of the attacker is: the blow can
    // end spawns of a linked attacker's owner (R21.19).
    let lifesteals =
        unit.kind == UnitKind::Berserker && state.unit_has_tech(&unit, Tech::Lifesteal);
    let max_hp = if lifesteals {
        state.max_hp_of(&unit)
    } else {
        Fx::ZERO
    };
    // The blow on the target never ignores armour.
    let blow = make_blow(target.id, unit.id, damage, false);
    let mut removed = deal_damage(state, frame, blow);
    give_variant_status(state, unit.id, target.id, Reached::ByHit);

    if splash_radius > Fx::ZERO {
        let cleaves = unit.kind == UnitKind::Bruiser && state.unit_has_tech(&unit, Tech::Cleave);
        // The units around the target take 7/10 of the blow (A145).
        let splash_damage = damage.scaled(rule_constants().melee_splash);
        let area = Area {
            team: unit.team,
            centre: target.pos,
            radius: splash_radius,
        };
        let spared = Some(target.id);
        hit_enemies_around(
            state,
            frame,
            area,
            spared,
            nearby,
            |state, frame, victim| {
                let blow = make_blow(victim, unit.id, splash_damage, cleaves);
                removed += deal_damage(state, frame, blow);
                give_variant_status(state, unit.id, victim, Reached::BySplash);
            },
        );
    }

    if lifesteals && max_hp > Fx::ZERO {
        // Two R6.10 ratios in this order: x 3/10, then x the fraction of its
        // HP that was missing before the attack.
        let missing = i64::from((max_hp - unit.hp).max(Fx::ZERO).raw());
        let heal = removed
            .scaled(rule_constants().lifesteal)
            .ratio(missing, i64::from(max_hp.raw()));
        let healed = &mut state.units[index];
        if healed.alive {
            healed.hp = (healed.hp + heal).min(max_hp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::damage::testing::{rocket, unit_aiming};
    use super::super::{count_down_timers, intercept_rockets};
    use super::*;
    use crate::data::{ProjectileKind, Tech, UnitKind};
    use crate::num::{Fx, ProjectileId, Slot, TeamId, UnitId, Vec2};
    use crate::state::{BattleEvent, Death};
    use crate::testing::{
        SLOT_1, battle, frame_of, give_techs, of, point, raw_of, unit, wall, whole,
    };

    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        make_attacks(state, &mut frame);
        frame
    }

    /// Unit 1 of `kind` at (500, 500) aiming at a Striker of player 1 that
    /// stands `distance` to its right.
    fn pair(kind: UnitKind, distance: i32) -> BattleState {
        battle(
            Vec::new(),
            vec![
                unit_aiming(1, kind, point(500, 500), FOE),
                unit(FOE, UnitKind::Striker, point(500 + distance, 500)),
            ],
        )
    }

    /// The ticks, of the first `ticks`, in which unit 1 attacks when steps 4
    /// and 6 run each tick.
    fn attack_ticks(state: &mut BattleState, ticks: u32) -> Vec<u32> {
        let mut attacked_in = Vec::new();
        for tick in 0..ticks {
            let mut frame = frame_of(state);
            count_down_timers(state, &mut frame);
            make_attacks(state, &mut frame);
            let attacked = frame.events.iter().any(|event| {
                matches!(event, BattleEvent::Attacked { attacker, .. } if *attacker == UnitId(1))
            });
            if attacked {
                attacked_in.push(tick);
            }
        }
        attacked_in
    }

    // ---- Who attacks ----

    #[test]
    fn r8_11_a_melee_attack_lands_at_once() {
        // A Sentinel (85 damage, range 80) and a Striker (600 HP, no armour).
        let mut state = pair(UnitKind::Sentinel, 60);

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(515));
        assert_eq!(of(&state, 1).cooldown, Fx::from_raw(4_915_275));
        assert_eq!(of(&state, 1).damage_dealt, raw_of(85));
        assert!(state.projectiles.is_empty());
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Attacked {
                    attacker: UnitId(1),
                    target: UnitId(FOE),
                },
                BattleEvent::Hit {
                    victim: UnitId(FOE),
                    attacker: UnitId(1),
                    removed: whole(85),
                    pos: point(560, 500),
                },
                // A Sentinel's blow splashes (radius 12).
                BattleEvent::Splash {
                    pos: point(560, 500),
                    radius: whole(12),
                },
            ]
        );
    }

    #[test]
    fn r8_11_a_ranged_attack_creates_a_projectile_aimed_at_the_targets_position() {
        let mut state = pair(UnitKind::Striker, 160);

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(600));
        assert_eq!(of(&state, 1).cooldown, whole(48));
        assert_eq!(state.projectiles.len(), 1);
        let bullet = &state.projectiles[0];
        assert_eq!(bullet.id, ProjectileId(1));
        assert_eq!(bullet.attacker, UnitId(1));
        assert_eq!(bullet.pos, point(500, 500));
        assert_eq!(bullet.damage, whole(210));
        assert_eq!(bullet.travel_left, whole(176));
        assert_eq!(
            bullet.step,
            Vec2 {
                x: Fx::from_raw(436_906),
                y: Fx::ZERO
            }
        );
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Attacked {
                    attacker: UnitId(1),
                    target: UnitId(FOE),
                },
                BattleEvent::ProjectileCreated {
                    projectile: ProjectileId(1),
                    attacker: UnitId(1),
                    kind: ProjectileKind::Bullet,
                    pos: point(500, 500),
                },
            ]
        );
    }

    /// Whether unit 1 attacks in `state`; when it does not, nothing at all
    /// may change.
    fn attacks(mut state: BattleState) -> bool {
        let before = state.clone();
        let frame = run(&mut state);
        if frame.events.is_empty() {
            assert_eq!(state, before);
            false
        } else {
            true
        }
    }

    #[test]
    fn r8_11_a_unit_on_cooldown_does_not_attack() {
        let mut state = pair(UnitKind::Striker, 160);
        state.units[0].cooldown = Fx::from_raw(1);
        assert!(!attacks(state));

        let mut state = pair(UnitKind::Striker, 160);
        state.units[0].cooldown = Fx::from_raw(-1);
        assert!(attacks(state));
    }

    #[test]
    fn r8_11_a_unit_without_a_living_target_does_not_attack() {
        let mut no_target = pair(UnitKind::Striker, 160);
        no_target.units[0].target = UnitId::NONE;
        assert!(!attacks(no_target));

        let mut unknown_target = pair(UnitKind::Striker, 160);
        unknown_target.units[0].target = UnitId(99);
        assert!(!attacks(unknown_target));

        let mut dead_target = pair(UnitKind::Striker, 160);
        dead_target.units[1].alive = false;
        assert!(!attacks(dead_target));
    }

    #[test]
    fn r8_11_a_dead_unit_is_not_in_the_list() {
        let mut state = pair(UnitKind::Striker, 160);
        state.units[0].alive = false;
        assert!(!attacks(state));
    }

    #[test]
    fn r8_11_the_target_must_be_within_the_attack_range() {
        // A Striker's range is 160.
        assert!(attacks(pair(UnitKind::Striker, 160)));
        let mut beyond = pair(UnitKind::Striker, 160);
        beyond.units[1].pos.x += Fx::from_raw(1);
        assert!(!attacks(beyond));

        // The range is the effective one: Range adds 40.
        let mut boosted = pair(UnitKind::Striker, 200);
        assert!(!attacks(boosted.clone()));
        give_techs(&mut boosted, 0, UnitKind::Striker, &[Tech::RangeBoost]);
        assert!(attacks(boosted));
    }

    #[test]
    fn r8_11_the_target_must_not_be_closer_than_the_minimum_range() {
        // An Artillery's minimum range is 150 and its range 400.
        assert!(attacks(pair(UnitKind::Artillery, 150)));
        assert!(attacks(pair(UnitKind::Artillery, 400)));
        assert!(!attacks(pair(UnitKind::Artillery, 401)));
        let mut too_close = pair(UnitKind::Artillery, 150);
        too_close.units[1].pos.x -= Fx::from_raw(1);
        assert!(!attacks(too_close));

        // Stabilizer makes a Sniper's minimum range 75.
        let mut sniper = pair(UnitKind::Sniper, 80);
        assert!(!attacks(sniper.clone()));
        give_techs(&mut sniper, 0, UnitKind::Sniper, &[Tech::Stabilizer]);
        assert!(attacks(sniper));
    }

    #[test]
    fn r8_11_a_unit_that_cannot_see_its_target_keeps_its_cooldown_melee_included() {
        let blocking = || wall(point(530, 500), 5, 40);

        let mut ranged = pair(UnitKind::Striker, 160);
        ranged.walls.push(blocking());
        assert!(!attacks(ranged));

        let mut melee = pair(UnitKind::Sentinel, 60);
        melee.walls.push(blocking());
        assert!(!attacks(melee));

        // A wall beside the line does not matter.
        let mut clear = pair(UnitKind::Sentinel, 60);
        clear.walls.push(wall(point(530, 600), 5, 40));
        assert!(attacks(clear));
    }

    #[test]
    fn r8_11_an_interceptor_that_shot_down_a_rocket_this_tick_does_not_attack() {
        let mut state = pair(UnitKind::Interceptor, 200);
        let mut frame = frame_of(&state);
        // Step 5 noted it and spent its cooldown; even a cooldown of zero or
        // below would not let it attack.
        frame.intercepted.push(UnitId(1));
        let before = state.clone();

        make_attacks(&mut state, &mut frame);

        assert_eq!(state, before);
        assert!(frame.events.is_empty());
    }

    // ---- Timing ----

    #[test]
    fn example_2_the_attack_interval_carries_its_remainder() {
        // A Sentinel, 0.4 per second. Each blow removes 85 of the target's
        // 600 HP, so the target is given enough for six.
        let mut sentinel = pair(UnitKind::Sentinel, 60);
        sentinel.units[1].hp = whole(10_000);
        assert_eq!(
            attack_ticks(&mut sentinel, 400),
            vec![0, 76, 151, 226, 301, 376]
        );

        // A Dragoon, 0.275 per second.
        let mut dragoon = pair(UnitKind::Dragoon, 100);
        assert_eq!(
            attack_ticks(&mut dragoon, 560),
            vec![0, 110, 219, 328, 437, 546]
        );
        assert_eq!(dragoon.projectiles.len(), 6);
    }

    #[test]
    fn examples_3_to_5_the_interval_uses_the_rate_at_the_moment_of_the_attack() {
        // Example 3: a Berserker at 500 of 1,000 HP.
        let mut berserker = pair(UnitKind::Berserker, 40);
        berserker.units[0].hp = whole(500);
        run(&mut berserker);
        assert_eq!(of(&berserker, 1).cooldown, Fx::from_raw(1_497_965));

        // Example 4: a Ranger with Entrench that has held for 95 ticks.
        let mut ranger = pair(UnitKind::Ranger, 250);
        give_techs(&mut ranger, 0, UnitKind::Ranger, &[Tech::Entrench]);
        ranger.units[0].still_ticks = 95;
        run(&mut ranger);
        assert_eq!(of(&ranger, 1).cooldown, Fx::from_raw(3_855_100));

        // Example 5: a Chaff with 3 Expendable stacks.
        let mut chaff = pair(UnitKind::Chaff, 20);
        chaff.units[0].expendable_stacks = 3;
        chaff.units[0].expendable_ticks = 40;
        run(&mut chaff);
        assert_eq!(of(&chaff, 1).cooldown, Fx::from_raw(1_807_899));
    }

    #[test]
    fn r8_11_the_interval_is_added_to_what_is_left_of_the_cooldown() {
        let mut state = pair(UnitKind::Striker, 160);
        state.units[0].cooldown = Fx::from_raw(-40_000);

        run(&mut state);

        assert_eq!(of(&state, 1).cooldown, Fx::from_raw(48 * 65_536 - 40_000));
    }

    // ---- The list is fixed first ----

    #[test]
    fn r8_11_two_units_that_kill_each_other_both_land_their_blow() {
        // Two Berserkers (135 damage, armour 15) with 100 HP each.
        let mut first = unit_aiming(1, UnitKind::Berserker, point(500, 500), FOE);
        let mut second = unit_aiming(FOE, UnitKind::Berserker, point(540, 500), 1);
        first.hp = whole(100);
        second.hp = whole(100);
        let mut state = battle(Vec::new(), vec![first, second]);

        let frame = run(&mut state);

        assert!(!of(&state, 1).alive);
        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, 1).kills, 1);
        assert_eq!(of(&state, FOE).kills, 1);
        assert_eq!(
            frame.deaths,
            vec![
                Death {
                    victim: UnitId(FOE),
                    killer: UnitId(1),
                    fall: false,
                    max_hp: Fx::from_int(1000),
                },
                Death {
                    victim: UnitId(1),
                    killer: UnitId(FOE),
                    fall: false,
                    max_hp: Fx::from_int(1000),
                },
            ]
        );
        // The dead attacker's cooldown is spent too. At 0 HP its rage is
        // x 2.5: 30 ticks / (0.75 x 2.5) = 16.
        assert_eq!(of(&state, FOE).cooldown, whole(16));
    }

    #[test]
    fn r8_11_a_ranged_unit_killed_earlier_in_the_step_still_fires() {
        // The Berserker (ID 1) kills the Striker, which is in the list.
        let mut striker = unit_aiming(FOE, UnitKind::Striker, point(540, 500), 1);
        striker.hp = whole(50);
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Berserker, point(500, 500), FOE),
                striker,
            ],
        );

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(state.projectiles.len(), 1);
        assert_eq!(state.projectiles[0].attacker, UnitId(FOE));
        assert_eq!(state.projectiles[0].pos, point(540, 500));
        assert_eq!(of(&state, FOE).cooldown, whole(48));
    }

    #[test]
    fn r8_11_a_melee_attack_on_a_target_that_died_earlier_in_the_step_does_nothing_more() {
        // Two Chaff (30 damage) aim at a Striker with 10 HP.
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(500, 500), FOE),
                unit_aiming(2, UnitKind::Chaff, point(500, 510), FOE),
                unit(FOE, UnitKind::Striker, point(520, 505)),
            ],
        );
        state.units[2].hp = whole(10);

        let frame = run(&mut state);

        assert_eq!(of(&state, 1).kills, 1);
        assert_eq!(of(&state, 1).damage_dealt, raw_of(10));
        // The second Chaff's cooldown is spent, and nothing else happens.
        assert_eq!(of(&state, 2).cooldown, whole(40));
        assert_eq!(of(&state, 2).damage_dealt, 0);
        assert_eq!(of(&state, 2).kills, 0);
        assert_eq!(frame.deaths.len(), 1);
        let hits = frame
            .events
            .iter()
            .filter(|event| matches!(event, BattleEvent::Hit { .. }))
            .count();
        assert_eq!(hits, 1);
    }

    #[test]
    fn r8_11_a_melee_attack_on_a_dead_target_splashes_nobody() {
        // The Chaff kills the target; the Sentinel's blow (splash 12) then
        // does nothing, also not to the enemy standing beside the target.
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(500, 500), FOE),
                unit_aiming(2, UnitKind::Sentinel, point(480, 505), FOE),
                unit(FOE, UnitKind::Striker, point(520, 505)),
                unit(FOE + 1, UnitKind::Striker, point(530, 505)),
            ],
        );
        state.units[2].hp = whole(10);

        run(&mut state);

        assert_eq!(of(&state, FOE + 1).hp, whole(600));
        assert_eq!(of(&state, 2).damage_dealt, 0);
    }

    #[test]
    fn r8_11_a_ranged_attack_on_a_target_that_died_earlier_in_the_step_still_fires() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(500, 500), FOE),
                unit_aiming(2, UnitKind::Striker, point(400, 505), FOE),
                unit(FOE, UnitKind::Striker, point(520, 505)),
            ],
        );
        state.units[2].hp = whole(10);

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(state.projectiles.len(), 1);
        assert_eq!(state.projectiles[0].attacker, UnitId(2));
        assert_eq!(state.projectiles[0].travel_left, whole(132));
    }

    #[test]
    fn r8_11_attackers_act_in_id_order() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Striker, point(500, 500), FOE),
                unit_aiming(2, UnitKind::Striker, point(500, 520), FOE),
                unit_aiming(FOE, UnitKind::Striker, point(600, 500), 2),
            ],
        );

        let frame = run(&mut state);

        let order: Vec<u32> = frame
            .events
            .iter()
            .filter_map(|event| match event {
                BattleEvent::Attacked { attacker, .. } => Some(attacker.0),
                _ => None,
            })
            .collect();
        assert_eq!(order, vec![1, 2, FOE]);
        let shooters: Vec<u32> = state.projectiles.iter().map(|p| p.attacker.0).collect();
        assert_eq!(shooters, vec![1, 2, FOE]);
    }

    // ---- Melee splash and Cleave ----

    /// A Bruiser (160 damage, splash 15) of player 0 aiming at a Sentinel
    /// (armour 60), with units around the Sentinel. The units other than
    /// the target take 160 x 7/10 = 112 (A145).
    fn bruiser_scene() -> BattleState {
        battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Bruiser, point(500, 500), FOE),
                // An ally of the Bruiser beside the target.
                unit(2, UnitKind::Striker, point(560, 510)),
                unit(FOE, UnitKind::Sentinel, point(560, 500)),
                // A Dragoon (armour 35) 15 from the target: inside.
                unit(FOE + 1, UnitKind::Dragoon, point(575, 500)),
                // A Striker 16 from the target: outside.
                unit(FOE + 2, UnitKind::Striker, point(560, 484)),
                // A Chaff (110 HP) 15 from the target: inside.
                unit(FOE + 3, UnitKind::Chaff, point(560, 515)),
            ],
        )
    }

    #[test]
    fn r8_11_melee_splash_hits_the_attackers_other_enemies_around_the_target() {
        let mut state = bruiser_scene();

        let frame = run(&mut state);

        // The target once, with armour: 160 - 60.
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 100));
        assert_eq!(of(&state, FOE).damage_soaked, raw_of(100));
        // Splash at 7/10, with armour: 112 - 35.
        assert_eq!(of(&state, FOE + 1).hp, whole(900 - 77));
        assert_eq!(of(&state, FOE + 2).hp, whole(600));
        // 112 kills a Chaff of 110 HP.
        assert!(!of(&state, FOE + 3).alive);
        assert_eq!(of(&state, 2).hp, whole(600));
        assert_eq!(of(&state, 1).hp, whole(1_500));
        assert_eq!(of(&state, 1).damage_dealt, raw_of(100 + 77 + 110));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Attacked {
                    attacker: UnitId(1),
                    target: UnitId(FOE),
                },
                BattleEvent::Hit {
                    victim: UnitId(FOE),
                    attacker: UnitId(1),
                    removed: whole(100),
                    pos: point(560, 500),
                },
                BattleEvent::Splash {
                    pos: point(560, 500),
                    radius: whole(15),
                },
                BattleEvent::Hit {
                    victim: UnitId(FOE + 1),
                    attacker: UnitId(1),
                    removed: whole(77),
                    pos: point(575, 500),
                },
                BattleEvent::Hit {
                    victim: UnitId(FOE + 3),
                    attacker: UnitId(1),
                    removed: whole(110),
                    pos: point(560, 515),
                },
                BattleEvent::Died {
                    victim: UnitId(FOE + 3),
                    killer: UnitId(1),
                    pos: point(560, 515),
                },
            ]
        );
    }

    #[test]
    fn cleave_makes_the_splash_ignore_armour_but_not_the_blow_on_the_target() {
        let mut state = bruiser_scene();
        give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::Cleave]);

        run(&mut state);

        // The splash is still 7/10 of the blow; Cleave takes away armour.
        assert_eq!(of(&state, FOE).hp, whole(2_200 - 100));
        assert_eq!(of(&state, FOE + 1).hp, whole(900 - 112));
    }

    #[test]
    fn r8_11_the_splash_radius_is_the_effective_one_and_centred_on_the_target() {
        let mut state = bruiser_scene();
        // Splash adds 10 for a Bruiser: the Striker 16 away is now inside.
        give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::SplashBoost]);

        run(&mut state);

        assert_eq!(of(&state, FOE + 2).hp, whole(600 - 112));
    }

    #[test]
    fn r8_11_the_splash_still_lands_when_the_blow_kills_the_target() {
        let mut state = bruiser_scene();
        state.units[2].hp = whole(50);

        run(&mut state);

        assert!(!of(&state, FOE).alive);
        assert_eq!(of(&state, FOE + 1).hp, whole(900 - 77));
    }

    #[test]
    fn r8_11_melee_splash_deals_seven_tenths_to_every_unit_but_the_target() {
        // A Sentinel (85, splash 12) hits a Chaff with another Chaff 10
        // from it: the target takes 85, the other 85 x 7/10 = 59.5 (raw
        // 3,899,392), so two splashes kill it at 110 HP (section 17.1).
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Sentinel, point(500, 500), FOE),
                unit(FOE, UnitKind::Chaff, point(560, 500)),
                unit(FOE + 1, UnitKind::Chaff, point(570, 500)),
            ],
        );

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(110 - 85));
        assert_eq!(
            of(&state, FOE + 1).hp,
            Fx::from_raw(110 * 65_536 - 3_899_392)
        );
        // A second blow on the first Chaff splashes the other again: 59.5
        // twice kills it.
        state.units[0].cooldown = Fx::ZERO;
        run(&mut state);
        assert!(!of(&state, FOE).alive);
        assert!(!of(&state, FOE + 1).alive);
    }

    #[test]
    fn r8_11_a_kind_without_splash_hits_only_its_target() {
        // A Chaff has no splash radius; another enemy stands on the target.
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(500, 500), FOE),
                unit(FOE, UnitKind::Striker, point(520, 500)),
                unit(FOE + 1, UnitKind::Striker, point(520, 500)),
            ],
        );

        let frame = run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(555));
        assert_eq!(of(&state, FOE + 1).hp, whole(600));
        assert_eq!(frame.events.len(), 2);
    }

    // ---- Overwhelm ----

    /// A Chaff of player 0 with Overwhelm at (500, 500) aiming at a Striker,
    /// with `others` more Chaff of player 0 standing 50 away or nearer.
    fn swarm(others: u32) -> BattleState {
        let mut units = vec![unit_aiming(1, UnitKind::Chaff, point(500, 500), FOE)];
        for n in 0..others {
            // Along the line x = 470, from y = 460 to y = 540: the farthest
            // are exactly 50 away.
            let y = 460 + (n as i32 % 9) * 10;
            units.push(unit(2 + n, UnitKind::Chaff, point(470, y)));
        }
        units.push(unit(FOE, UnitKind::Striker, point(520, 500)));
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Overwhelm]);
        state
    }

    #[test]
    fn example_7_overwhelm_adds_3_for_each_other_chaff_nearby_counting_at_most_6() {
        let mut four = swarm(4);
        run(&mut four);
        assert_eq!(of(&four, FOE).hp, whole(600 - 57));

        let mut fourteen = swarm(14);
        run(&mut fourteen);
        assert_eq!(of(&fourteen, FOE).hp, whole(600 - 63));

        let mut six = swarm(6);
        run(&mut six);
        assert_eq!(of(&six, FOE).hp, whole(600 - 63));

        let mut five = swarm(5);
        run(&mut five);
        assert_eq!(of(&five, FOE).hp, whole(600 - 60));

        let mut seven = swarm(7);
        run(&mut seven);
        assert_eq!(of(&seven, FOE).hp, whole(600 - 63));

        let mut alone = swarm(0);
        run(&mut alone);
        assert_eq!(of(&alone, FOE).hp, whole(600 - 45));
    }

    #[test]
    fn overwhelm_needs_the_tech() {
        let mut state = swarm(4);
        give_techs(&mut state, 0, UnitKind::Chaff, &[]);
        run(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(600 - 45));
    }

    #[test]
    fn overwhelm_counts_only_living_chaff_of_the_same_owner_within_50() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(500, 500), FOE),
                // Counted: exactly 50 away.
                unit(2, UnitKind::Chaff, point(450, 500)),
                // Not counted: a raw unit beyond 50 (moved below), dead, not
                // a Chaff, and another owner's Chaff.
                unit(3, UnitKind::Chaff, point(500, 550)),
                unit(4, UnitKind::Chaff, point(490, 500)),
                unit(5, UnitKind::Skirmisher, point(490, 510)),
                unit(FOE, UnitKind::Striker, point(520, 500)),
                unit(FOE + 1, UnitKind::Chaff, point(510, 510)),
            ],
        );
        state.units[2].pos.y += Fx::from_raw(1);
        state.units[3].alive = false;
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Overwhelm]);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(600 - 48));
    }

    #[test]
    fn overwhelm_does_not_count_a_chaff_that_died_earlier_in_the_step() {
        // The enemy Chaff has the lower ID and kills one of the four Chaff
        // beside the attacker, which has 10 HP, before the attacker's turn.
        let mut state = swarm(4);
        for unit in &mut state.units {
            unit.id.0 += 10;
            unit.target.0 += 10;
        }
        let mut killer = unit_aiming(1, UnitKind::Chaff, point(450, 460), 12);
        killer.owner = Slot(1);
        killer.team = TeamId(1);
        state.units.insert(0, killer);
        state.units[2].hp = whole(10);

        run(&mut state);

        assert!(!of(&state, 12).alive);
        // Three others left: 45 + 9.
        assert_eq!(of(&state, FOE + 10).hp, whole(600 - 54));
    }

    #[test]
    fn overwhelm_is_for_chaff_only() {
        // A Skirmisher among Chaff; its owner has Overwhelm for Chaff and,
        // though no plan could buy it, for Skirmishers.
        let mut state = swarm(4);
        state.units[0].kind = UnitKind::Skirmisher;
        give_techs(&mut state, 0, UnitKind::Skirmisher, &[Tech::Overwhelm]);
        run(&mut state);
        assert_eq!(state.projectiles[0].damage, whole(30));
    }

    // ---- Charge ----

    /// A Bruiser with Charge that started `walked` to the left of where it
    /// stands, aiming at a Striker 60 away.
    fn charger(walked: i32) -> BattleState {
        let mut state = pair(UnitKind::Bruiser, 60);
        state.units[0].start_pos = point(500 - walked, 500);
        give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::Charge]);
        state
    }

    #[test]
    fn charge_doubles_the_first_attack_made_100_or_more_from_the_start() {
        let mut state = charger(100);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(600 - 320));
        assert!(of(&state, 1).charge_used);

        // Once per battle: the next attack is a plain one.
        state.units[0].cooldown = Fx::ZERO;
        run(&mut state);
        assert_eq!(of(&state, FOE).hp, whole(600 - 320 - 160));
    }

    #[test]
    fn charge_is_kept_for_later_by_an_attack_made_nearer_to_the_start() {
        let mut state = charger(100);
        state.units[0].start_pos.x += Fx::from_raw(1);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(600 - 160));
        assert!(!of(&state, 1).charge_used);
    }

    #[test]
    fn charge_measures_the_straight_line_from_the_start_position() {
        let mut state = charger(0);
        state.units[0].start_pos = point(440, 420);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(600 - 320));
    }

    #[test]
    fn charge_needs_the_tech_and_a_bruiser() {
        let mut no_tech = charger(100);
        give_techs(&mut no_tech, 0, UnitKind::Bruiser, &[]);
        run(&mut no_tech);
        assert_eq!(of(&no_tech, FOE).hp, whole(600 - 160));
        assert!(!of(&no_tech, 1).charge_used);

        // A Sentinel whose owner has Charge for Sentinels, though no plan
        // could buy it.
        let mut sentinel = charger(100);
        sentinel.units[0].kind = UnitKind::Sentinel;
        give_techs(&mut sentinel, 0, UnitKind::Sentinel, &[Tech::Charge]);
        run(&mut sentinel);
        assert_eq!(of(&sentinel, FOE).hp, whole(600 - 85));
        assert!(!of(&sentinel, 1).charge_used);
    }

    #[test]
    fn charge_doubles_the_splash_too() {
        // A second Striker 12 from the target, inside the splash of 15,
        // takes 7/10 of the doubled blow: 320 x 7/10.
        let mut state = charger(100);
        state
            .units
            .push(unit(FOE + 1, UnitKind::Striker, point(560, 512)));

        run(&mut state);

        assert_eq!(of(&state, FOE + 1).hp, whole(600 - 224));
    }

    #[test]
    fn r8_11_a_charge_is_spent_on_a_target_that_died_earlier_in_the_step() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Chaff, point(540, 500), FOE),
                unit_aiming(2, UnitKind::Bruiser, point(500, 500), FOE),
                unit(FOE, UnitKind::Striker, point(560, 500)),
            ],
        );
        state.units[1].start_pos = point(300, 500);
        state.units[2].hp = whole(10);
        give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::Charge]);

        run(&mut state);

        assert!(of(&state, 2).charge_used);
        assert_eq!(of(&state, 2).damage_dealt, 0);
        assert_eq!(of(&state, 2).cooldown, whole(60));
    }

    // ---- Lifesteal ----

    /// A Berserker of player 0 with Lifesteal at `hp`, aiming at a Berserker
    /// (armour 15, so 135 - 15 = 120 is removed) 40 away.
    fn leech(hp: i32) -> BattleState {
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Berserker, point(500, 500), FOE),
                unit(FOE, UnitKind::Berserker, point(540, 500)),
            ],
        );
        state.units[0].hp = whole(hp);
        give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Lifesteal]);
        state
    }

    #[test]
    fn example_8_lifesteal_heals_three_tenths_of_the_hp_removed_times_the_missing_fraction() {
        let mut state = leech(400);

        run(&mut state);

        assert_eq!(of(&state, FOE).hp, whole(1_000 - 120));
        // 120 x 3/10 x 600/1,000 = 21.6: raw 1,415,577.
        assert_eq!(of(&state, 1).hp, Fx::from_raw(400 * 65_536 + 1_415_577));
    }

    #[test]
    fn lifesteal_counts_the_hp_removed_by_the_splash_as_well() {
        let mut state = leech(400);
        // With the Splash tech a Berserker's splash radius is 12. A second
        // Berserker 12 from the target is inside it and takes 135 x 7/10 -
        // 15 = 79.5.
        give_techs(
            &mut state,
            0,
            UnitKind::Berserker,
            &[Tech::Lifesteal, Tech::SplashBoost],
        );
        state
            .units
            .push(unit(FOE + 1, UnitKind::Berserker, point(540, 512)));

        run(&mut state);

        assert_eq!(
            of(&state, FOE + 1).hp,
            Fx::from_raw(1_000 * 65_536 - 5_210_112)
        );
        // (120 + 79.5) x 3/10 x 600/1,000: raw 13,074,432 x 3/10 =
        // 3,922,329, x 3/5 = 2,353,397.
        assert_eq!(of(&state, 1).hp, Fx::from_raw(400 * 65_536 + 2_353_397));
    }

    #[test]
    fn lifesteal_counts_the_hp_removed_not_the_damage() {
        let mut state = leech(400);
        // The target has 50 HP left: 50 x 3/10 x 600/1,000 = 9.
        state.units[1].hp = whole(50);

        run(&mut state);

        assert_eq!(of(&state, 1).hp, whole(409));
    }

    #[test]
    fn lifesteal_heals_nothing_at_full_hp_and_never_above_the_maximum() {
        let mut full = leech(1_000);
        run(&mut full);
        assert_eq!(of(&full, 1).hp, whole(1_000));

        // Forty Strikers stand on the target, inside the splash of 12 that
        // the Splash tech gives: with the target, 120 + 40 x 94.5 = 3,900
        // removed; x 3/10 x 500/1,000 = 585, more than the 500 missing.
        let mut crowd = leech(500);
        give_techs(
            &mut crowd,
            0,
            UnitKind::Berserker,
            &[Tech::Lifesteal, Tech::SplashBoost],
        );
        for n in 1..=40 {
            crowd
                .units
                .push(unit(FOE + n, UnitKind::Striker, point(540, 500)));
        }
        run(&mut crowd);
        assert_eq!(of(&crowd, 1).hp, whole(1_000));
    }

    #[test]
    fn lifesteal_needs_the_tech_and_a_living_berserker() {
        let mut no_tech = leech(400);
        give_techs(&mut no_tech, 0, UnitKind::Berserker, &[]);
        run(&mut no_tech);
        assert_eq!(of(&no_tech, 1).hp, whole(400));

        // Both have the tech and kill each other. Unit 1 attacks first and
        // heals 90 x 3/10 x 910/1,000 = 24.57 (raw 1,610,219) while it
        // lives; the blow of the dead FOE then removes all of it, 120 being
        // more. FOE, dead, heals nothing.
        let mut both = leech(90);
        both.units[1].hp = whole(90);
        both.units[1].target = UnitId(1);
        give_techs(&mut both, 1, UnitKind::Berserker, &[Tech::Lifesteal]);
        run(&mut both);
        assert_eq!(of(&both, 1).hp, Fx::ZERO);
        assert_eq!(of(&both, FOE).hp, Fx::ZERO);
        assert!(!of(&both, 1).alive && !of(&both, FOE).alive);
        assert_eq!(of(&both, 1).damage_soaked, raw_of(90) + 1_610_219);
    }

    // ---- Dual Weapon ----

    /// An Interceptor of player 0 with cooldown 0 aiming at an enemy Striker
    /// 200 away, and an enemy rocket 100 away.
    fn interceptor_scene(dual_weapon: bool) -> BattleState {
        let mut state = pair(UnitKind::Interceptor, 200);
        state.projectiles.push(rocket(1, FOE, point(500, 400)));
        state.next_projectile_id = 2;
        if dual_weapon {
            give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::DualWeapon]);
        }
        state
    }

    /// Steps 4 to 6 of one tick.
    fn steps_4_to_6(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
        intercept_rockets(state, &mut frame);
        make_attacks(state, &mut frame);
        frame
    }

    #[test]
    fn example_18_without_dual_weapon_an_interception_takes_the_place_of_the_attack() {
        let mut state = interceptor_scene(false);

        let frame = steps_4_to_6(&mut state);

        // The rocket is gone and no shot was fired.
        assert!(state.projectiles.is_empty());
        assert_eq!(frame.intercepted, vec![UnitId(1)]);
        assert_eq!(of(&state, 1).cooldown, Fx::from_raw(3_276_766));

        // It next attacks in tick T + 50.
        let mut next_attack = None;
        for tick in 1..=60 {
            steps_4_to_6(&mut state);
            if !state.projectiles.is_empty() {
                next_attack = Some(tick);
                break;
            }
        }
        assert_eq!(next_attack, Some(50));
    }

    #[test]
    fn example_18_with_dual_weapon_it_also_fires_and_the_cooldown_is_the_same() {
        let mut state = interceptor_scene(true);

        let frame = steps_4_to_6(&mut state);

        // The rocket (ID 1) is gone; the Interceptor's own shot is ID 2.
        assert_eq!(state.projectiles.len(), 1);
        assert_eq!(state.projectiles[0].id, ProjectileId(2));
        assert_eq!(state.projectiles[0].attacker, UnitId(1));
        assert_eq!(state.projectiles[0].kind, ProjectileKind::Bullet);
        assert_eq!(of(&state, 1).cooldown, Fx::from_raw(3_276_766));
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::RocketIntercepted {
                    interceptor: UnitId(1),
                    projectile: ProjectileId(1),
                    pos: point(500, 400),
                },
                BattleEvent::Attacked {
                    attacker: UnitId(1),
                    target: UnitId(FOE),
                },
                BattleEvent::ProjectileCreated {
                    projectile: ProjectileId(2),
                    attacker: UnitId(1),
                    kind: ProjectileKind::Bullet,
                    pos: point(500, 500),
                },
            ]
        );
    }

    #[test]
    fn dual_weapon_still_needs_a_living_target_in_range_and_in_sight() {
        let quiet = |state: &mut BattleState| {
            steps_4_to_6(state);
            assert!(state.projectiles.is_empty());
            assert_eq!(of(state, 1).cooldown, Fx::from_raw(3_276_766));
        };

        let mut out_of_range = interceptor_scene(true);
        out_of_range.units[1].pos = point(751, 500);
        quiet(&mut out_of_range);

        let mut no_target = interceptor_scene(true);
        no_target.units[0].target = UnitId::NONE;
        quiet(&mut no_target);

        let mut dead_target = interceptor_scene(true);
        dead_target.units[1].alive = false;
        quiet(&mut dead_target);

        let mut hidden = interceptor_scene(true);
        hidden.walls.push(wall(point(600, 500), 5, 40));
        quiet(&mut hidden);
    }

    #[test]
    fn dual_weapon_does_nothing_in_a_tick_without_an_interception() {
        // On cooldown and with no rocket about: no attack.
        let mut state = pair(UnitKind::Interceptor, 200);
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::DualWeapon]);
        state.units[0].cooldown = whole(5);

        let frame = steps_4_to_6(&mut state);

        assert!(state.projectiles.is_empty());
        assert!(frame.events.is_empty());
        assert_eq!(of(&state, 1).cooldown, whole(4));
    }

    #[test]
    fn example_18_it_next_intercepts_in_tick_t_plus_50() {
        // No target, so only interceptions spend the cooldown. A fresh
        // rocket is in reach every tick.
        let mut state = interceptor_scene(false);
        state.units[0].target = UnitId::NONE;

        let mut intercepted_in = Vec::new();
        for tick in 0..60 {
            if state.projectiles.is_empty() {
                state
                    .projectiles
                    .push(rocket(100 + tick, FOE, point(500, 400)));
            }
            let frame = steps_4_to_6(&mut state);
            if !frame.intercepted.is_empty() {
                intercepted_in.push(tick);
            }
        }

        assert_eq!(intercepted_in, vec![0, 50]);
    }

    #[test]
    fn dual_weapon_on_a_miss_the_interceptor_also_fires_and_the_cooldown_is_the_same() {
        // The Interceptor has shot down one rocket, and seed 1's first
        // value fails its roll of 80% (R8.7).
        let mut state = interceptor_scene(true);
        state.units[0].intercepts = 1;
        state.rng = crate::num::Rng::from_seed(1);

        let frame = steps_4_to_6(&mut state);

        // The rocket (ID 1) flies on, marked; the Interceptor's own shot is
        // ID 2, and the one cooldown covers both.
        assert_eq!(frame.intercepted, vec![UnitId(1)]);
        assert_eq!(state.projectiles.len(), 2);
        assert_eq!(state.projectiles[0].id, ProjectileId(1));
        assert!(state.projectiles[0].missed);
        assert_eq!(state.projectiles[1].id, ProjectileId(2));
        assert_eq!(state.projectiles[1].attacker, UnitId(1));
        assert_eq!(state.projectiles[1].kind, ProjectileKind::Bullet);
        assert_eq!(of(&state, 1).cooldown, Fx::from_raw(3_276_766));
        assert_eq!(of(&state, 1).intercepts, 1);
    }

    #[test]
    fn without_dual_weapon_a_miss_takes_the_place_of_the_attack() {
        let mut state = interceptor_scene(false);
        state.units[0].intercepts = 1;
        state.rng = crate::num::Rng::from_seed(1);

        let frame = steps_4_to_6(&mut state);

        // It fired at the rocket and missed: no shot at its target.
        assert_eq!(frame.intercepted, vec![UnitId(1)]);
        assert_eq!(state.projectiles.len(), 1);
        assert!(state.projectiles[0].missed);
        assert_eq!(of(&state, 1).cooldown, Fx::from_raw(3_276_766));
        assert!(
            !frame
                .events
                .iter()
                .any(|event| matches!(event, BattleEvent::Attacked { .. }))
        );
    }

    #[test]
    fn dual_weapon_does_not_let_an_interceptor_killed_in_step_5_attack() {
        // Player 0's Interceptor (10 HP) shoots down rocket 1. Player 1's
        // Interceptor then shoots down rocket 2, player 0's, beside it, and
        // its Flak Burst kills it.
        let mut state = battle(
            Vec::new(),
            vec![
                unit_aiming(1, UnitKind::Interceptor, point(500, 500), FOE),
                unit(FOE, UnitKind::Interceptor, point(600, 500)),
            ],
        );
        state.units[0].hp = whole(10);
        state.projectiles.push(rocket(1, FOE, point(500, 400)));
        state.projectiles.push(rocket(2, 1, point(510, 500)));
        state.next_projectile_id = 3;
        give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::DualWeapon]);
        give_techs(&mut state, 1, UnitKind::Interceptor, &[Tech::FlakBurst]);

        let frame = steps_4_to_6(&mut state);

        assert_eq!(frame.intercepted, vec![UnitId(1), UnitId(FOE)]);
        assert!(!of(&state, 1).alive);
        assert!(state.projectiles.is_empty());
    }

    #[test]
    fn dual_weapon_is_the_interceptors_owners_tech() {
        // Player 1 owns it; player 0's Interceptor does not attack.
        let mut state = interceptor_scene(false);
        give_techs(&mut state, 1, UnitKind::Interceptor, &[Tech::DualWeapon]);

        steps_4_to_6(&mut state);

        assert!(state.projectiles.is_empty());
    }
}
