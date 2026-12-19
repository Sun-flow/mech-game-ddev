//! The Build screen's arena: packs, the mark of a pack that can still be
//! moved, the selection and dragged packs (section 10.5 and R11.4), the
//! facing of planned units (section 12.9) and focus lines (UI17).

use sim::data::{layout, pack};
use sim::rules::pack_box;
use sim::state::pack_unit_positions;
use sim::{MatchState, PlacedPack, PlannedPack, PlayerState, RoundPlan};

use super::*;
use crate::frame::{Drag, PlanningColours, PlanningScene};
use crate::look::{Rgb, world_colours};
use crate::world::canvas::{Bounds, ScreenBox, point};
use crate::world::planning::{box_edge_towards, planned_facing, with_draft};

const COLOURS: PlanningColours = PlanningColours {
    movable: Rgb::hex(0x7BD88F),
    invalid: Rgb::hex(0xFF8A80),
    // Not the theme's #FFD23F, so a test sees that the colour is handed in.
    selection: Rgb::hex(0x24C8B0),
};

/// The light marks of section 12.12.
fn light() -> Rgb {
    world_colours().light
}

fn player_with(slot: u8, packs: Vec<PlacedPack>) -> PlayerState {
    PlayerState {
        slot: Slot(slot),
        team: TeamId(slot),
        lp: 3_000,
        gold: 0,
        out: false,
        packs,
        techs: Vec::new(),
        next_unit_counter: 10,
    }
}

fn placed(kind: UnitKind, centre: [f32; 2], first_unit_id: UnitId) -> PlacedPack {
    PlacedPack {
        kind,
        centre: at(centre[0], centre[1]),
        rotated: false,
        first_unit_id,
        round: 1,
    }
}

/// Slot 0 owns a locked pack of Strikers at (240, 300) and plans a pack of
/// Bruisers at (240, 700); slot 1 owns a locked pack of Sentinels at
/// (720, 300).
struct Build {
    match_state: MatchState,
    draft: RoundPlan,
}

const STRIKERS: [f32; 2] = [240.0, 300.0];
const BRUISERS: [f32; 2] = [240.0, 700.0];
const SENTINELS: [f32; 2] = [720.0, 300.0];

fn bruisers_id() -> UnitId {
    id(0, 4)
}

fn sentinels_id() -> UnitId {
    id(1, 1)
}

impl Build {
    fn new() -> Build {
        Build {
            match_state: MatchState {
                layout: LayoutId::Duel,
                wall_layout: WallLayoutId::NONE,
                banned: Vec::new(),
                round: 2,
                players: vec![
                    player_with(0, vec![placed(UnitKind::Striker, STRIKERS, id(0, 1))]),
                    player_with(
                        1,
                        vec![placed(UnitKind::Sentinel, SENTINELS, sentinels_id())],
                    ),
                ],
                pack_totals: Vec::new(),
                rules: sim::MatchRules::standard(),
            },
            draft: RoundPlan {
                packs: vec![PlannedPack {
                    kind: UnitKind::Bruiser as u8,
                    centre: at(BRUISERS[0], BRUISERS[1]),
                    rotated: false,
                    first_unit_id: bruisers_id(),
                }],
                techs: Vec::new(),
            },
        }
    }

    fn scene<'a>(&'a self, selection: &'a [PackId]) -> PlanningScene<'a> {
        PlanningScene {
            match_state: &self.match_state,
            owner: Slot(0),
            draft: &self.draft,
            draft_movable: true,
            selection,
            ranges: &[],
            drag: None,
            grid: false,
            colours: COLOURS,
        }
    }
}

fn frame_of(scene: PlanningScene<'_>) -> DrawList {
    let (camera, settings) = (identity_camera(), settings());
    paint_once(&input(
        &camera,
        &settings,
        Some(duel_world(Scene::Planning(scene))),
    ))
}

fn units_of(kind: UnitKind, centre: [f32; 2]) -> Vec<[f32; 2]> {
    pack_unit_positions(kind, at(centre[0], centre[1]), false)
        .into_iter()
        .map(point)
        .collect()
}

fn box_of(kind: UnitKind, centre: [f32; 2]) -> Bounds {
    Bounds::of_rect(&pack_box(kind, at(centre[0], centre[1]), false))
}

