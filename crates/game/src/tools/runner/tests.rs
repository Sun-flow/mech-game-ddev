//! SPECS.md section 5.4 step 3, 6.8, R6.28 and 13.7 (fault injection): a
//! battle `game` shows itself.

use sim::state::{TickFrame, step};
use sim::{BattleState, Fx, TechLevels, UnitKind, WallLayoutId};
use ui::debug::{SandboxSetup, SandboxSide};

use super::{Runner, digest_of};
use crate::tools::sandbox::build_battle;

/// A small battle: two Strikers' packs against two Sentinels' packs.
fn small_battle() -> BattleState {
    let mut sides = [SandboxSide {
        packs: [0; UnitKind::COUNT],
        techs: [TechLevels::NONE; UnitKind::COUNT],
    }; 2];
    sides[0].packs[UnitKind::Striker as usize] = 2;
    sides[1].packs[UnitKind::Sentinel as usize] = 2;
    let setup = SandboxSetup {
        sides,
        seed: 11,
        wall_layout: WallLayoutId::NONE,
    };
    build_battle(&setup).1
}

/// The battle run by `sim` alone for `ticks` ticks, with no fault.
fn clean_after(ticks: u32) -> BattleState {
    let mut battle = small_battle();
    let mut frame = TickFrame::default();
    for _ in 0..ticks {
        step(&mut battle, &mut frame);
    }
    battle
}

/// Section 13.7: "for 0: when the battle is created", before the tick-0
/// digest: the lowest-ID living unit has 1 raw unit more HP.
#[test]
fn section_13_7_a_fault_at_tick_0_comes_before_the_tick_0_digest() {
    let clean = small_battle();
    let faulty = Runner::new(small_battle(), Some(0));
    let first = clean.units.first().expect("a unit");
    let faulty_first = faulty.battle().units.first().expect("a unit");
    assert_eq!(faulty_first.id, first.id);
    assert_eq!(faulty_first.hp, Fx::from_raw(first.hp.raw() + 1));
    for (clean_unit, faulty_unit) in clean.units.iter().zip(&faulty.battle().units).skip(1) {
        assert_eq!(clean_unit, faulty_unit, "only the lowest-ID unit changes");
    }
    assert_eq!(faulty.last_digest().tick, 0);
    assert_eq!(faulty.last_digest().digest, digest_of(faulty.battle()));
    assert_ne!(faulty.last_digest().digest, digest_of(&clean));
    assert_eq!(
        Runner::new(small_battle(), None).last_digest().digest,
        digest_of(&clean)
    );
}

/// Section 13.7: the fault is applied "when the state's tick count becomes
/// TICK": after the tick that makes it TICK, and nothing before.
#[test]
fn section_13_7_a_fault_at_tick_t_comes_when_the_tick_count_becomes_t() {
    let mut runner = Runner::new(small_battle(), Some(5));
    for _ in 0..4 {
        runner.step_once(None);
    }
    assert_eq!(runner.battle(), &clean_after(4), "nothing before tick 5");
    runner.step_once(None);
    let clean = clean_after(5);
    assert_eq!(runner.battle().tick, 5);
    let living = clean.units.iter().find(|unit| unit.alive).expect("a unit");
    let changed = runner.battle().unit(living.id).expect("the same unit");
    assert_eq!(changed.hp, Fx::from_raw(living.hp.raw() + 1));
}

/// Section 5.4, step 3: one tick per 1/30 s at the speed, at most the
/// frame's limit; the sandbox's limit is 32 (section 13.7).
#[test]
fn section_5_4_a_frame_runs_the_ticks_due_up_to_its_limit() {
    let mut runner = Runner::new(small_battle(), None);
    // 100 ms at 1x is 3 ticks.
    assert_eq!(runner.advance(100, 1, 8, None).ticks, 3);
    // A second at 1x is 30 ticks, of which 8 run.
    assert_eq!(runner.advance(1_000, 1, 8, None).ticks, 8);
    // A second at 16x with the sandbox's limit.
    assert_eq!(runner.advance(1_000, 16, 32, None).ticks, 32);
    // A pause counts no time.
    assert_eq!(runner.advance(1_000, 0, 32, None).ticks, 0);
    assert_eq!(runner.battle().tick, 43);
}

/// Section 13.3: a battle that never finished stops at the tick it had
/// reached.
#[test]
fn section_13_3_a_battle_stops_at_the_tick_given() {
    let mut runner = Runner::new(small_battle(), None);
    assert_eq!(runner.advance(1_000, 4, 8, Some(5)).ticks, 5);
    assert!(runner.is_done(Some(5)));
    assert_eq!(runner.step_once(Some(5)).ticks, 0);
    assert_eq!(runner.battle().tick, 5);
}

/// R6.28: a digest after every tick whose new tick count is a multiple of
/// 30; section 6.8: the positions one tick back.
#[test]
fn r6_28_the_last_digest_follows_every_30_ticks() {
    let mut runner = Runner::new(small_battle(), None);
    for _ in 0..29 {
        runner.step_once(None);
    }
    assert_eq!(runner.last_digest().tick, 0);
    let before: Vec<_> = runner
        .battle()
        .units
        .iter()
        .map(|unit| (unit.id, unit.pos))
        .collect();
    runner.step_once(None);
    assert_eq!(runner.last_digest().tick, 30);
    assert_eq!(runner.last_digest().digest, digest_of(&clean_after(30)));
    assert_eq!(runner.previous_positions(), before.as_slice());
}
