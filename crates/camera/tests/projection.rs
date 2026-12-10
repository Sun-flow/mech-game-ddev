//! World to screen, screen to world, the starting rotation and the fit
//! heights (SPECS.md section 10.12, "Value", "Projection" and "Fit heights";
//! section 13.8, "screen to world and back").

mod common;

use std::f32::consts::{FRAC_PI_2, PI};

use camera::{
    Camera, ScreenPoint, ViewRect, WorldRect, arena_fit, screen_to_world, start_rotation,
    world_to_screen, world_to_screen_transform, zone_fit,
};
use common::{
    ARENA, DOCKED_VIEW, WINDOW, assert_near, assert_same_angle, assert_screen_near,
    assert_world_near, at_rest, duel_scene, screen, upright_scene, view, view_centre, world,
};

const ROTATIONS: [f32; 7] = [0.0, 0.3, FRAC_PI_2, 2.0, PI, -1.2, -FRAC_PI_2];

fn cameras() -> Vec<(Camera, ViewRect)> {
    let mut cameras = Vec::new();
    for view in [WINDOW, DOCKED_VIEW, view(0.0, 0.0, 600.0, 1200.0)] {
        for rotation in ROTATIONS {
            for view_height in [300.0, 1050.0, 1066.0] {
                let camera = at_rest(
                    &duel_scene(0),
                    view,
                    world(700.0, 350.0),
                    view_height,
                    rotation,
                );
                cameras.push((camera, view));
            }
        }
    }
    cameras
}

#[test]
fn world_to_screen_and_back_returns_the_same_point() {
    let points = [
        world(0.0, 0.0),
        world(960.0, 1680.0),
        world(700.0, 350.0),
        world(-200.0, 1100.0),
        world(67.8, 1234.5),
    ];
    for (camera, view) in cameras() {
        for point in points {
            let back = screen_to_world(&camera, view, world_to_screen(&camera, view, point));
            assert_world_near(back, point, 0.01, "world to screen and back");
        }
    }
}

#[test]
fn screen_to_world_and_back_returns_the_same_point() {
    let points = [
        screen(0.0, 0.0),
        screen(1280.0, 720.0),
        screen(640.0, 360.0),
        screen(17.0, 703.0),
        screen(-40.0, 900.0),
    ];
    for (camera, view) in cameras() {
        for point in points {
            let back = world_to_screen(&camera, view, screen_to_world(&camera, view, point));
            assert_screen_near(back, point, 0.01, "screen to world and back");
        }
    }
}

#[test]
fn the_focus_point_is_drawn_at_the_centre_of_the_view() {
    for (camera, view) in cameras() {
        let drawn = world_to_screen(&camera, view, camera.focus.current);
        assert_screen_near(drawn, view_centre(view), 0.01, "focus point");
    }
}

/// Hand calculation: the view's 720 pixels show 400 world units, so a world
/// unit is 1.8 pixels; (600, 350) is 100 right of and 50 below the focus
/// (500, 300), so it is drawn 180 right of and 90 below the view centre
/// (640, 360).
#[test]
fn unturned_the_view_height_sets_the_scale() {
    let camera = at_rest(&upright_scene(), WINDOW, world(500.0, 300.0), 400.0, 0.0);
    let drawn = world_to_screen(&camera, WINDOW, world(600.0, 350.0));
    assert_screen_near(drawn, screen(820.0, 450.0), 0.001, "unturned point");

    // A docked view: 640 pixels show 320 units, 2 pixels a unit, about the
    // view centre (740, 360).
    let camera = at_rest(
        &upright_scene(),
        DOCKED_VIEW,
        world(500.0, 300.0),
        320.0,
        0.0,
    );
    let drawn = world_to_screen(&camera, DOCKED_VIEW, world(600.0, 350.0));
    assert_screen_near(drawn, screen(940.0, 460.0), 0.001, "point in a docked view");
}