fn shifted(p: [f32; 2], by: [f32; 2]) -> [f32; 2] {
    [p[0] + by[0], p[1] + by[1]]
}

/// Section 10.5: every player's packs from earlier rounds and this round's
/// own packs are drawn as their units, each in its owner's team entry.
#[test]
fn section_10_5_packs_are_drawn_as_their_units_in_their_owners_colours() {
    let build = Build::new();
    let list = frame_of(build.scene(&[]));
    for p in units_of(UnitKind::Striker, STRIKERS) {
        assert_eq!(top_rgb_at(&list, p), Some(entry_colour(1)), "{p:?}");
    }
    for p in units_of(UnitKind::Bruiser, BRUISERS) {
        assert_eq!(top_rgb_at(&list, p), Some(entry_colour(1)), "{p:?}");
    }
    for p in units_of(UnitKind::Sentinel, SENTINELS) {
        assert!(
            painted_at(&list, shifted(p, [3.0, 0.0]), entry_colour(2)),
            "{p:?}"
        );
    }
    assert_eq!(
        units_of(UnitKind::Striker, STRIKERS).len(),
        pack(UnitKind::Striker).size as usize
    );
}

/// Whether the unit of `kind` drawn at `centre` points along `facing`: its
/// team colour 9 points ahead of its centre and not 9 points behind it.
fn points_along(list: &DrawList, centre: [f32; 2], facing: [f32; 2], colour: Rgb) -> bool {
    let ahead = [centre[0] + 9.0 * facing[0], centre[1] + 9.0 * facing[1]];
    let behind = [centre[0] - 9.0 * facing[0], centre[1] - 9.0 * facing[1]];
    top_rgb_at(list, ahead) == Some(colour) && top_rgb_at(list, behind) != Some(colour)
}

/// The way from `from` to `to`, of length 1.
fn towards(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = f32::hypot(dx, dy);
    [dx / length, dy / length]
}

/// The middle Striker of the pack at (240, 300), and the point its first
/// target stands at (R17.16).
fn middle_striker_and_target(build: &Build) -> (UnitId, [f32; 2]) {
    let striker = units_of(UnitKind::Striker, STRIKERS)
        .iter()
        .position(|&p| p == STRIKERS)
        .expect("a Striker stands at the pack's centre");
    let unit = UnitId(id(0, 1).0 + striker as u32);
    let targets = sim::first_targets(&with_draft(&build.scene(&[])));
    let first = targets
        .iter()
        .find(|each| each.unit == unit)
        .expect("the Striker is in the battle");
    let sentinels = units_of(UnitKind::Sentinel, SENTINELS);
    let n = (first.target.0 - sentinels_id().0) as usize;
    (unit, sentinels[n])
}

/// Section 12.9 (R17.16): on the Build screen each unit faces its first
/// target; the middle Striker targets one of the Sentinels, the only enemy
/// pack.
#[test]
fn section_12_9_a_planned_unit_faces_its_first_target() {
    let build = Build::new();
    let (_, target) = middle_striker_and_target(&build);
    let list = frame_of(build.scene(&[]));
    let facing = towards(STRIKERS, target);
    assert!(
        facing[0] > 0.9,
        "the Sentinels stand to the right: {facing:?}"
    );
    assert!(points_along(&list, STRIKERS, facing, entry_colour(1)));
}

/// Section 12.9: a planned unit with no first target, as in round 1, faces
/// along its seat's starting camera direction, towards the enemy side; a
/// unit beyond the arena's centre along that direction faces the opposite
/// way, as an opponent's turned packs in a round robin do.
#[test]
fn section_12_9_with_no_enemy_a_unit_faces_along_its_seats_direction() {
    let mut build = Build::new();
    build.match_state.players[1].packs.clear();
    let list = frame_of(build.scene(&[]));
    let up = layout(LayoutId::Duel).seats[0].camera_up;
    let up = [f32::from(up.x), f32::from(up.y)];
    assert!(points_along(&list, STRIKERS, up, entry_colour(1)));

    // A unit beyond the arena's centre along that direction faces back;
    // a target, where it has one, wins.
    let centre = [720.0, 1_260.0];
    assert_eq!(
        planned_facing([1_000.0, 300.0], None, up, centre),
        [-up[0], -up[1]]
    );
    assert_eq!(planned_facing([240.0, 300.0], None, up, centre), up);
    assert_eq!(
        planned_facing([1_000.0, 300.0], Some([1_000.0, 400.0]), up, centre),
        [0.0, 1.0]
    );
}

