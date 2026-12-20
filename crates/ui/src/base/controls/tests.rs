//! Tests of the slider's places against SPECS.md section 10.9 (A183): the
//! lowest number at the left end of the track and the highest at the right,
//! the number nearest to the pointer, steps of 1 that stop at the ends, and
//! the frame-rate cap's "Off" one place below 30.

use egui::{Rangef, Rect};

use super::{SliderRange, slider_track};

/// The interface scale: 75 to 150.
const SCALE: SliderRange = SliderRange {
    min: 75,
    max: 150,
    off_below: false,
};

/// The frame-rate cap: Off, then 30 to 360.
const CAP: SliderRange = SliderRange {
    min: 30,
    max: 360,
    off_below: true,
};

/// A track from 100 to 400 points.
const TRACK: Rangef = Rangef {
    min: 100.0,
    max: 400.0,
};

/// Every number has a place of its own, in order, and the place gives the
/// number back.
#[test]
fn a183_each_number_has_its_place() {
    assert_eq!(SCALE.last_place(), 75);
    assert_eq!(SCALE.place_of(75), 0);
    assert_eq!(SCALE.place_of(100), 25);
    assert_eq!(SCALE.place_of(150), 75);
    for value in 75..=150 {
        assert_eq!(SCALE.value_at(SCALE.place_of(value)), value);
    }
    // A number outside the range has the place of the nearest end.
    assert_eq!(SCALE.place_of(10), 0);
    assert_eq!(SCALE.place_of(900), 75);
    assert_eq!(SCALE.value_at(76), 150);
    assert_eq!(SCALE.value_at(u32::MAX), 150);
}

/// "The frame-rate cap's slider has "Off" as its left end, one place below
/// 30": its places are Off, 30, 31 and so on to 360.
#[test]
fn a183_off_is_one_place_below_the_lowest_number() {
    assert_eq!(CAP.last_place(), 331);
    assert_eq!(CAP.place_of(0), 0);
    assert_eq!(CAP.place_of(30), 1);
    assert_eq!(CAP.place_of(31), 2);
    assert_eq!(CAP.place_of(360), 331);
    assert_eq!(CAP.value_at(0), 0);
    assert_eq!(CAP.value_at(1), 30);
    assert_eq!(CAP.value_at(2), 31);
    assert_eq!(CAP.value_at(331), 360);
    assert_eq!(CAP.value_at(332), 360);
    for value in (30..=360).chain([0]) {
        assert_eq!(CAP.value_at(CAP.place_of(value)), value);
    }
    // A number under the lowest, as a file may hold, is at "Off".
    assert_eq!(CAP.place_of(12), 0);
}

/// "Left and Right change the number by 1 ... and stop at the ends."
#[test]
fn a183_a_step_is_one_and_stops_at_the_ends() {
    assert_eq!(SCALE.nudged(100, 1), 101);
    assert_eq!(SCALE.nudged(100, -1), 99);
    assert_eq!(SCALE.nudged(100, 3), 103);
    assert_eq!(SCALE.nudged(150, 1), 150);
    assert_eq!(SCALE.nudged(75, -1), 75);
    assert_eq!(SCALE.nudged(149, 5), 150);
    assert_eq!(SCALE.nudged(76, -5), 75);
    assert_eq!(SCALE.nudged(100, i64::MAX), 150);
    assert_eq!(SCALE.nudged(100, i64::MIN + 1000), 75);

    assert_eq!(CAP.nudged(0, 1), 30);
    assert_eq!(CAP.nudged(30, -1), 0);
    assert_eq!(CAP.nudged(0, -1), 0);
    assert_eq!(CAP.nudged(30, 1), 31);
    assert_eq!(CAP.nudged(144, 1), 145);
    assert_eq!(CAP.nudged(144, -1), 143);
    assert_eq!(CAP.nudged(360, 1), 360);
    assert_eq!(CAP.nudged(31, -5), 0);
}

