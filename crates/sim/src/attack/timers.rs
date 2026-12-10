//! Tick step 4: timers (SPECS.md rule R8.11).

use crate::num::Fx;
use crate::state::BattleState;

/// Step 4, timers: every living unit's cooldown and Expendable timer count
/// down (R8.11).
pub fn count_down_timers(state: &mut BattleState) {
    for unit in state.units.iter_mut().filter(|unit| unit.alive) {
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
    }
}

#[cfg(test)]
mod tests {
    use super::super::damage::testing::{battle, point, unit};
    use super::*;
    use crate::data::UnitKind;
    use crate::num::Fx;
    use crate::state::Unit;

    fn one_unit(change: impl Fn(&mut Unit)) -> BattleState {
        let mut state = battle(Vec::new(), vec![unit(1, UnitKind::Chaff, point(100, 100))]);
        change(&mut state.units[0]);
        state
    }

    fn cooldown_after_step_4(raw_before: i32) -> i32 {
        let mut state = one_unit(|unit| unit.cooldown = Fx::from_raw(raw_before));
        count_down_timers(&mut state);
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

        count_down_timers(&mut state);
        assert_eq!(state.units[0].expendable_ticks, 1);
        assert_eq!(state.units[0].expendable_stacks, 3);

        count_down_timers(&mut state);
        assert_eq!(state.units[0].expendable_ticks, 0);
        assert_eq!(state.units[0].expendable_stacks, 0);

        count_down_timers(&mut state);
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
            count_down_timers(&mut state);
        }
        assert_eq!(state.units[0].expendable_stacks, 2);
        count_down_timers(&mut state);
        assert_eq!(state.units[0].expendable_stacks, 0);
    }

    #[test]
    fn r8_11_only_the_two_timers_change() {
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

        count_down_timers(&mut state);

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

        count_down_timers(&mut state);

        assert_eq!(state, before);
    }
}
