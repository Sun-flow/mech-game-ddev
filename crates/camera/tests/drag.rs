//! Pan by dragging (SPECS.md section 10.12, "Pan by dragging" and "Bounds";
//! section 13.8, "a drag keeps the grabbed point under the cursor at every
//! rotation while the focus is inside its bounds").

mod common;

use std::f32::consts::{FRAC_PI_2, PI};

use camera::{Camera, CameraInput, ScreenPoint, ViewRect};
use camera::{screen_to_world, world_to_screen};
use common::{
    DOCKED_VIEW, WINDOW, assert_near, assert_screen_near, assert_world_near, at_rest,
    default_settings, duel_scene, frame, no_input, screen, world,
};

fn dragging_at(cursor: ScreenPoint) -> CameraInput {
    CameraInput {
        drag: Some(cursor),
        ..no_input()
    }
}

const PATH: [ScreenPoint; 5] = [
    screen(500.0, 300.0),
    screen(520.0, 310.0),
    screen(600.0, 350.0),
    screen(700.0, 420.0),
    screen(450.0, 200.0),
];

fn drag_along_path(mut camera: Camera, view: ViewRect, extra: CameraInput) {
    let scene = duel_scene(0);
    let grabbed = screen_to_world(&camera, view, PATH[0]);
    for cursor in PATH {
        let input = CameraInput {
            drag: Some(cursor),
            ..extra
        };
        camera.update(&input, &frame(scene, view, default_settings(), 1.0 / 60.0));
        assert_eq!(camera.grabbed, Some(grabbed), "the grabbed point is kept");
        assert_eq!(camera.focus.current, camera.focus.target, "no easing");
        let drawn = world_to_screen(&camera, view, grabbed);
        assert_screen_near(drawn, cursor, 0.05, "grabbed point under the cursor");
    }
}

#[test]
fn a_drag_keeps_the_grabbed_point_under_the_cursor_at_every_rotation() {
    for view in [WINDOW, DOCKED_VIEW] {
        for rotation in [0.0, 0.5, FRAC_PI_2, 2.0, PI, -1.0, -FRAC_PI_2] {
            // Between the limits of both views (213.33 and 1,066.67 in the
            // window).
            for view_height in [250.0, 600.0, 1050.0] {
                let camera = at_rest(
                    &duel_scene(0),
                    view,
                    world(480.0, 840.0),
                    view_height,
                    rotation,
                );
                drag_along_path(camera, view, no_input());
            }
        }
    }
}

/// While the rotation and the view height ease during a drag, the grabbed
/// point still stays under the cursor in every frame.
#[test]
fn a_drag_holds_while_the_camera_turns_and_zooms() {
    let turning = CameraInput {
        rotate_left: true,
        zoom_notches: 0.5,
        ..no_input()
    };
    let camera = at_rest(&duel_scene(0), WINDOW, world(480.0, 840.0), 900.0, 0.3);
    drag_along_path(camera, WINDOW, turning);
}

#[test]
fn releasing_the_button_ends_the_drag() {
    let scene = duel_scene(0);
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 900.0, 0.0);
    let settings = default_settings();
    camera.update(
        &dragging_at(screen(500.0, 300.0)),
        &frame(scene, WINDOW, settings, 0.016),
    );
    camera.update(
        &dragging_at(screen(560.0, 330.0)),
        &frame(scene, WINDOW, settings, 0.016),
    );
    let focus = camera.focus;
    camera.update(&no_input(), &frame(scene, WINDOW, settings, 0.016));
    assert_eq!(camera.grabbed, None);
    assert_eq!(
        camera.focus, focus,
        "the focus stays where the drag left it"
    );
}

/// Rotation 0, view height 900: 0.8 pixels a world unit. Grabbing (1270,
/// 360) grabs the ground at x = 480 + 630 / 0.8 = 1,267.5. Dragged to
/// (10, 360), the focus would be 480 + 1,260 / 0.8 = 2,055, past the bound
/// at 1,152 (960 x 1.2): it stops there and the grabbed point slips. Dragged
/// back to (1000, 360), the focus is 480 + 270 / 0.8 = 817.5 and the grabbed
/// point is under the cursor again.
#[test]
fn at_a_bound_the_focus_stops_and_the_grabbed_point_slips_until_the_drag_comes_back() {
    let scene = duel_scene(0);
    let settings = default_settings();
    let mut camera = at_rest(&scene, WINDOW, world(480.0, 840.0), 900.0, 0.0);
    camera.update(
        &dragging_at(screen(1270.0, 360.0)),
        &frame(scene, WINDOW, settings, 0.016),
    );
    let grabbed = camera.grabbed.expect("grabbed");
    assert_world_near(grabbed, world(1267.5, 840.0), 0.01, "grabbed point");

    camera.update(
        &dragging_at(screen(10.0, 360.0)),
        &frame(scene, WINDOW, settings, 0.016),
    );
    assert_world_near(camera.focus.current, world(1152.0, 840.0), 0.01, "stopped");
    assert_world_near(
        camera.focus.target,
        world(1152.0, 840.0),
        0.01,
        "target stopped",
    );
    let slipped = world_to_screen(&camera, WINDOW, grabbed);
    // 640 + 0.8 x (1,267.5 - 1,152) = 732.4.
    assert_near(slipped.x, 732.4, 0.05, "slipped from the cursor");

    camera.update(
        &dragging_at(screen(1000.0, 360.0)),
        &frame(scene, WINDOW, settings, 0.016),
    );
    assert_world_near(camera.focus.current, world(817.5, 840.0), 0.01, "came back");
    let drawn = world_to_screen(&camera, WINDOW, grabbed);
    assert_screen_near(drawn, screen(1000.0, 360.0), 0.05, "under the cursor again");
}
