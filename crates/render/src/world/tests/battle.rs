//! The battle: units between ticks, facing, patterns, health bars,
//! barriers, projectiles and the marks timed by the clock (sections 6.8,
//! 10.6, 11, 12.6 and 12.9).

use settings::{HealthBars, TeamPatterns};
use sim::{BattleEvent, BattleState, Fx, Projectile, ProjectileId, ProjectileKind, UnitKind};

use super::*;
use crate::look::{proportions, world_colours};

/// One frame of `state` through the identity camera.
fn frame_of(
    state: &BattleState,
    previous: &[(UnitId, Vec2)],
    fraction: f32,
    settings: &InterfaceSettings,
) -> DrawList {
    let camera = identity_camera();
    paint_once(&input(
        &camera,
        settings,
        Some(duel_world(battle_scene(state, previous, fraction, &[]))),
    ))
}

/// One frame at `now_ms` with `events`, drawn by `painter`.
fn frame_at(
    painter: &mut Painter,
    state: &BattleState,
    events: &[BattleEvent],
    now_ms: u64,
    settings: &InterfaceSettings,
) -> DrawList {
    let camera = identity_camera();
    let mut frame = input(
        &camera,
        settings,
        Some(duel_world(battle_scene(state, &[], 0.0, events))),
    );
    frame.now_ms = now_ms;
    painter.paint(&frame)
}

// ---------------------------------------------------------------------------
// Section 6.8: between ticks.
// ---------------------------------------------------------------------------

/// Section 6.8: a unit is drawn between its position at the previous tick
/// and at the current one, blended by the fraction of a tick that has
/// passed: a quarter of the way from (100, 500) to (200, 500) is (125, 500).
#[test]
fn section_6_8_a_unit_is_drawn_between_its_two_tick_positions() {
    let state = battle(vec![unit(id(0, 1), UnitKind::Sentinel, [200.0, 500.0])]);
    let previous = [(id(0, 1), at(100.0, 500.0))];
    let list = frame_of(&state, &previous, 0.25, &settings());
    let middle = middle_of(&list, entry_colour(1));
    assert!(distance(middle, [125.0, 500.0]) < 0.01, "{middle:?}");
}

/// Section 6.8 (`BattleScene`): "A unit that is not listed is drawn where
/// it is."
#[test]
fn section_6_8_a_unit_without_a_previous_position_is_drawn_where_it_is() {
    let state = battle(vec![unit(id(0, 1), UnitKind::Sentinel, [200.0, 500.0])]);
    let list = frame_of(&state, &[], 0.5, &settings());
    let middle = middle_of(&list, entry_colour(1));
    assert!(distance(middle, [200.0, 500.0]) < 0.01, "{middle:?}");
}

// ---------------------------------------------------------------------------
// Section 12.9: facing.
// ---------------------------------------------------------------------------

/// Whether the Striker's triangle at `centre` points along `facing`: its
/// tip is on the circle of radius 10 that way, and its back is r / 2
/// behind the centre (section 12.9: a regular triangle on the circle).
fn points_along(list: &DrawList, centre: [f32; 2], facing: [f32; 2], colour: Rgb) -> bool {
    let ahead = [centre[0] + 9.0 * facing[0], centre[1] + 9.0 * facing[1]];
    let behind = [centre[0] - 9.0 * facing[0], centre[1] - 9.0 * facing[1]];
    top_rgb_at(list, ahead) == Some(colour) && top_rgb_at(list, behind) != Some(colour)
}

/// Section 12.9: "A unit faces its target".
#[test]
fn section_12_9_a_unit_faces_its_target() {
    let mut striker = unit(id(0, 1), UnitKind::Striker, [300.0, 500.0]);
    striker.target = id(1, 1);
    let target = unit(id(1, 1), UnitKind::Chaff, [300.0, 300.0]);
    // It moves along +x, but the target, up the screen, wins.
    let previous = [(id(0, 1), at(290.0, 500.0))];
    let state = battle(vec![striker, target]);
    let list = frame_of(&state, &previous, 0.5, &settings());
    assert!(points_along(
        &list,
        [295.0, 500.0],
        [0.0, -1.0],
        entry_colour(1)
    ));
}

/// Section 12.9: "or its direction of movement when it has none".
#[test]
fn section_12_9_without_a_target_a_unit_faces_the_way_it_moves() {
    let state = battle(vec![unit(id(0, 1), UnitKind::Striker, [310.0, 500.0])]);
    let previous = [(id(0, 1), at(300.0, 500.0))];
    let list = frame_of(&state, &previous, 0.5, &settings());
    assert!(points_along(
        &list,
        [305.0, 500.0],
        [1.0, 0.0],
        entry_colour(1)
    ));
}

/// Section 12.9: "and the centre of the arena before it has had either":
/// the duel's centre is (1,000, 1,750), which from (400, 950) lies 600 along
/// x and 800 along y, the direction (0.6, 0.8).
#[test]
fn section_12_9_before_either_a_unit_faces_the_centre_of_the_arena() {
    let state = battle(vec![unit(id(0, 1), UnitKind::Striker, [400.0, 950.0])]);
    let list = frame_of(&state, &[], 0.0, &settings());
    assert!(points_along(
        &list,
        [400.0, 950.0],
        [0.6, 0.8],
        entry_colour(1)
    ));
}

/// Section 12.9: facing "is display only and is not in the simulation
/// state", so the painter keeps it: a unit that has moved and then stands
/// still, with no target, keeps facing the way it last moved.
#[test]
fn section_12_9_a_unit_that_stops_keeps_its_facing() {
    let mut painter = Painter::new();
    let (camera, settings) = (identity_camera(), settings());
    let state = battle(vec![unit(id(0, 1), UnitKind::Striker, [480.0, 600.0])]);
    let previous = [(id(0, 1), at(470.0, 600.0))];
    let moving = painter.paint(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &previous, 0.0, &[]))),
    ));
    assert!(points_along(
        &moving,
        [470.0, 600.0],
        [1.0, 0.0],
        entry_colour(1)
    ));
    let standing = painter.paint(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    assert!(points_along(
        &standing,
        [480.0, 600.0],
        [1.0, 0.0],
        entry_colour(1)
    ));
}

// ---------------------------------------------------------------------------
// Section 12.6: team colours, patterns and the rim.
// ---------------------------------------------------------------------------

/// A Sentinel of slot 0 drawn with team entry 6 (vermilion, half), moving
/// along `direction` to (500, 500).
fn half_pattern_sentinel(direction: [f32; 2]) -> DrawList {
    let state = battle(vec![unit(id(0, 1), UnitKind::Sentinel, [500.0, 500.0])]);
    let previous = [(id(0, 1), at(500.0 - direction[0], 500.0 - direction[1]))];
    let scene = battle_scene(&state, &previous, 0.999, &[]);
    let mut world = duel_world(scene);
    world.team_entries[0] = 6;
    let (camera, settings) = (identity_camera(), settings());
    paint_once(&input(&camera, &settings, Some(world)))
}

/// Section 12.6: a unit is its shape filled with its team's colour, the
/// pattern in ink inside it, a rim r / 10 wide in the team's colour that
/// the pattern is not drawn on; "the ink half is the left one", and the
/// pattern turns with the unit. The Sentinel's square has radius 20, so
/// its sides are 20 / sqrt 2 = 14.1 from the centre, and its rim 2 wide.
#[test]
fn section_12_6_the_pattern_turns_with_the_unit_and_stays_off_the_rim() {
    let vermilion = entry_colour(6);
    // Facing +x, its left is up the screen.
    let east = half_pattern_sentinel([1.0, 0.0]);
    assert_eq!(top_rgb_at(&east, [500.0, 492.0]), Some(ink()));
    assert_eq!(top_rgb_at(&east, [500.0, 508.0]), Some(vermilion));
    // On the rim, 0.6 inside the top edge: the team colour, no ink.
    assert_eq!(top_rgb_at(&east, [495.0, 486.5]), Some(vermilion));
    // Just inside the rim: ink.
    assert_eq!(top_rgb_at(&east, [495.0, 488.6]), Some(ink()));
    // Facing -x, its left is down the screen.
    let west = half_pattern_sentinel([-1.0, 0.0]);
    assert_eq!(top_rgb_at(&west, [500.0, 508.0]), Some(ink()));
    assert_eq!(top_rgb_at(&west, [500.0, 492.0]), Some(vermilion));
}

/// Section 12.6: each slot's units are drawn with its team entry: slot 0
/// orange, slot 1 sky blue with stripes.
#[test]
fn section_12_6_units_are_drawn_in_their_slots_team_entry() {
    let state = battle(vec![
        unit(id(0, 1), UnitKind::Bruiser, [300.0, 500.0]),
        unit(id(1, 1), UnitKind::Bruiser, [700.0, 500.0]),
    ]);
    let list = frame_of(&state, &[], 0.0, &settings());
    assert!(distance(middle_of(&list, entry_colour(1)), [300.0, 500.0]) < 0.01);
    assert!(distance(middle_of(&list, entry_colour(2)), [700.0, 500.0]) < 0.01);
    // Stripes are ink; solid has none.
    let ink_middle = middle_of(&list, ink());
    assert!(
        distance(ink_middle, [700.0, 500.0]) < 15.0,
        "{ink_middle:?}"
    );
}

