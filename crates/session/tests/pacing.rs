//! Battle pacing: ticks per frame from real time (SPECS.md section 5.4, step
//! 3, rule R7.18 and section 6.8). Expected values are hand calculations: one
//! tick takes 1/30 s of real time at 1x, so `elapsed` milliseconds at speed
//! `s` are `elapsed x 30 x s / 1000` ticks.

use proptest::prelude::*;
use session::match_flow::BattlePacer;
use session::view::TickFraction;

/// The cap of a match (section 5.4, step 3).
const MOST: u32 = BattlePacer::MAX_TICKS_PER_FRAME;

/// Whether `fraction` is `thousandths` / 1000 of a tick, whatever unit the
/// pacer counts in.
fn is_thousandths(fraction: TickFraction, thousandths: u64) -> bool {
    u64::from(fraction.numerator) * 1_000 == thousandths * u64::from(fraction.denominator)
}

/// Section 5.4, step 3: "one tick for every 1/30 s accumulated". 33 ms are
/// 0.99 ticks, 34 ms are 1.02.
#[test]
fn section_5_4_one_tick_for_every_thirtieth_of_a_second() {
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(33, 1, MOST), 0, "33 ms: 0.99 ticks");
    assert_eq!(pacer.ticks_due(1, 1, MOST), 1, "34 ms: 1.02 ticks");
    // 0.02 ticks are kept: 33 ms more make 1.01.
    assert_eq!(pacer.ticks_due(33, 1, MOST), 1, "67 ms: 2.01 ticks");

    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(100, 1, MOST), 3, "100 ms: 3 ticks");
    assert_eq!(pacer.ticks_due(200, 1, MOST), 6, "200 ms: 6 ticks");
}

/// A frame in which no time passed runs no tick.
#[test]
fn section_5_4_no_time_runs_no_tick() {
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(0, 1, MOST), 0);
    assert_eq!(pacer.ticks_due(0, 4, MOST), 0);
}

/// R7.18: speed changes how many ticks run per second of real time: 100 ms
/// are 3 ticks at 1x, 6 at 2x and 12 at 4x (of which a frame runs 8).
#[test]
fn r7_18_speed_multiplies_the_ticks_per_second() {
    assert_eq!(BattlePacer::default().ticks_due(100, 1, MOST), 3);
    assert_eq!(BattlePacer::default().ticks_due(100, 2, MOST), 6);
    assert_eq!(BattlePacer::default().ticks_due(50, 4, MOST), 6);
    assert_eq!(BattlePacer::default().ticks_due(100, 4, MOST), 8);
}

/// Section 5.4, step 3: "at most 8 ticks per frame; time beyond that is
/// dropped, so a slow frame never causes a burst". Ten seconds are 300
/// ticks: 8 run, and nothing of the rest comes back in the next frames.
#[test]
fn section_5_4_at_most_eight_ticks_and_the_rest_is_dropped() {
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(10_000, 1, MOST), 8);
    assert_eq!(pacer.ticks_due(0, 1, MOST), 0, "the dropped time is gone");
    assert_eq!(pacer.ticks_due(33, 1, MOST), 0, "no fraction of it is kept");
    assert_eq!(pacer.ticks_due(1, 1, MOST), 1);
}

/// Exactly the cap is not beyond it: 8 ticks and a fraction keep the
/// fraction. 270 ms are 8.1 ticks.
#[test]
fn section_5_4_exactly_the_cap_keeps_its_fraction() {
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(270, 1, MOST), 8);
    assert!(is_thousandths(pacer.tick_fraction(1), 100));
    // 0.1 + 0.9 ticks.
    assert_eq!(pacer.ticks_due(30, 1, MOST), 1);
}

/// Section 13.7: the sandbox paces with the same type, at up to 16x, and
/// there "up to 32 ticks may run per frame". 100 ms at 16x are 48 ticks.
#[test]
fn section_13_7_the_sandbox_runs_up_to_32_ticks_per_frame() {
    assert_eq!(BattlePacer::default().ticks_due(100, 16, 32), 32);
    assert_eq!(BattlePacer::default().ticks_due(50, 16, 32), 24);
    assert_eq!(BattlePacer::default().ticks_due(100, 8, 32), 24);
}

