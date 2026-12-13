//! Start, recentre, zoom and the zoom limits (SPECS.md section 10.12,
//! "Start", "Zoom" and "Fit heights"; section 13.8, "zoom keeps the focus
//! point fixed").

mod common;

use std::f32::consts::FRAC_PI_2;

use camera::{
    Camera, CameraInput, Scene, ViewRect, arena_fit, notches_from_scroll_pixels, screen_to_world,
    side_fit, zone_fit,
};
use common::{
    DOCKED_VIEW, WINDOW, assert_near, assert_same_angle, assert_world_near, at_rest,
    default_settings, duel_scene, frame, no_easing, no_input, upright_scene, view, view_centre,
    world,
};

#[test]
fn start_shows_the_local_zone_at_the_zone_fit() {
    let camera = Camera::start(&duel_scene(0), WINDOW);
    for focus in [camera.focus.current, camera.focus.target] {
        assert_world_near(focus, world(240.0, 840.0), 1e-3, "seat 0 focus");
    }
    for view_height in [camera.view_height.current, camera.view_height.target] {
        assert_near(view_height, 1050.0, 0.01, "zone fit");
    }
    for rotation in [camera.rotation.current, camera.rotation.target] {
        assert_same_angle(rotation, FRAC_PI_2, "seat 0 rotation");
    }
    assert_eq!(camera.tilt, 0.0);
    assert_eq!(camera.grabbed, None);

    let camera = Camera::start(&duel_scene(1), WINDOW);
    assert_world_near(
        camera.focus.current,
        world(720.0, 840.0),
        1e-3,
        "seat 1 focus",
    );
    assert_same_angle(camera.rotation.target, -FRAC_PI_2, "seat 1 rotation");
}

/// Section 16.8 (Q323): a free-for-all starts on the player's side of the
/// field: focus halfway between the zone's centre (720, 840) and the
/// arena's (480, 840), at the side fit, settled, with the seat's rotation.
/// The side fit holds the whole zone and the arena's centre, so it lies
/// between the zone fit and the arena fit.
#[test]
fn a_free_for_all_starts_on_the_players_side() {
    let scene = duel_scene(1);
    let camera = Camera::start_on_side(&scene, WINDOW);
    for focus in [camera.focus.current, camera.focus.target] {
        assert_world_near(focus, world(600.0, 840.0), 1e-3, "side focus");
    }
    let fit = side_fit(&scene, WINDOW);
    for view_height in [camera.view_height.current, camera.view_height.target] {
        assert_near(view_height, fit, 0.01, "side fit");
    }
    assert!(zone_fit(&scene, WINDOW) <= fit && fit <= arena_fit(&scene, WINDOW));
    assert_same_angle(camera.rotation.current, -FRAC_PI_2, "seat 1 rotation");
    assert_eq!(camera.grabbed, None);
}

/// Section 16.8 (Q323): a later Build screen eases back to the side view:
/// its targets, with the rotation kept.
#[test]
fn show_side_targets_the_side_view_and_keeps_the_rotation() {
    let scene = duel_scene(1);
    let mut camera = at_rest(&scene, WINDOW, world(100.0, 900.0), 500.0, 1.0);
    camera.show_side(&scene, WINDOW);
    assert_world_near(
        camera.focus.target,
        world(600.0, 840.0),
        1e-3,
        "focus target",
    );
    assert_near(
        camera.view_height.target,
        side_fit(&scene, WINDOW),
        0.01,
        "side fit",
    );
    assert_eq!(camera.rotation.target, 1.0);
}

#[test]
fn recentre_shows_the_whole_field_and_keeps_the_rotation() {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, world(100.0, 900.0), 500.0, 1.0);
    camera.recentre(&scene, WINDOW);
    assert_world_near(
        camera.focus.target,
        world(480.0, 840.0),
        1e-3,
        "focus target",
    );
    assert_near(camera.view_height.target, 1066.667, 0.01, "arena fit");
    assert_eq!(camera.rotation.target, 1.0);
    assert_eq!(camera.rotation.current, 1.0);

    // As a pressed action, with easing 0.
    let mut camera = at_rest(&scene, WINDOW, world(100.0, 900.0), 500.0, 1.0);
    let input = CameraInput {
        recentre: true,
        ..no_input()
    };
    camera.update(&input, &frame(scene, WINDOW, no_easing(), 0.016));
    assert_world_near(camera.focus.current, world(480.0, 840.0), 1e-3, "focus");
    assert_near(camera.view_height.current, 1066.667, 0.01, "view height");
    assert_near(camera.rotation.current, 1.0, 1e-6, "rotation");
}

