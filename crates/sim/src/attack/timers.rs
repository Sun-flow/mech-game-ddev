//! Tick step 4: timers, the damage of poison and burn, the grounds a unit
//! stands on, the card Field Repairs, and the timers of section 21
//! (SPECS.md rules R8.11, R17.19, R20.21, R21.1, R21.6 and R21.10).

use super::regeneration::regenerate;
use super::variants::{count_down_variants, mark_units_in_static_barriers};
use super::{Blow, deal_damage};
use crate::data::{Card, rule_constants};
use crate::ground::{mark_units_on_grounds, stand_on_acid, stand_on_grounds};
use crate::num::Fx;
use crate::state::{BattleState, TickFrame, Unit};

/// Step 4, timers: every living unit's cooldown and Expendable timer count
/// down, then its poison and its burn count down and do their damage, unit
/// after unit in ID order (R8.11); then, for the same unit if it is still
/// alive, the grounds it stands on act on it (R17.19), Static Barrier slows
/// it and its mark and its chill count down (R20.22), Field Repairs heals it
/// (R20.21), its timers of section 21 count down (R8.11), Regeneration heals
/// it (R21.11), and last its time on acid counts down and starts again on an
/// acid ground (R21.17).
pub(crate) fn count_down_timers(state: &mut BattleState, frame: &mut TickFrame) {
    mark_units_on_grounds(state, frame);
    mark_units_in_static_barriers(state, frame);
    // No unit is added in step 4, so the places stay as they are.
    for index in 0..state.units.len() {
        let unit = &mut state.units[index];
        if !unit.alive {
            continue;
        }
        if unit.cooldown > Fx::ZERO {
            // One whole tick; the result may be below zero, and that
            // fraction of a tick carries over into the next interval.
            unit.cooldown -= Fx::ONE;
        }
        if unit.expendable_ticks > 0 {
            unit.expendable_ticks -= 1;
            if unit.expendable_ticks == 0 {
                unit.expendable_stacks = 0;
            }
        }
        // R20.21: one more tick without damage. The damage this step does
        // to the unit makes it 0 again, so it is raised before that damage.
        unit.unhit_ticks = unit.unhit_ticks.saturating_add(1);
        let before = Fired::of(unit);
        if unit.poison_ticks > 0 || unit.burn_ticks > 0 {
            damage_over_time(state, frame, index);
        }
        stand_on_grounds(state, frame, index);
        count_down_variants(state, frame, index);
        field_repairs(state, index);
        count_down_tech_timers(state, index, before);
        regenerate(state, index);
        stand_on_acid(state, frame, index);
    }
}

/// Which of a unit's once-a-battle techs have fired (R21.4, R21.6, R21.10).
/// Step 4 reads it before the unit's damage over time and its grounds: a
/// timer that this same step then set is first lowered in the next tick
/// (section 21, "Timers").
#[derive(Clone, Copy, PartialEq, Eq)]
struct Fired {
    final_stand: bool,
    undying: bool,
    bulk_up: bool,
}

impl Fired {
    fn of(unit: &Unit) -> Fired {
        Fired {
            final_stand: unit.final_stand_used,
            undying: unit.undying_used,
            bulk_up: unit.bulk_used,
        }
    }
}

/// R8.11, Field Repairs (R20.21), for the unit at `index` if it is still
/// alive: once no damage has reached it for 90 ticks it gains 1/100 of its
/// maximum HP each 15 ticks, up to maximum HP, if its owner holds the card.
fn field_repairs(state: &mut BattleState, index: usize) {
    let constants = rule_constants();
    let unit = &state.units[index];
    if unit.unhit_ticks < constants.field_repairs_after
        || !unit
            .unhit_ticks
            .is_multiple_of(constants.field_repairs_ticks)
        || !unit.alive
        || !state.holds_card(unit.owner, Card::FieldRepairs)
    {
        return;
    }
    let max_hp = state.stats_of(unit).max_hp;
    let unit = &mut state.units[index];
    unit.hp = (unit.hp + max_hp.scaled(constants.field_repairs_heal)).min(max_hp);
}