/// Section 12.6: the pattern's lines are 1/5 of r wide, 2/5 with the Team
/// patterns setting on "bold": stripes r / 2 apart then cover about twice
/// as much of the shape.
#[test]
fn section_12_6_bold_patterns_have_lines_twice_as_wide() {
    let state = battle(vec![unit(id(1, 1), UnitKind::Sentinel, [500.0, 500.0])]);
    let normal = area_of(&frame_of(&state, &[], 0.0, &settings()), ink());
    let mut bold_settings = settings();
    bold_settings.team_patterns = TeamPatterns::Bold;
    let bold = area_of(&frame_of(&state, &[], 0.0, &bold_settings), ink());
    assert!(normal > 50.0, "{normal}");
    assert!(
        bold > 1.7 * normal && bold < 2.1 * normal,
        "{normal} {bold}"
    );
}

// ---------------------------------------------------------------------------
// Sections 10.6 and 12.9: health bars.
// ---------------------------------------------------------------------------

/// A Sentinel of slot 0 at (500, 500) with `share` of its maximum HP.
fn sentinel_with_hp(share: i64) -> BattleState {
    let mut sentinel = unit(id(0, 1), UnitKind::Sentinel, [500.0, 500.0]);
    sentinel.hp = sentinel.hp.ratio(share, 100);
    battle(vec![sentinel])
}

fn bar_settings(health_bars: HealthBars) -> InterfaceSettings {
    InterfaceSettings {
        health_bars,
        ..settings()
    }
}

/// Section 12.9: "The health bar is 2 r wide and r / 4 high, never less
/// than 3 pixels high, and sits r / 2 above the shape." For the Sentinel at
/// (500, 500), r = 20: from x 480 to 520, its bottom 20 + 10 above the
/// centre at y 470, 5 high. Section 10.6: "a bar whose length shows HP": at
/// 75% it is filled to x 510.
#[test]
fn section_12_9_the_health_bar_is_2r_wide_r_4_high_and_r_2_above() {
    let list = frame_of(&sentinel_with_hp(75), &[], 0.0, &settings());
    let light = crate::look::world_colours().light;
    assert_eq!(top_rgb_at(&list, [482.0, 467.5]), Some(light));
    assert_eq!(top_rgb_at(&list, [509.0, 467.5]), Some(light));
    assert_eq!(top_rgb_at(&list, [511.0, 467.5]), Some(ink()));
    assert_eq!(top_rgb_at(&list, [518.0, 467.5]), Some(ink()));
    // Nothing between the bar and the shape, nor beyond its ends.
    assert_eq!(top_at(&list, [500.0, 472.0]), None);
    assert_eq!(top_at(&list, [523.0, 467.5]), None);
    // The bar itself is 5 high: from 465 to 470, its outline round it.
    let bar = corners_of(&list, ink());
    let (top, bottom) = bar
        .iter()
        .fold((f32::MAX, f32::MIN), |(t, b), p| (t.min(p[1]), b.max(p[1])));
    assert!(
        close(top, 465.0, 1e-3) && close(bottom, 470.0, 1e-3),
        "{top} {bottom}"
    );
}

/// Section 12.9: never less than 3 pixels high. Zoomed out to 0.2 pixels
/// per unit, r / 4 is one pixel, so the bar is 3.
#[test]
fn section_12_9_the_health_bar_is_never_less_than_3_pixels_high() {
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    let state = sentinel_with_hp(75);
    let list = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    let bar = corners_of(&list, ink());
    let (top, bottom) = bar
        .iter()
        .fold((f32::MAX, f32::MIN), |(t, b), p| (t.min(p[1]), b.max(p[1])));
    assert!(close(bottom - top, 3.0, 1e-3), "{top} {bottom}");
}

/// Section 10.6: the bar "also changes from a full outline to a notched one
/// below half, so it does not rely on colour". The outline runs one pixel
/// above the bar's top at y 465; below half it is cut a third of the way
/// along.
#[test]
fn section_10_6_below_half_the_health_bars_outline_is_notched() {
    let light = crate::look::world_colours().light;
    let a_third = [480.0 + 40.0 / 3.0, 464.5];
    let a_sixth = [480.0 + 40.0 / 6.0, 464.5];
    let above_half = frame_of(&sentinel_with_hp(60), &[], 0.0, &settings());
    assert_eq!(top_rgb_at(&above_half, a_third), Some(light));
    assert_eq!(top_rgb_at(&above_half, a_sixth), Some(light));
    let below_half = frame_of(&sentinel_with_hp(40), &[], 0.0, &settings());
    assert_eq!(top_at(&below_half, a_third), None);
    assert_eq!(top_rgb_at(&below_half, a_sixth), Some(light));
}

/// Section 12.11, Health bars: "never, impaired, always". Section 12.9: with
/// Impaired the bar is drawn for a unit that has lost HP, or that is
/// poisoned, burning, frozen or on acid at full HP (A169).
#[test]
fn section_12_11_health_bars_follow_the_setting() {
    let full = battle(vec![unit(id(0, 1), UnitKind::Sentinel, [500.0, 500.0])]);
    let damaged = sentinel_with_hp(75);
    let has_bar = |state: &BattleState, setting| {
        painted(&frame_of(state, &[], 0.0, &bar_settings(setting)), ink())
    };
    assert!(has_bar(&full, HealthBars::Always));
    assert!(has_bar(&damaged, HealthBars::Always));
    assert!(!has_bar(&full, HealthBars::Impaired));
    assert!(has_bar(&damaged, HealthBars::Impaired));
    assert!(!has_bar(&full, HealthBars::Never));
    assert!(!has_bar(&damaged, HealthBars::Never));
    let mut poisoned = full.clone();
    poisoned.units[0].poison_stacks = 1;
    let mut burning = full.clone();
    burning.units[0].burn_ticks = 30;
    let mut frozen = full.clone();
    frozen.units[0].frozen_ticks = 22;
    let mut on_acid = full.clone();
    on_acid.units[0].acid_ticks = 1;
    for state in [&poisoned, &burning, &frozen, &on_acid] {
        assert!(has_bar(state, HealthBars::Always));
        assert!(has_bar(state, HealthBars::Impaired));
        assert!(!has_bar(state, HealthBars::Never));
    }
}

// ---------------------------------------------------------------------------
// Sections 10.6 and 12.9: the poison mark and the burn mark (A152).
// ---------------------------------------------------------------------------

/// A Sentinel of slot 0 at (500, 500) with 75% of its HP, poisoned with
/// `stacks` stacks and burning for `burn_ticks` more ticks. Its bar runs
/// from x 480 to 520 and from y 465 to 470, with its outline a pixel
/// outside; a mark is 10 wide and 10 high.
fn sentinel_with_statuses(stacks: u8, burn_ticks: u16) -> BattleState {
    let mut state = sentinel_with_hp(75);
    state.units[0].poison_stacks = stacks;
    state.units[0].poison_ticks = if stacks > 0 { 100 } else { 0 };
    state.units[0].burn_ticks = burn_ticks;
    state
}

/// Section 12.9: "A poisoned unit shows a small filled triangle pointing
/// down at the left end of its health bar", twice the bar's height each
/// way, just outside the outline. Here: from x 469 to 479 and y 462.5 to
/// 472.5, its point at (474, 472.5).
#[test]
fn section_12_9_a_poisoned_unit_shows_a_triangle_pointing_down_at_the_left_end_of_its_bar() {
    let light = crate::look::world_colours().light;
    let list = frame_of(&sentinel_with_statuses(1, 0), &[], 0.0, &settings());
    // Wide at the top, narrow at the bottom.
    assert_eq!(top_rgb_at(&list, [470.5, 463.5]), Some(light));
    assert_eq!(top_rgb_at(&list, [477.5, 463.5]), Some(light));
    assert_eq!(top_rgb_at(&list, [474.0, 471.0]), Some(light));
    assert_eq!(top_at(&list, [470.5, 471.5]), None);
    assert_eq!(top_at(&list, [477.5, 471.5]), None);
    // Nothing beyond it, and nothing at the right end.
    assert_eq!(top_at(&list, [468.0, 463.5]), None);
    assert_eq!(top_at(&list, [474.0, 461.5]), None);
    assert_eq!(top_at(&list, [526.0, 465.0]), None);
    // The bar is whole: its first pixels still show HP.
    assert_eq!(top_rgb_at(&list, [480.5, 467.5]), Some(light));

    // Any number of stacks shows the one mark; none shows none.
    let five = frame_of(&sentinel_with_statuses(5, 0), &[], 0.0, &settings());
    assert_eq!(top_rgb_at(&five, [474.0, 471.0]), Some(light));
    let none = frame_of(&sentinel_with_statuses(0, 0), &[], 0.0, &settings());
    assert_eq!(top_at(&none, [474.0, 464.0]), None);
}

