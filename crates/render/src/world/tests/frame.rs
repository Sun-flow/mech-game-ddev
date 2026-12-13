//! The frame as a whole: no world, the arena view, the camera, the scale
//! factor and true size (sections 5.4, 10.12 and 10.13).

use camera::{ViewRect, WorldPoint, world_to_screen};
use sim::UnitKind;

use super::*;
use crate::world::canvas::ClipRect;

/// Section 5.4, step 5: "With no world in `input` it draws nothing."
#[test]
fn with_no_world_nothing_is_drawn() {
    let (camera, settings) = (identity_camera(), settings());
    assert_eq!(
        Painter::new().try_paint(&input(&camera, &settings, None)),
        None
    );
}

/// The painter builds a frame's list in the storage of the frame before:
/// the list holds nothing of that frame, and a frame that draws nothing
/// leaves the storage as it was.
#[test]
fn a_list_built_in_the_storage_of_the_frame_before_is_the_same_list() {
    let (camera, settings) = (identity_camera(), settings());
    let crowded = battle(vec![unit(id(0, 1), UnitKind::Striker, [480.0, 840.0])]);
    let empty = battle(Vec::new());
    let with_a_unit = input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&crowded, &[], 0.0, &[]))),
    );
    let without = input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&empty, &[], 0.0, &[]))),
    );
    let fresh = paint_once(&without);

    let mut spare = paint_once(&with_a_unit).vertices;
    assert!(spare.len() > fresh.vertices.len());
    let (mut memory, mut looks) = (Memory::default(), UnitLooks::default());
    let built = paint(&without, SURFACE, &mut memory, &mut looks, &mut spare);
    assert_eq!(built.as_ref(), Some(&fresh));
    assert!(spare.is_empty(), "the storage was taken");

    let mut spare = fresh.vertices.clone();
    let nothing = input(&camera, &settings, None);
    assert_eq!(
        paint(&nothing, SURFACE, &mut memory, &mut looks, &mut spare),
        None
    );
    assert_eq!(spare, fresh.vertices);
}

/// Section 10.12: the world is drawn inside the arena view, which is given
/// in logical pixels; drawing is in physical pixels (`FrameInput`).
#[test]
fn section_10_12_the_world_is_kept_inside_the_arena_view_in_physical_pixels() {
    let (camera, settings) = (identity_camera(), settings());
    let state = battle(Vec::new());
    let mut frame = input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    );
    frame.view = ViewRect {
        x: 100.0,
        y: 50.0,
        width: 800.0,
        height: 600.0,
    };
    frame.scale_factor = 1.5;
    let list = paint_once(&frame);
    assert_eq!(
        list.clip,
        ClipRect {
            x: 150,
            y: 75,
            width: 1_200,
            height: 900,
        }
    );

    // A view that has left the surface leaves nothing to draw.
    frame.view.x = 1_400.0;
    assert_eq!(Painter::new().try_paint(&frame), None);
    // A view of zero height (a minimised window) neither.
    frame.view = ViewRect {
        height: 0.0,
        ..VIEW
    };
    assert_eq!(Painter::new().try_paint(&frame), None);
}

/// Sections 10.12 and 10.13: a unit is drawn where the camera's projection
/// puts it, at its true size: a Chaff is a dot of radius 5 (section 12.9).
/// The view shows 300 world units in 600 logical pixels, at a scale factor
/// of 2: 4 physical pixels per unit, so the dot is 20 pixels in radius.
#[test]
fn section_10_12_the_camera_places_units_at_their_true_size() {
    let camera = camera([200.0, 300.0], 300.0, 0.7);
    let settings = settings();
    let state = battle(vec![unit(id(0, 1), UnitKind::Chaff, [210.0, 300.0])]);
    let mut frame = input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    );
    frame.view = ViewRect {
        x: 100.0,
        y: 50.0,
        width: 800.0,
        height: 600.0,
    };
    frame.scale_factor = 2.0;
    let list = paint_once(&frame);

    let logical = world_to_screen(&camera, frame.view, WorldPoint { x: 210.0, y: 300.0 });
    let centre = [logical.x * 2.0, logical.y * 2.0];
    let orange = entry_colour(1);
    let middle = middle_of(&list, orange);
    assert!(
        distance(middle, centre) < 0.01,
        "{middle:?} against {centre:?}"
    );
    for corner in corners_of(&list, orange) {
        assert!(close(distance(corner, centre), 20.0, 0.01) || distance(corner, centre) < 0.01);
    }
    assert_eq!(
        top_rgb_at(&list, [centre[0] + 19.0, centre[1]]),
        Some(orange)
    );
    assert_ne!(
        top_rgb_at(&list, [centre[0] + 21.0, centre[1]]),
        Some(orange)
    );
}

/// Section 10.13 (Q323, a trial): "a unit whose radius would be drawn
/// under 3 pixels is drawn with a radius of 3 pixels". Zoomed out to 0.2
/// pixels per unit, a Chaff (radius 5, so 1 pixel) is drawn 3 pixels in
/// radius, and no larger.
#[test]
fn section_10_13_a_unit_is_drawn_at_least_3_pixels_in_radius() {
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    let state = battle(vec![unit(id(0, 1), UnitKind::Chaff, [500.0, 500.0])]);
    let list = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    let corners = corners_of(&list, entry_colour(1));
    assert!(!corners.is_empty());
    let farthest = corners
        .iter()
        .map(|corner| distance(*corner, [500.0, 500.0]))
        .fold(0.0_f32, f32::max);
    assert!(farthest <= 3.0 + 1e-3, "{farthest}");
    assert!(farthest > 2.0, "enlarged from 1 pixel: {farthest}");
}

/// Sections 10.12 and 12.5: the camera's rotation turns what is drawn.
/// Seat 0 of `duel` starts with the world's +x up the screen (a rotation
/// of a quarter turn), so a Striker that moves along +x points up.
#[test]
fn section_10_12_a_turned_camera_turns_the_units() {
    let camera = camera([300.0, 500.0], 1_000.0, std::f32::consts::FRAC_PI_2);
    let settings = settings();
    let state = battle(vec![unit(id(0, 1), UnitKind::Striker, [300.0, 500.0])]);
    let previous = [(id(0, 1), at(290.0, 500.0))];
    let list = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &previous, 0.0, &[]))),
    ));
    // Drawn at (290, 500), 10 below the focus along the world's x, which
    // points up: 10 pixels below the view's centre.
    let orange = entry_colour(1);
    assert_eq!(top_rgb_at(&list, [500.0, 510.0 - 9.0]), Some(orange));
    assert_ne!(top_rgb_at(&list, [500.0, 510.0 + 9.0]), Some(orange));
}