fn zoomed(input: CameraInput, settings_zoom_speed: f32) -> Camera {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 500.0, FRAC_PI_2);
    let settings = camera::CameraSettings {
        zoom_speed: settings_zoom_speed,
        ..no_easing()
    };
    camera.update(&input, &frame(scene, WINDOW, settings, 0.016));
    camera
}

fn notches(count: f32) -> CameraInput {
    CameraInput {
        zoom_notches: count,
        ..no_input()
    }
}

/// From a view height of 500 (every result is inside the limits 213.33 and
/// 1,066.67): in 4/5, out 5/4, raised to the zoom speed.
#[test]
fn each_notch_or_press_multiplies_the_view_height() {
    let cases = [
        // 500 x 0.8 = 400; 500 x 1.25 = 625; 500 x 0.64 = 320.
        (notches(1.0), 1.0, 400.0),
        (notches(-1.0), 1.0, 625.0),
        (notches(2.0), 1.0, 320.0),
        // A touchpad's 100 pixels: 2.5 notches, 0.8^2.5 = 0.572433; 500 x
        // 0.572433 = 286.217.
        (notches(2.5), 1.0, 286.217),
        // Zoom speed 200%: 500 x 0.8^2 = 320; 500 x 1.25^2 = 781.25.
        (notches(1.0), 2.0, 320.0),
        (notches(-1.0), 2.0, 781.25),
        // 0.8^0.5 = 0.894427; 500 x 0.894427 = 447.214.
        (notches(1.0), 0.5, 447.214),
        (
            CameraInput {
                zoom_in: true,
                ..no_input()
            },
            1.0,
            400.0,
        ),
        (
            CameraInput {
                zoom_out: true,
                ..no_input()
            },
            1.0,
            625.0,
        ),
    ];
    for (input, zoom_speed, expected) in cases {
        let camera = zoomed(input, zoom_speed);
        assert_near(camera.view_height.target, expected, 0.01, "target");
        assert_near(camera.view_height.current, expected, 0.01, "current");
    }
}

#[test]
fn forty_pixels_of_scrolling_are_one_notch() {
    assert_eq!(notches_from_scroll_pixels(40.0), 1.0);
    assert_eq!(notches_from_scroll_pixels(100.0), 2.5);
    assert_eq!(notches_from_scroll_pixels(-20.0), -0.5);
    assert_eq!(notches_from_scroll_pixels(0.0), 0.0);
}

#[test]
fn zoom_keeps_the_focus_point_fixed() {
    for view in [WINDOW, DOCKED_VIEW] {
        for rotation in [0.0, 0.7, FRAC_PI_2, -2.4] {
            let scene = duel_scene(0);
            let focus = world(700.0, 300.0);
            // From 500: 400, 625, 320, all inside the limits of both views.
            let mut camera = at_rest(&scene, view, focus, 500.0, rotation);
            for (count, settings) in [
                (1.0, default_settings()),
                (-2.0, default_settings()),
                (3.0, no_easing()),
            ] {
                camera.update(&notches(count), &frame(scene, view, settings, 0.02));
                assert_eq!(camera.focus.current, focus);
                assert_eq!(camera.focus.target, focus);
                let ground_at_centre = screen_to_world(&camera, view, view_centre(view));
                assert_world_near(ground_at_centre, focus, 0.01, "ground at the centre");
            }
        }
    }
}

/// The arena fit in 1,280 x 720 is 1,066.67, so the limits are 213.33 and
/// 1,066.67.
#[test]
fn the_view_height_stays_between_a_fifth_of_the_arena_fit_and_the_arena_fit() {
    let fully_in = zoomed(notches(30.0), 1.0);
    assert_near(fully_in.view_height.target, 213.333, 0.01, "closest");
    assert_near(
        fully_in.view_height.current,
        213.333,
        0.01,
        "closest, current",
    );
    let fully_out = zoomed(notches(-30.0), 1.0);
    assert_near(fully_out.view_height.target, 1066.667, 0.01, "farthest");

    let mut camera = Camera::start(&duel_scene(0), WINDOW);
    let held_in = CameraInput {
        zoom_in: true,
        ..no_input()
    };
    for _ in 0..200 {
        camera.update(
            &held_in,
            &frame(duel_scene(0), WINDOW, default_settings(), 0.02),
        );
    }
    assert_near(camera.view_height.target, 213.333, 0.01, "held in");
    assert_near(
        camera.view_height.current,
        213.333,
        0.01,
        "held in, current",
    );
}