/// Section 12.9: "a burning one a small filled chevron pointing up, a
/// triangle whose base is notched to its centre, at the right end". Here:
/// from x 521 to 531 and y 462.5 to 472.5, its point at (526, 462.5) and
/// the notch reaching up to (526, 467.5).
#[test]
fn section_12_9_a_burning_unit_shows_a_chevron_pointing_up_at_the_right_end_of_its_bar() {
    let light = crate::look::world_colours().light;
    let list = frame_of(&sentinel_with_statuses(0, 1), &[], 0.0, &settings());
    // The point, and the two arms beside the notch.
    assert_eq!(top_rgb_at(&list, [526.0, 465.0]), Some(light));
    assert_eq!(top_rgb_at(&list, [522.5, 470.0]), Some(light));
    assert_eq!(top_rgb_at(&list, [529.5, 470.0]), Some(light));
    // The notch, and the corners above the arms.
    assert_eq!(top_at(&list, [526.0, 470.5]), None);
    assert_eq!(top_at(&list, [522.0, 463.5]), None);
    assert_eq!(top_at(&list, [530.0, 463.5]), None);
    // Nothing beyond it, and nothing at the left end.
    assert_eq!(top_at(&list, [532.0, 471.5]), None);
    assert_eq!(top_at(&list, [474.0, 464.0]), None);
}

/// Section 12.9: "so neither relies on colour": both are in the light
/// marks colour, and differ by their shape and their end of the bar. A
/// unit that is both shows both.
#[test]
fn section_12_9_the_two_marks_differ_by_shape_and_side_not_by_colour() {
    let light = crate::look::world_colours().light;
    let list = frame_of(&sentinel_with_statuses(3, 40), &[], 0.0, &settings());
    // The poison mark is filled at its top corners and the burn mark is
    // not; the burn mark is filled at its bottom corners and the poison
    // mark is not.
    assert_eq!(top_rgb_at(&list, [470.5, 463.5]), Some(light));
    assert_eq!(top_at(&list, [470.5, 471.5]), None);
    assert_eq!(top_at(&list, [522.0, 463.5]), None);
    assert_eq!(top_rgb_at(&list, [522.5, 471.0]), Some(light));
}

/// Section 12.9 (R21.17): a unit on acid shows "a small zigzag under its
/// health bar": four strokes, 20 wide and 5 high under a bar 5 high, so from
/// x 490 to 510 and y 472 to 477, with its corners at the bottom at x 495
/// and 505. It follows the Health bars setting, and at the ends of the bar
/// stands nothing.
#[test]
fn section_12_9_a_unit_on_acid_shows_a_zigzag_under_its_bar() {
    let light = crate::look::world_colours().light;
    let mut state = sentinel_with_hp(75);
    state.units[0].acid_ticks = 2;
    let list = frame_of(&state, &[], 0.0, &settings());
    let shown = |x: f32, y: f32| top_rgb_at(&list, [x, y]) == Some(light);
    for (x, y) in [
        (492.5, 474.5),
        (497.5, 474.5),
        (502.5, 474.5),
        (507.5, 474.5),
    ] {
        assert!(shown(x, y), "the middle of a stroke at {x}, {y}");
    }
    for (x, y) in [(495.0, 476.0), (505.0, 476.0), (500.0, 473.0)] {
        assert!(shown(x, y), "a corner at {x}, {y}");
    }
    for (x, y) in [(495.0, 473.0), (505.0, 473.0), (500.0, 476.5)] {
        assert!(!shown(x, y), "between two strokes at {x}, {y}");
    }
    assert_eq!(top_at(&list, [474.0, 464.0]), None);
    assert_eq!(top_at(&list, [526.0, 465.0]), None);

    let plain = frame_of(&sentinel_with_hp(75), &[], 0.0, &settings());
    assert_eq!(top_at(&plain, [497.5, 474.5]), None);
    let never = frame_of(&state, &[], 0.0, &bar_settings(HealthBars::Never));
    assert_eq!(top_at(&never, [497.5, 474.5]), None);
}

/// Section 12.9: "The marks are part of the health bar: they are drawn
/// when the bar is, by the Health bars setting."
#[test]
fn section_12_9_the_marks_are_drawn_when_the_health_bar_is() {
    let light = crate::look::world_colours().light;
    let damaged = sentinel_with_statuses(2, 30);
    let mut full = damaged.clone();
    full.units[0].hp = Fx::from_int(2_200);
    let marks = |state: &BattleState, setting| {
        let list = frame_of(state, &[], 0.0, &bar_settings(setting));
        (
            top_rgb_at(&list, [474.0, 464.0]) == Some(light),
            top_rgb_at(&list, [526.0, 465.0]) == Some(light),
        )
    };
    assert_eq!(marks(&damaged, HealthBars::Always), (true, true));
    assert_eq!(marks(&full, HealthBars::Always), (true, true));
    assert_eq!(marks(&damaged, HealthBars::Impaired), (true, true));
    // A poisoned and burning unit at full HP is impaired (A169).
    assert_eq!(marks(&full, HealthBars::Impaired), (true, true));
    assert_eq!(marks(&full, HealthBars::Never), (false, false));
    assert_eq!(marks(&damaged, HealthBars::Never), (false, false));
}

/// Section 12.9: "twice as wide and twice as high as the bar is high, so
/// never less than 6 pixels". Zoomed out to 0.2 pixels per unit the bar is
/// 3 pixels high and the poison mark 6 by 6.
#[test]
fn section_12_9_a_mark_is_never_less_than_6_pixels() {
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    let state = sentinel_with_statuses(1, 0);
    let with_mark = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    let plain = sentinel_with_statuses(0, 0);
    let without = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&plain, &[], 0.0, &[]))),
    ));
    // The mark is the one triangle the poisoned frame has more.
    let light = crate::look::world_colours().light;
    let before: Vec<_> = triangles(&without).collect();
    let extra: Vec<_> = triangles(&with_mark)
        .filter(|triangle| !before.contains(triangle))
        .collect();
    assert_eq!(extra.len(), 1);
    let (corners, colour) = extra[0];
    assert_eq!(colour.rgb(), light);
    let (min_x, max_x, min_y, max_y) = corners.iter().fold(
        (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
        |(x0, x1, y0, y1), p| (x0.min(p[0]), x1.max(p[0]), y0.min(p[1]), y1.max(p[1])),
    );
    assert!(close(max_x - min_x, 6.0, 1e-3), "{min_x} {max_x}");
    assert!(close(max_y - min_y, 6.0, 1e-3), "{min_y} {max_y}");
}

// ---------------------------------------------------------------------------
// Section 10.6: barriers.
// ---------------------------------------------------------------------------

/// Section 10.6: "barriers as a ring at their radius with a second arc
/// showing remaining barrier HP". The Shield's barrier has radius 80 and
/// 3,500 HP (section 12.1); at half of it the arc runs from the top of the
/// ring clockwise to its bottom, so on the right.
#[test]
fn section_10_6_a_barrier_is_a_ring_with_an_arc_for_its_hp() {
    let mut shield = unit(id(1, 1), UnitKind::Shield, [500.0, 500.0]);
    shield.barrier_hp = Fx::from_int(1_750);
    let state = battle(vec![shield.clone()]);
    let list = frame_of(&state, &[], 0.0, &settings());
    let centre = [500.0, 500.0];

    let ring: Vec<_> = corners_of(&list, entry_colour(2))
        .into_iter()
        .filter(|p| distance(*p, centre) > 40.0)
        .collect();
    assert!(!ring.is_empty());
    assert!(ring.iter().all(|p| close(distance(*p, centre), 80.0, 1.5)));

    let arc = corners_of(&list, crate::look::world_colours().light);
    assert!(!arc.is_empty());
    assert!(arc.iter().all(|p| distance(*p, centre) > 80.0));
    assert!(
        arc.iter().all(|p| p[0] >= 500.0 - 1e-3),
        "only on the right"
    );
    assert!(
        arc.iter().any(|p| close(p[0], 500.0, 1e-3) && p[1] < 500.0),
        "from the top"
    );
    assert!(
        arc.iter().any(|p| close(p[0], 500.0, 1e-3) && p[1] > 500.0),
        "to the bottom"
    );
    assert!(arc.iter().any(|p| p[0] > 580.0), "through the right");

    // A unit whose barrier is gone has no ring.
    let mut broken = shield;
    broken.barrier_hp = Fx::ZERO;
    let list = frame_of(&battle(vec![broken]), &[], 0.0, &settings());
    assert!(
        corners_of(&list, entry_colour(2))
            .iter()
            .all(|p| distance(*p, centre) < 40.0)
    );
}

// ---------------------------------------------------------------------------
// Section 12.9: projectiles.
// ---------------------------------------------------------------------------