/// Section 12.9: a unit keeps the way it faced on the Build screen in the
/// battle until it has a target or moves, so it does not turn when the
/// battle starts (Q205).
#[test]
fn section_12_9_a_unit_keeps_its_build_screen_facing_into_the_battle() {
    let build = Build::new();
    let (striker, target) = middle_striker_and_target(&build);
    let (camera, settings) = (identity_camera(), settings());
    let mut painter = Painter::new();
    painter.paint(&input(
        &camera,
        &settings,
        Some(duel_world(Scene::Planning(build.scene(&[])))),
    ));
    let mut state = battle(vec![unit(striker, UnitKind::Striker, STRIKERS)]);
    state.tick = 0;
    let list = painter.paint(&input(
        &camera,
        &settings,
        Some(duel_world(battle_scene(&state, &[], 0.0, &[]))),
    ));
    assert!(points_along(
        &list,
        STRIKERS,
        towards(STRIKERS, target),
        entry_colour(1)
    ));
}

/// Section 10.5 (UI17): a selected pack draws a dashed line in the focus
/// ring colour from the centre of its box to the edge of the box of each
/// enemy pack its units target, 1 + 2 x share points wide, ending in a
/// filled arrowhead 10 points long and 8 wide.
#[test]
fn section_10_5_a_selected_pack_draws_arrowed_focus_lines() {
    let build = Build::new();
    let strikers = [PackId(id(0, 1).0)];
    let list = frame_of(build.scene(&strikers));
    let colour = COLOURS.selection;
    let sentinels = box_of(UnitKind::Sentinel, SENTINELS);
    let tip = [sentinels.min[0], SENTINELS[1]];
    // Every Striker targets a Sentinel: the line is 3 points wide; its
    // first dash starts at the box's centre.
    assert!(painted_at(
        &list,
        [STRIKERS[0] + 4.0, STRIKERS[1] + 1.3],
        colour
    ));
    assert!(!painted_at(
        &list,
        [STRIKERS[0] + 4.0, STRIKERS[1] + 1.8],
        colour
    ));
    // Dashed: 8 on, 5 off.
    assert!(!painted_at(
        &list,
        [STRIKERS[0] + 10.0, STRIKERS[1]],
        colour
    ));
    assert!(painted_at(&list, [STRIKERS[0] + 15.0, STRIKERS[1]], colour));
    // The arrowhead: its tip on the box's edge, 8 wide at its base.
    assert!(painted_at(&list, [tip[0] - 1.0, tip[1]], colour));
    assert!(painted_at(&list, [tip[0] - 9.0, tip[1] + 3.5], colour));
    assert!(!painted_at(&list, [tip[0] - 2.0, tip[1] + 3.5], colour));
    assert!(!painted_at(&list, [tip[0] + 2.0, tip[1]], colour));

    // No line without a selection, nor from a pack with no enemy in front.
    assert!(!painted(&frame_of(build.scene(&[])), colour));
}

/// Section 10.5 (UI17): any player's selected pack shows its focus lines,
/// and they show while the plan is locked in.
#[test]
fn section_10_5_focus_lines_for_any_pack_and_while_locked_in() {
    let build = Build::new();
    let sentinels = [PackId(sentinels_id().0)];
    let mut scene = build.scene(&sentinels);
    scene.draft_movable = false;
    let list = frame_of(scene);
    let colour = COLOURS.selection;
    // The Sentinels aim at the Strikers or the Bruisers, both to their left:
    // a line leaves the Sentinels' box centre.
    let dash = [SENTINELS[0] - 3.0, SENTINELS[1]];
    let near = colours_at(&list, dash);
    let rises = [SENTINELS[0] - 3.0, SENTINELS[1] + 3.0];
    assert!(
        near.contains(&Rgba::opaque(colour)) || painted_at(&list, rises, colour),
        "{near:?}"
    );
}