/// Holds a zoom key for a number of frames of 0.007 s, from the arena fit,
/// with zoom speed 50% (each step x 0.8^0.5), and returns the steps taken.
fn steps_while_held(frames: usize, camera: &mut Camera) -> f32 {
    let scene = duel_scene(0);
    let settings = camera::CameraSettings {
        zoom_speed: 0.5,
        ..no_easing()
    };
    let before = camera.view_height.target;
    let held = CameraInput {
        zoom_in: true,
        ..no_input()
    };
    for _ in 0..frames {
        camera.update(&held, &frame(scene, WINDOW, settings, 0.007));
    }
    (camera.view_height.target / before).ln() / 0.8_f32.sqrt().ln()
}

/// A press steps at once, then the key repeats every 1/8 s: within 0.497 s
/// of the press, steps at 0, 1/8, 2/8 and 3/8 s; within 0.994 s, eight.
#[test]
fn a_held_zoom_key_repeats_eight_times_a_second() {
    let scene = duel_scene(0);
    let fit = arena_fit(&scene, WINDOW);
    let fresh = || at_rest(&scene, WINDOW, world(480.0, 840.0), fit, FRAC_PI_2);

    let mut camera = fresh();
    assert_near(steps_while_held(1, &mut camera), 1.0, 1e-3, "one frame");
    let mut camera = fresh();
    assert_near(steps_while_held(72, &mut camera), 4.0, 1e-3, "72 frames");
    let mut camera = fresh();
    assert_near(steps_while_held(143, &mut camera), 8.0, 1e-3, "143 frames");

    // Released for a frame, then pressed again: a step at once.
    let mut camera = fresh();
    steps_while_held(3, &mut camera);
    camera.update(&no_input(), &frame(scene, WINDOW, no_easing(), 0.007));
    assert_near(steps_while_held(1, &mut camera), 1.0, 1e-3, "pressed again");
}

fn update_in_view(camera: &mut Camera, scene: Scene, view: ViewRect) {
    camera.update(&no_input(), &frame(scene, view, default_settings(), 0.016));
}

/// Unturned, the arena (960 across, 1,680 up) fits by its width in a tall
/// 500 x 1,000 view: 960 x 1,000 / 450 = 2,133.33 (limits 426.67 and
/// 2,133.33). In 1,280 x 720 it fits by its height: 1,680 / 0.9 = 1,866.67
/// (limits 373.33 and 1,866.67).
#[test]
fn a_changed_view_keeps_the_view_height_and_only_clamps_it() {
    let scene = upright_scene();
    let tall = view(0.0, 0.0, 500.0, 1000.0);

    let mut camera = at_rest(&scene, tall, world(480.0, 840.0), 2000.0, 0.0);
    update_in_view(&mut camera, scene, tall);
    assert_eq!(camera.view_height.target, 2000.0, "inside the limits: kept");
    assert_eq!(camera.view_height.current, 2000.0);

    update_in_view(&mut camera, scene, WINDOW);
    assert_near(
        camera.view_height.target,
        1866.667,
        0.01,
        "clamped to the new fit",
    );
    assert_near(
        camera.view_height.current,
        1866.667,
        0.01,
        "current clamped",
    );

    update_in_view(&mut camera, scene, tall);
    assert_near(
        camera.view_height.target,
        1866.667,
        0.01,
        "kept, not restored",
    );

    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 400.0, 0.0);
    update_in_view(&mut camera, scene, WINDOW);
    assert_eq!(camera.view_height.target, 400.0, "inside the limits: kept");
    update_in_view(&mut camera, scene, tall);
    assert_near(camera.view_height.target, 426.667, 0.01, "clamped up");
    assert_near(
        camera.view_height.current,
        426.667,
        0.01,
        "current clamped up",
    );
}