/// A projectile of slot 1 at `pos`, moving `step` per tick.
fn projectile(kind: ProjectileKind, pos: [f32; 2], step: [f32; 2]) -> Projectile {
    Projectile {
        id: ProjectileId(1),
        team: TeamId(1),
        attacker: id(1, 1),
        kind,
        pos: at(pos[0], pos[1]),
        step: at(step[0], step[1]),
        travel_left: Fx::from_int(100),
        damage: Fx::from_int(10),
        splash_radius: Fx::ZERO,
        armour_pierce: false,
        slows: false,
        pierce_left: 0,
        tested: Vec::new(),
        poisons: false,
        burns: false,
        missed: false,
    }
}

fn with_projectile(projectile: Projectile) -> BattleState {
    let mut state = battle(Vec::new());
    state.projectiles.push(projectile);
    state
}

/// Section 12.9: "a bullet is a dot of radius 2", tinted with its team's
/// colour (section 12.6), the team of the slot that fired it.
#[test]
fn section_12_9_a_bullet_is_a_dot_of_radius_2() {
    let state = with_projectile(projectile(
        ProjectileKind::Bullet,
        [300.0, 300.0],
        [0.0, 0.0],
    ));
    let list = frame_of(&state, &[], 0.0, &settings());
    let blue = entry_colour(2);
    assert_eq!(top_rgb_at(&list, [301.9, 300.0]), Some(blue));
    assert_eq!(top_at(&list, [302.1, 300.0]), None);
}

/// Section 12.9: projectiles are "never smaller than 2 pixels": at 0.2
/// pixels per unit a bullet's radius would be 0.4 pixels; it is drawn 2
/// pixels across.
#[test]
fn section_12_9_a_projectile_is_never_smaller_than_2_pixels() {
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    let state = with_projectile(projectile(
        ProjectileKind::Bullet,
        [500.0, 500.0],
        [0.0, 0.0],
    ));
    let list = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    let blue = entry_colour(2);
    assert_eq!(top_rgb_at(&list, [500.95, 500.0]), Some(blue));
    assert_eq!(top_at(&list, [501.05, 500.0]), None);
}

/// Section 12.9: "a laser a line 12 long and 1.5 wide along its
/// direction"; 1.5 pixels is below 2, so it is 2 wide. A projectile is
/// drawn between ticks like a unit (section 6.8): half a tick after the
/// state, half a step behind its position.
#[test]
fn section_12_9_a_laser_is_a_line_12_long_along_its_direction() {
    let state = with_projectile(projectile(
        ProjectileKind::Laser,
        [500.0, 500.0],
        [12.0, 0.0],
    ));
    let list = frame_of(&state, &[], 0.5, &settings());
    let blue = entry_colour(2);
    let centre = [494.0, 500.0];
    for (dx, dy, inside) in [
        (5.9, 0.0, true),
        (-5.9, 0.0, true),
        (6.1, 0.0, false),
        (-6.1, 0.0, false),
        (0.0, 0.95, true),
        (0.0, 1.05, false),
    ] {
        let p = [centre[0] + dx, centre[1] + dy];
        assert_eq!(top_rgb_at(&list, p) == Some(blue), inside, "{p:?}");
    }
}

/// Section 12.9: "a rocket a diamond 8 long and 4 wide", along its
/// direction.
#[test]
fn section_12_9_a_rocket_is_a_diamond_8_long_and_4_wide() {
    let state = with_projectile(projectile(
        ProjectileKind::Rocket,
        [500.0, 600.0],
        [0.0, 12.0],
    ));
    let list = frame_of(&state, &[], 0.5, &settings());
    let blue = entry_colour(2);
    let centre = [500.0, 594.0];
    for (dx, dy, inside) in [
        (0.0, 3.9, true),
        (0.0, -3.9, true),
        (0.0, 4.1, false),
        (1.9, 0.0, true),
        (-1.9, 0.0, true),
        (2.1, 0.0, false),
        (1.5, 2.0, false),
    ] {
        let p = [centre[0] + dx, centre[1] + dy];
        assert_eq!(top_rgb_at(&list, p) == Some(blue), inside, "{p:?}");
    }
}

// ---------------------------------------------------------------------------
// Sections 10.6, 11 and 12.9: marks timed by the clock.
// ---------------------------------------------------------------------------

/// Section 12.9: "A splash ring is drawn at the splash radius for 300 ms."
#[test]
fn section_12_9_a_splash_ring_is_drawn_for_300_ms() {
    let state = battle(Vec::new());
    let splash = [BattleEvent::Splash {
        pos: at(400.0, 400.0),
        radius: Fx::from_int(45),
    }];
    let light = crate::look::world_colours().light;
    let ring_drawn = |list: &DrawList| {
        let ring = corners_of(list, light);
        !ring.is_empty()
            && ring
                .iter()
                .all(|p| close(distance(*p, [400.0, 400.0]), 45.0, 1.5))
    };
    let mut painter = Painter::new();
    assert!(ring_drawn(&frame_at(
        &mut painter,
        &state,
        &splash,
        1_000,
        &settings()
    )));
    assert!(ring_drawn(&frame_at(
        &mut painter,
        &state,
        &[],
        1_299,
        &settings()
    )));
    assert!(!ring_drawn(&frame_at(
        &mut painter,
        &state,
        &[],
        1_300,
        &settings()
    )));
    assert_eq!(proportions().splash_ring_ms, 300);
}

/// Section 12.9: "a death mark, an X of the unit's size in the colour
/// `#A9B4C2`, for 600 ms". The Sentinel's radius is 20, so the X reaches
/// 20 along each axis from where it died; a dead unit is not drawn.
#[test]
fn section_12_9_a_death_mark_is_an_x_of_the_units_size_for_600_ms() {
    let mut dead = unit(id(0, 1), UnitKind::Sentinel, [400.0, 400.0]);
    dead.alive = false;
    dead.hp = Fx::ZERO;
    let state = battle(vec![dead]);
    let died = [BattleEvent::Died {
        victim: id(0, 1),
        killer: id(1, 1),
        pos: at(400.0, 400.0),
    }];
    let mark = world_colours().death_mark;
    let mut painter = Painter::new();
    let list = frame_at(&mut painter, &state, &died, 1_000, &settings());
    assert!(!painted(&list, entry_colour(1)), "a dead unit is not drawn");
    for p in [
        [414.0, 414.0],
        [386.0, 414.0],
        [419.0, 381.0],
        [400.0, 400.0],
    ] {
        assert_eq!(top_rgb_at(&list, p), Some(mark), "{p:?}");
    }
    for p in [[414.0, 400.0], [400.0, 386.0], [422.0, 422.0]] {
        assert_eq!(top_at(&list, p), None, "{p:?}");
    }
    let later = frame_at(&mut painter, &state, &[], 1_599, &settings());
    assert!(painted(&later, mark));
    let gone = frame_at(&mut painter, &state, &[], 1_600, &settings());
    assert!(!painted(&gone, mark));
}

/// Section 10.6: "a hit flash (a unit's fill lightens for 100 ms when it
/// is hit)".
#[test]
fn section_10_6_a_hit_lightens_the_units_fill_for_100_ms() {
    let state = battle(vec![unit(id(0, 1), UnitKind::Chaff, [500.0, 500.0])]);
    let hit = [BattleEvent::Hit {
        victim: id(0, 1),
        attacker: id(1, 1),
        removed: Fx::from_int(30),
        pos: at(500.0, 500.0),
    }];
    let orange = entry_colour(1);
    let mut painter = Painter::new();
    let lit = top_rgb_at(
        &frame_at(&mut painter, &state, &hit, 1_000, &settings()),
        [500.0, 501.0],
    )
    .expect("the unit is drawn");
    assert_ne!(lit, orange);
    assert!(
        lit.r >= orange.r && lit.g > orange.g && lit.b > orange.b,
        "{lit:?}"
    );
    let still = frame_at(&mut painter, &state, &[], 1_099, &settings());
    assert_eq!(top_rgb_at(&still, [500.0, 501.0]), Some(lit));
    let over = frame_at(&mut painter, &state, &[], 1_100, &settings());
    assert_eq!(top_rgb_at(&over, [500.0, 501.0]), Some(orange));
}

/// Section 12.9: "An instant shot is a line 2 pixels wide from the
/// attacker to the point where the shot ended, in the attacker's team
/// colour, drawn for 150 ms and fading out over that time" (R8.11). The
/// Sniper of slot 1 stands at (300, 300); the shot ended at (600, 300).
fn shot_scene() -> (BattleState, [BattleEvent; 1]) {
    let state = battle(vec![unit(id(1, 1), UnitKind::Sniper, [300.0, 300.0])]);
    let shot = [BattleEvent::Shot {
        attacker: id(1, 1),
        end: at(600.0, 300.0),
    }];
    (state, shot)
}

