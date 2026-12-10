//! Pan by keys, edge scrolling and the focus bounds (SPECS.md section
//! 10.12, "Pan by keys" and "Bounds").

mod common;

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use camera::{Camera, CameraInput, CameraSettings, ScreenPoint, ViewRect, WorldPoint};
use camera::{screen_to_world, world_to_screen};
use common::{
    DOCKED_VIEW, WINDOW, assert_near, assert_world_near, at_rest, default_settings, difference,
    duel_scene, frame, length, no_easing, no_input, screen, view_centre, world,
};

const START: WorldPoint = world(480.0, 840.0);

fn pan_input(up: bool, down: bool, left: bool, right: bool) -> CameraInput {
    CameraInput {
        pan_up: up,
        pan_down: down,
        pan_left: left,
        pan_right: right,
        ..no_input()
    }
}

const UP: (bool, bool, bool, bool) = (true, false, false, false);
const DOWN: (bool, bool, bool, bool) = (false, true, false, false);
const LEFT: (bool, bool, bool, bool) = (false, false, true, false);
const RIGHT: (bool, bool, bool, bool) = (false, false, false, true);

fn held(keys: (bool, bool, bool, bool)) -> CameraInput {
    pan_input(keys.0, keys.1, keys.2, keys.3)
}

/// One frame of 0.05 s with no easing, from a camera at rest at [`START`]
/// with view height 1,000; returns how far the focus moved.
fn pan_once(
    input: CameraInput,
    rotation: f32,
    view: ViewRect,
    settings: CameraSettings,
) -> WorldPoint {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, view, START, 1000.0, rotation);
    camera.update(&input, &frame(scene, view, settings, 0.05));
    assert_eq!(camera.focus.current, camera.focus.target, "no easing");
    difference(camera.focus.target, START)
}

/// 0.8 x 1,000 per second, for 0.05 s: 40 world units, in the world
/// direction that is screen-right or screen-up at that rotation (worked out
/// by hand from the counter-clockwise rule).
#[test]
fn pan_keys_move_along_the_screen_directions_by_hand() {
    let cases = [
        (0.0, RIGHT, world(40.0, 0.0)),
        (0.0, UP, world(0.0, -40.0)),
        (FRAC_PI_2, RIGHT, world(0.0, 40.0)),
        (FRAC_PI_2, UP, world(40.0, 0.0)),
        (FRAC_PI_2, LEFT, world(0.0, -40.0)),
        (FRAC_PI_2, DOWN, world(-40.0, 0.0)),
        (-FRAC_PI_2, RIGHT, world(0.0, -40.0)),
        (-FRAC_PI_2, UP, world(-40.0, 0.0)),
        (PI, RIGHT, world(-40.0, 0.0)),
        (PI, UP, world(0.0, 40.0)),
    ];
    for (rotation, keys, expected) in cases {
        let moved = pan_once(held(keys), rotation, WINDOW, no_easing());
        assert_world_near(moved, expected, 0.01, "pan by hand");
    }
}

/// The ground at the centre of the view moves the way `screen_to_world`
/// says each screen direction points.
#[test]
fn pan_directions_come_from_the_transform_at_every_rotation() {
    let screen_steps = [
        (UP, screen(0.0, -1.0)),
        (DOWN, screen(0.0, 1.0)),
        (LEFT, screen(-1.0, 0.0)),
        (RIGHT, screen(1.0, 0.0)),
    ];
    for view in [WINDOW, DOCKED_VIEW] {
        for rotation in [0.0, 0.3, 1.0, 2.5, -2.0, -0.7] {
            for (keys, step) in screen_steps {
                let scene = duel_scene(0);
                let mut camera = at_rest(&scene, view, START, 1000.0, rotation);
                let centre = view_centre(view);
                let before = screen_to_world(&camera, view, centre);
                let towards = screen_to_world(
                    &camera,
                    view,
                    ScreenPoint {
                        x: centre.x + step.x,
                        y: centre.y + step.y,
                    },
                );
                let direction = difference(towards, before);
                let unit = world(
                    direction.x / length(direction),
                    direction.y / length(direction),
                );

                camera.update(&held(keys), &frame(scene, view, no_easing(), 0.05));
                let after = screen_to_world(&camera, view, centre);
                let expected = world(unit.x * 40.0, unit.y * 40.0);
                assert_world_near(difference(after, before), expected, 0.01, "pan direction");
            }
        }
    }
}

