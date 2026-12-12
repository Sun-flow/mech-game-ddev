//! The ground: grid, centre line, the outlined deploy zone, walls and the
//! arena's edge (sections 10.5, 10.6, 12.5 and 12.12).

use sim::{MatchState, RoundPlan, WallLayoutId};

use super::*;
use crate::frame::{PlanningColours, PlanningScene};
use crate::look::world_colours;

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

fn build_frame_through(camera: &Camera, grid: bool) -> DrawList {
    let (match_state, draft) = (empty_match(), RoundPlan::default());
    let scene = PlanningScene {
        match_state: &match_state,
        owner: Slot(0),
        draft: &draft,
        draft_movable: true,
        selection: &[],
        ranges: &[],
        drag: None,
        grid,
        colours: PlanningColours {
            movable: Rgb::hex(0x7BD88F),
            invalid: Rgb::hex(0xFF8A80),
            selection: Rgb::hex(0xFFD23F),
        },
    };
    let settings = settings();
    paint_once(&input(
        camera,
        &settings,
        Some(duel_world(Scene::Planning(scene))),
    ))
}

fn build_frame(grid: bool) -> DrawList {
    build_frame_through(&identity_camera(), grid)
}

/// Section 10.5: "the optional grid (lines every 10)".
#[test]
fn section_10_5_the_grid_has_lines_every_10() {
    let grid = world_colours().grid;
    let list = build_frame(true);
    assert!(painted_at(&list, [250.0, 333.0], grid));
    assert!(painted_at(&list, [333.0, 250.0], grid));
    assert!(painted_at(&list, [10.0, 777.0], grid));
    assert!(!painted_at(&list, [255.0, 333.0], grid));
    assert!(!painted_at(&list, [333.0, 255.0], grid));
    assert!(!painted(&build_frame(false), grid));
}

/// A battle frame of the duel with `walls` and the zone of `outlined`.
fn battle_frame(walls: WallLayoutId, outlined: Option<Slot>) -> DrawList {
    battle_frame_through(&identity_camera(), walls, outlined)
}

/// [`battle_frame`] through `camera`.
fn battle_frame_through(camera: &Camera, walls: WallLayoutId, outlined: Option<Slot>) -> DrawList {
    let mut state = battle(Vec::new());
    state.walls = sim::data::wall_layout(walls)
        .map(|row| row.walls.to_vec())
        .unwrap_or_default();
    let mut world = duel_world(battle_scene(&state, &[], 0.0, &[]));
    world.wall_layout = walls;
    world.outlined_zone = outlined;
    let settings = settings();
    paint_once(&input(camera, &settings, Some(world)))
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

/// Section 12.12: the arena edge is "a line one pixel wide along the
/// arena's boundary" (Q207): the duel's right edge is at x 960.
#[test]
fn section_12_12_the_arenas_edge_is_drawn() {
    let edge = world_colours().arena_edge;
    let list = battle_frame(WallLayoutId::NONE, None);
    assert!(painted_at(&list, [960.0, 500.0], edge));
    assert!(!painted_at(&list, [950.0, 500.0], edge));
    assert_eq!(top_rgb_at(&list, [960.0, 500.0]), Some(edge));
}

/// The two screens that show the arena, through `camera`: the Build screen
/// and a battle, both with nothing standing on the ground.
fn both_screens(camera: &Camera) -> [DrawList; 2] {
    [
        build_frame_through(camera, false),
        battle_frame_through(camera, WallLayoutId::NONE, None),
    ]
}

/// Section 12.12: "Outside the arena the view shows the colour of that row,
/// with the arena's edge line along the boundary, on every screen that
/// shows the arena (Q207)"; the arena ground is "the ground inside the
/// arena". The backdrop is painted first, under everything else. Through
/// the identity camera the duel's arena (960 wide) leaves a strip of the
/// view at its right.
#[test]
fn section_12_12_outside_the_arena_the_view_is_the_outside_colour() {
    let colours = world_colours();
    let (outside, ground) = (Rgba::opaque(colours.outside), Rgba::opaque(colours.ground));
    for list in both_screens(&identity_camera()) {
        assert_eq!(all_colours_at(&list, [980.0, 500.0]), vec![outside]);
        assert_eq!(all_colours_at(&list, [999.0, 990.0]), vec![outside]);
        assert_eq!(
            all_colours_at(&list, [700.0, 600.0]),
            vec![outside, ground],
            "the arena inside stays ground"
        );
        let first: Vec<Rgba> = all_triangles(&list).take(4).map(|(_, c)| c).collect();
        assert_eq!(first, vec![outside, outside, ground, ground]);
        assert_eq!(
            top_rgb_at(&list, [960.0, 500.0]),
            Some(colours.arena_edge),
            "the edge line stays on the boundary"
        );
    }
}

/// Section 12.12 (Q207), zoomed out so that the whole duel arena is inside
/// the view: it shows 4,000 world units in 1,000 pixels, so the arena,
/// 960 by 1,680 about (480, 840), lands on x 380 to 620 and y 290 to 710,
/// and the outside colour shows on all four sides.
#[test]
fn section_12_12_the_outside_colour_surrounds_an_arena_seen_whole() {
    let colours = world_colours();
    let (outside, ground) = (Rgba::opaque(colours.outside), Rgba::opaque(colours.ground));
    let camera = camera([480.0, 840.0], 4_000.0, 0.0);
    for list in both_screens(&camera) {
        for p in [
            [500.0, 100.0],
            [500.0, 900.0],
            [100.0, 500.0],
            [900.0, 500.0],
        ] {
            assert_eq!(all_colours_at(&list, p), vec![outside], "{p:?}");
        }
        assert_eq!(all_colours_at(&list, [560.0, 400.0]), vec![outside, ground]);
        for p in [
            [620.0, 500.0],
            [380.0, 500.0],
            [560.0, 290.0],
            [560.0, 710.0],
        ] {
            assert_eq!(top_rgb_at(&list, p), Some(colours.arena_edge), "{p:?}");
        }
    }
}