#[test]
fn section_12_9_an_instant_shot_is_a_line_2_pixels_wide_for_150_ms_that_fades() {
    let (state, shot) = shot_scene();
    let blue = entry_colour(2);
    let mut painter = Painter::new();

    let list = frame_at(&mut painter, &state, &shot, 1_000, &settings());
    for (p, inside) in [
        ([450.0, 300.0], true),
        ([590.0, 300.9], true),
        ([450.0, 301.1], false),
        ([450.0, 298.9], false),
        ([610.0, 300.0], false),
    ] {
        assert_eq!(top_rgb_at(&list, p) == Some(blue), inside, "{p:?}");
    }
    assert_eq!(top_at(&list, [450.0, 300.0]).map(|c| c.a), Some(255));

    // Half way through it is half faded, and it is gone at 150 ms.
    let half = frame_at(&mut painter, &state, &[], 1_075, &settings());
    let faded = top_at(&half, [450.0, 300.0]).expect("still drawn");
    assert_eq!(faded.rgb(), blue);
    assert!((120..=135).contains(&faded.a), "{faded:?}");
    let last = frame_at(&mut painter, &state, &[], 1_149, &settings());
    assert!(top_at(&last, [450.0, 300.0]).is_some());
    let gone = frame_at(&mut painter, &state, &[], 1_150, &settings());
    assert_eq!(top_at(&gone, [450.0, 300.0]), None);
}

/// Section 12.9: "with reduced motion on it is drawn for the same time
/// without fading".
#[test]
fn section_12_9_with_reduced_motion_an_instant_shot_is_drawn_150_ms_without_fading() {
    let (state, shot) = shot_scene();
    let mut calm = settings();
    calm.reduced_motion = true;
    let mut painter = Painter::new();

    let first = frame_at(&mut painter, &state, &shot, 1_000, &calm);
    assert_eq!(top_at(&first, [450.0, 300.0]).map(|c| c.a), Some(255));
    let half = frame_at(&mut painter, &state, &[], 1_075, &calm);
    let full = top_at(&half, [450.0, 300.0]).expect("still drawn");
    assert_eq!((full.rgb(), full.a), (entry_colour(2), 255));
    let gone = frame_at(&mut painter, &state, &[], 1_150, &calm);
    assert_eq!(top_at(&gone, [450.0, 300.0]), None);
}

/// Section 10.6 and R11.5: "With reduced motion on, splash rings, death
/// marks and hit flashes are not drawn"; "units, projectiles and health
/// still are drawn".
#[test]
fn section_11_reduced_motion_draws_no_splash_death_mark_or_flash() {
    let mut dead = unit(id(1, 2), UnitKind::Sentinel, [300.0, 300.0]);
    dead.alive = false;
    let mut hurt = unit(id(0, 1), UnitKind::Chaff, [500.0, 500.0]);
    hurt.hp = hurt.hp.ratio(1, 2);
    let mut state = battle(vec![hurt, dead]);
    state.projectiles.push(projectile(
        ProjectileKind::Bullet,
        [700.0, 700.0],
        [0.0, 0.0],
    ));
    let events = [
        BattleEvent::Splash {
            pos: at(600.0, 600.0),
            radius: Fx::from_int(45),
        },
        BattleEvent::Died {
            victim: id(1, 2),
            killer: id(0, 1),
            pos: at(300.0, 300.0),
        },
        BattleEvent::Hit {
            victim: id(0, 1),
            attacker: id(1, 2),
            removed: Fx::from_int(10),
            pos: at(500.0, 500.0),
        },
    ];
    let mut calm = settings();
    calm.reduced_motion = true;
    let list = frame_at(&mut Painter::new(), &state, &events, 1_000, &calm);
    assert!(!painted(&list, world_colours().death_mark));
    let splash_ring = corners_of(&list, crate::look::world_colours().light)
        .into_iter()
        .any(|p| close(distance(p, [600.0, 600.0]), 45.0, 1.5));
    assert!(!splash_ring, "no splash ring");
    assert_eq!(
        top_rgb_at(&list, [500.0, 501.0]),
        Some(entry_colour(1)),
        "no flash"
    );
    assert_eq!(
        top_rgb_at(&list, [700.0, 700.0]),
        Some(entry_colour(2)),
        "the bullet"
    );
    assert!(painted(&list, ink()), "the health bar");
}

/// The marks of one battle are not carried into the next: a state whose
/// tick count went down is a new battle.
#[test]
fn a_new_battle_forgets_the_marks_of_the_last() {
    let mut painter = Painter::new();
    let state = battle(Vec::new());
    let splash = [BattleEvent::Splash {
        pos: at(400.0, 400.0),
        radius: Fx::from_int(45),
    }];
    let light = crate::look::world_colours().light;
    assert!(painted(
        &frame_at(&mut painter, &state, &splash, 1_000, &settings()),
        light
    ));
    let mut next = battle(Vec::new());
    next.tick = 0;
    assert!(!painted(
        &frame_at(&mut painter, &next, &[], 1_010, &settings()),
        light
    ));
}

/// Section 10.6 (A128): the unit whose card shows has a dashed circle about
/// it at its attack range in its owner's effective stats: a Striker's 160.
/// No other unit has one, and with no card there is none.
#[test]
fn section_10_6_the_carded_unit_shows_its_range_circle() {
    let colour = Rgba::translucent(world_colours().light, crate::world::planning::RANGE_OPACITY);
    let striker = id(0, 1);
    let carded = [striker];
    let state = battle(vec![
        unit(striker, UnitKind::Striker, [500.0, 500.0]),
        unit(id(1, 1), UnitKind::Ranger, [900.0, 500.0]),
    ]);
    let camera = identity_camera();
    let settings = settings();
    let mut world = duel_world(battle_scene(&state, &[], 0.0, &[]));
    let none = paint_once(&input(&camera, &settings, Some(world.clone())));
    assert!(!triangles(&none).any(|(_, c)| c == colour));

    if let Scene::Battle(scene) = &mut world.scene {
        scene.carded_units = &carded;
    }
    let list = paint_once(&input(&camera, &settings, Some(world)));
    let pieces: Vec<[f32; 2]> = triangles(&list)
        .filter(|(_, c)| *c == colour)
        .map(|(t, _)| t[0])
        .collect();
    assert!(pieces.len() > 50, "{}", pieces.len());
    for p in pieces {
        assert!(close(distance(p, [500.0, 500.0]), 160.0, 1.5), "{p:?}");
    }
}

/// Section 10.6 (A128): a carded unit with a minimum range, a Sniper (150),
/// shows a see-through disc of that radius in the minimum range colour,
/// outlined by a solid line of it.
#[test]
fn section_10_6_the_carded_unit_shows_its_minimum_range() {
    let red = world_colours().min_range;
    let sniper = id(0, 1);
    let carded = [sniper];
    let state = battle(vec![unit(sniper, UnitKind::Sniper, [600.0, 600.0])]);
    let camera = identity_camera();
    let settings = settings();
    let mut world = duel_world(battle_scene(&state, &[], 0.0, &[]));
    if let Scene::Battle(scene) = &mut world.scene {
        scene.carded_units = &carded;
    }
    let list = paint_once(&input(&camera, &settings, Some(world)));
    let fill = Rgba::translucent(red, crate::world::planning::MIN_RANGE_FILL);
    assert!(colours_at(&list, [600.0, 700.0]).contains(&fill));
    assert!(!colours_at(&list, [600.0, 770.0]).contains(&fill));
    let outline: Vec<[f32; 2]> = triangles(&list)
        .filter(|(_, c)| *c == Rgba::opaque(red))
        .map(|(t, _)| t[0])
        .collect();
    assert!(outline.len() > 50);
    for p in outline {
        assert!(close(distance(p, [600.0, 600.0]), 150.0, 2.0), "{p:?}");
    }
}

// ---------------------------------------------------------------------------
// Section 12.9: the Echo's pulse and Aftershock's delayed blast (A148).
// ---------------------------------------------------------------------------

/// Section 12.9: "A pulse is a ring of radius 4": its outer edge is 4 from
/// its centre and its middle is not filled, in its team's colour.
#[test]
fn section_12_9_a_pulse_is_a_ring_of_radius_4() {
    let state = with_projectile(projectile(
        ProjectileKind::Pulse,
        [300.0, 300.0],
        [0.0, 0.0],
    ));
    let list = frame_of(&state, &[], 0.0, &settings());
    let blue = entry_colour(2);
    for (dx, dy) in [(3.9, 0.0), (-3.9, 0.0), (0.0, 3.9), (0.0, -3.9)] {
        let p = [300.0 + dx, 300.0 + dy];
        assert_eq!(top_rgb_at(&list, p), Some(blue), "{p:?}");
    }
    assert_eq!(top_at(&list, [304.1, 300.0]), None);
    assert_eq!(top_at(&list, [300.0, 300.0]), None, "a ring, not a dot");
    assert_eq!(top_at(&list, [302.0, 300.0]), None, "a ring, not a dot");
    assert_eq!(proportions().pulse_radius, 4.0);
}

/// Section 12.9: a pulse is "never smaller than 3 pixels": at 0.2 pixels per
/// unit its radius would be 0.8 pixels; it is drawn 3 pixels across.
#[test]
fn section_12_9_a_pulse_is_never_smaller_than_3_pixels() {
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    let state = with_projectile(projectile(
        ProjectileKind::Pulse,
        [500.0, 500.0],
        [0.0, 0.0],
    ));
    let list = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    let blue = entry_colour(2);
    assert_eq!(top_rgb_at(&list, [501.45, 500.0]), Some(blue));
    assert_eq!(top_at(&list, [501.55, 500.0]), None);
    assert_eq!(proportions().pulse_min_px, 3.0);
}

