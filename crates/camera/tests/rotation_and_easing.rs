//! Rotation, easing, no input and the tilt (SPECS.md section 10.12,
//! "Rotation", "Easing", "Blocked by menus" and "Value").

mod common;

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use camera::{Camera, CameraInput, CameraSettings};
use camera::{screen_to_world, world_to_screen};
use common::{
    WINDOW, assert_near, assert_same_angle, assert_same_view, assert_screen_near,
    assert_world_near, at_rest, default_settings, duel_scene, frame, no_easing, no_input, screen,
    view_centre, world,
};

fn turning(left: bool, right: bool) -> CameraInput {
    CameraInput {
        rotate_left: left,
        rotate_right: right,
        ..no_input()
    }
}

/// 90 degrees a second for 0.5 s: a quarter of pi.
#[test]
fn rotate_left_increases_the_target_and_rotate_right_decreases_it() {
    let scene = duel_scene(0);
    let cases = [
        (turning(true, false), FRAC_PI_4),
        (turning(false, true), -FRAC_PI_4),
        (turning(true, true), 0.0),
    ];
    for (input, expected) in cases {
        let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 1000.0, 0.0);
        camera.update(&input, &frame(scene, WINDOW, no_easing(), 0.5));
        assert_near(camera.rotation.target, expected, 1e-5, "target");
        assert_near(camera.rotation.current, expected, 1e-5, "current");
    }

    let settings = CameraSettings {
        rotation_speed: 180_f32.to_radians(),
        ..no_easing()
    };
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 1000.0, 0.0);
    camera.update(&turning(true, false), &frame(scene, WINDOW, settings, 0.5));
    assert_near(
        camera.rotation.target,
        FRAC_PI_2,
        1e-5,
        "rotation speed 180",
    );
}

/// The rotation is about the focus point: it stays at the view centre, and
/// ground to its right turns counter-clockwise on the screen.
#[test]
fn rotation_turns_the_field_counter_clockwise_about_the_focus() {
    let scene = duel_scene(0);
    let focus = world(700.0, 400.0);
    let mut camera = at_rest(&scene, WINDOW, focus, 1000.0, 0.0);
    camera.update(
        &turning(true, false),
        &frame(scene, WINDOW, no_easing(), 0.2),
    );
    assert_eq!(camera.focus.current, focus);
    assert_screen_near(
        world_to_screen(&camera, WINDOW, focus),
        view_centre(WINDOW),
        0.01,
        "focus at the centre",
    );
    // 0.2 s at 90 degrees a second turns pi / 10; 100 units are 72 pixels.
    let drawn = world_to_screen(&camera, WINDOW, world(800.0, 400.0));
    let turn = PI / 10.0;
    let expected = screen(640.0 + 72.0 * turn.cos(), 360.0 - 72.0 * turn.sin());
    assert_screen_near(drawn, expected, 0.01, "turned counter-clockwise");
}

/// Resets a camera at rest at `rotation` in a frame of no time, so that only
/// the target moves, and returns the target minus the current value.
fn reset_turn(rotation: f32) -> f32 {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 1000.0, rotation);
    let input = CameraInput {
        reset_rotation: true,
        ..no_input()
    };
    camera.update(&input, &frame(scene, WINDOW, default_settings(), 0.0));
    assert_same_angle(camera.rotation.target, FRAC_PI_2, "back to the start");
    camera.rotation.target - camera.rotation.current
}

/// Seat 0 starts at a quarter turn (pi / 2).
#[test]
fn reset_rotation_turns_back_by_the_shorter_way() {
    assert_near(reset_turn(FRAC_PI_2 + 0.5), -0.5, 1e-4, "just past");
    assert_near(reset_turn(FRAC_PI_2 - 0.4), 0.4, 1e-4, "just before");
    // From -pi / 2 - 0.3 the start is pi + 0.3 one way and pi - 0.3 the
    // other.
    assert_near(
        reset_turn(-FRAC_PI_2 - 0.3),
        -(PI - 0.3),
        1e-4,
        "the other way",
    );
    assert_near(
        reset_turn(-FRAC_PI_2 + 0.3),
        PI - 0.3,
        1e-4,
        "round the top",
    );
    assert_near(
        reset_turn(FRAC_PI_2 + 3.0 * TAU + 0.5),
        -0.5,
        1e-3,
        "after turns",
    );
    assert_near(
        reset_turn(FRAC_PI_2 - 2.0 * TAU + 0.4),
        -0.4,
        1e-3,
        "turns back",
    );
}