/// A positive angle turns the field counter-clockwise on the screen: at a
/// quarter turn, ground that was to the right of the focus is above it, and
/// ground that was below it is to the right. 100 units are 180 pixels.
#[test]
fn a_positive_rotation_turns_the_field_counter_clockwise() {
    let camera = at_rest(
        &upright_scene(),
        WINDOW,
        world(500.0, 300.0),
        400.0,
        FRAC_PI_2,
    );
    let right_of_focus = world_to_screen(&camera, WINDOW, world(600.0, 300.0));
    assert_screen_near(
        right_of_focus,
        screen(640.0, 180.0),
        0.001,
        "right of focus",
    );
    let below_focus = world_to_screen(&camera, WINDOW, world(500.0, 400.0));
    assert_screen_near(below_focus, screen(820.0, 360.0), 0.001, "below focus");

    // A small turn: the on-screen angle of that ground, counted
    // counter-clockwise from screen-right, grows by the rotation.
    let camera = at_rest(&upright_scene(), WINDOW, world(500.0, 300.0), 400.0, 0.25);
    let drawn = world_to_screen(&camera, WINDOW, world(600.0, 300.0));
    let counter_clockwise_angle = (360.0 - drawn.y).atan2(drawn.x - 640.0);
    assert_near(counter_clockwise_angle, 0.25, 1e-5, "on-screen angle");
}

#[test]
fn the_transform_draws_what_world_to_screen_draws() {
    for (camera, view) in cameras() {
        let transform = world_to_screen_transform(&camera, view);
        for point in [world(0.0, 0.0), world(960.0, 1680.0), world(-30.0, 500.0)] {
            let by_numbers = ScreenPoint {
                x: transform.xx * point.x + transform.xy * point.y + transform.tx,
                y: transform.yx * point.x + transform.yy * point.y + transform.ty,
            };
            assert_screen_near(
                by_numbers,
                world_to_screen(&camera, view, point),
                0.01,
                "transform",
            );
        }
    }
}

/// Section 12.5: the camera start of seat 0 puts world +x up the screen, of
/// seat 1 world -x, and of the upright scene world -y.
#[test]
fn the_start_rotation_puts_the_seat_direction_up_the_screen() {
    assert_same_angle(start_rotation(&duel_scene(0)), FRAC_PI_2, "seat 0");
    assert_same_angle(start_rotation(&duel_scene(1)), -FRAC_PI_2, "seat 1");
    assert_same_angle(start_rotation(&upright_scene()), 0.0, "upright");

    for scene in [duel_scene(0), duel_scene(1), upright_scene()] {
        let focus = world(480.0, 840.0);
        let camera = at_rest(&scene, WINDOW, focus, 1000.0, start_rotation(&scene));
        let ahead = world(focus.x + scene.up.x * 100.0, focus.y + scene.up.y * 100.0);
        let drawn = world_to_screen(&camera, WINDOW, ahead);
        // 100 units of 0.72 pixels straight up from the centre.
        assert_screen_near(drawn, screen(640.0, 360.0 - 72.0), 0.01, "up direction");
    }
}

#[test]
fn each_player_starts_with_their_own_half_at_the_bottom() {
    for slot in [0, 1] {
        let scene = duel_scene(slot);
        let arena_centre = world(480.0, 840.0);
        let camera = at_rest(&scene, WINDOW, arena_centre, 1066.0, start_rotation(&scene));
        let zone_centre = world(
            (scene.zone.min.x + scene.zone.max.x) / 2.0,
            (scene.zone.min.y + scene.zone.max.y) / 2.0,
        );
        let drawn = world_to_screen(&camera, WINDOW, zone_centre);
        assert!(drawn.y > 360.0, "seat {slot}: own zone drawn at {drawn:?}");
        assert_near(drawn.x, 640.0, 0.01, "own zone straight below");
    }
}

/// Hand calculation for a 1,280 x 720 view: 90% of it is 1,152 x 648. Turned
/// a quarter, the arena spans 1,680 across the screen and 960 up it: 960 /
/// 0.9 = 1,066.67 by the height; 1,680 x 720 / 1,152 = 1,050 by the width.
/// Seat 0's zone spans 1,680 across and 480 up: 480 / 0.9 = 533.33 by the
/// height; 1,050 by the width.
#[test]
fn fit_heights_of_the_duel_seats_by_hand() {
    for slot in [0, 1] {
        let scene = duel_scene(slot);
        assert_near(arena_fit(&scene, WINDOW), 1066.667, 0.01, "arena fit");
        assert_near(zone_fit(&scene, WINDOW), 1050.0, 0.01, "zone fit");
    }

    // A tall 600 x 1,200 view: 1,680 x 1,200 / 540 = 3,733.33 by the width,
    // more than 1,066.67 by the height. The zone: 3,733.33 and 533.33.
    let tall = view(0.0, 0.0, 600.0, 1200.0);
    assert_near(
        arena_fit(&duel_scene(0), tall),
        3733.333,
        0.01,
        "tall arena fit",
    );
    assert_near(
        zone_fit(&duel_scene(0), tall),
        3733.333,
        0.01,
        "tall zone fit",
    );

    // The docked 1,080 x 640 view: 960 / 0.9 = 1,066.67 by the height;
    // 1,680 x 640 / 972 = 1,106.17 by the width.
    assert_near(
        arena_fit(&duel_scene(1), DOCKED_VIEW),
        1106.173,
        0.01,
        "docked",
    );
}

