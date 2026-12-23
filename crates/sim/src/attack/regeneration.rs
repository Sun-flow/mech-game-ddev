//! The healing of Regeneration (SPECS.md rule R21.11).

use crate::data::{Tech, rule_constants};
use crate::state::BattleState;

/// R21.11, in step 4 of tick T: when T is a multiple of 15, the unit at
/// `index`, if it is alive and its owner has Regeneration for its kind,
/// gains 2/100 of its own maximum HP (at its level, R17.7), a Sentinel 1/100
/// (A234), never above it.
pub(super) fn regenerate(state: &mut BattleState, index: usize) {
    let constants = rule_constants();
    if !state.tick.is_multiple_of(constants.regeneration_ticks) {
        return;
    }
    let unit = &state.units[index];
    if !unit.alive || !state.unit_has_tech(unit, Tech::Regeneration) {
        return;
    }
    let max_hp = state.stats_of(unit).max_hp;
    let healed = max_hp.scaled(constants.regeneration.of(unit.kind));
    let unit = &mut state.units[index];
    unit.hp = (unit.hp + healed).min(max_hp);
}

#[cfg(test)]
mod tests {
    use super::super::count_down_timers;
    use crate::data::{Tech, UnitKind};
    use crate::num::Fx;
    use crate::state::{BattleState, LevelledStats, TickFrame, effective_stats_at_level, step};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, of, point, unit, whole};

    /// The four kinds of section 12.3 with 2/100 of their maximum HP at
    /// level 1, the Sentinel with 1/100 (A234), by hand from section 12.1:
    /// 1,500, 2,200, 900 and 900.
    const HEALED: [(UnitKind, i32); 4] = [
        (UnitKind::Bruiser, 30),
        (UnitKind::Sentinel, 22),
        (UnitKind::Dragoon, 18),
        (UnitKind::Seeder, 18),
    ];

    /// Runs step 4 of tick `tick`.
    fn step_4_of(state: &mut BattleState, tick: u32) {
        state.tick = tick;
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
    }

    /// A unit of `kind` of player 0 with 100 HP, whose owner has
    /// Regeneration for it.
    fn hurt(kind: UnitKind) -> BattleState {
        let mut hurt = unit(1, kind, point(500, 500));
        hurt.hp = whole(100);
        let mut state = battle(Vec::new(), vec![hurt]);
        give_techs(&mut state, 0, kind, &[Tech::Regeneration]);
        state
    }

    #[test]
    fn r21_11_a_sentinel_gains_1_hundredth_of_its_maximum_hp_and_the_others_2() {
        for (kind, heals) in HEALED {
            let mut state = hurt(kind);
            step_4_of(&mut state, 15);
            assert_eq!(of(&state, 1).hp, whole(100 + heals), "{kind:?}");
        }
    }

    #[test]
    fn r21_11_it_heals_in_the_ticks_that_are_multiples_of_15_and_in_no_other() {
        let mut state = hurt(UnitKind::Sentinel);
        let mut healed_in = Vec::new();
        for tick in 0..=60 {
            let before = of(&state, 1).hp;
            step_4_of(&mut state, tick);
            if of(&state, 1).hp != before {
                healed_in.push(tick);
            }
        }
        // T is `state.tick` when the tick is stepped, so 0 counts.
        assert_eq!(healed_in, [0, 15, 30, 45, 60]);
        assert_eq!(of(&state, 1).hp, whole(100 + 5 * 22));
    }

    #[test]
    fn r21_11_it_never_heals_above_the_maximum() {
        let mut state = hurt(UnitKind::Sentinel);
        state.units[0].hp = whole(2_200 - 10);
        step_4_of(&mut state, 15);
        assert_eq!(of(&state, 1).hp, whole(2_200));
        step_4_of(&mut state, 30);
        assert_eq!(of(&state, 1).hp, whole(2_200));
    }

    #[test]
    fn r21_11_a_level_2_unit_gains_twice_a_level_1_units_amount() {
        let mut state = hurt(UnitKind::Sentinel);
        state.units[0].level = 2;
        state.players[0].levelled = vec![LevelledStats {
            kind: UnitKind::Sentinel,
            level: 2,
            stats: effective_stats_at_level(UnitKind::Sentinel, &[Tech::Regeneration], 2),
        }];
        step_4_of(&mut state, 15);
        assert_eq!(of(&state, 1).hp, whole(100 + 44));
    }

    #[test]
    fn r21_11_it_needs_the_owners_tech_for_that_kind() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Sentinel, point(500, 300)),
                unit(SLOT_1 | 1, UnitKind::Sentinel, point(500, 900)),
            ],
        );
        state.units[0].hp = whole(100);
        state.units[1].hp = whole(100);
        // Player 0 has it for its Bruisers, player 1 for its Sentinels.
        give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::Regeneration]);
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::Regeneration]);
        step_4_of(&mut state, 15);
        assert_eq!(of(&state, 1).hp, whole(100));
        assert_eq!(of(&state, SLOT_1 | 1).hp, whole(122));
    }

    #[test]
    fn r21_11_it_cancels_one_stack_of_poison_and_comes_after_it() {
        let mut state = hurt(UnitKind::Sentinel);
        let sentinel = &mut state.units[0];
        sentinel.hp = whole(22);
        sentinel.poison_stacks = 1;
        // Falls to 15, a multiple of 15, so its damage of 22 is due.
        sentinel.poison_ticks = 16;
        step_4_of(&mut state, 15);
        // The poison comes first and takes the last 22 HP: a dead unit is
        // not healed.
        assert!(!of(&state, 1).alive);
        assert_eq!(of(&state, 1).hp, Fx::ZERO);

        let mut state = hurt(UnitKind::Sentinel);
        state.units[0].poison_stacks = 1;
        state.units[0].poison_ticks = 16;
        step_4_of(&mut state, 15);
        assert_eq!(of(&state, 1).hp, whole(100));
    }

    #[test]
    fn r21_11_through_the_whole_tick_it_heals_in_ticks_0_15_and_30() {
        let mut state = hurt(UnitKind::Sentinel);
        // An enemy out of reach, so that the battle goes on.
        let foe = unit(SLOT_1 | 1, UnitKind::Artillery, point(500, 1_600));
        state.units.push(foe);
        state.units[1].cooldown = whole(1_000);
        let mut frame = TickFrame::default();
        let hp_after = |ticks: u32, state: &mut BattleState, frame: &mut TickFrame| {
            for _ in 0..ticks {
                step(state, frame);
            }
            of(state, 1).hp
        };
        // The first call of `step` is tick 0, the sixteenth tick 15.
        assert_eq!(hp_after(1, &mut state, &mut frame), whole(122));
        assert_eq!(hp_after(14, &mut state, &mut frame), whole(122));
        assert_eq!(hp_after(1, &mut state, &mut frame), whole(144));
        assert_eq!(hp_after(15, &mut state, &mut frame), whole(166));
    }

    #[test]
    fn r21_11_a_frozen_unit_heals_too() {
        let mut state = hurt(UnitKind::Dragoon);
        state.units[0].frozen_ticks = 10;
        step_4_of(&mut state, 15);
        assert_eq!(of(&state, 1).hp, whole(118));
    }
}
