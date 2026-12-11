//! SPECS.md rule R5.3 and sections 5.4, 12.11 and 13.7: the clock, the
//! frame-rate cap and the times of the debug overlay.

use super::{Clock, FramePacer, FrameTimes, TickTimes, frame_interval_us};

#[test]
fn the_clock_counts_from_the_start_of_the_program_and_never_goes_back() {
    let clock = Clock::start();
    let first = clock.now_us();
    std::thread::sleep(std::time::Duration::from_millis(2));
    let second = clock.now_us();
    assert!(second >= first + 2_000, "{first} then {second}");
    // A program that has just started is nowhere near a minute old.
    assert!(first < 60_000_000);
}

#[test]
fn the_first_frame_only_sets_the_clock() {
    // Time passes from one frame to the next (Q94): before the first frame
    // there is no "since".
    let mut times = FrameTimes::default();
    let first = times.advance(5_000_000);
    assert_eq!(first.dt_s, 0.0);
    assert_eq!(first.now_ms, 5_000);
    assert_eq!(times.frame_us(), 0);
}

#[test]
fn a_frame_is_handed_the_real_time_since_the_one_before() {
    let mut times = FrameTimes::default();
    let _ = times.advance(1_000_000);
    let second = times.advance(1_016_667);
    assert!((second.dt_s - 0.016_667).abs() < 1e-6, "{}", second.dt_s);
    assert_eq!(second.now_ms, 1_016);
    assert_eq!(times.frame_us(), 16_667);
    let third = times.advance(1_116_667);
    assert!((third.dt_s - 0.1).abs() < 1e-6, "{}", third.dt_s);
    assert_eq!(times.frame_us(), 100_000);
}

#[test]
fn time_that_goes_back_counts_as_no_time() {
    let mut times = FrameTimes::default();
    let _ = times.advance(2_000_000);
    let back = times.advance(1_500_000);
    assert_eq!(back.dt_s, 0.0);
    // The session's clock never goes back (R5.3).
    assert_eq!(back.now_ms, 2_000);
}

#[test]
fn the_cap_is_one_frame_every_nth_of_a_second() {
    assert_eq!(frame_interval_us(0), None);
    assert_eq!(frame_interval_us(30), Some(33_333));
    assert_eq!(frame_interval_us(60), Some(16_666));
    assert_eq!(frame_interval_us(144), Some(6_944));
    assert_eq!(frame_interval_us(360), Some(2_777));
}

#[test]
fn a_cap_below_30_is_read_as_30_and_one_above_360_as_360() {
    // Section 12.11: "0 is off; otherwise 30 to 360 (1 to 29 are read as
    // 30)".
    for cap in [1, 15, 29] {
        assert_eq!(frame_interval_us(cap), frame_interval_us(30), "{cap}");
    }
    assert_eq!(frame_interval_us(1000), frame_interval_us(360));
}

#[test]
fn with_no_cap_every_moment_is_time_for_a_frame() {
    let mut pacer = FramePacer::default();
    assert_eq!(pacer.due_us(0, 123), 123);
    pacer.frame_started(0, 123);
    assert_eq!(pacer.due_us(0, 124), 124);
}

#[test]
fn with_a_cap_the_next_frame_waits_for_its_turn() {
    let mut pacer = FramePacer::default();
    // The first frame is due at once.
    assert_eq!(pacer.due_us(60, 1_000_000), 1_000_000);
    pacer.frame_started(60, 1_000_000);
    assert_eq!(pacer.due_us(60, 1_000_100), 1_016_666);
    assert_eq!(pacer.due_us(60, 1_016_000), 1_016_666);
    // Once it is due, it is due now.
    assert_eq!(pacer.due_us(60, 1_017_000), 1_017_000);
}

#[test]
fn a_frame_that_starts_a_little_late_does_not_push_the_next_one_back() {
    // The turns stay on the cap's beat, so the rate does not sag below it.
    let mut pacer = FramePacer::default();
    pacer.frame_started(60, 1_000_000);
    pacer.frame_started(60, 1_017_000);
    assert_eq!(pacer.due_us(60, 1_017_100), 1_033_332);
}

#[test]
fn a_frame_that_starts_very_late_starts_the_beat_again() {
    // A slow frame is never followed by a burst.
    let mut pacer = FramePacer::default();
    pacer.frame_started(60, 1_000_000);
    pacer.frame_started(60, 1_500_000);
    assert_eq!(pacer.due_us(60, 1_500_100), 1_516_666);
}

#[test]
fn a_changed_cap_takes_effect_at_the_next_frame() {
    let mut pacer = FramePacer::default();
    pacer.frame_started(60, 1_000_000);
    assert_eq!(pacer.due_us(30, 1_000_100), 1_033_333);
    assert_eq!(pacer.due_us(0, 1_000_100), 1_000_100);
}

#[test]
fn the_tick_time_is_the_updates_time_shared_among_its_ticks() {
    // Section 13.7: "`game` times the ticks, since `session` reads no
    // clock".
    let mut ticks = TickTimes::default();
    assert_eq!(ticks.last_us(), 0);
    assert_eq!(ticks.average_us(), 0);
    ticks.record(1, 300);
    assert_eq!(ticks.last_us(), 300);
    assert_eq!(ticks.average_us(), 300);
    // An update that ran 4 ticks in 800 microseconds: 200 each.
    ticks.record(4, 800);
    assert_eq!(ticks.last_us(), 200);
    // (300 + 4 x 200) / 5.
    assert_eq!(ticks.average_us(), 220);
}

#[test]
fn an_update_that_ran_no_tick_changes_no_tick_time() {
    let mut ticks = TickTimes::default();
    ticks.record(2, 500);
    ticks.record(0, 9_000);
    assert_eq!(ticks.last_us(), 250);
    assert_eq!(ticks.average_us(), 250);
}

#[test]
fn the_average_is_over_the_latest_ticks() {
    let mut ticks = TickTimes::default();
    for _ in 0..TickTimes::WINDOW {
        ticks.record(1, 100);
    }
    assert_eq!(ticks.average_us(), 100);
    for _ in 0..TickTimes::WINDOW {
        ticks.record(1, 500);
    }
    assert_eq!(ticks.average_us(), 500);
}