#[test]
fn two_directions_together_move_at_the_same_speed() {
    for rotation in [0.0, FRAC_PI_2, 1.1] {
        let up = pan_once(held(UP), rotation, WINDOW, no_easing());
        let right = pan_once(held(RIGHT), rotation, WINDOW, no_easing());
        let both = pan_once(
            pan_input(true, false, false, true),
            rotation,
            WINDOW,
            no_easing(),
        );
        let expected = world(
            (up.x + right.x) * FRAC_1_SQRT_2,
            (up.y + right.y) * FRAC_1_SQRT_2,
        );
        assert_world_near(both, expected, 0.01, "diagonal");
        assert_near(length(both), 40.0, 0.01, "diagonal speed");
    }
    let opposite = pan_once(
        pan_input(false, false, true, true),
        0.4,
        WINDOW,
        no_easing(),
    );
    assert_eq!(opposite, world(0.0, 0.0), "left and right cancel");
}

#[test]
fn the_pan_speed_setting_scales_the_speed() {
    let settings = CameraSettings {
        pan_speed: 2.5,
        ..no_easing()
    };
    let moved = pan_once(held(RIGHT), 0.0, WINDOW, settings);
    assert_world_near(moved, world(100.0, 0.0), 0.01, "pan speed 250%");
}

/// The speed is 0.8 x the current view height: with the current at 1,000
/// and the target at 800, 0.05 s moves the target focus 40.
#[test]
fn the_pan_speed_follows_the_current_view_height() {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, START, 1000.0, 0.0);
    camera.view_height.target = 800.0;
    camera.update(
        &held(RIGHT),
        &frame(scene, WINDOW, default_settings(), 0.05),
    );
    assert_world_near(
        camera.focus.target,
        world(520.0, 840.0),
        0.01,
        "target focus",
    );
}

/// The ground moves at the same apparent speed at every zoom and rotation:
/// 0.8 x 720 pixels a second, 28.8 pixels in 0.05 s. The view heights lie
/// between the limits of the 1,280 x 720 view, 213.33 and 1,066.67.
#[test]
fn the_ground_moves_at_the_same_apparent_speed() {
    for view_height in [250.0, 600.0, 1050.0] {
        for rotation in [0.0, 0.9, -2.2] {
            let scene = duel_scene(0);
            let mut camera = at_rest(&scene, WINDOW, START, view_height, rotation);
            camera.update(&held(UP), &frame(scene, WINDOW, no_easing(), 0.05));
            let old_focus_drawn = world_to_screen(&camera, WINDOW, START);
            assert_near(old_focus_drawn.x, 640.0, 0.01, "straight down");
            assert_near(old_focus_drawn.y, 360.0 + 28.8, 0.01, "28.8 pixels");
        }
    }
}

fn edge_scrolling() -> CameraSettings {
    CameraSettings {
        edge_scrolling: true,
        ..no_easing()
    }
}

fn cursor_at(x: f32, y: f32) -> CameraInput {
    CameraInput {
        cursor: Some(screen(x, y)),
        ..no_input()
    }
}