/// A state with one delayed blast of slot 1 at (400, 400), radius 15, with
/// `ticks_left` to wait.
fn with_blast(ticks_left: u16) -> BattleState {
    let mut state = battle(Vec::new());
    state.delayed_blasts.push(sim::DelayedBlast {
        team: TeamId(1),
        attacker: id(1, 1),
        pos: at(400.0, 400.0),
        ticks_left,
        damage: Fx::from_int(80),
        splash_radius: Fx::from_int(15),
        slows: false,
    });
    state
}

/// Whether `list` holds a ring in `colour` about (400, 400) at `radius`.
fn blast_ring_at(list: &DrawList, colour: Rgb, radius: f32) -> bool {
    let ring = corners_of(list, colour);
    !ring.is_empty()
        && ring
            .iter()
            .all(|p| close(distance(*p, [400.0, 400.0]), radius, 1.0))
}

/// Section 12.9: "A delayed blast (R8.8) shows a thin ring at its splash
/// radius that closes to its centre over the second it waits, its radius
/// being the splash radius x `ticks_left` / 30", in its team's colour.
#[test]
fn section_12_9_a_delayed_blast_is_a_ring_that_closes_over_its_second() {
    let blue = entry_colour(2);
    for (ticks_left, radius) in [(30, 15.0), (20, 10.0), (10, 5.0), (2, 1.0)] {
        let list = frame_of(&with_blast(ticks_left), &[], 0.0, &settings());
        assert!(blast_ring_at(&list, blue, radius), "{ticks_left} ticks");
        // Thin: nothing is drawn at its centre.
        if radius > 2.0 {
            assert_eq!(top_at(&list, [400.0, 400.0]), None);
        }
    }
    // Without a blast nothing is drawn there.
    let list = frame_of(&battle(Vec::new()), &[], 0.0, &settings());
    assert!(corners_of(&list, blue).is_empty());
}

/// Section 12.9: "with reduced motion: a still ring at the splash radius".
#[test]
fn section_12_9_with_reduced_motion_a_delayed_blast_is_a_still_ring() {
    let mut calm = settings();
    calm.reduced_motion = true;
    let blue = entry_colour(2);
    for ticks_left in [30, 20, 10, 1] {
        let list = frame_of(&with_blast(ticks_left), &[], 0.0, &calm);
        assert!(blast_ring_at(&list, blue, 15.0), "{ticks_left} ticks");
    }
}

/// Section 12.9: the Echo is drawn as a filled circle inside a ring, in its
/// team's colour: its centre and its ring are painted and the gap between
/// them is not.
#[test]
fn section_12_9_an_echo_is_drawn_as_a_filled_circle_inside_a_ring() {
    let state = battle(vec![unit(id(1, 1), UnitKind::Echo, [300.0, 300.0])]);
    let list = frame_of(&state, &[], 0.0, &settings());
    let blue = entry_colour(2);
    // Radius 12: the ring from 10 to 12, the centre out to 6.
    assert!(painted_at(&list, [311.0, 300.0], blue));
    assert!(painted_at(&list, [300.0, 289.0], blue));
    assert!(painted_at(&list, [305.5, 300.0], blue));
    assert!(colours_at(&list, [308.0, 300.0]).is_empty());
    assert!(colours_at(&list, [300.0, 308.0]).is_empty());
    assert!(colours_at(&list, [312.5, 300.0]).is_empty());
}

// ---------------------------------------------------------------------------
// Section 12.9: the Seeder, its canisters, the grounds and a frozen unit
// (A159).
// ---------------------------------------------------------------------------

/// Section 12.9: the Seeder is "the front half of the disc of radius r, its
/// flat side a diameter across the unit's centre, at right angles to the way
/// it faces". With no target and no move it faces the centre of the arena.
#[test]
fn section_12_9_a_seeder_is_drawn_as_the_front_half_of_its_disc() {
    let centre = [300.0, 300.0];
    let state = battle(vec![unit(id(1, 1), UnitKind::Seeder, centre)]);
    let list = frame_of(&state, &[], 0.0, &settings());
    let blue = entry_colour(2);
    let to_middle: [f32; 2] = [1_000.0 - 300.0, 1_750.0 - 300.0];
    let length = to_middle[0].hypot(to_middle[1]);
    let front = [to_middle[0] / length, to_middle[1] / length];
    let side = [-front[1], front[0]];
    let place = |ahead: f32, across: f32| {
        [
            centre[0] + ahead * front[0] + across * side[0],
            centre[1] + ahead * front[1] + across * side[1],
        ]
    };
    // Radius 12: painted ahead of the flat side out to the circle, and not
    // behind it.
    for (ahead, across) in [
        (11.0, 0.0),
        (1.0, 0.0),
        (1.0, 11.0),
        (1.0, -11.0),
        (8.0, 8.0),
    ] {
        assert!(
            painted_at(&list, place(ahead, across), blue),
            "{ahead} {across}"
        );
    }
    for (ahead, across) in [
        (-1.0, 0.0),
        (-6.0, 0.0),
        (-1.0, 11.0),
        (-11.0, 0.0),
        (12.5, 0.0),
    ] {
        assert!(
            colours_at(&list, place(ahead, across)).is_empty(),
            "{ahead} {across}"
        );
    }
}

/// A ground of slot 1's Seeder `id(1, 1)` about (400, 400), radius 40.
fn ground(delay: u16, burns: bool, freezes: bool) -> sim::Ground {
    sim::Ground {
        team: TeamId(1),
        attacker: id(1, 1),
        pos: at(400.0, 400.0),
        radius: Fx::from_int(40),
        delay,
        ticks_left: 60,
        burns,
        freezes,
        toxic: false,
        slows: true,
        acid: false,
    }
}

/// A state with `ground` and the units `units`.
fn with_ground(ground: sim::Ground, units: Vec<sim::Unit>) -> BattleState {
    let mut state = battle(units);
    state.grounds.push(ground);
    state
}

/// A Seeder of slot 1 at `pos` that has died: it is in the state and is not
/// drawn, so only its canister shows in its colour.
fn dead_seeder(pos: [f32; 2]) -> sim::Unit {
    let mut seeder = unit(id(1, 1), UnitKind::Seeder, pos);
    seeder.alive = false;
    seeder
}

/// The smallest rectangle round everything painted in `colour`: its least
/// and greatest corner.
fn box_of(list: &DrawList, colour: Rgb) -> ([f32; 2], [f32; 2]) {
    let corners = corners_of(list, colour);
    assert!(!corners.is_empty(), "nothing is painted in {colour:?}");
    corners
        .iter()
        .fold(([f32::MAX; 2], [f32::MIN; 2]), |(min, max), p| {
            (
                [min[0].min(p[0]), min[1].min(p[1])],
                [max[0].max(p[0]), max[1].max(p[1])],
            )
        })
}

/// One frame of `state` at `fraction` of a tick.
fn frame_between(state: &BattleState, fraction: f32) -> DrawList {
    frame_of(state, &[], fraction, &settings())
}

/// Section 12.9: "A canister in flight ... is a square 4 across ... drawn at
/// the point `delay` x the Seeder's projectile speed per tick from `pos`
/// towards the Seeder". The Seeder's speed is 125 a second, 25/6 a tick, so
/// 6 ticks from landing the canister is 25 from where it lands.
#[test]
fn section_12_9_a_canister_is_a_square_4_across_on_its_way_to_its_ground() {
    let state = with_ground(ground(6, true, true), vec![dead_seeder([200.0, 400.0])]);
    let list = frame_between(&state, 1.0);
    let (min, max) = box_of(&list, entry_colour(2));
    for (got, want) in [
        (min[0], 373.0),
        (max[0], 377.0),
        (min[1], 398.0),
        (max[1], 402.0),
    ] {
        assert!(close(got, want, 0.01), "{min:?} to {max:?}");
    }
    assert_eq!(proportions().canister_size, 4.0);
    // A canister in flight shows no ground yet: the square's two triangles
    // are all that is painted in its colour.
    assert_eq!(corners_of(&list, entry_colour(2)).len(), 6);
}

/// Section 6.8 for a canister, as for a projectile: between ticks it is a
/// tick's flight behind, blended forward by the fraction of a tick.
#[test]
fn section_6_8_a_canister_is_drawn_between_its_two_tick_positions() {
    let state = with_ground(ground(6, false, false), vec![dead_seeder([200.0, 400.0])]);
    let step = 125.0 / 30.0;
    for (fraction, away) in [(0.0, 7.0 * step), (0.5, 6.5 * step), (1.0, 6.0 * step)] {
        let list = frame_between(&state, fraction);
        let middle = middle_of(&list, entry_colour(2));
        assert!(
            distance(middle, [400.0 - away, 400.0]) < 0.01,
            "{fraction}: {middle:?}"
        );
    }
}

