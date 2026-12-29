//! Tests of the pure layer of drawing the world, against SPECS.md sections
//! 6.8, 10.5, 10.6, 10.12, 10.13, 11, 12.5, 12.6, 12.9 and 13.7. They need no
//! graphics device: they read the draw list, the triangles in physical
//! pixels that the graphics layer would draw.
//!
//! Unless a test says otherwise the camera is the "identity": a 1,000 by
//! 1,000 view at the window's top left, its focus at world (500, 500) with
//! a view height of 1,000 and no rotation, at a scale factor of 1; a world
//! point then lands on the pixel with the same numbers.

mod arena;
mod battle;
mod beacon;
mod clip;
mod debug;
mod frame;
mod gpu;
mod planning;
mod state_marks;

use camera::{Camera, Eased, ViewRect, WorldPoint};
use settings::{HealthBars, InterfaceSettings, TeamPatterns};
use sim::state::{effective_stats, tech_levels};
use sim::{
    BattleEvent, BattlePlayer, BattleState, Fx, LayoutId, PackId, Rng, Slot, TeamId, Unit, UnitId,
    UnitKind, Vec2, WallLayoutId,
};

use super::canvas::{DrawList, Rgba};
use super::memory::Memory;
use super::paint::paint;
use super::unit_look::UnitLooks;
use crate::frame::{BattleScene, DebugViews, FrameInput, PlanningScene, Scene, World};
use crate::look::Rgb;
use sim::data::layout;
use sim::rules::player_after_plan;
use sim::{MatchState, PlayerState, first_targets, first_targets_on_board};

/// The scene's owner as their draft leaves them (section 20.10, "The board
/// as the draft leaves it"), as whoever makes a scene works it out for
/// [`PlanningScene::owner_after`].
pub(super) fn owner_after(scene: &PlanningScene<'_>) -> Option<PlayerState> {
    player_after_plan(scene.match_state, scene.owner, scene.draft)
        .ok()
        .or_else(|| scene.match_state.player(scene.owner).cloned())
}

/// R17.16: the match state the Build screen's packs give a battle: the
/// scene's match state with `owner`, the scene's owner as the draft leaves
/// them, in place of the player it holds.
///
/// On a round robin's board (R16.6) the opponent's packs go back to where
/// their plans put them, since the battle turns units, not packs, and the
/// opponent is in the battle: a copy of a player who is out still fights,
/// and one who is out and no copy has no pack in the scene.
#[cfg(test)]
pub(super) fn with_draft(scene: &PlanningScene<'_>, owner: Option<&PlayerState>) -> MatchState {
    let mut state = scene.match_state.clone();
    if let Some(board) = scene.board {
        let row = layout(state.layout);
        for player in &mut state.players {
            if player.slot == board.opponent {
                player.out = false;
                for pack in &mut player.packs {
                    pack.centre = Vec2 {
                        x: row.arena_width - pack.centre.x,
                        y: row.arena_height - pack.centre.y,
                    };
                }
            }
        }
    }
    for player in &mut state.players {
        if let Some(owner) = owner.filter(|owner| owner.slot == player.slot) {
            player.clone_from(owner);
        }
    }
    state
}

/// `scene` with what its maker works out for it: its owner as the draft
/// leaves them and the first targets of its field (R17.16), on a round
/// robin's board those of the board's battle (R16.6). They live as long as
/// the test's process.
pub(super) fn planned<'a>(scene: PlanningScene<'a>) -> PlanningScene<'a> {
    let after = owner_after(&scene);
    let state = with_draft(&scene, after.as_ref());
    let targets = match scene.board {
        Some(board) if board.local_seat_1 => first_targets_on_board(&state, scene.owner),
        Some(board) => first_targets_on_board(&state, board.opponent),
        None => first_targets(&state),
    };
    PlanningScene {
        owner_after: after.map(|player| &*Box::leak(Box::new(player))),
        first_targets: Box::leak(targets.into_boxed_slice()),
        ..scene
    }
}