/// Section 6.8: the fraction of a tick that has passed since the latest
/// tick. A new battle has 0; 50 ms at 1x are 1.5 ticks, so half a tick is
/// left; the fraction is always below 1 and its denominator above zero.
#[test]
fn section_6_8_the_fraction_of_a_tick_since_the_latest_tick() {
    let mut pacer = BattlePacer::default();
    let fresh = pacer.tick_fraction(1);
    assert!(fresh.denominator > 0);
    assert_eq!(fresh.numerator, 0);

    assert_eq!(pacer.ticks_due(50, 1, MOST), 1);
    assert!(is_thousandths(pacer.tick_fraction(1), 500));

    // 33 ms at 1x: 0.99 of a tick, and no tick yet.
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(33, 1, MOST), 0);
    assert!(is_thousandths(pacer.tick_fraction(1), 990));

    // After a frame that hit the cap nothing is left.
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(5_000, 2, MOST), 8);
    assert_eq!(pacer.tick_fraction(2).numerator, 0);
}

/// Section 4.1: while a battle is paused no time is added, so the pacer is
/// where it was: the caller hands it nothing, and the fraction stays.
#[test]
fn section_4_1_a_paused_battle_keeps_its_fraction() {
    let mut pacer = BattlePacer::default();
    assert_eq!(pacer.ticks_due(20, 1, MOST), 0);
    let before = pacer.tick_fraction(1);
    assert_eq!(pacer.ticks_due(0, 1, MOST), 0);
    assert_eq!(pacer.tick_fraction(1), before);
    assert!(is_thousandths(before, 600));
}

/// A new battle starts with a new pacer: the default has nothing accumulated.
#[test]
fn a_new_pacer_has_nothing_accumulated() {
    let mut used = BattlePacer::default();
    assert_eq!(used.ticks_due(20, 1, MOST), 0);
    let mut fresh = BattlePacer::default();
    assert_eq!(fresh.ticks_due(20, 1, MOST), 0, "0.6 ticks, not 1.2");
    assert_eq!(used.ticks_due(20, 1, MOST), 1);
}

proptest! {
    /// Over frames that never reach the cap no time is lost and none is
    /// invented: the ticks run are the whole ticks of the total time, and
    /// the fraction is what is left of it.
    #[test]
    fn frames_below_the_cap_lose_no_time(
        frames in proptest::collection::vec(0u64..=60, 1..200),
        speed in prop_oneof![Just(1u32), Just(2u32), Just(4u32)],
    ) {
        // 60 ms at 4x are 7.2 ticks, and with up to 0.999 left over the
        // most a frame can owe is 8.199: the cap of 8 could be reached, so
        // the frames are run with a cap that cannot be.
        let mut pacer = BattlePacer::default();
        let mut ticks = 0u64;
        let mut total_ms = 0u64;
        for frame in frames {
            total_ms += frame;
            ticks += u64::from(pacer.ticks_due(frame, speed, 32));
        }
        let thousandths = total_ms * 30 * u64::from(speed);
        prop_assert_eq!(ticks, thousandths / 1_000);
        prop_assert!(is_thousandths(pacer.tick_fraction(speed), thousandths % 1_000));
    }

    /// A frame never runs more than the cap, and the fraction stays below 1.
    #[test]
    fn a_frame_never_runs_more_than_the_cap(
        frames in proptest::collection::vec(0u64..=100_000, 1..50),
        speed in prop_oneof![Just(1u32), Just(2u32), Just(4u32)],
    ) {
        let mut pacer = BattlePacer::default();
        for frame in frames {
            prop_assert!(pacer.ticks_due(frame, speed, MOST) <= MOST);
            let fraction = pacer.tick_fraction(speed);
            prop_assert!(fraction.denominator > 0);
            prop_assert!(fraction.numerator < fraction.denominator);
        }
    }
}