/// Section 12.9: "and no nearer the Seeder than the Seeder itself": a
/// canister 30 ticks from landing would be 125 from its ground; its Seeder
/// is 100 away, and it is drawn there.
#[test]
fn section_12_9_a_canister_is_never_drawn_beyond_its_seeder() {
    let state = with_ground(ground(30, false, false), vec![dead_seeder([400.0, 300.0])]);
    let middle = middle_of(&frame_between(&state, 1.0), entry_colour(2));
    assert!(distance(middle, [400.0, 300.0]) < 0.01, "{middle:?}");
    // It follows a living Seeder, drawn where the Seeder is drawn; the
    // square is then on the Seeder's own shape, so a state without the
    // Seeder shows the other end: the canister is drawn where it lands.
    let alone = with_ground(ground(30, false, false), Vec::new());
    let middle = middle_of(&frame_between(&alone, 1.0), entry_colour(2));
    assert!(distance(middle, [400.0, 400.0]) < 0.01, "{middle:?}");
}

/// Section 12.9: a canister is "never smaller than 3 pixels": at 0.2 pixels
/// per unit it would be 0.8 pixels across.
#[test]
fn section_12_9_a_canister_is_never_smaller_than_3_pixels() {
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    let mut canister = ground(3, false, false);
    canister.pos = at(500.0, 500.0);
    let state = with_ground(canister, Vec::new());
    let list = paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    let (min, max) = box_of(&list, entry_colour(2));
    assert!(close(max[0] - min[0], 3.0, 0.01), "{min:?} to {max:?}");
    assert!(close(max[1] - min[1], 3.0, 0.01), "{min:?} to {max:?}");
    assert_eq!(proportions().canister_min_px, 3.0);
}

/// What is painted in slot 1's colour for a lying ground about (400, 400)
/// of radius 40: the triangles of its outline, whose corners are all within
/// a pixel of the radius, and the marks inside it, each with how far apart
/// its corners reach.
struct GroundLook {
    outline: usize,
    marks: Vec<f32>,
}

impl GroundLook {
    fn of(list: &DrawList) -> GroundLook {
        let mut look = GroundLook {
            outline: 0,
            marks: Vec::new(),
        };
        let blue = entry_colour(2);
        for (triangle, _) in triangles(list).filter(|(_, c)| c.rgb() == blue) {
            let from_centre = triangle.map(|p| distance(p, [400.0, 400.0]));
            assert!(
                from_centre.iter().all(|d| *d <= 41.0),
                "outside the ground: {triangle:?}"
            );
            if from_centre.iter().all(|d| *d >= 39.0) {
                look.outline += 1;
            } else {
                let [a, b, c] = triangle;
                let reach = distance(a, b).max(distance(b, c)).max(distance(c, a));
                look.marks.push(reach);
            }
        }
        look
    }

    /// The marks that are lines: longer than any dot.
    fn lines(&self) -> usize {
        self.marks.iter().filter(|reach| **reach >= 6.0).count()
    }

    /// The marks that are dots: no more than 3 pixels from corner to corner.
    fn dots(&self) -> usize {
        self.marks.iter().filter(|reach| **reach <= 3.0).count()
    }
}

/// Section 12.9: "A ground that lies is a disc at its `radius` outlined in
/// its team's colour: a plain outline when it only slows".
#[test]
fn section_12_9_a_ground_that_only_slows_is_a_plain_outline() {
    let state = with_ground(ground(0, false, false), Vec::new());
    let look = GroundLook::of(&frame_between(&state, 0.0));
    assert!(look.outline > 50, "{}", look.outline);
    assert!(look.marks.is_empty(), "{:?}", look.marks);
}

/// Section 12.9: "crossed by diagonal lines when it burns, dotted when it
/// freezes, both when both, so the kinds of ground do not rely on colour".
#[test]
fn section_12_9_a_burning_ground_has_lines_and_a_freezing_one_dots() {
    let look_of = |burns, freezes| {
        let state = with_ground(ground(0, burns, freezes), Vec::new());
        GroundLook::of(&frame_between(&state, 0.0))
    };
    let burning = look_of(true, false);
    assert!(burning.outline > 50);
    assert!(burning.lines() >= 8, "{}", burning.lines());
    assert_eq!(burning.lines(), burning.marks.len(), "lines only");

    let freezing = look_of(false, true);
    assert!(freezing.outline > 50);
    assert!(freezing.dots() >= 40, "{}", freezing.dots());
    assert_eq!(freezing.dots(), freezing.marks.len(), "dots only");

    let both = look_of(true, true);
    assert_eq!(both.lines(), burning.lines());
    assert_eq!(both.dots(), freezing.dots());
    assert_eq!(both.marks.len(), both.lines() + both.dots());
}

/// Section 12.9 (R21.17): an acid ground's outline is a zigzag between the
/// circle of its radius and one 5 pixels inside it, so it differs from every
/// other ground by its shape; nothing is inside it, and it stands still.
#[test]
fn section_12_9_an_acid_ground_has_a_zigzag_edge() {
    let mut acid = ground(0, false, false);
    acid.slows = false;
    acid.acid = true;
    let state = with_ground(acid, Vec::new());
    let blue = entry_colour(2);
    let list = frame_between(&state, 0.0);
    let reaches: Vec<f32> = corners_of(&list, blue)
        .into_iter()
        .map(|p| distance(p, [400.0, 400.0]))
        .collect();
    let (least, most) = reaches
        .iter()
        .fold((f32::MAX, 0.0_f32), |(least, most), reach| {
            (least.min(*reach), most.max(*reach))
        });
    assert!((38.5..=40.5).contains(&most), "{most}");
    assert!((32.5..=35.5).contains(&least), "{least}");
    // 251 pixels round at 8 a tooth: 31 teeth of two strokes each.
    assert_eq!(reaches.len(), 31 * 2 * 6);
    // Walking round at the middle of the teeth crosses the line again and
    // again; a plain outline is crossed nowhere.
    let crossed = |state: &BattleState| {
        let list = frame_between(state, 0.0);
        let on = |step: u32| {
            let turn = std::f32::consts::TAU * step as f32 / 1_000.0;
            let at = [400.0 + 36.7 * turn.cos(), 400.0 + 36.7 * turn.sin()];
            top_rgb_at(&list, at) == Some(blue)
        };
        (0..1_000).filter(|step| on(*step) && !on(step + 1)).count()
    };
    assert_eq!(crossed(&state), 62);
    let slowing = with_ground(ground(0, false, false), Vec::new());
    assert_eq!(crossed(&slowing), 0);
    let mut painter = Painter::new();
    let first = frame_at(&mut painter, &state, &[], 0, &settings());
    let later = frame_at(&mut painter, &state, &[], 500, &settings());
    assert_eq!(corners_of(&first, blue), corners_of(&later, blue));
}

/// Section 12.9: a burning ground's lines are diagonal: each runs at 45
/// degrees on the screen.
#[test]
fn section_12_9_a_burning_grounds_lines_are_diagonal() {
    let state = with_ground(ground(0, true, false), Vec::new());
    let list = frame_between(&state, 0.0);
    let blue = entry_colour(2);
    let mut lines = 0;
    for (triangle, _) in triangles(&list).filter(|(_, c)| c.rgb() == blue) {
        if triangle
            .iter()
            .all(|p| distance(*p, [400.0, 400.0]) >= 39.0)
        {
            continue;
        }
        // The longest side of a line's triangle runs along the line.
        let [a, b, c] = triangle;
        let longest = [(a, b), (b, c), (c, a)]
            .into_iter()
            .max_by(|x, y| distance(x.0, x.1).total_cmp(&distance(y.0, y.1)))
            .unwrap();
        let (dx, dy) = (longest.1[0] - longest.0[0], longest.1[1] - longest.0[1]);
        // Within the line's own width of 45 degrees.
        assert!((dx.abs() - dy.abs()).abs() <= 2.2, "{triangle:?}");
        lines += 1;
    }
    assert!(lines >= 8);
}

/// The marks of a ground with both effects at `now_ms`.
fn marks_at(now_ms: u64, settings: &InterfaceSettings) -> Vec<[f32; 2]> {
    let state = with_ground(ground(0, true, true), Vec::new());
    let mut painter = Painter::new();
    let list = frame_at(&mut painter, &state, &[], now_ms, settings);
    corners_of(&list, entry_colour(2))
        .into_iter()
        .filter(|p| distance(*p, [400.0, 400.0]) < 39.0)
        .collect()
}

/// Section 12.9: "its lines drift slowly across it, and with reduced motion
/// they do not move."
#[test]
fn section_12_9_a_grounds_lines_drift_and_with_reduced_motion_stay_still() {
    let moving = settings();
    assert_ne!(marks_at(0, &moving), marks_at(500, &moving));
    // Slowly: in a tenth of a second no mark moves a pixel.
    let (first, later) = (marks_at(1_000, &moving), marks_at(1_100, &moving));
    assert_ne!(first, later);
    let mut calm = settings();
    calm.reduced_motion = true;
    assert_eq!(marks_at(0, &calm), marks_at(500, &calm));
    assert_eq!(marks_at(0, &calm), marks_at(12_345, &calm));
}

