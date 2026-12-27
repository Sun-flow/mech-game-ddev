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
        rules: sim::MatchRules::standard(),
        offer: None,
    }
}

fn build_frame_through(camera: &Camera, grid: bool) -> DrawList {
    let (match_state, draft) = (empty_match(), RoundPlan::default());
    let scene = PlanningScene {
        match_state: &match_state,
        owner: Slot(0),
        draft: &draft,
        owner_after: match_state.player(Slot(0)),
        first_targets: &[],
        draft_movable: true,
        selection: &[],
        ranges: &[],
        board: None,
        drag: None,
        beacon: None,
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

/// A camera on (1,000, 500) that shows 1,000 world units in the 1,000
/// pixels of the view: world x 500 to 1,500 and y 0 to 1,000, so the duel's
/// middle line, at x 1,000, is at x 500 of the view.
fn middle_line_camera() -> Camera {
    camera([1_000.0, 500.0], 1_000.0, 0.0)
}

/// Sections 10.5 and 12.5: the centre line, here between the duel's two
/// zones at x 1,000, dashed as in the mockups (14 drawn, 8 left out, from
/// the arena's edge), in the deploy-zone line colour of section 12.12.
#[test]
fn section_12_5_the_centre_line_runs_between_the_deploy_zones() {
    let zone_line = world_colours().deploy_zone_line;
    let list = battle_frame_through(&middle_line_camera(), WallLayoutId::NONE, None);
    assert!(painted_at(&list, [500.0, 5.0], zone_line));
    assert!(painted_at(&list, [500.0, 27.0], zone_line));
    assert!(
        !painted_at(&list, [500.0, 18.0], zone_line),
        "a gap of the dashes"
    );
    assert!(!painted_at(&list, [490.0, 5.0], zone_line));
}

/// Section 10.5: "the local player's deploy zone outlined"; slot 0's zone
/// of `duel` is x 0 to 1,000, y 0 to 3,500 (section 12.5). Through the
/// camera of [`middle_line_camera`] its top edge crosses the left half of
/// the view and its right edge is at x 500.
#[test]
fn section_10_5_the_named_deploy_zone_is_outlined() {
    let zone_line = world_colours().deploy_zone_line;
    let camera = middle_line_camera();
    let outlined = battle_frame_through(&camera, WallLayoutId::NONE, Some(Slot(0)));
    assert!(painted_at(&outlined, [200.0, 0.5], zone_line));
    assert!(painted_at(&outlined, [500.0, 18.0], zone_line));
    assert!(
        !painted_at(&outlined, [800.0, 0.5], zone_line),
        "slot 1's zone is not"
    );
    let plain = battle_frame_through(&camera, WallLayoutId::NONE, None);
    assert!(!painted_at(&plain, [200.0, 0.5], zone_line));
}

/// Section 12.5: walls are rectangles; "Two pillars" has one at (1,000,
/// 1,050), 65 to each side along x and 125 along y, so x 935 to 1,065 and
/// y 925 to 1,175; section 12.12 colours them `#6B7686`. The camera shows
/// world x and y 500 to 1,500, so a world point is 500 less in the view.
#[test]
fn section_12_5_walls_are_drawn_in_the_wall_colour() {
    let wall = world_colours().wall;
    let camera = camera([1_000.0, 1_000.0], 1_000.0, 0.0);
    let list = battle_frame_through(&camera, WallLayoutId(2), None);
    assert!(painted_at(&list, [490.0, 566.0], wall));
    assert!(painted_at(&list, [437.0, 427.0], wall));
    assert!(!painted_at(&list, [575.0, 566.0], wall));
    assert!(!painted_at(&list, [500.0, 421.0], wall));
    assert!(!painted(&battle_frame(WallLayoutId::NONE, None), wall));
}

/// A camera on (1,560, 500) that shows 1,000 world units in the 1,000
/// pixels of the view: world x 1,060 to 2,060, so the duel's right edge, at
/// x 2,000, is at x 940 of the view.
fn right_edge_camera() -> Camera {
    camera([1_560.0, 500.0], 1_000.0, 0.0)
}

/// Section 12.12: the arena edge is "a line one pixel wide along the
/// arena's boundary" (Q207): the duel's right edge is at x 2,000.
#[test]
fn section_12_12_the_arenas_edge_is_drawn() {
    let edge = world_colours().arena_edge;
    let list = battle_frame_through(&right_edge_camera(), WallLayoutId::NONE, None);
    assert!(painted_at(&list, [940.0, 500.0], edge));
    assert!(!painted_at(&list, [930.0, 500.0], edge));
    assert_eq!(top_rgb_at(&list, [940.0, 500.0]), Some(edge));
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
/// the camera of [`right_edge_camera`] the duel's arena (2,000 wide) leaves
/// a strip of the view at its right.
#[test]
fn section_12_12_outside_the_arena_the_view_is_the_outside_colour() {
    let colours = world_colours();
    let (outside, ground) = (Rgba::opaque(colours.outside), Rgba::opaque(colours.ground));
    for list in both_screens(&right_edge_camera()) {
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
            top_rgb_at(&list, [940.0, 500.0]),
            Some(colours.arena_edge),
            "the edge line stays on the boundary"
        );
    }
}

/// Section 12.12 (Q207), zoomed out so that the whole duel arena is inside
/// the view: it shows 5,000 world units in 1,000 pixels, so the arena,
/// 2,000 by 3,500 about (1,000, 1,750), lands on x 300 to 700 and y 150 to
/// 850, and the outside colour shows on all four sides.
#[test]
fn section_12_12_the_outside_colour_surrounds_an_arena_seen_whole() {
    let colours = world_colours();
    let (outside, ground) = (Rgba::opaque(colours.outside), Rgba::opaque(colours.ground));
    let camera = camera([1_000.0, 1_750.0], 5_000.0, 0.0);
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
            [700.0, 500.0],
            [300.0, 500.0],
            [560.0, 150.0],
            [560.0, 850.0],
        ] {
            assert_eq!(top_rgb_at(&list, p), Some(colours.arena_edge), "{p:?}");
        }
    }
}
