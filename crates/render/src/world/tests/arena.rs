//! The ground: grid, centre line, the outlined deploy zone, walls and the
//! arena's edge (sections 10.5, 10.6, 12.5 and 12.12).

use sim::{MatchState, RoundPlan, WallLayoutId};

use super::*;
use crate::frame::{PlanningColours, PlanningScene};
use crate::look::world_colours;
use crate::world::palette::{ARENA_EDGE, GRID};

fn empty_match() -> MatchState {
    MatchState {
        layout: LayoutId::Duel,
        wall_layout: WallLayoutId::NONE,
        banned: Vec::new(),
        round: 1,
        players: Vec::new(),
        pack_totals: Vec::new(),
    }
}

fn build_frame(grid: bool) -> DrawList {
    let (match_state, draft) = (empty_match(), RoundPlan::default());
    let scene = PlanningScene {
        match_state: &match_state,
        owner: Slot(0),
        draft: &draft,
        draft_movable: true,
        selection: &[],
        ghost: None,
        drag: None,
        grid,
        colours: PlanningColours {
            movable: Rgb::hex(0x7BD88F),
            invalid: Rgb::hex(0xFF8A80),
            selection: Rgb::hex(0xFFD23F),
        },
    };
    let (camera, settings) = (identity_camera(), settings());
    paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(Scene::Planning(scene))),
    ))
}

/// Section 10.5: "the optional grid (lines every 10)".
#[test]
fn section_10_5_the_grid_has_lines_every_10() {
    let list = build_frame(true);
    assert!(painted_at(&list, [250.0, 333.0], GRID));
    assert!(painted_at(&list, [333.0, 250.0], GRID));
    assert!(painted_at(&list, [10.0, 777.0], GRID));
    assert!(!painted_at(&list, [255.0, 333.0], GRID));
    assert!(!painted_at(&list, [333.0, 255.0], GRID));
    assert!(!painted(&build_frame(false), GRID));
}

/// A battle frame of the duel with `walls` and the zone of `outlined`.
fn battle_frame(walls: WallLayoutId, outlined: Option<Slot>) -> DrawList {
    let mut state = battle(Vec::new());
    state.walls = sim::data::wall_layout(walls)
        .map(|row| row.walls.to_vec())
        .unwrap_or_default();
    let mut world = duel_world(battle_scene(&state, &[], 0.0, &[]));
    world.wall_layout = walls;
    world.outlined_zone = outlined;
    let (camera, settings) = (identity_camera(), settings());
    paint_once(&input(&camera, &settings, Some(world)))
}

/// Sections 10.5 and 12.5: the centre line, here between the duel's two
/// zones at x 480, dashed as in the mockups (14 drawn, 8 left out, from the
/// arena's edge), in the deploy-zone line colour of section 12.12.
#[test]
fn section_12_5_the_centre_line_runs_between_the_deploy_zones() {
    let zone_line = world_colours().deploy_zone_line;
    let list = battle_frame(WallLayoutId::NONE, None);
    assert!(painted_at(&list, [480.0, 5.0], zone_line));
    assert!(painted_at(&list, [480.0, 27.0], zone_line));
    assert!(
        !painted_at(&list, [480.0, 18.0], zone_line),
        "a gap of the dashes"
    );
    assert!(!painted_at(&list, [470.0, 5.0], zone_line));
}

/// Section 10.5: "the local player's deploy zone outlined"; slot 0's zone
/// of `duel` is x 0 to 480, y 0 to 1,680 (section 12.5).
#[test]
fn section_10_5_the_named_deploy_zone_is_outlined() {
    let zone_line = world_colours().deploy_zone_line;
    let outlined = battle_frame(WallLayoutId::NONE, Some(Slot(0)));
    assert!(painted_at(&outlined, [240.0, 0.5], zone_line));
    assert!(painted_at(&outlined, [480.0, 18.0], zone_line));
    assert!(
        !painted_at(&outlined, [720.0, 0.5], zone_line),
        "slot 1's zone is not"
    );
    let plain = battle_frame(WallLayoutId::NONE, None);
    assert!(!painted_at(&plain, [240.0, 0.5], zone_line));
}

/// Section 12.5: walls are rectangles; "Two pillars" has one at (480, 504),
/// 30 to each side along x and 60 along y; section 12.12 colours them
/// `#6B7686`.
#[test]
fn section_12_5_walls_are_drawn_in_the_wall_colour() {
    let wall = world_colours().wall;
    let list = battle_frame(WallLayoutId(2), None);
    assert!(painted_at(&list, [470.0, 520.0], wall));
    assert!(painted_at(&list, [452.0, 446.0], wall));
    assert!(!painted_at(&list, [520.0, 520.0], wall));
    assert!(!painted_at(&list, [480.0, 440.0], wall));
    assert!(!painted(&battle_frame(WallLayoutId::NONE, None), wall));
}

/// The arena's edge is drawn, so the field's end shows on a ground of one
/// colour: the duel's right edge is at x 960.
#[test]
fn the_arenas_edge_is_drawn() {
    let list = battle_frame(WallLayoutId::NONE, None);
    assert!(painted_at(&list, [960.0, 500.0], ARENA_EDGE));
    assert!(!painted_at(&list, [950.0, 500.0], ARENA_EDGE));
}