/// Section 12.9: a ground lies under the units: a unit standing on it is
/// painted after it.
#[test]
fn section_12_9_a_ground_is_drawn_under_the_units() {
    let sentinel = unit(id(0, 1), UnitKind::Sentinel, [400.0, 400.0]);
    let state = with_ground(ground(0, true, true), vec![sentinel]);
    let list = frame_between(&state, 0.0);
    assert_eq!(top_rgb_at(&list, [400.0, 400.0]), Some(entry_colour(1)));
    assert_eq!(top_rgb_at(&list, [405.0, 395.0]), Some(entry_colour(1)));
}

/// Section 12.9: "A frozen unit (`frozen_ticks` above 0) is drawn with a
/// ring around it, at 5/4 of its radius, in the light marks colour": 25 for
/// a Sentinel of radius 20.
#[test]
fn section_12_9_a_frozen_unit_has_a_ring_at_five_quarters_of_its_radius() {
    let light = world_colours().light;
    let mut frozen = unit(id(0, 1), UnitKind::Sentinel, [300.0, 300.0]);
    frozen.frozen_ticks = 1;
    // Without its health bar, which a frozen unit shows with Impaired and
    // which is light too (A169).
    let list = frame_of(
        &battle(vec![frozen]),
        &[],
        0.0,
        &bar_settings(HealthBars::Never),
    );
    let ring = corners_of(&list, light);
    assert!(ring.len() > 50);
    for p in ring {
        assert!(close(distance(p, [300.0, 300.0]), 25.0, 1.0), "{p:?}");
    }
    assert_eq!(proportions().frozen_ring, 1.25);

    // Not frozen: no ring, also when frost is building up on it.
    let mut chilled = unit(id(0, 1), UnitKind::Sentinel, [300.0, 300.0]);
    chilled.frost_ticks = 44;
    let list = frame_between(&battle(vec![chilled]), 0.0);
    assert!(corners_of(&list, light).is_empty());
}

// ---------------------------------------------------------------------------
// Sections 10.6 and 12.9: the level outline (A188).
// ---------------------------------------------------------------------------

/// A Sentinel of slot 0 at (500, 500) at `level`, facing +x: the centre of
/// the arena is at (1,000, 1,750), so it is given a target straight ahead.
fn sentinel_at_level(level: u8) -> BattleState {
    let mut sentinel = unit(id(0, 1), UnitKind::Sentinel, [500.0, 500.0]);
    sentinel.level = level;
    sentinel.target = id(1, 1);
    let far = unit(id(1, 1), UnitKind::Chaff, [900.0, 500.0]);
    battle(vec![sentinel, far])
}

/// Section 12.9: "its own shape, turned and sized as it is drawn, in a
/// level colour ... under it, eight times, each moved by the outline's
/// width ... silver at level 2, gold at level 3 and ruby from level 4 on
/// ... Its width is r / 4 in silver, 5 r / 16 in gold and 3 r / 8 in
/// ruby". The Sentinel is a square with its corners on the circle of
/// r = 20, so its sides are 14.14 from its centre; the outline's are 5,
/// 6.25 and 7.5 farther out.
#[test]
fn section_12_9_a_levelled_unit_has_an_outline_in_its_levels_colour_and_width() {
    let colours = world_colours();
    let side = 20.0 / std::f32::consts::SQRT_2;
    for (level, colour, width) in [
        (2, colours.level_silver, 5.0),
        (3, colours.level_gold, 6.25),
        (4, colours.level_ruby, 7.5),
        (9, colours.level_ruby, 7.5),
    ] {
        let list = frame_of(&sentinel_at_level(level), &[], 0.0, &settings());
        let edge = side + width;
        // The border shows on every side, just inside its edge, and
        // nothing is painted just beyond it.
        for [dx, dy] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
            let inside = [500.0 + dx * (edge - 0.3), 500.0 + dy * (edge - 0.3)];
            let beyond = [500.0 + dx * (edge + 0.3), 500.0 + dy * (edge + 0.3)];
            assert_eq!(
                top_rgb_at(&list, inside),
                Some(colour),
                "{level} {inside:?}"
            );
            assert_eq!(top_at(&list, beyond), None, "{level} {beyond:?}");
        }
        // The border goes round the corners too: a corner of the square
        // moved along the diagonal by the width.
        let corner = side + width / std::f32::consts::SQRT_2 - 0.3;
        assert_eq!(
            top_rgb_at(&list, [500.0 + corner, 500.0 + corner]),
            Some(colour),
            "{level}"
        );
        // The unit itself is drawn over it, unchanged.
        assert_eq!(
            top_rgb_at(&list, [500.0, 500.0 + side - 0.5]),
            Some(entry_colour(1))
        );
        // The outline is eight copies of the square.
        let square = (2.0 * side) * (2.0 * side);
        assert!(close(area_of(&list, colour), 8.0 * square, 0.5), "{level}");
    }
}

/// Section 12.9: "Every level outline of a battle is drawn before any
/// unit, so that in a close formation no outline covers a neighbour's team
/// colour." Two Sentinels of level 4 stand 30 apart: the second's ruby
/// reaches 21.64 to its left, over the first's square, which still shows
/// its team colour there.
#[test]
fn section_12_9_no_outline_covers_a_neighbouring_unit() {
    let mut first = unit(id(0, 1), UnitKind::Sentinel, [500.0, 500.0]);
    let mut second = unit(id(0, 2), UnitKind::Sentinel, [530.0, 500.0]);
    for sentinel in [&mut first, &mut second] {
        sentinel.level = 4;
        sentinel.target = id(1, 1);
    }
    let far = unit(id(1, 1), UnitKind::Chaff, [900.0, 500.0]);
    let list = frame_of(&battle(vec![first, second, far]), &[], 0.0, &settings());
    assert_eq!(top_rgb_at(&list, [512.0, 500.0]), Some(entry_colour(1)));
    assert_eq!(top_rgb_at(&list, [518.0, 500.0]), Some(entry_colour(1)));
    // Between the two squares, at x 514.14 to 515.86, the ruby shows.
    assert_eq!(
        top_rgb_at(&list, [515.0, 500.0]),
        Some(world_colours().level_ruby)
    );
}

/// Section 12.9: "A unit of level 1 has no outline."
#[test]
fn section_12_9_a_unit_of_level_1_has_no_outline() {
    let list = frame_of(&sentinel_at_level(1), &[], 0.0, &settings());
    let colours = world_colours();
    for colour in [colours.level_silver, colours.level_gold, colours.level_ruby] {
        assert!(!painted(&list, colour));
    }
    let side = 20.0 / std::f32::consts::SQRT_2;
    assert_eq!(top_at(&list, [500.0 + side + 0.5, 500.0]), None);
}

/// Section 12.9: "never less than 2 pixels at 100% scale". Zoomed out to
/// 0.2 pixels per unit the Sentinel's r is 4 pixels, and r / 4, 5 r / 16
/// and 3 r / 8 are 1, 1.25 and 1.5, so each outline is 2 wide: it reaches
/// 2.83 + 2 to each side of the centre.
#[test]
fn section_12_9_an_outline_is_never_less_than_its_least_width() {
    let colours = world_colours();
    let camera = camera([500.0, 500.0], 5_000.0, 0.0);
    let settings = settings();
    for (level, colour, width) in [
        (2, colours.level_silver, 2.0),
        (3, colours.level_gold, 2.0),
        (4, colours.level_ruby, 2.0),
    ] {
        let state = sentinel_at_level(level);
        let list = paint_once(&input(
            &camera,
            &settings,
            Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
        ));
        let corners = corners_of(&list, colour);
        let left = corners.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
        let right = corners.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        let wanted = 2.0 * (4.0 / std::f32::consts::SQRT_2 + width);
        assert!(close(right - left, wanted, 1e-2), "{level}: {left} {right}");
    }
}

/// Section 12.9: the outline is the unit's "own shape, turned and sized
/// as it is drawn": a Striker's triangle points the way the unit faces,
/// and so does its outline, which reaches farther ahead of the centre, past
/// the tip, than behind it, past the base.
#[test]
fn section_12_9_the_outline_turns_with_the_unit() {
    let mut striker = unit(id(0, 1), UnitKind::Striker, [500.0, 500.0]);
    striker.level = 3;
    striker.target = id(1, 1);
    let far = unit(id(1, 1), UnitKind::Chaff, [900.0, 500.0]);
    let list = frame_of(&battle(vec![striker, far]), &[], 0.0, &settings());
    let gold = world_colours().level_gold;
    // The tip is at x 510; the outline's at 510 + 10 x 5 / 16.
    assert_eq!(top_rgb_at(&list, [512.5, 500.0]), Some(gold));
    assert_eq!(top_at(&list, [513.5, 500.0]), None);
    // The base is at x 495, and the outline's at 495 less the same.
    assert_eq!(top_rgb_at(&list, [492.5, 500.0]), Some(gold));
    assert_eq!(top_at(&list, [491.0, 500.0]), None);
}
