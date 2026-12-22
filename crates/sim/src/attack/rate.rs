//! The attack rate and the attack interval (SPECS.md section 8.5).

use crate::data::{Card, Tech, UnitKind, rule_constants};
use crate::num::{Fx, Ratio};
use crate::state::{BattleState, Unit};

/// R8.6: the Entrench stack count of a unit: `min(still_ticks / 30, 4)`.
pub(crate) fn entrench_stacks(unit: &Unit) -> u32 {
    let constants = rule_constants();
    let stacks = unit.still_ticks / constants.entrench_ticks_per_stack;
    u32::from(stacks.min(constants.entrench_max_stacks))
}

/// Section 8.5, "attack rate": a unit's attacks per second at the moment it
/// attacks: its stat, changed by Berserker rage, Entrench, Expendable and
/// the card Adrenaline, in that order.
fn attacks_per_second(state: &BattleState, unit: &Unit) -> Fx {
    let constants = rule_constants();
    let stats = state.stats_of(unit);
    let mut rate = stats.attacks_per_second;

    // 1. Berserker rage: x (2 x max + 3 x (max - HP)) / (2 x max), with the
    // 3/2 of the data table. Every kind's maximum HP is above zero.
    if unit.kind == UnitKind::Berserker && stats.max_hp > Fx::ZERO {
        let max_hp = i64::from(stats.max_hp.raw());
        let missing = (max_hp - i64::from(unit.hp.raw())).max(0);
        let Ratio { n, d } = constants.berserker_rage;
        rate = rate.ratio(d * max_hp + n * missing, d * max_hp);
    }
    // 2. Entrench.
    if state.unit_has_tech(unit, Tech::Entrench) {
        rate = with_stacks(
            rate,
            constants.entrench_rate_per_stack,
            entrench_stacks(unit),
        );
    }
    // 3. Expendable.
    if unit.expendable_stacks > 0 {
        rate = with_stacks(
            rate,
            constants.expendable_rate_per_stack,
            u32::from(unit.expendable_stacks),
        );
    }
    // 4. Adrenaline (R20.21).
    if state.tick < constants.adrenaline_ticks && state.holds_card(unit.owner, Card::Adrenaline) {
        rate = rate.scaled(constants.adrenaline_rate);
    }
    rate
}

/// `rate` x (1 + `per_stack` x `stacks`), as one fraction (R6.10): with 3/25
/// per stack, x (25 + 3 x stacks) / 25.
fn with_stacks(rate: Fx, per_stack: Ratio, stacks: u32) -> Fx {
    rate.ratio(per_stack.d + per_stack.n * i64::from(stacks), per_stack.d)
}

/// Section 8.5: the attack interval for a rate: `(30 << 32) / raw rate` in
/// `i64`, truncated; a raw `Fx` number of ticks. The rate is above zero.
fn attack_interval(attacks_per_second: Fx) -> Fx {
    let rate = i64::from(attacks_per_second.raw());
    if rate <= 0 {
        // No rule produces such a rate; a unit that had one would never
        // attack again.
        return Fx::MAX;
    }
    let ticks = i64::from(rule_constants().ticks_per_second);
    Fx::saturating_from_raw((ticks << (2 * Fx::FRACTION_BITS)) / rate)
}