/// A surface larger than every view of the tests.
pub(super) const SURFACE: [u32; 2] = [2_000, 1_200];

/// What the painter keeps between frames, without its graphics layer.
pub(super) struct Painter {
    memory: Memory,
    looks: UnitLooks,
}

impl Painter {
    pub(super) fn new() -> Painter {
        Painter {
            memory: Memory::default(),
            looks: UnitLooks::default(),
        }
    }

    /// The draw list of one frame, or `None` when nothing is drawn.
    pub(super) fn try_paint(&mut self, input: &FrameInput<'_>) -> Option<DrawList> {
        paint(
            input,
            SURFACE,
            &mut self.memory,
            &mut self.looks,
            &mut Vec::new(),
        )
    }

    /// The draw list of one frame that draws something.
    pub(super) fn paint(&mut self, input: &FrameInput<'_>) -> DrawList {
        self.try_paint(input).expect("the frame draws something")
    }
}

/// The draw list of one frame with a fresh painter.
pub(super) fn paint_once(input: &FrameInput<'_>) -> DrawList {
    Painter::new().paint(input)
}

// ---------------------------------------------------------------------------
// Fixtures.
// ---------------------------------------------------------------------------

pub(super) fn camera(focus: [f32; 2], view_height: f32, rotation: f32) -> Camera {
    let focus = WorldPoint {
        x: focus[0],
        y: focus[1],
    };
    Camera {
        focus: Eased {
            current: focus,
            target: focus,
        },
        view_height: Eased {
            current: view_height,
            target: view_height,
        },
        rotation: Eased {
            current: rotation,
            target: rotation,
        },
        tilt: 0.0,
        grabbed: None,
        zoom_held_s: 0.0,
    }
}

/// The identity camera of the module's comment.
pub(super) fn identity_camera() -> Camera {
    camera([500.0, 500.0], 1_000.0, 0.0)
}

pub(super) const VIEW: ViewRect = ViewRect {
    x: 0.0,
    y: 0.0,
    width: 1_000.0,
    height: 1_000.0,
};

pub(super) fn settings() -> InterfaceSettings {
    InterfaceSettings {
        reduced_motion: false,
        team_patterns: TeamPatterns::Normal,
        health_bars: HealthBars::Impaired,
        damage_numbers: false,
        pack_names: true,
        timer_alert: true,
        tutorial_seen: false,
    }
}

/// A frame of `world` through `camera` in [`VIEW`] at scale factor 1, at
/// time 0, with no debug view.
pub(super) fn input<'a>(
    camera: &'a Camera,
    settings: &'a InterfaceSettings,
    world: Option<World<'a>>,
) -> FrameInput<'a> {
    FrameInput {
        camera,
        view: VIEW,
        scale_factor: 1.0,
        settings,
        now_ms: 0,
        world,
        debug: DebugViews::default(),
    }
}

/// The world of `duel` without walls: slot 0 has team entry 1 (orange,
/// solid), slot 1 entry 2 (sky blue, stripes); no zone is outlined.
pub(super) fn duel_world(scene: Scene<'_>) -> World<'_> {
    let mut team_entries = [0; Slot::COUNT];
    team_entries[0] = 1;
    team_entries[1] = 2;
    World {
        layout: LayoutId::Duel,
        wall_layout: WallLayoutId::NONE,
        team_entries,
        outlined_zone: None,
        scene,
    }
}

pub(super) fn battle_scene<'a>(
    state: &'a BattleState,
    previous_positions: &'a [(UnitId, Vec2)],
    tick_fraction: f32,
    events: &'a [BattleEvent],
) -> Scene<'a> {
    Scene::Battle(BattleScene {
        state,
        previous_positions,
        tick_fraction,
        events,
        carded_units: &[],
    })
}

pub(super) fn at(x: f32, y: f32) -> Vec2 {
    Vec2 {
        x: Fx::from_raw((x * 65_536.0).round() as i32),
        y: Fx::from_raw((y * 65_536.0).round() as i32),
    }
}