/// Section 10.5: where a focus line leaves the target's box, for a box seen
/// turned.
#[test]
fn section_10_5_a_focus_line_ends_on_the_box_edge() {
    let to = ScreenBox {
        centre: [100.0, 100.0],
        along: [0.0, 1.0],
        across: [-1.0, 0.0],
        half: [20.0, 10.0],
    };
    // From the left: across is the screen's x, half 10.
    let edge = box_edge_towards(&to, [0.0, 100.0]).expect("outside");
    assert!(
        close(edge[0], 90.0, 1e-3) && close(edge[1], 100.0, 1e-3),
        "{edge:?}"
    );
    // From below: along is the screen's y, half 20.
    let edge = box_edge_towards(&to, [100.0, 300.0]).expect("outside");
    assert!(
        close(edge[0], 100.0, 1e-3) && close(edge[1], 120.0, 1e-3),
        "{edge:?}"
    );
    assert_eq!(box_edge_towards(&to, [105.0, 105.0]), None, "inside");
    assert_eq!(box_edge_towards(&to, [100.0, 100.0]), None, "the centre");
}

/// R17.16: the Build screen's battle holds the draft's packs and the techs
/// it buys, and leaves out an entry with no kind.
#[test]
fn r17_16_the_draft_is_placed_in_the_match_state() {
    let mut build = Build::new();
    build.draft.techs.push(sim::PlannedTech {
        kind: UnitKind::Bruiser as u8,
        tech: sim::Tech::HardenedFrame as u8,
    });
    build.draft.packs.push(PlannedPack {
        kind: 200,
        centre: at(600.0, 600.0),
        rotated: false,
        first_unit_id: id(0, 20),
    });
    let state = with_draft(&build.scene(&[]));
    let owner = &state.players[0];
    assert_eq!(owner.packs.len(), 2);
    assert_eq!(owner.packs[1].kind, UnitKind::Bruiser);
    assert_eq!(owner.packs[1].first_unit_id, bruisers_id());
    assert_eq!(owner.packs[1].round, 2);
    assert_eq!(
        owner.techs,
        vec![sim::OwnedTech {
            kind: UnitKind::Bruiser,
            tech: sim::Tech::HardenedFrame,
        }]
    );
    assert_eq!(state.players[1], build.match_state.players[1]);
}

/// Section 10.5 and R11.4: this round's own packs, while they can be moved,
/// are "each marked by an outline in the success colour around its box and
/// a tint of that colour on the ground inside it (locked packs carry no
/// mark at all)". The outline runs 5 pixels outside the box, as in the
/// mockups.
#[test]
fn section_10_5_a_movable_pack_has_an_outline_and_a_ground_tint() {
    let build = Build::new();
    let movable = COLOURS.movable;
    let list = frame_of(build.scene(&[]));
    let bruisers = box_of(UnitKind::Bruiser, BRUISERS);
    let outline = [bruisers.max[0] + 5.0, BRUISERS[1]];
    assert!(colours_at(&list, outline).contains(&Rgba::opaque(movable)));
    let inside = [bruisers.min[0] + 1.0, bruisers.min[1] + 1.0];
    let tint = colours_at(&list, inside);
    assert!(
        tint.iter().any(|c| c.rgb() == movable && c.a < 255),
        "{tint:?}"
    );
    // A locked pack has no mark.
    let strikers = box_of(UnitKind::Striker, STRIKERS);
    assert!(!painted_at(
        &list,
        [strikers.max[0] + 5.0, STRIKERS[1]],
        movable
    ));
    assert!(!painted_at(
        &list,
        [strikers.min[0] + 1.0, strikers.min[1] + 1.0],
        movable
    ));

    // Once the plan is locked in, the draft's packs carry no mark either.
    let mut locked = build.scene(&[]);
    locked.draft_movable = false;
    assert!(!painted(&frame_of(locked), movable));
}

/// Section 10.5: "the selection, as corner brackets around the pack's box,
/// in the focus ring colour (section 12.12; Q212)", which `game` hands in
/// as [`PlanningColours::selection`]; "any pack on the field can be
/// selected", another player's included. The brackets stand 10 pixels
/// outside the box with arms 12 pixels long, as in the mockups.
#[test]
fn section_10_5_the_selection_is_corner_brackets_around_the_box() {
    let build = Build::new();
    let selection = [PackId(sentinels_id().0)];
    let list = frame_of(build.scene(&selection));
    let sentinels = box_of(UnitKind::Sentinel, SENTINELS);
    let corner = [sentinels.max[0] + 10.0, sentinels.min[1] - 10.0];
    assert!(painted_at(
        &list,
        [corner[0] - 6.0, corner[1]],
        COLOURS.selection
    ));
    assert!(painted_at(
        &list,
        [corner[0], corner[1] + 6.0],
        COLOURS.selection
    ));
    assert!(
        !painted_at(&list, [SENTINELS[0], corner[1]], COLOURS.selection),
        "only at the corners"
    );
    // Packs that are not selected carry none.
    let strikers = box_of(UnitKind::Striker, STRIKERS);
    assert!(!painted_at(
        &list,
        [strikers.max[0] + 4.0, strikers.min[1] - 10.0],
        COLOURS.selection
    ));
    assert!(!painted(&frame_of(build.scene(&[])), COLOURS.selection));
    // The painter keeps no colour of its own for them.
    assert!(!painted(&list, Rgb::hex(0xFFD23F)));
}

