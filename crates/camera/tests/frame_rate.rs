//! The easing test of SPECS.md section 10.12 ("Easing"), listed again in
//! section 13.8: with the default settings and a view height at the arena
//! fit, runs in frames of 1/30 s and of 1/144 s, with one shorter last frame
//! where a sample time is not a whole number of frames, end in the same
//! place.

mod common;

use std::f32::consts::FRAC_PI_2;

use camera::{Camera, CameraInput, arena_fit};
use common::{
    WINDOW, assert_near, at_rest, default_settings, duel_scene, frame, length, no_input, world,
};

const FRAME_LENGTHS: [f64; 2] = [1.0 / 30.0, 1.0 / 144.0];

/// Runs `duration` seconds in frames of `frame_length`, the last one shorter
/// if the duration is not a whole number of frames. The first frame gets
/// `first`, every other `rest`.
fn run(
    mut camera: Camera,
    frame_length: f64,
    duration: f64,
    first: CameraInput,
    rest: CameraInput,
) -> Camera {
    let whole_frames = (duration / frame_length + 1e-6).floor();
    let mut frame_lengths = vec![frame_length; whole_frames as usize];
    let remainder = duration - whole_frames * frame_length;
    if remainder > 1e-9 {
        frame_lengths.push(remainder);
    }
    let scene = duel_scene(0);
    for (index, dt) in frame_lengths.into_iter().enumerate() {
        let input = if index == 0 { first } else { rest };
        camera.update(&input, &frame(scene, WINDOW, default_settings(), dt as f32));
    }
    camera
}

/// After one notch in, the current view height is fit x (0.8 + 0.2 x
/// exp(-t / tau)) with tau = 1/30 s: 0.809957 x fit at 0.1 s, 0.800496 x
/// fit at 0.2 s, 0.800000 x fit at 0.5 s.
#[test]
fn a_zoom_notch_eases_the_same_at_30_and_144_frames_a_second() {
    let scene = duel_scene(0);
    let fit = arena_fit(&scene, WINDOW);
    let camera = at_rest(&scene, WINDOW, world(840.0, 480.0), fit, FRAC_PI_2);
    let notch = CameraInput {
        zoom_notches: 1.0,
        ..no_input()
    };
    for (sample, share_of_fit) in [(0.1, 0.809_957), (0.2, 0.800_496), (0.5, 0.800_000)] {
        let heights = FRAME_LENGTHS.map(|length| {
            run(camera, length, sample, notch, no_input())
                .view_height
                .current
        });
        assert!(
            (heights[0] - heights[1]).abs() < 0.001 * fit,
            "at {sample} s: {heights:?} differ by 0.1% of {fit} or more"
        );
        for height in heights {
            assert_near(
                height,
                share_of_fit * fit,
                0.001 * fit,
                "against the formula",
            );
        }
    }
}

/// One second of screen-up pan from (-300, 480) at seat 0's quarter turn:
/// the target moves along +x by 0.8 x 1,866.67 = 1,493.33 to 1,193.33,
/// short of the bound at 2,016, in both runs.
#[test]
fn a_held_pan_eases_the_same_at_30_and_144_frames_a_second() {
    let scene = duel_scene(0);
    let fit = arena_fit(&scene, WINDOW);
    let camera = at_rest(&scene, WINDOW, world(-300.0, 480.0), fit, FRAC_PI_2);
    let pan = CameraInput {
        pan_up: true,
        ..no_input()
    };
    let runs = FRAME_LENGTHS.map(|length| run(camera, length, 1.0, pan, pan));
    for camera in runs {
        assert_near(
            camera.focus.target.x,
            1193.333,
            0.05,
            "target, short of the bound",
        );
        assert_near(camera.focus.target.y, 480.0, 0.01, "target");
        assert!(
            camera.focus.current.x < camera.focus.target.x,
            "the current lags"
        );
    }
    let a = runs[0].focus.current;
    let b = runs[1].focus.current;
    let apart = length(world(a.x - b.x, a.y - b.y));
    assert!(
        apart < 0.01 * fit,
        "focus {a:?} and {b:?} are {apart} apart, 1% of {fit} or more"
    );
}
