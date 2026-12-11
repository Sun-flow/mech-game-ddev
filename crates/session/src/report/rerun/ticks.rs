//! Running a battle tick by tick, as every battle on a client runs (SPECS.md
//! sections 6.6 and 13.7).

use sim::BattleState;
use sim::data::rule_constants;
use sim::state::{BattleStatus, TickFrame, step};

use crate::match_flow::corrupt_if_due;

/// Runs `battle` from its creation. `visit` sees the state at tick 0 and
/// after every tick, with whether the battle is over; the run stops when it
/// is, or when `visit` answers `false`.
///
/// Section 13.7: with `corrupt_tick`, the fault is applied when the tick
/// count becomes that tick, before `visit` sees the state (for 0: before the
/// first visit). The battle ends by tick 2,700 at the latest (R8.15), and
/// the run never takes more ticks than that.
pub(super) fn drive(
    battle: &mut BattleState,
    corrupt_tick: Option<u32>,
    mut visit: impl FnMut(&BattleState, bool) -> bool,
) {
    let corrupt = |battle: &mut BattleState| {
        if let Some(tick) = corrupt_tick {
            corrupt_if_due(battle, tick);
        }
    };
    corrupt(battle);
    if !visit(battle, false) {
        return;
    }
    let mut frame = TickFrame::default();
    for _ in 0..rule_constants().longest_battle_ticks {
        let over = step(battle, &mut frame) == BattleStatus::Over;
        corrupt(battle);
        if !visit(battle, over) || over {
            return;
        }
    }
}

/// Runs `battle` to its end and returns its final state.
pub(super) fn run_to_end(mut battle: BattleState, corrupt_tick: Option<u32>) -> BattleState {
    drive(&mut battle, corrupt_tick, |_, _| true);
    battle
}