/// Section 10.5, Move: dragged packs are drawn at their place plus the
/// offset; "while a drag is over such a spot the dragged packs are drawn in
/// the warning colour with a cross" (A93): outline and units, so the state
/// does not rest on colour (R11.4). On a valid spot they keep their team's
/// colour and carry no cross.
#[test]
fn section_10_5_dragged_packs_are_drawn_at_their_place_plus_the_offset() {
    let build = Build::new();
    let dragged = [PackId(bruisers_id().0)];
    let offset = [0.0, 60.0];
    let drag = |valid| Drag {
        packs: &dragged,
        delta: at(offset[0], offset[1]),
        valid,
    };

    let mut scene = build.scene(&[]);
    scene.drag = Some(drag(true));
    let list = frame_of(scene);
    for p in units_of(UnitKind::Bruiser, BRUISERS) {
        assert_eq!(top_rgb_at(&list, shifted(p, offset)), Some(entry_colour(1)));
        assert!(!painted_at(&list, p, entry_colour(1)), "{p:?} is left");
    }
    assert!(
        !colours_at(&list, shifted(BRUISERS, offset)).contains(&Rgba::opaque(light())),
        "no cross"
    );
    assert!(!painted(&list, COLOURS.invalid));

    let mut scene = build.scene(&[]);
    scene.drag = Some(drag(false));
    let list = frame_of(scene);
    for p in units_of(UnitKind::Bruiser, BRUISERS) {
        let colours = colours_at(&list, shifted(shifted(p, offset), [6.0, 0.0]));
        assert!(
            colours.iter().any(|c| c.rgb() == COLOURS.invalid),
            "{colours:?}"
        );
        assert!(
            !colours.iter().any(|c| c.rgb() == entry_colour(1)),
            "{colours:?}"
        );
    }
    assert_eq!(
        top_at(&list, shifted(BRUISERS, offset)),
        Some(Rgba::opaque(light())),
        "the cross"
    );
    let dragged_box = box_of(UnitKind::Bruiser, shifted(BRUISERS, offset));
    assert!(
        painted_at(
            &list,
            [dragged_box.max[0] + 5.0, dragged_box.centre()[1]],
            COLOURS.invalid
        ),
        "outline"
    );
}

/// The triangles of the range circles (A128): the light marks colour at
/// the circles' opacity.
fn range_triangles(list: &DrawList) -> Vec<[f32; 2]> {
    let colour = Rgba::translucent(light(), crate::world::planning::RANGE_OPACITY);
    triangles(list)
        .filter(|(_, c)| *c == colour)
        .map(|(t, _)| {
            [
                (t[0][0] + t[1][0] + t[2][0]) / 3.0,
                (t[0][1] + t[1][1] + t[2][1]) / 3.0,
            ]
        })
        .collect()
}