/// R8.11, "the timers of section 21", for the unit at `index` if it is
/// still alive, in this order: `intangible_ticks`; `revive_ticks`, with the
/// HP that rises in a straight line to 3/10 of maximum HP, and the haste
/// that starts when it ends (R21.6); `haste_ticks`; `bulk_ticks`, with its
/// healing each 15 ticks (R21.10). `before` says which techs had fired
/// before this step's damage: a timer set since is left as it is.
fn count_down_tech_timers(state: &mut BattleState, index: usize, before: Fired) {
    let unit = &state.units[index];
    if !unit.alive
        || (unit.intangible_ticks == 0
            && unit.revive_ticks == 0
            && unit.haste_ticks == 0
            && unit.bulk_ticks == 0)
    {
        // Every unit without these techs, in two reads.
        return;
    }
    let constants = rule_constants();
    let now = Fired::of(unit);
    let max_hp = state.stats_of(unit).max_hp;
    let unit = &mut state.units[index];

    if unit.intangible_ticks > 0 && now.final_stand == before.final_stand {
        unit.intangible_ticks -= 1;
    }

    let mut haste_is_new = false;
    if unit.revive_ticks > 0 && now.undying == before.undying {
        unit.revive_ticks -= 1;
        // Two R6.10 ratios in this order: x 3/10, then x the part of the
        // time that has passed.
        let whole = i64::from(constants.undying_revive_ticks);
        let passed = whole - i64::from(unit.revive_ticks);
        unit.hp = max_hp.scaled(constants.undying_hp).ratio(passed, whole);
        if unit.revive_ticks == 0 {
            unit.haste_ticks = constants.undying_haste_ticks;
            haste_is_new = true;
        }
    }
    if unit.haste_ticks > 0 && !haste_is_new {
        unit.haste_ticks -= 1;
    }

    if unit.bulk_ticks > 0 && now.bulk_up == before.bulk_up {
        unit.bulk_ticks -= 1;
        if unit
            .bulk_ticks
            .is_multiple_of(constants.status_damage_ticks)
        {
            unit.hp = (unit.hp + constants.bulk_up_heal).min(max_hp);
        }
    }
}

/// R8.11, "damage over time", for the living unit at `index`: its poison
/// counts down and, each 15 ticks, takes its maximum HP x stacks / 100; then,
/// if it is still alive, its burn counts down and, each 15 ticks, takes 10.
/// Both ignore armour and are credited to the unit whose shot applied them,
/// alive or not; a death joins this tick's death list.
fn damage_over_time(state: &mut BattleState, frame: &mut TickFrame, index: usize) {
    let constants = rule_constants();

    let unit = &mut state.units[index];
    let victim = unit.id;
    if unit.poison_ticks > 0 {
        let due = counts_down_to_damage(&mut unit.poison_ticks);
        // The damage of the last time is that of the stacks it had.
        let stacks = unit.poison_stacks;
        if unit.poison_ticks == 0 {
            unit.poison_stacks = 0;
        }
        if due {
            let unit = &state.units[index];
            let attacker = unit.poison_by;
            let per_stack = constants.poison_damage_per_stack;
            // The unit's own maximum HP: its kind's for its owner, at its
            // level (R17.7).
            let amount = state
                .stats_of(unit)
                .max_hp
                .ratio(i64::from(stacks) * per_stack.n, per_stack.d);
            // R17.21 covers the poison of a toxic ground of its own side
            // too (R20.29).
            let own_side = state
                .unit(attacker)
                .is_some_and(|attacker| attacker.team == unit.team);
            let blow = Blow {
                credited: !own_side,
                ..Blow::new(victim, attacker, amount, true)
            };
            deal_damage(state, frame, blow);
        }
    }

    let unit = &mut state.units[index];
    if unit.alive && unit.burn_ticks > 0 && counts_down_to_damage(&mut unit.burn_ticks) {
        let blow = Blow::new(victim, unit.burn_by, constants.burn_damage, true);
        deal_damage(state, frame, blow);
    }
}