/// "A press on the track or a drag along it sets the whole number whose
/// place on the track is nearest to the pointer, the lowest number at the
/// left end and the highest at the right."
#[test]
fn a183_the_pointer_sets_the_nearest_number() {
    // 75 places over 300 points: 4 points a place.
    assert_eq!(SCALE.value_near(100.0, TRACK), 75);
    assert_eq!(SCALE.value_near(400.0, TRACK), 150);
    assert_eq!(SCALE.value_near(250.0, TRACK), 113, "37.5 places: up");
    assert_eq!(SCALE.value_near(249.0, TRACK), 112);
    assert_eq!(SCALE.value_near(200.0, TRACK), 100);
    // To the nearest place: under half a place stays, over half moves on.
    assert_eq!(SCALE.value_near(201.9, TRACK), 100);
    assert_eq!(SCALE.value_near(202.1, TRACK), 101);
    assert_eq!(SCALE.value_near(198.1, TRACK), 100);
    assert_eq!(SCALE.value_near(197.9, TRACK), 99);
    // Past either end of the track: the end's number.
    assert_eq!(SCALE.value_near(-50.0, TRACK), 75);
    assert_eq!(SCALE.value_near(99.0, TRACK), 75);
    assert_eq!(SCALE.value_near(401.0, TRACK), 150);
    assert_eq!(SCALE.value_near(9000.0, TRACK), 150);
}

/// The frame-rate cap under the pointer: "Off" at the left end, 30 one
/// place to its right.
#[test]
fn a183_the_pointer_reaches_off_at_the_left_end() {
    let place = 300.0 / 331.0;
    assert_eq!(CAP.value_near(100.0, TRACK), 0);
    assert_eq!(CAP.value_near(100.0 + 0.4 * place, TRACK), 0);
    assert_eq!(CAP.value_near(100.0 + 0.6 * place, TRACK), 30);
    assert_eq!(CAP.value_near(100.0 + place, TRACK), 30);
    assert_eq!(CAP.value_near(100.0 + 2.0 * place, TRACK), 31);
    assert_eq!(CAP.value_near(400.0, TRACK), 360);
    assert_eq!(CAP.value_near(400.0 - place, TRACK), 359);
}

/// A range of one number, and a track with no length, give the lowest
/// number and no division by zero.
#[test]
fn a183_a_range_or_track_of_nothing() {
    let one = SliderRange {
        min: 5,
        max: 5,
        off_below: false,
    };
    assert_eq!(one.last_place(), 0);
    assert_eq!(one.value_near(250.0, TRACK), 5);
    assert_eq!(one.nudged(5, 1), 5);
    assert_eq!(one.along(5), 0.0);
    assert_eq!(SCALE.value_near(5.0, Rangef::new(10.0, 10.0)), 75);
}

/// Where the handle is drawn: at the left end for the lowest number, the
/// right end for the highest, and in step with the places between.
#[test]
fn a183_the_handle_is_at_the_numbers_place() {
    assert_eq!(SCALE.along(75), 0.0);
    assert_eq!(SCALE.along(150), 1.0);
    assert!((SCALE.along(100) - 25.0 / 75.0).abs() < 1e-6);
    assert_eq!(CAP.along(0), 0.0);
    assert!((CAP.along(30) - 1.0 / 331.0).abs() < 1e-6);
    assert_eq!(CAP.along(360), 1.0);
    // The handle and the pointer agree: a press where the handle is drawn
    // sets the number it shows.
    for value in 75..=150 {
        let x = TRACK.min + (TRACK.max - TRACK.min) * SCALE.along(value);
        assert_eq!(SCALE.value_near(x, TRACK), value);
    }
}

/// The track starts 8 points inside the control and ends 8 points before
/// the value's column of 112 points.
#[test]
fn a183_the_track_is_inside_the_control() {
    let rect = Rect::from_min_size(egui::pos2(500.0, 40.0), egui::vec2(320.0, 44.0));
    let track = slider_track(rect);
    assert_eq!(track.min, 508.0);
    assert_eq!(track.max, 700.0);
}