/// R8.11, sub-step 1, and R8.7: the unit at `index` pays for an attack, a
/// launch or an interception: its cooldown rises by the attack interval at
/// the rate the unit has now. Steps 5 and 6 call it.
pub(crate) fn pay_cooldown(state: &mut BattleState, index: usize) {
    let interval = attack_interval(attacks_per_second(state, &state.units[index]));
    state.units[index].cooldown += interval;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Tech, UnitKind};
    use crate::testing::{battle, give_cards, give_techs, point, unit};

    fn raw(value: i32) -> Fx {
        Fx::from_raw(value)
    }

    /// The rate of one unit of `kind` owned by player 0 with `bought`, after
    /// `change` has been applied to the unit.
    fn rate_of(kind: UnitKind, bought: &[Tech], change: impl Fn(&mut Unit)) -> Fx {
        let mut state = battle(Vec::new(), vec![unit(1, kind, point(100, 100))]);
        give_techs(&mut state, 0, kind, bought);
        change(&mut state.units[0]);
        attacks_per_second(&state, &state.units[0])
    }

    #[test]
    fn r8_6_one_entrench_stack_per_30_ticks_held_at_most_4() {
        let mut held = unit(1, UnitKind::Ranger, point(100, 100));
        for (still_ticks, stacks) in [
            (0, 0),
            (29, 0),
            (30, 1),
            (59, 1),
            (60, 2),
            (95, 3),
            (119, 3),
            (120, 4),
        ] {
            held.still_ticks = still_ticks;
            assert_eq!(entrench_stacks(&held), stacks, "{still_ticks} ticks");
        }
    }

    #[test]
    fn examples_2_to_5_and_18_the_attack_interval_is_30_ticks_divided_by_the_rate() {
        // Example 2: a Sentinel (0.8) and a Dragoon (0.55).
        assert_eq!(attack_interval(raw(52_429)), raw(2_457_590));
        assert_eq!(attack_interval(raw(36_045)), raw(3_574_671));
        // Example 3: a Berserker at half HP.
        assert_eq!(attack_interval(raw(114_688)), raw(1_123_474));
        // Example 4: a Ranger with 3 stacks and a Skirmisher with 4.
        assert_eq!(attack_interval(raw(66_846)), raw(1_927_550));
        assert_eq!(attack_interval(raw(193_986)), raw(664_218));
        // Example 5: a Chaff with 3 Expendable stacks.
        assert_eq!(attack_interval(raw(142_540)), raw(903_949));
        // Example 18: an Interceptor (1.2).
        assert_eq!(attack_interval(raw(78_643)), raw(1_638_404));
        // Whole numbers of ticks: 1.5 per second is 20 ticks, 1 is 30.
        assert_eq!(attack_interval(raw(98_304)), Fx::from_int(20));
        assert_eq!(attack_interval(Fx::ONE), Fx::from_int(30));
    }

    #[test]
    fn a_rate_of_zero_or_below_which_no_rule_produces_gives_the_longest_interval() {
        assert_eq!(attack_interval(Fx::ZERO), Fx::MAX);
        assert_eq!(attack_interval(raw(-1)), Fx::MAX);
        // A rate too small for the interval to fit saturates.
        assert_eq!(attack_interval(raw(1)), Fx::MAX);
    }

    #[test]
    fn section_8_5_a_unit_without_rage_or_stacks_attacks_at_its_stat() {
        assert_eq!(rate_of(UnitKind::Sentinel, &[], |_| {}), raw(52_429));
        // Lost HP changes nothing for a kind other than the Berserker.
        let hurt = |unit: &mut Unit| unit.hp = Fx::from_int(300);
        assert_eq!(rate_of(UnitKind::Striker, &[], hurt), raw(81_920));
        // The stat is the effective one (example 6: Rapid Fire).
        assert_eq!(
            rate_of(UnitKind::Striker, &[Tech::RapidFire], |_| {}),
            raw(108_134)
        );
    }

    #[test]
    fn example_3_berserker_rage_rises_in_a_straight_line_to_two_and_a_half_times() {
        let at = |hp: i32| rate_of(UnitKind::Berserker, &[], |unit| unit.hp = Fx::from_int(hp));
        assert_eq!(at(1_000), raw(98_304));
        assert_eq!(at(500), raw(172_032));
        assert_eq!(at(0), raw(245_760));
        // 98,304 x (2,000 + 3 x 999) / 2,000 = 245,612.544.
        assert_eq!(at(1), raw(245_612));
    }

    #[test]
    fn example_4_entrench_adds_three_twenty_fifths_per_stack_with_the_tech() {
        let held = |ticks: u16| move |unit: &mut Unit| unit.still_ticks = ticks;
        assert_eq!(
            rate_of(UnitKind::Ranger, &[Tech::Entrench], held(95)),
            raw(66_846)
        );
        assert_eq!(
            rate_of(UnitKind::Skirmisher, &[Tech::Entrench], held(120)),
            raw(193_986)
        );
        assert_eq!(
            rate_of(UnitKind::Ranger, &[Tech::Entrench], held(29)),
            raw(49_152)
        );
        // Without the tech, holding position changes nothing.
        assert_eq!(rate_of(UnitKind::Ranger, &[], held(95)), raw(49_152));
        assert_eq!(
            rate_of(UnitKind::Ranger, &[Tech::Pierce], held(95)),
            raw(49_152)
        );
    }

    #[test]
    fn entrench_owned_for_another_kind_does_not_count() {
        let mut state = battle(Vec::new(), vec![unit(1, UnitKind::Ranger, point(100, 100))]);
        give_techs(&mut state, 0, UnitKind::Skirmisher, &[Tech::Entrench]);
        state.units[0].still_ticks = 95;
        assert_eq!(attacks_per_second(&state, &state.units[0]), raw(49_152));
    }

    #[test]
    fn example_5_expendable_adds_three_twentieths_per_stack() {
        let stacks = |n: u8| move |unit: &mut Unit| unit.expendable_stacks = n;
        assert_eq!(rate_of(UnitKind::Chaff, &[], stacks(3)), raw(142_540));
        // 98,304 x 23 / 20 = 113,049.6.
        assert_eq!(rate_of(UnitKind::Chaff, &[], stacks(1)), raw(113_049));
        assert_eq!(rate_of(UnitKind::Chaff, &[], stacks(0)), raw(98_304));
    }

    #[test]
    fn section_8_5_entrench_is_applied_before_expendable() {
        // 131,072 x 28 / 25 = 146,800.64, cut to 146,800; x 23 / 20 = 168,820.
        // The other order gives 150,732 x 28 / 25 = 168,819.84, cut to 168,819.
        let rate = rate_of(UnitKind::Skirmisher, &[Tech::Entrench], |unit| {
            unit.still_ticks = 30;
            unit.expendable_stacks = 1;
        });
        assert_eq!(rate, raw(168_820));
    }

    #[test]
    fn section_8_5_rage_is_applied_before_expendable() {
        let rate = rate_of(UnitKind::Berserker, &[], |unit| {
            unit.hp = Fx::from_int(333);
            unit.expendable_stacks = 3;
        });
        // 98,304 x (2,000 + 3 x 667) / 2,000 = 196,657.152, cut to 196,657;
        // x 29 / 20 = 285,152.65, cut to 285,152. The other order gives
        // 142,540 x 4,001 / 2,000 = 285,151.27, cut to 285,151.
        assert_eq!(rate, raw(285_152));
    }
    /// The rate at `tick` of one unit of `kind` whose owner holds
    /// Adrenaline, after `change`.
    fn rate_with_adrenaline(kind: UnitKind, tick: u32, change: impl Fn(&mut Unit)) -> Fx {
        let mut state = battle(Vec::new(), vec![unit(1, kind, point(100, 100))]);
        give_cards(&mut state, 0, &[Card::Adrenaline]);
        state.tick = tick;
        change(&mut state.units[0]);
        attacks_per_second(&state, &state.units[0])
    }

    #[test]
    fn example_25_adrenaline_is_a_quarter_more_in_the_first_150_ticks() {
        let striker = |tick| rate_with_adrenaline(UnitKind::Striker, tick, |_| {});
        assert_eq!(striker(0), raw(102_400));
        assert_eq!(striker(149), raw(102_400));
        assert_eq!(attack_interval(striker(149)), raw(1_258_291));
        assert_eq!(striker(150), raw(81_920));
        assert_eq!(attack_interval(striker(150)), raw(1_572_864));
        // Without the card tick 0 is like any other.
        assert_eq!(rate_of(UnitKind::Striker, &[], |_| {}), raw(81_920));
    }

    #[test]
    fn r20_21_adrenaline_comes_after_expendable() {
        // 98,304 x 23 / 20 = 113,049 (113,049.6 cut), x 5/4 = 141,311
        // (141,311.25 cut). The other order gives 122,880 x 23 / 20 =
        // 141,312.
        let rate = rate_with_adrenaline(UnitKind::Chaff, 0, |unit| unit.expendable_stacks = 1);
        assert_eq!(rate, raw(141_311));
    }

    #[test]
    fn r20_21_a_launch_and_an_interception_pay_adrenalines_interval() {
        // A Seeder: 16,384 raw x 5/4 = 20,480, 96 ticks instead of 120. An
        // Interceptor: 78,643 x 5/4 = 98,303 (98,303.75 cut), an interval
        // of 1,310,733 raw.
        for (kind, interval) in [
            (UnitKind::Seeder, Fx::from_int(96)),
            (UnitKind::Interceptor, raw(1_310_733)),
        ] {
            let mut state = battle(Vec::new(), vec![unit(1, kind, point(100, 100))]);
            give_cards(&mut state, 0, &[Card::Adrenaline]);
            pay_cooldown(&mut state, 0);
            assert_eq!(state.units[0].cooldown, interval, "{kind:?}");
        }
    }
}