/// Unit `counter` of `slot`.
pub(super) fn id(slot: u8, counter: u32) -> UnitId {
    UnitId::from_parts(Slot(slot), counter)
}

/// A living unit of `kind` with ID `id`, owned by the ID's slot, on the team
/// of the same number, at full HP, with no target.
pub(super) fn unit(id: UnitId, kind: UnitKind, pos: [f32; 2]) -> Unit {
    let pos = at(pos[0], pos[1]);
    let stats = effective_stats(kind, &[]);
    Unit {
        id,
        owner: id.owner(),
        team: TeamId(id.owner().0),
        kind,
        pack_id: PackId(id.0),
        alive: true,
        pos,
        start_pos: pos,
        hp: stats.max_hp,
        barrier_hp: stats.barrier_hp,
        target: UnitId::NONE,
        cooldown: Fx::ZERO,
        slow_ticks: 0,
        still_ticks: 0,
        anchor: pos,
        expendable_stacks: 0,
        expendable_ticks: 0,
        charge_used: false,
        damage_dealt: 0,
        damage_soaked: 0,
        kills: 0,
        level: 1,
        xp_earned: 0,
        damagers: Vec::new(),
        poison_stacks: 0,
        poison_ticks: 0,
        poison_by: UnitId::NONE,
        burn_ticks: 0,
        burn_by: UnitId::NONE,
        fire_ticks: 0,
        frost_ticks: 0,
        frozen_ticks: 0,
        intercepts: 0,
        intangible_ticks: 0,
        final_stand_used: false,
        undying_used: false,
        revive_ticks: 0,
        haste_ticks: 0,
        bulk_used: false,
        bulk_ticks: 0,
        elusive: 0,
        shrouded: false,
        attacked: false,
        shield_hp: Fx::ZERO,
        unhit_ticks: 0,
        armour_lost: Fx::ZERO,
        mark_ticks: 0,
        mark_pct: 0,
        chill: 0,
        chill_ticks: 0,
        chill_immune: 0,
        toxic_stand: 0,
        blows: 0,
        route_left: 0,
        route_offset: Vec2::ZERO,
        summon_ticks: 0,
        summoned: 0,
        essence: 0,
        acid_ticks: 0,
        copied: false,
    }
}

fn player(slot: u8) -> BattlePlayer {
    BattlePlayer {
        slot: Slot(slot),
        team: TeamId(slot),
        stats: UnitKind::EVERY.map(|kind| effective_stats(kind, &[])),
        techs: UnitKind::ALL.map(|_| tech_levels(&[])),
        levelled: Vec::new(),
        cards: Vec::new(),
        beacon: None,
        salvage: 0,
    }
}

/// A battle in the duel's arena with players 0 and 1, no walls, no
/// projectiles and no fields, at tick 10.
pub(super) fn battle(mut units: Vec<Unit>) -> BattleState {
    units.sort_by_key(|unit| unit.id);
    BattleState {
        tick: 10,
        rng: Rng::from_seed(1),
        next_projectile_id: 1,
        spawn_count: [0; Slot::COUNT],
        arena_width: Fx::from_int(2_000),
        arena_height: Fx::from_int(3_500),
        walls: Vec::new(),
        players: vec![player(0), player(1)],
        units,
        projectiles: Vec::new(),
        delayed_blasts: Vec::new(),
        grounds: Vec::new(),
        fields: Vec::new(),
        spawns: [0; Slot::COUNT],
        longest_battle_ticks: 5_400,
    }
}

/// The colour of team entry `n`.
pub(super) fn entry_colour(n: u8) -> Rgb {
    crate::team::team(n).expect("an entry of the table").colour
}

pub(super) fn ink() -> Rgb {
    crate::look::world_colours().pattern_ink
}

// ---------------------------------------------------------------------------
// Reading the draw list.
// ---------------------------------------------------------------------------

fn cross(o: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// Whether the triangle covers `p`, whichever way it is wound: the graphics
/// layer culls no face.
fn covers(triangle: [[f32; 2]; 3], p: [f32; 2]) -> bool {
    let [a, b, c] = triangle;
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive) && cross(a, b, c) != 0.0
}