/// Unturned, the arena spans 960 across and 1,680 up: 1,680 / 0.9 =
/// 1,866.67 by the height in every view. In 1,280 x 720: 960 x 720 / 1,152 =
/// 600 by the width, so 1,866.67. In 1,000 x 1,000: 960 x 1,000 / 900 =
/// 1,066.67 by the width, so 1,866.67. In a tall 500 x 1,000 view the width
/// decides: 960 x 1,000 / 450 = 2,133.33. The zone, 480 across and 1,680 up:
/// 1,866.67 by the height in all three views (by the width 480 x 720 / 1,152
/// = 300, 480 x 1,000 / 900 = 533.33 and 480 x 1,000 / 450 = 1,066.67).
#[test]
fn fit_heights_of_an_unturned_seat_by_hand() {
    let scene = upright_scene();
    let square = view(0.0, 0.0, 1000.0, 1000.0);
    let tall = view(0.0, 0.0, 500.0, 1000.0);
    assert_near(
        arena_fit(&scene, WINDOW),
        1866.667,
        0.01,
        "arena, wide view",
    );
    assert_near(
        arena_fit(&scene, square),
        1866.667,
        0.01,
        "arena, square view",
    );
    assert_near(arena_fit(&scene, tall), 2133.333, 0.01, "arena, tall view");
    assert_near(zone_fit(&scene, WINDOW), 1866.667, 0.01, "zone, wide view");
    assert_near(
        zone_fit(&scene, square),
        1866.667,
        0.01,
        "zone, square view",
    );
    assert_near(zone_fit(&scene, tall), 1866.667, 0.01, "zone, tall view");
}

/// At the fit, with the rectangle centred, every corner lies inside the
/// margins and the rectangle touches the margins on one axis.
fn assert_fits_with_margins(rectangle: WorldRect, fit: f32, rotation: f32, view: ViewRect) {
    let centre = world(
        (rectangle.min.x + rectangle.max.x) / 2.0,
        (rectangle.min.y + rectangle.max.y) / 2.0,
    );
    let camera = at_rest(&duel_scene(0), view, centre, fit, rotation);
    let corners = [
        world(rectangle.min.x, rectangle.min.y),
        world(rectangle.max.x, rectangle.min.y),
        world(rectangle.min.x, rectangle.max.y),
        world(rectangle.max.x, rectangle.max.y),
    ]
    .map(|corner| world_to_screen(&camera, view, corner));
    let left = corners.iter().map(|c| c.x).fold(f32::MAX, f32::min);
    let right = corners.iter().map(|c| c.x).fold(f32::MIN, f32::max);
    let top = corners.iter().map(|c| c.y).fold(f32::MAX, f32::min);
    let bottom = corners.iter().map(|c| c.y).fold(f32::MIN, f32::max);
    let tolerance = 0.05;
    assert!(
        left >= view.x + 0.05 * view.width - tolerance,
        "left {left}"
    );
    assert!(
        right <= view.x + 0.95 * view.width + tolerance,
        "right {right}"
    );
    assert!(top >= view.y + 0.05 * view.height - tolerance, "top {top}");
    assert!(
        bottom <= view.y + 0.95 * view.height + tolerance,
        "bottom {bottom}"
    );
    let touches_sides = (right - left - 0.9 * view.width).abs() <= tolerance;
    let touches_ends = (bottom - top - 0.9 * view.height).abs() <= tolerance;
    assert!(touches_sides || touches_ends, "not the smallest fit");
}

#[test]
fn at_the_fit_heights_the_rectangle_just_fits_inside_the_margins() {
    let views = [
        WINDOW,
        DOCKED_VIEW,
        view(0.0, 0.0, 600.0, 1200.0),
        view(10.0, 20.0, 1900.0, 400.0),
    ];
    for scene in [duel_scene(0), duel_scene(1), upright_scene()] {
        for view in views {
            let rotation = start_rotation(&scene);
            assert_fits_with_margins(ARENA, arena_fit(&scene, view), rotation, view);
            assert_fits_with_margins(scene.zone, zone_fit(&scene, view), rotation, view);
        }
    }
}