/// Easing 100 ms: tau = 1/30 s. In 0.01 s the fraction is 1 - exp(-0.3) =
/// 0.259182. One notch in from 1,000 sets the target to 800 in that frame,
/// before easing, so the current value is 1,000 - 200 x 0.259182 =
/// 948.164.
#[test]
fn targets_move_first_and_the_current_value_eases_by_the_fraction() {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 1000.0, FRAC_PI_2);
    let input = CameraInput {
        zoom_notches: 1.0,
        ..no_input()
    };
    camera.update(&input, &frame(scene, WINDOW, default_settings(), 0.01));
    assert_near(camera.view_height.target, 800.0, 1e-3, "target");
    assert_near(camera.view_height.current, 948.164, 1e-3, "current");

    // A second frame of 0.01 s: 800 + 148.164 x 0.740818 = 909.762.
    camera.update(&no_input(), &frame(scene, WINDOW, default_settings(), 0.01));
    assert_near(camera.view_height.current, 909.762, 1e-3, "second frame");
}

/// Easing 300 ms: tau = 0.1 s. In 0.05 s the fraction is 1 - exp(-0.5) =
/// 0.393469. Recentring from seat 0's start at (240, 840) towards the arena
/// centre (480, 840) moves the focus to 240 + 240 x 0.393469 = 334.433.
#[test]
fn the_focus_eases_by_the_same_fraction() {
    let scene = duel_scene(0);
    let mut camera = Camera::start(&scene, WINDOW);
    let settings = CameraSettings {
        easing_s: 0.3,
        ..default_settings()
    };
    let input = CameraInput {
        recentre: true,
        ..no_input()
    };
    camera.update(&input, &frame(scene, WINDOW, settings, 0.05));
    assert_world_near(camera.focus.current, world(334.433, 840.0), 1e-3, "focus");
    // The view height, from the zone fit 1,050 towards the arena fit
    // 1,066.667: 1,050 + 16.667 x 0.393469 = 1,056.558.
    assert_near(camera.view_height.current, 1056.558, 0.01, "view height");
}

/// The target turns first by 90 degrees a second x 0.01 s = 0.0157080, then
/// the current value eases by 0.259182 of it: 0.0040712.
#[test]
fn the_rotation_eases_by_the_same_fraction() {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 1000.0, 0.0);
    camera.update(
        &turning(true, false),
        &frame(scene, WINDOW, default_settings(), 0.01),
    );
    assert_near(camera.rotation.target, 0.015_708, 1e-6, "target");
    assert_near(camera.rotation.current, 0.004_071_2, 1e-6, "current");
}

#[test]
fn with_easing_0_or_reduced_motion_the_current_value_jumps_to_the_target() {
    let reduced_motion = CameraSettings {
        reduced_motion: true,
        ..default_settings()
    };
    for settings in [no_easing(), reduced_motion] {
        let scene = duel_scene(0);
        let mut camera = Camera::start(&scene, WINDOW);
        let input = CameraInput {
            recentre: true,
            rotate_left: true,
            ..no_input()
        };
        camera.update(&input, &frame(scene, WINDOW, settings, 0.001));
        assert_eq!(camera.focus.current, camera.focus.target);
        assert_eq!(camera.view_height.current, camera.view_height.target);
        assert_eq!(camera.rotation.current, camera.rotation.target);
    }
}

#[test]
fn with_no_input_nothing_moves() {
    let scene = duel_scene(1);
    let settings = CameraSettings {
        edge_scrolling: true,
        ..default_settings()
    };
    let mut camera = Camera::start(&scene, WINDOW);
    let started = camera;
    for _ in 0..120 {
        camera.update(&no_input(), &frame(scene, WINDOW, settings, 1.0 / 60.0));
    }
    assert_same_view(&camera, &started, "a camera at rest");

    // Mid-ease, no input leaves the targets where they are.
    let mut camera = Camera::start(&scene, WINDOW);
    camera.recentre(&scene, WINDOW);
    let targets = (camera.focus.target, camera.view_height.target);
    for _ in 0..10 {
        camera.update(&no_input(), &frame(scene, WINDOW, settings, 1.0 / 60.0));
        assert_eq!((camera.focus.target, camera.view_height.target), targets);
    }
    assert_eq!(camera.grabbed, None);
}

#[test]
fn the_tilt_is_always_straight_down() {
    let scene = duel_scene(0);
    let mut camera = Camera::start(&scene, WINDOW);
    assert_eq!(camera.tilt, 0.0);
    let inputs = [
        CameraInput {
            zoom_notches: 2.0,
            rotate_left: true,
            pan_up: true,
            ..no_input()
        },
        CameraInput {
            drag: Some(screen(300.0, 300.0)),
            ..no_input()
        },
        CameraInput {
            drag: Some(screen(400.0, 200.0)),
            ..no_input()
        },
        CameraInput {
            recentre: true,
            reset_rotation: true,
            zoom_out: true,
            ..no_input()
        },
    ];
    for input in inputs {
        camera.update(&input, &frame(scene, WINDOW, default_settings(), 0.05));
        assert_eq!(camera.tilt, 0.0);
    }
    camera.recentre(&scene, WINDOW);
    assert_eq!(camera.tilt, 0.0);
    // The tilt plays no part in drawing straight down.
    let centre = screen_to_world(&camera, WINDOW, view_centre(WINDOW));
    assert_world_near(centre, camera.focus.current, 0.01, "straight down");
}