/// Every triangle of the list with its colour, in paint order, the
/// backdrop included: the view outside the arena and the arena's ground,
/// which are painted first, under everything else (section 12.12).
pub(super) fn all_triangles(list: &DrawList) -> impl Iterator<Item = ([[f32; 2]; 3], Rgba)> + '_ {
    assert_eq!(list.vertices.len() % 3, 0);
    list.vertices.as_chunks::<3>().0.iter().map(|corners| {
        assert!(corners.iter().all(|v| v.colour == corners[0].colour));
        (
            [
                corners[0].position,
                corners[1].position,
                corners[2].position,
            ],
            corners[0].colour,
        )
    })
}

/// Every triangle of the list with its colour, in paint order, after the
/// backdrop: the leading triangles in the outside colour and the ground
/// colour. The readers below see only these, so "nothing is painted" means
/// nothing over the ground, and the outside colour, which is also the
/// pattern ink, is not mistaken for a pattern.
pub(super) fn triangles(list: &DrawList) -> impl Iterator<Item = ([[f32; 2]; 3], Rgba)> + '_ {
    let colours = crate::look::world_colours();
    let backdrop = [Rgba::opaque(colours.outside), Rgba::opaque(colours.ground)];
    all_triangles(list).skip_while(move |(_, colour)| backdrop.contains(colour))
}

/// The colours painted at `p`, in paint order, the backdrop included.
pub(super) fn all_colours_at(list: &DrawList, p: [f32; 2]) -> Vec<Rgba> {
    all_triangles(list)
        .filter(|(triangle, _)| covers(*triangle, p))
        .map(|(_, colour)| colour)
        .collect()
}

/// The colours painted at `p` over the backdrop, in paint order.
pub(super) fn colours_at(list: &DrawList, p: [f32; 2]) -> Vec<Rgba> {
    triangles(list)
        .filter(|(triangle, _)| covers(*triangle, p))
        .map(|(_, colour)| colour)
        .collect()
}

/// The colour painted last at `p`, if any.
pub(super) fn top_at(list: &DrawList, p: [f32; 2]) -> Option<Rgba> {
    colours_at(list, p).last().copied()
}

/// The colour painted last at `p`, without its opacity.
pub(super) fn top_rgb_at(list: &DrawList, p: [f32; 2]) -> Option<Rgb> {
    top_at(list, p).map(Rgba::rgb)
}

/// Whether `colour`, at any opacity, is painted at `p`.
pub(super) fn painted_at(list: &DrawList, p: [f32; 2], colour: Rgb) -> bool {
    colours_at(list, p).iter().any(|c| c.rgb() == colour)
}

/// Whether `colour`, at any opacity, is painted anywhere.
pub(super) fn painted(list: &DrawList, colour: Rgb) -> bool {
    triangles(list).any(|(_, c)| c.rgb() == colour)
}

/// The corners of every triangle painted in `colour`.
pub(super) fn corners_of(list: &DrawList, colour: Rgb) -> Vec<[f32; 2]> {
    triangles(list)
        .filter(|(_, c)| c.rgb() == colour)
        .flat_map(|(triangle, _)| triangle)
        .collect()
}

/// The middle of the smallest rectangle round every corner painted in
/// `colour`.
pub(super) fn middle_of(list: &DrawList, colour: Rgb) -> [f32; 2] {
    let corners = corners_of(list, colour);
    assert!(!corners.is_empty(), "nothing is painted in {colour:?}");
    let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in corners {
        for axis in 0..2 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0]
}

/// The distance between two points.
pub(super) fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The summed area of the triangles painted in `colour`.
pub(super) fn area_of(list: &DrawList, colour: Rgb) -> f32 {
    triangles(list)
        .filter(|(_, c)| c.rgb() == colour)
        .map(|([a, b, c], _)| cross(a, b, c).abs() / 2.0)
        .sum()
}

pub(super) fn close(a: f32, b: f32, tolerance: f32) -> bool {
    (a - b).abs() <= tolerance
}