/// R8.11: one tick of a poison or a burn with time left: `ticks` goes down
/// by 1, and its damage is due each 15 ticks, counted from its end: when what
/// is left is a multiple of 15, 0 included.
fn counts_down_to_damage(ticks: &mut u16) -> bool {
    *ticks -= 1;
    ticks.is_multiple_of(rule_constants().status_damage_ticks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Tech;
    use crate::data::UnitKind;
    use crate::num::Fx;
    use crate::num::UnitId;
    use crate::state::Unit;
    use crate::state::{BattleEvent, Death};
    use crate::testing::{SLOT_1, battle, give_techs, of, point, raw_of, unit, whole};

    fn one_unit(change: impl Fn(&mut Unit)) -> BattleState {
        let mut state = battle(Vec::new(), vec![unit(1, UnitKind::Chaff, point(100, 100))]);
        change(&mut state.units[0]);
        state
    }

    fn cooldown_after_step_4(raw_before: i32) -> i32 {
        let mut state = one_unit(|unit| unit.cooldown = Fx::from_raw(raw_before));
        count_down_timers(&mut state, &mut TickFrame::default());
        state.units[0].cooldown.raw()
    }

    #[test]
    fn r8_11_a_cooldown_above_zero_goes_down_by_one_whole_tick() {
        // 2.5 ticks become 1.5.
        assert_eq!(cooldown_after_step_4(163_840), 98_304);
        assert_eq!(cooldown_after_step_4(65_536), 0);
        // Half a tick becomes minus half a tick: the fraction carries over.
        assert_eq!(cooldown_after_step_4(32_768), -32_768);
        assert_eq!(cooldown_after_step_4(1), -65_535);
    }

    #[test]
    fn r8_11_a_cooldown_of_zero_or_below_stays() {
        assert_eq!(cooldown_after_step_4(0), 0);
        assert_eq!(cooldown_after_step_4(-1), -1);
        assert_eq!(cooldown_after_step_4(-32_768), -32_768);
    }

    #[test]
    fn r8_11_the_expendable_timer_counts_down_and_takes_the_stacks_with_it() {
        let mut state = one_unit(|unit| {
            unit.expendable_stacks = 3;
            unit.expendable_ticks = 2;
        });

        count_down_timers(&mut state, &mut TickFrame::default());
        assert_eq!(state.units[0].expendable_ticks, 1);
        assert_eq!(state.units[0].expendable_stacks, 3);

        count_down_timers(&mut state, &mut TickFrame::default());
        assert_eq!(state.units[0].expendable_ticks, 0);
        assert_eq!(state.units[0].expendable_stacks, 0);

        count_down_timers(&mut state, &mut TickFrame::default());
        assert_eq!(state.units[0].expendable_ticks, 0);
        assert_eq!(state.units[0].expendable_stacks, 0);
    }

    #[test]
    fn r8_11_stacks_given_for_90_ticks_are_gone_after_the_90th_step_4() {
        let mut state = one_unit(|unit| {
            unit.expendable_stacks = 2;
            unit.expendable_ticks = 90;
        });
        for _ in 0..89 {
            count_down_timers(&mut state, &mut TickFrame::default());
        }
        assert_eq!(state.units[0].expendable_stacks, 2);
        count_down_timers(&mut state, &mut TickFrame::default());
        assert_eq!(state.units[0].expendable_stacks, 0);
    }

    #[test]
    fn r8_11_only_the_two_timers_and_the_ticks_without_damage_change() {
        let mut state = one_unit(|unit| {
            unit.cooldown = Fx::from_int(3);
            unit.expendable_stacks = 1;
            unit.expendable_ticks = 5;
            unit.slow_ticks = 7;
            unit.still_ticks = 9;
        });
        let mut expected = state.clone();
        expected.units[0].cooldown = Fx::from_int(2);
        expected.units[0].expendable_ticks = 4;
        // Counted for every unit, whatever cards its owner holds (R20.21).
        expected.units[0].unhit_ticks = 1;

        count_down_timers(&mut state, &mut TickFrame::default());

        assert_eq!(state, expected);
    }

    #[test]
    fn r8_11_a_dead_units_timers_do_not_count_down() {
        let mut state = one_unit(|unit| {
            unit.alive = false;
            unit.cooldown = Fx::from_int(3);
            unit.expendable_stacks = 1;
            unit.expendable_ticks = 5;
        });
        let before = state.clone();

        count_down_timers(&mut state, &mut TickFrame::default());

        assert_eq!(state, before);
    }

    // -----------------------------------------------------------------------
    // Damage over time (R8.11; A152).
    // -----------------------------------------------------------------------

    /// The Ranger of player 0 whose shots poisoned.
    const RANGER: u32 = 1;
    /// The Skirmisher of player 0 whose shots set units burning.
    const SKIRMISHER: u32 = 2;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    /// The two shooters of player 0 and `victims` of player 1, far apart.
    fn scene(victims: Vec<Unit>) -> BattleState {
        let mut units = vec![
            unit(RANGER, UnitKind::Ranger, point(100, 100)),
            unit(SKIRMISHER, UnitKind::Skirmisher, point(100, 140)),
        ];
        units.extend(victims);
        battle(Vec::new(), units)
    }

    fn poisoned(id: u32, kind: UnitKind, stacks: u8, ticks: u16) -> Unit {
        Unit {
            poison_stacks: stacks,
            poison_ticks: ticks,
            poison_by: UnitId(RANGER),
            ..unit(id, kind, point(800, 800))
        }
    }

    fn burning(id: u32, kind: UnitKind, ticks: u16) -> Unit {
        Unit {
            burn_ticks: ticks,
            burn_by: UnitId(SKIRMISHER),
            ..unit(id, kind, point(800, 800))
        }
    }

    /// Step 4 once, with the frame it filled.
    fn step_4(state: &mut BattleState) -> TickFrame {
        let mut frame = TickFrame::default();
        count_down_timers(state, &mut frame);
        frame
    }

    /// The step-4 calls, counted from 1, of the first `calls` in which the
    /// unit `id` lost HP, each with the raw amount.
    fn losses(state: &mut BattleState, id: u32, calls: u32) -> Vec<(u32, i32)> {
        let mut lost = Vec::new();
        for call in 1..=calls {
            let before = of(state, id).hp;
            step_4(state);
            let after = of(state, id).hp;
            if after != before {
                lost.push((call, (before - after).raw()));
            }
        }
        lost
    }

    #[test]
    fn example_22_three_stacks_take_66_from_a_sentinel_each_15_ticks_eight_times() {
        // 2,200 x 3 / 100 = 66, with the Sentinel's armour of 60 ignored.
        let mut state = scene(vec![poisoned(FOE, UnitKind::Sentinel, 3, 120)]);

        let lost = losses(&mut state, FOE, 119);
        let expected: Vec<(u32, i32)> = (1..=7).map(|n| (15 * n, 66 * 65_536)).collect();
        assert_eq!(lost, expected);
        // One tick is left, and the stacks are still there.
        assert_eq!(of(&state, FOE).poison_ticks, 1);
        assert_eq!(of(&state, FOE).poison_stacks, 3);

        // The eighth and last comes as the time reaches 0, with the stacks
        // it had; then they are gone.
        assert_eq!(losses(&mut state, FOE, 1), vec![(1, 66 * 65_536)]);
        let sentinel = of(&state, FOE);
        assert_eq!(sentinel.hp, whole(2_200 - 528));
        assert_eq!(sentinel.poison_ticks, 0);
        assert_eq!(sentinel.poison_stacks, 0);
        // Who applied it stays written.
        assert_eq!(sentinel.poison_by, UnitId(RANGER));
        assert_eq!(sentinel.damage_soaked, raw_of(528));
        assert_eq!(of(&state, RANGER).damage_dealt, raw_of(528));

        // Nothing more happens.
        assert_eq!(losses(&mut state, FOE, 40), vec![]);
    }

    #[test]
    fn example_22_the_damage_is_maximum_hp_times_stacks_over_100() {
        let first_loss = |kind: UnitKind, stacks: u8| {
            let mut state = scene(vec![poisoned(FOE, kind, stacks, 1)]);
            losses(&mut state, FOE, 1)
        };
        // A Sentinel of 2,200 HP with five stacks: 110.
        assert_eq!(first_loss(UnitKind::Sentinel, 5), vec![(1, 110 * 65_536)]);
        assert_eq!(first_loss(UnitKind::Sentinel, 1), vec![(1, 22 * 65_536)]);
        // A Chaff of 110 HP with five stacks: 5.5, raw 360,448.
        assert_eq!(first_loss(UnitKind::Chaff, 5), vec![(1, 360_448)]);
        // A Striker of 600 HP with two: 12.
        assert_eq!(first_loss(UnitKind::Striker, 2), vec![(1, 12 * 65_536)]);
    }

    #[test]
    fn r8_11_poison_takes_a_share_of_the_maximum_hp_with_techs_not_of_the_hp_left() {
        // A Striker with Hardened Frame has 720 HP: three stacks take 21.6,
        // which is 720 x 65,536 x 3 / 100 = 1,415,577.6, truncated (R6.10).
        let mut state = scene(vec![poisoned(FOE, UnitKind::Striker, 3, 1)]);
        give_techs(&mut state, 1, UnitKind::Striker, &[Tech::HardenedFrame]);
        state.units[2].hp = whole(100);
        assert_eq!(losses(&mut state, FOE, 1), vec![(1, 1_415_577)]);
    }

    #[test]
    fn r8_11_poison_takes_a_share_of_the_units_own_maximum_hp_at_its_level() {
        // A level 2 Sentinel has 4,400 HP (R17.7): three stacks take 132.
        let mut state = scene(vec![Unit {
            level: 2,
            hp: whole(4_400),
            ..poisoned(FOE, UnitKind::Sentinel, 3, 1)
        }]);
        state.players[1].levelled = vec![crate::state::LevelledStats {
            kind: UnitKind::Sentinel,
            level: 2,
            stats: crate::state::effective_stats_at_level(UnitKind::Sentinel, &[], 2),
        }];
        assert_eq!(losses(&mut state, FOE, 1), vec![(1, 132 * 65_536)]);
    }

    #[test]
    fn r17_8_poison_and_burn_name_their_units_as_damagers_and_a_kill_shares_experience() {
        // A Chaff (tier 1, a pack of 18: w = 360 / 18 = 20) with 15 HP left,
        // burning by the Skirmisher and poisoned by the Ranger.
        let mut state = scene(vec![Unit {
            hp: whole(15),
            burn_ticks: 16,
            burn_by: UnitId(SKIRMISHER),
            ..poisoned(FOE, UnitKind::Chaff, 5, 32)
        }]);

        // Call 1: the burn takes 10. Call 2: the poison takes the 5 left.
        step_4(&mut state);
        assert_eq!(of(&state, FOE).damagers, vec![UnitId(SKIRMISHER)]);
        step_4(&mut state);

        let chaff = of(&state, FOE);
        assert!(!chaff.alive);
        assert_eq!(chaff.damagers, vec![UnitId(RANGER), UnitId(SKIRMISHER)]);
        let whole_kill = crate::rules::kill_experience(UnitKind::Chaff, 1);
        // The killer is the Ranger; the Skirmisher, the one other damager,
        // earns half.
        assert_eq!(of(&state, SKIRMISHER).xp_earned, whole_kill / 2);
        assert_eq!(of(&state, RANGER).xp_earned, whole_kill - whole_kill / 2);
        assert_eq!(of(&state, RANGER).kills, 1);
    }

    #[test]
    fn example_22_a_new_stack_starts_the_time_again() {
        // A third stack at tick T; a fourth lands in step 7 of tick T + 20.
        let mut state = scene(vec![poisoned(FOE, UnitKind::Sentinel, 3, 120)]);
        assert_eq!(losses(&mut state, FOE, 20), vec![(15, 66 * 65_536)]);
        state.units[2].poison_stacks = 4;
        state.units[2].poison_ticks = 120;

        // 88 in ticks T + 35 to T + 140: calls 15 to 120 from here.
        let lost = losses(&mut state, FOE, 130);
        let expected: Vec<(u32, i32)> = (1..=8).map(|n| (15 * n, 88 * 65_536)).collect();
        assert_eq!(lost, expected);
        assert_eq!(of(&state, FOE).poison_stacks, 0);
    }

    #[test]
    fn example_23_a_burn_takes_10_each_15_ticks_six_times_ignoring_armour() {
        // A Sentinel has armour 60: the 10 is taken whole.
        let mut state = scene(vec![burning(FOE, UnitKind::Sentinel, 90)]);

        let lost = losses(&mut state, FOE, 130);

        let expected: Vec<(u32, i32)> = (1..=6).map(|n| (15 * n, 10 * 65_536)).collect();
        assert_eq!(lost, expected);
        let sentinel = of(&state, FOE);
        assert_eq!(sentinel.hp, whole(2_200 - 60));
        assert_eq!(sentinel.burn_ticks, 0);
        assert_eq!(sentinel.burn_by, UnitId(SKIRMISHER));
        assert_eq!(of(&state, SKIRMISHER).damage_dealt, raw_of(60));
        assert_eq!(of(&state, RANGER).damage_dealt, 0);
    }

    #[test]
    fn example_23_a_new_burn_starts_the_time_again_and_takes_no_more_each_time() {
        let mut state = scene(vec![burning(FOE, UnitKind::Sentinel, 90)]);
        assert_eq!(
            losses(&mut state, FOE, 40),
            vec![(15, 10 * 65_536), (30, 10 * 65_536)]
        );
        assert_eq!(of(&state, FOE).burn_ticks, 50);
        // Set burning again in step 7 of tick T + 40.
        state.units[2].burn_ticks = 90;

        // 10 in ticks T + 55 to T + 130: calls 15 to 90 from here.
        let lost = losses(&mut state, FOE, 100);
        let expected: Vec<(u32, i32)> = (1..=6).map(|n| (15 * n, 10 * 65_536)).collect();
        assert_eq!(lost, expected);
    }

    #[test]
    fn r8_11_poison_comes_before_burn_and_each_is_credited_to_its_own_unit() {
        let mut state = scene(vec![Unit {
            burn_ticks: 31,
            burn_by: UnitId(SKIRMISHER),
            ..poisoned(FOE, UnitKind::Sentinel, 2, 16)
        }]);

        let frame = step_4(&mut state);

        let pos = point(800, 800);
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Hit {
                    victim: UnitId(FOE),
                    attacker: UnitId(RANGER),
                    removed: whole(44),
                    pos,
                },
                BattleEvent::Hit {
                    victim: UnitId(FOE),
                    attacker: UnitId(SKIRMISHER),
                    removed: whole(10),
                    pos,
                },
            ]
        );
        assert!(frame.deaths.is_empty());
        assert_eq!(of(&state, RANGER).damage_dealt, raw_of(44));
        assert_eq!(of(&state, SKIRMISHER).damage_dealt, raw_of(10));
        let sentinel = of(&state, FOE);
        assert_eq!(sentinel.damage_soaked, raw_of(54));
        assert_eq!((sentinel.poison_ticks, sentinel.burn_ticks), (15, 30));
    }

    #[test]
    fn r8_11_a_death_by_poison_joins_the_death_list_and_credits_a_dead_ranger() {
        let mut state = scene(vec![
            Unit {
                hp: whole(5),
                burn_ticks: 16,
                burn_by: UnitId(SKIRMISHER),
                ..poisoned(FOE, UnitKind::Chaff, 5, 31)
            },
            poisoned(FOE + 1, UnitKind::Sentinel, 1, 31),
        ]);
        // The Ranger died before its poison did its work.
        state.units[0].alive = false;
        state.units[0].hp = Fx::ZERO;

        let frame = step_4(&mut state);

        // 110 x 5 / 100 = 5.5, of which the Chaff had 5.
        let chaff = of(&state, FOE);
        assert!(!chaff.alive);
        assert_eq!(chaff.hp, Fx::ZERO);
        assert_eq!(chaff.damage_soaked, raw_of(5));
        // Dead of the poison, it does not burn: its burn stays as it was.
        assert_eq!(chaff.burn_ticks, 16);
        assert_eq!(chaff.poison_ticks, 30);
        let ranger = of(&state, RANGER);
        assert_eq!(ranger.kills, 1);
        assert_eq!(ranger.damage_dealt, raw_of(5 + 22));
        assert_eq!(of(&state, SKIRMISHER).kills, 0);
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(FOE),
                killer: UnitId(RANGER),
                by_death_throes: false,
                fall: false,
                max_hp: Fx::from_int(110),
            }]
        );
        let pos = point(800, 800);
        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Hit {
                    victim: UnitId(FOE),
                    attacker: UnitId(RANGER),
                    removed: whole(5),
                    pos,
                },
                BattleEvent::Died {
                    victim: UnitId(FOE),
                    killer: UnitId(RANGER),
                    pos,
                },
                // The next unit in ID order follows.
                BattleEvent::Hit {
                    victim: UnitId(FOE + 1),
                    attacker: UnitId(RANGER),
                    removed: whole(22),
                    pos,
                },
            ]
        );
    }

    #[test]
    fn r8_11_a_death_by_burn_credits_the_unit_that_set_it_burning_alive_or_not() {
        for skirmisher_alive in [true, false] {
            let mut state = scene(vec![Unit {
                hp: whole(10),
                ..burning(FOE, UnitKind::Striker, 46)
            }]);
            state.units[1].alive = skirmisher_alive;

            let frame = step_4(&mut state);

            assert!(!of(&state, FOE).alive);
            assert_eq!(of(&state, SKIRMISHER).kills, 1);
            assert_eq!(of(&state, SKIRMISHER).damage_dealt, raw_of(10));
            assert_eq!(of(&state, RANGER).kills, 0);
            assert_eq!(
                frame.deaths,
                vec![Death {
                    victim: UnitId(FOE),
                    killer: UnitId(SKIRMISHER),
                    by_death_throes: false,
                    fall: false,
                    max_hp: Fx::from_int(600),
                }]
            );
        }
    }

    #[test]
    fn r8_11_between_two_multiples_of_15_the_statuses_only_count_down() {
        let mut state = scene(vec![Unit {
            burn_ticks: 44,
            burn_by: UnitId(SKIRMISHER),
            ..poisoned(FOE, UnitKind::Sentinel, 5, 107)
        }]);
        let mut expected = state.clone();
        expected.units[2].poison_ticks = 106;
        expected.units[2].burn_ticks = 43;
        for unit in &mut expected.units {
            unit.unhit_ticks = 1;
        }

        let frame = step_4(&mut state);

        assert_eq!(state, expected);
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r8_11_a_dead_units_poison_and_burn_do_not_count_down() {
        let mut state = scene(vec![Unit {
            alive: false,
            hp: Fx::ZERO,
            burn_ticks: 16,
            burn_by: UnitId(SKIRMISHER),
            ..poisoned(FOE, UnitKind::Sentinel, 5, 16)
        }]);
        let expected = of(&state, FOE);

        let frame = step_4(&mut state);

        assert_eq!(of(&state, FOE), expected);
        assert!(frame.events.is_empty());
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_11_no_value_of_the_generator_is_used() {
        let mut state = scene(vec![Unit {
            burn_ticks: 16,
            burn_by: UnitId(SKIRMISHER),
            ..poisoned(FOE, UnitKind::Sentinel, 5, 16)
        }]);
        let rng = state.rng;
        step_4(&mut state);
        assert_eq!(state.rng, rng);
    }
}