/// Section 10.5 (A128): each unit of a pack in `ranges` has a dashed
/// circle at its range, and where the circles of the pack overlap only
/// their outer edge is drawn: every piece of the Strikers' circles lies on
/// one of them (range 200) and inside none of the others.
#[test]
fn section_10_5_a_ringed_pack_shows_the_outer_edge_of_its_range_circles() {
    let build = Build::new();
    assert!(range_triangles(&frame_of(build.scene(&[]))).is_empty());

    let ranges = [(PackId(id(0, 1).0), Fx::from_int(200), Fx::ZERO)];
    let mut scene = build.scene(&[]);
    scene.ranges = &ranges;
    let pieces = range_triangles(&frame_of(scene));
    assert!(pieces.len() > 100, "{}", pieces.len());
    let centres = units_of(UnitKind::Striker, STRIKERS);
    for piece in &pieces {
        let nearest = centres
            .iter()
            .map(|c| distance(*c, *piece))
            .fold(f32::INFINITY, f32::min);
        assert!(close(nearest, 200.0, 1.5), "{piece:?} at {nearest}");
    }
    // The outer edge reaches round every side: straight out from the
    // pack's two end units and above and below its middle one.
    let left = centres[0][0] - 200.0;
    let right = centres[2][0] + 200.0;
    let near = |p: [f32; 2]| pieces.iter().any(|q| distance(*q, p) < 8.0);
    assert!(near([left, STRIKERS[1]]) || near([left, STRIKERS[1] + 10.0]));
    assert!(near([right, STRIKERS[1]]) || near([right, STRIKERS[1] + 10.0]));
    assert!(
        near([STRIKERS[0], STRIKERS[1] - 200.0]) || near([STRIKERS[0] + 10.0, STRIKERS[1] - 200.0])
    );
}

/// Section 10.5 (A128): the circles follow a pack while it is dragged.
#[test]
fn section_10_5_range_circles_follow_a_dragged_pack() {
    let build = Build::new();
    let dragged = [PackId(bruisers_id().0)];
    let ranges = [(dragged[0], Fx::from_int(100), Fx::ZERO)];
    let offset = [0.0, 60.0];
    let mut scene = build.scene(&dragged);
    scene.ranges = &ranges;
    scene.drag = Some(Drag {
        packs: &dragged,
        delta: at(offset[0], offset[1]),
        valid: true,
    });
    let pieces = range_triangles(&frame_of(scene));
    assert!(!pieces.is_empty());
    let centres: Vec<[f32; 2]> = units_of(UnitKind::Bruiser, BRUISERS)
        .into_iter()
        .map(|c| shifted(c, offset))
        .collect();
    for piece in &pieces {
        let nearest = centres
            .iter()
            .map(|c| distance(*c, *piece))
            .fold(f32::INFINITY, f32::min);
        assert!(close(nearest, 100.0, 1.5), "{piece:?} at {nearest}");
    }
}

/// Section 10.5 (A128): a minimum range above 0 shows the ground within it
/// filled once in the minimum range colour, see-through, and outlined by a
/// solid line of that colour: here the Bruisers given a minimum range of
/// 150. With a minimum range of 0 nothing of it is drawn.
#[test]
fn section_10_5_a_minimum_range_is_a_red_see_through_area() {
    let build = Build::new();
    let red = world_colours().min_range;
    let bruisers = PackId(bruisers_id().0);
    let mut scene = build.scene(&[]);
    let without = [(bruisers, Fx::from_int(300), Fx::ZERO)];
    scene.ranges = &without;
    assert!(!painted(&frame_of(scene), red));

    let ranges = [(bruisers, Fx::from_int(300), Fx::from_int(150))];
    let mut scene = build.scene(&[]);
    scene.ranges = &ranges;
    let list = frame_of(scene);
    let fill = Rgba::translucent(red, crate::world::planning::MIN_RANGE_FILL);
    let centres = units_of(UnitKind::Bruiser, BRUISERS);
    // Inside: between the two units, and beside each, filled once only.
    for p in [
        // Off the fan's centre, which every triangle of the fill touches.
        shifted(BRUISERS, [3.0, 7.0]),
        shifted(centres[0], [-100.0, 3.0]),
        shifted(centres[1], [100.0, 3.0]),
    ] {
        let fills = colours_at(&list, p)
            .into_iter()
            .filter(|c| *c == fill)
            .count();
        assert_eq!(fills, 1, "{p:?}");
    }
    // Outside the minimum range: no fill.
    assert!(!colours_at(&list, shifted(centres[1], [170.0, 0.0])).contains(&fill));
    // The solid outline lies on the outer edge only.
    let outline: Vec<[f32; 2]> = triangles(&list)
        .filter(|(_, c)| *c == Rgba::opaque(red))
        .map(|(t, _)| t[0])
        .collect();
    assert!(outline.len() > 50);
    for p in outline {
        let nearest = centres
            .iter()
            .map(|c| distance(*c, p))
            .fold(f32::INFINITY, f32::min);
        assert!(close(nearest, 150.0, 2.0), "{p:?} at {nearest}");
    }
}
