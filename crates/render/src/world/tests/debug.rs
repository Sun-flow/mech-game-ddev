//! The debug views of section 13.7: the distance field of a chosen team,
//! the uniform grid, unit IDs, targets and hit discs.

use sim::field::{UNREACHABLE, field_size};
use sim::{DistanceField, FieldCell, TeamId, UnitKind};

use super::*;
use crate::look::world_colours;
use crate::world::digits::segments;

fn debug_frame(state: &BattleState, debug: DebugViews) -> DrawList {
    let (camera, settings) = (identity_camera(), settings());
    let mut frame = input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(state, &[], 0.0, &[]))),
    );
    frame.debug = debug;
    paint_once(&frame)
}

/// Team 0's field over the duel's 96 x 168 cells of 10 (R8.2): a cell's
/// cost is ten times its column, and the cell in column 10, row 10 is
/// unreachable.
fn with_field() -> BattleState {
    let mut state = battle(Vec::new());
    let size = field_size(state.arena_width, state.arena_height);
    let cells = (0..size.rows)
        .flat_map(|row| (0..size.cols).map(move |col| (col, row)))
        .map(|(col, row)| {
            if (col, row) == (10, 10) {
                FieldCell {
                    dist: UNREACHABLE,
                    label: UnitId::NONE,
                }
            } else {
                FieldCell {
                    dist: (col * 10) as u16,
                    label: id(1, 1),
                }
            }
        })
        .collect::<Vec<_>>();
    state.fields.push(DistanceField {
        team: TeamId(0),
        cells: cells.into(),
    });
    state
}

/// Section 13.7: "the distance field of a chosen team (as shaded cells)".
/// A cell nearer a source is shaded more strongly; a cell no path reaches
/// is shaded apart.
#[test]
fn section_13_7_the_distance_field_is_drawn_as_shaded_cells() {
    let state = with_field();
    let views = DebugViews {
        distance_field: Some(TeamId(0)),
        ..DebugViews::default()
    };
    let list = debug_frame(&state, views);
    let shade = |p| {
        colours_at(&list, p)
            .into_iter()
            .find(|c| c.rgb() == world_colours().debug_reachable)
            .map(|c| c.a)
    };
    let near = shade([5.0, 5.0]).expect("the source's cell is shaded");
    let far = shade([505.0, 5.0]).expect("a far cell is shaded");
    assert!(near > far, "{near} {far}");
    assert!(painted_at(
        &list,
        [105.0, 105.0],
        world_colours().debug_unreached
    ));
    assert!(!painted_at(
        &list,
        [115.0, 105.0],
        world_colours().debug_unreached
    ));

    // Another team's field, which the battle does not have, shades nothing.
    let other = DebugViews {
        distance_field: Some(TeamId(1)),
        ..DebugViews::default()
    };
    assert!(!painted(
        &debug_frame(&state, other),
        world_colours().debug_reachable
    ));
    assert!(!painted(
        &debug_frame(&state, DebugViews::default()),
        world_colours().debug_reachable
    ));
}

/// Section 13.7: "the uniform grid", whose cells are 50 on a side (R8.4:
/// "50 to start with").
#[test]
fn section_13_7_the_uniform_grid_is_drawn() {
    let state = battle(Vec::new());
    let views = DebugViews {
        uniform_grid: true,
        ..DebugViews::default()
    };
    let list = debug_frame(&state, views);
    assert!(painted_at(
        &list,
        [50.0, 333.0],
        world_colours().debug_uniform_grid
    ));
    assert!(painted_at(
        &list,
        [333.0, 100.0],
        world_colours().debug_uniform_grid
    ));
    assert!(!painted_at(
        &list,
        [75.0, 333.0],
        world_colours().debug_uniform_grid
    ));
    assert!(!painted(
        &debug_frame(&state, DebugViews::default()),
        world_colours().debug_uniform_grid
    ));
}

/// Section 13.7: unit IDs are digits, "which `render` draws with digit
/// shapes of its own": ten shapes, no two alike, of seven segments.
#[test]
fn section_13_7_there_are_ten_digit_shapes() {
    let all: Vec<[bool; 7]> = (0..10).map(segments).collect();
    for (digit, shape) in all.iter().enumerate() {
        assert!(shape.iter().any(|on| *on), "{digit}");
        assert_eq!(
            all.iter().position(|other| other == shape),
            Some(digit),
            "{digit}"
        );
    }
    assert!(segments(8).iter().all(|on| *on));
    assert_eq!(segments(1).iter().filter(|on| **on).count(), 2);
    assert_eq!(segments(0).iter().filter(|on| **on).count(), 6);
}

/// Section 13.7: each unit's ID is written beside it. ID 1 is the digit 1
/// (two segments); ID 80 is 8 and 0 (seven and six). Each segment is a
/// rectangle, two triangles.
#[test]
fn section_13_7_unit_ids_are_written_in_digit_shapes() {
    let views = DebugViews {
        unit_ids: true,
        ..DebugViews::default()
    };
    let one = battle(vec![unit(UnitId(1), UnitKind::Chaff, [500.0, 500.0])]);
    let list = debug_frame(&one, views);
    assert_eq!(corners_of(&list, world_colours().light).len(), 2 * 2 * 3);
    let eighty = battle(vec![unit(UnitId(80), UnitKind::Chaff, [500.0, 500.0])]);
    let list = debug_frame(&eighty, views);
    assert_eq!(
        corners_of(&list, world_colours().light).len(),
        (7 + 6) * 2 * 3
    );
    // The digits stand below the unit.
    assert!(
        corners_of(&list, world_colours().light)
            .iter()
            .all(|p| p[1] > 505.0)
    );
    assert!(!painted(
        &debug_frame(&eighty, DebugViews::default()),
        world_colours().light
    ));
}

/// Section 13.7: "targets (a line from each unit to its target)".
#[test]
fn section_13_7_targets_are_lines_to_the_target() {
    let mut striker = unit(id(0, 1), UnitKind::Striker, [300.0, 500.0]);
    striker.target = id(1, 1);
    let state = battle(vec![
        striker,
        unit(id(1, 1), UnitKind::Chaff, [700.0, 500.0]),
    ]);
    let views = DebugViews {
        targets: true,
        ..DebugViews::default()
    };
    assert!(painted_at(
        &debug_frame(&state, views),
        [500.0, 500.0],
        entry_colour(1)
    ));
    assert!(!painted_at(
        &debug_frame(&state, DebugViews::default()),
        [500.0, 500.0],
        entry_colour(1)
    ));
}

/// Section 13.7: "hit discs": the circle of each unit's radius, the one its
/// hits are measured against: 20 for a Sentinel.
#[test]
fn section_13_7_hit_discs_are_drawn_at_each_units_radius() {
    let state = battle(vec![unit(id(0, 1), UnitKind::Sentinel, [500.0, 500.0])]);
    let views = DebugViews {
        hit_discs: true,
        ..DebugViews::default()
    };
    let disc = corners_of(&debug_frame(&state, views), world_colours().light);
    assert!(!disc.is_empty());
    assert!(
        disc.iter()
            .all(|p| close(distance(*p, [500.0, 500.0]), 20.0, 1.0))
    );
    assert!(!painted(
        &debug_frame(&state, DebugViews::default()),
        world_colours().light
    ));
}
