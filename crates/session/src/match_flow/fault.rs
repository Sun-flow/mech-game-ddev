//! The fault-injection hook (SPECS.md section 13.7).
//!
//! Owned by package 21, which fills in the body in this file.

use sim::{BattleState, Fx};

/// Section 13.7, "Fault injection": if `battle.tick` equals `corrupt_tick`,
/// adds 1 raw unit to the HP of the lowest-ID living unit; if no unit is
/// alive then, nothing happens.
///
/// It exists to exercise the mismatch path in a two-client match (HR3, LG3).
/// The caller calls it when the state's tick count becomes that tick and
/// before that tick's digest is taken: after creating the battle, for tick
/// 0, and after every tick. Every battle on a client started with
/// `--debug-corrupt` goes through it: the match, a replay, and the re-run
/// for a mismatch report.
pub fn corrupt_if_due(battle: &mut BattleState, corrupt_tick: u32) {
    if battle.tick != corrupt_tick {
        return;
    }
    // The units are kept in ascending ID order (section 6.5), so the first
    // living one has the lowest ID.
    if let Some(unit) = battle.units.iter_mut().find(|unit| unit.alive) {
        unit.hp = Fx::from_raw(unit.hp.raw().saturating_add(1));
    }
}