/// The window is 1,280 x 720; within 8 logical pixels of an edge the camera
/// pans as the pan key of that edge does. Rotation 0: right is +x, up is -y.
#[test]
fn edge_scrolling_pans_near_the_window_edges() {
    let cases = [
        (3.0, 360.0, world(-40.0, 0.0)),
        (7.5, 360.0, world(-40.0, 0.0)),
        (1277.0, 360.0, world(40.0, 0.0)),
        (640.0, 4.0, world(0.0, -40.0)),
        (640.0, 716.0, world(0.0, 40.0)),
        (
            2.0,
            716.0,
            world(-40.0 * FRAC_1_SQRT_2, 40.0 * FRAC_1_SQRT_2),
        ),
        (8.5, 360.0, world(0.0, 0.0)),
        (640.0, 360.0, world(0.0, 0.0)),
        (1271.0, 711.0, world(0.0, 0.0)),
    ];
    for (x, y, expected) in cases {
        let moved = pan_once(cursor_at(x, y), 0.0, WINDOW, edge_scrolling());
        assert_world_near(moved, expected, 0.01, "edge scrolling");
    }
    // The edge is the window's, not the arena view's.
    let moved = pan_once(cursor_at(3.0, 360.0), 0.0, DOCKED_VIEW, edge_scrolling());
    assert_world_near(moved, world(-40.0, 0.0), 0.01, "docked view");
}

#[test]
fn edge_scrolling_needs_the_setting_and_the_cursor_inside_the_window() {
    let off = pan_once(cursor_at(3.0, 360.0), 0.0, WINDOW, no_easing());
    assert_eq!(off, world(0.0, 0.0), "setting off");
    let no_cursor = pan_once(no_input(), 0.0, WINDOW, edge_scrolling());
    assert_eq!(no_cursor, world(0.0, 0.0), "no cursor");
    for (x, y) in [
        (-5.0, 360.0),
        (1290.0, 360.0),
        (640.0, -3.0),
        (640.0, 730.0),
    ] {
        let outside = pan_once(cursor_at(x, y), 0.0, WINDOW, edge_scrolling());
        assert_eq!(outside, world(0.0, 0.0), "cursor outside at {x}, {y}");
    }
}

/// A key and the edge in the same direction pan at the one speed.
#[test]
fn a_key_and_the_edge_together_pan_once() {
    let input = CameraInput {
        pan_left: true,
        ..cursor_at(3.0, 360.0)
    };
    let moved = pan_once(input, 0.0, WINDOW, edge_scrolling());
    assert_world_near(moved, world(-40.0, 0.0), 0.01, "key and edge");
}

/// The arena 960 x 1,680 grown by 20% of its size on each side (192 along
/// x, 336 along y): x from -192 to 1,152, y from -336 to 2,016. At rotation
/// 0, screen-right is +x and screen-up is -y.
#[test]
fn the_target_focus_stays_inside_the_grown_arena() {
    let cases = [
        (RIGHT, world(1152.0, 840.0)),
        (LEFT, world(-192.0, 840.0)),
        (UP, world(480.0, -336.0)),
        (DOWN, world(480.0, 2016.0)),
    ];
    for (keys, expected) in cases {
        let scene = duel_scene(0);
        let mut camera = at_rest(&scene, WINDOW, START, 1000.0, 0.0);
        for _ in 0..100 {
            camera.update(&held(keys), &frame(scene, WINDOW, default_settings(), 0.05));
        }
        assert_world_near(camera.focus.target, expected, 1e-3, "bound");
        assert_world_near(camera.focus.current, expected, 0.01, "current at the bound");
    }
}

#[test]
fn a_started_camera_pans_from_its_zone() {
    let scene = duel_scene(1);
    let mut camera = Camera::start(&scene, WINDOW);
    camera.update(&held(UP), &frame(scene, WINDOW, no_easing(), 0.05));
    // Seat 1 starts at (720, 840) and looks along -x; 0.8 x 1,050 x 0.05 =
    // 42.
    assert_world_near(
        camera.focus.target,
        world(720.0 - 42.0, 840.0),
        0.01,
        "seat 1",
    );
}
