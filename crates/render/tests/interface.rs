//! The shape of the interface of `render`, fixed against SPECS.md sections
//! 5.1, 5.4, 6.8, 12.6, 12.9, 12.12 and 13.7. These tests call no
//! placeholder: they build values of the interface's plain types and check
//! that the entry points have the signatures the frame loop needs. The rows
//! of the two tables are package 11's, which adds the tests that compare
//! them with the spec.

use camera::{Camera, ViewRect};
use render::frame::{
    BattleScene, BeaconPreview, DebugViews, Drag, FrameInput, PlanningColours, PlanningScene,
    Scene, World,
};
use render::look::{LookRow, Proportions, Rgb, Shape, Triangle, WorldColours};
use render::team::{Pattern, PatternProportions, TEAM_ENTRY_COUNT, TeamRow};
use render::{Frame, Renderer, RendererError, SurfaceSize, WorldPainter};
use settings::{HealthBars, InterfaceSettings, TeamPatterns};
use sim::{
    BattleEvent, BattleState, Fx, LayoutId, MatchState, PackId, Rng, RoundPlan, Slot, TeamId,
    UnitId, UnitKind, Vec2, WallLayoutId,
};

fn match_state() -> MatchState {
    MatchState {
        layout: LayoutId::Duel,
        wall_layout: WallLayoutId::NONE,
        banned: Vec::new(),
        round: 2,
        players: Vec::new(),
        pack_totals: Vec::new(),
        rules: sim::MatchRules::standard(),
        offer: None,
    }
}

fn battle_state() -> BattleState {
    BattleState {
        tick: 0,
        rng: Rng::default(),
        next_projectile_id: 1,
        spawn_count: [0; Slot::COUNT],
        arena_width: Fx::ZERO,
        arena_height: Fx::ZERO,
        walls: Vec::new(),
        players: Vec::new(),
        units: Vec::new(),
        projectiles: Vec::new(),
        delayed_blasts: Vec::new(),
        grounds: Vec::new(),
        fields: Vec::new(),
        spawns: [0; Slot::COUNT],
        longest_battle_ticks: 5_400,
    }
}

fn interface_settings() -> InterfaceSettings {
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

// ---------------------------------------------------------------------------
// Section 12.9: the look table.
// ---------------------------------------------------------------------------

/// Section 12.9: the table's columns are Kind, Shape and Radius.
#[test]
fn section_12_9_a_row_of_the_look_table_has_the_tables_columns() {
    let LookRow {
        kind,
        shape,
        radius,
    } = LookRow {
        kind: UnitKind::Striker,
        shape: Shape::Triangle,
        radius: 10.0,
    };
    assert_eq!(kind, UnitKind::Striker);
    assert_eq!(shape, Shape::Triangle);
    assert_eq!(radius, 10.0);
}

/// Section 12.9 and UI8: seventeen shapes, one per kind, in the order of the
/// table's rows, and no two the same. "No two kinds are the same shape
/// turned": the Ranger is a narrow diamond, not the Sentinel's square on its
/// corner, and the Interceptor has three arms, not the Sniper's plus sign
/// turned.
#[test]
fn section_12_9_there_is_one_shape_per_kind_in_table_order() {
    let table = [
        (UnitKind::Striker, Shape::Triangle),
        (UnitKind::Sentinel, Shape::Square),
        (UnitKind::Ranger, Shape::NarrowDiamond),
        (UnitKind::Scout, Shape::Ring),
        (UnitKind::Bruiser, Shape::Hexagon),
        (UnitKind::Artillery, Shape::Pentagon),
        (UnitKind::Chaff, Shape::Dot),
        (UnitKind::Sniper, Shape::Plus),
        (UnitKind::Skirmisher, Shape::Chevron),
        (UnitKind::Dragoon, Shape::Octagon),
        (UnitKind::Berserker, Shape::Star),
        (UnitKind::Shield, Shape::Trapezoid),
        (UnitKind::Interceptor, Shape::ThreeArms),
        (UnitKind::Echo, Shape::RingedDot),
        (UnitKind::Seeder, Shape::Semicircle),
        (UnitKind::Summoner, Shape::FramedDot),
        (UnitKind::Thrall, Shape::Teardrop),
    ];
    assert_eq!(Shape::COUNT, 17);
    // A shape for each row of section 12.9.
    assert_eq!(Shape::COUNT, render::look::look_table().len());
    for (index, (kind, shape)) in table.into_iter().enumerate() {
        // The rows of 12.9 are in the order of the kinds' numbers.
        assert_eq!(kind as usize, index, "{kind:?}");
        assert_eq!(Shape::ALL[index], shape, "the shape of {kind:?}");
        let first = Shape::ALL.iter().position(|other| *other == shape);
        assert_eq!(first, Some(index), "{shape:?} is listed twice");
    }
}

/// Section 12.9, "Proportions and times": the starting values that the
/// mockups may change through this table. The values here are the spec's;
/// the test pins the fields, and package 11 compares its table with them.
#[test]
fn section_12_9_the_proportions_and_times_are_part_of_the_table() {
    let spec = Proportions {
        // "the narrow diamond is 2 r long and 11/10 r wide".
        narrow_diamond_length: 2.0,
        narrow_diamond_width: 1.1,
        ring_hole: 0.5,
        // "a filled circle of radius r / 2 inside a ring of outer radius r
        // and width r / 6".
        ringed_dot_centre: 0.5,
        ringed_dot_ring_width: 1.0 / 6.0,
        framed_dot_centre: 1.0 / 3.0,
        framed_dot_frame_width: 1.0 / 6.0,
        teardrop_body: 3.0 / 5.0,
        // "the arms of the plus sign and of the three-armed shape are r / 3
        // wide and reach from the centre to the circle".
        arm_width: 1.0 / 3.0,
        star_inner: 0.5,
        trapezoid_top: 0.5,
        health_bar_width: 2.0,
        health_bar_height: 0.25,
        health_bar_min_px: 3.0,
        health_bar_gap: 0.5,
        // "Each mark is twice as wide and twice as high as the bar is high".
        status_mark: 2.0,
        level_outline: [1.0 / 4.0, 5.0 / 16.0, 3.0 / 8.0],
        level_outline_min_px: 2.0,
        splash_ring_ms: 300,
        death_mark_ms: 600,
        // Section 10.6: "a unit's fill lightens for 100 ms when it is hit".
        hit_flash_ms: 100,
        damage_number_rise_points: 12.0,
        damage_number_ms: 600,
        damage_number_fade_ms: 200,
        projectile_min_px: 2.0,
        bullet_radius: 2.0,
        laser_length: 12.0,
        laser_width: 1.5,
        rocket_length: 8.0,
        rocket_width: 4.0,
        // "A pulse is a ring of radius 4, never smaller than 3 pixels."
        pulse_radius: 4.0,
        pulse_min_px: 3.0,
        // "a square 4 across, never smaller than 3 pixels".
        canister_size: 4.0,
        canister_min_px: 3.0,
        // "a ring around it, at 5/4 of its radius".
        frozen_ring: 1.25,
        state_outline: 1.5,
        state_outline_min_px: 4.0,
        // R8.11: "a line 2 pixels wide ... drawn for 150 ms".
        shot_line_px: 2.0,
        shot_line_ms: 150,
    };
    assert_eq!(spec.damage_number_ms - spec.damage_number_fade_ms, 400);
    // The narrow diamond's long corners are on the circle of radius r, like
    // every polygon's, and it is narrower than it is long.
    assert_eq!(spec.narrow_diamond_length, 2.0);
    assert!(spec.narrow_diamond_width < spec.narrow_diamond_length);
}

/// Section 12.12: "These world colours, and the death mark's, are held in
/// `render`'s look table"; section 12.6 gives the ink of the patterns.
#[test]
fn section_12_12_the_world_colours_are_part_of_the_look_table() {
    let spec = WorldColours {
        ground: Rgb::hex(0x1B1E24),
        outside: Rgb::hex(0x14171C),
        arena_edge: Rgb::hex(0x3A424E),
        grid: Rgb::hex(0x262B33),
        light: Rgb::hex(0xE8ECF1),
        debug_reachable: Rgb::hex(0x5AB0FF),
        debug_unreached: Rgb::hex(0xFF5C8A),
        debug_uniform_grid: Rgb::hex(0xE8B84A),
        wall: Rgb::hex(0x6B7686),
        deploy_zone_line: Rgb::hex(0x8FA3B8),
        death_mark: Rgb::hex(0xA9B4C2),
        min_range: Rgb::hex(0xFF4D4D),
        level_silver: Rgb::hex(0xB8C2CF),
        level_gold: Rgb::hex(0xFFE680),
        level_ruby: Rgb::hex(0xE8274B),
        pattern_ink: Rgb::hex(0x14171C),
    };
    assert_eq!(
        spec.ground,
        Rgb {
            r: 0x1B,
            g: 0x1E,
            b: 0x24
        }
    );
}

/// A colour is written as in the spec's tables: `#E69F00`.
#[test]
fn a_colour_is_read_from_its_six_hexadecimal_digits() {
    assert_eq!(
        Rgb::hex(0xE69F00),
        Rgb {
            r: 0xE6,
            g: 0x9F,
            b: 0x00
        }
    );
    assert_eq!(
        Rgb::hex(0x3D7FE0),
        Rgb {
            r: 0x3D,
            g: 0x7F,
            b: 0xE0
        }
    );
}

/// Sections 5.1 and 5.5 (UI9): `ui` paints its kind icons and team swatches
/// from the two tables, so the tables hand out geometry it can paint without
/// knowing what a shape or a pattern is.
#[test]
fn ui9_the_tables_hand_out_what_an_icon_and_a_swatch_are_painted_from() {
    let _look: fn(UnitKind) -> &'static LookRow = render::look::look;
    let _table: fn() -> &'static [LookRow; 17] = render::look::look_table;
    let _colours: fn() -> &'static WorldColours = render::look::world_colours;
    let _proportions: fn() -> &'static Proportions = render::look::proportions;
    let _icon: fn(UnitKind) -> Vec<Triangle> = render::look::kind_mesh;
    // The last argument is the size in pixels of 1 in the mesh: a unit's
    // radius, or half a swatch's side. Section 12.6: "a line that would be
    // thinner than one pixel is drawn one pixel wide", and the rim is "never
    // less than one pixel".
    let _swatch: fn(Pattern, TeamPatterns, f32) -> Vec<Triangle> = render::team::pattern_mesh;
    let _rim: fn(UnitKind, f32) -> Vec<Triangle> = render::look::rim_mesh;
    let _inside_rim: fn(UnitKind, f32) -> Vec<Triangle> = render::look::inside_rim_mesh;
    let _measures: fn() -> &'static PatternProportions = render::team::pattern_proportions;
    let _triangle: Triangle = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
}

// ---------------------------------------------------------------------------
// Section 12.6: the team table.
// ---------------------------------------------------------------------------

/// Section 12.6: "Eight entries, one per possible seat", numbered 1 to 8.
#[test]
fn section_12_6_there_are_eight_team_entries() {
    assert_eq!(TEAM_ENTRY_COUNT, 8);
    assert_eq!(TEAM_ENTRY_COUNT, Slot::COUNT);
    let _table: fn() -> &'static [TeamRow; TEAM_ENTRY_COUNT] = render::team::team_table;
    // `colour` arrives in a message, so looking an entry up cannot panic
    // (R5.5): a number outside 1 to 8 has no row.
    let _row: fn(u8) -> Option<&'static TeamRow> = render::team::team;
}

/// Section 12.6: a row is a number, a colour and a pattern, so teams never
/// differ by colour alone (W4); the eight patterns in the order of the table:
/// solid, stripes, dots, one band, cross-hatch, half, quarters, rings. The
/// pattern turns with the unit, so no two differ only by the direction of
/// their lines. There is no team marker: a row has these three columns and
/// nothing else.
#[test]
fn section_12_6_a_row_of_the_team_table_is_a_number_a_colour_and_a_pattern() {
    let TeamRow {
        number,
        colour,
        pattern,
    } = TeamRow {
        number: 1,
        colour: Rgb::hex(0xE69F00),
        pattern: Pattern::Solid,
    };
    assert_eq!(
        (number, colour, pattern),
        (1, Rgb::hex(0xE69F00), Pattern::Solid)
    );

    let patterns = [
        (1, Pattern::Solid, "solid"),
        (2, Pattern::Stripes, "stripes"),
        (3, Pattern::Dots, "dots"),
        (4, Pattern::OneBand, "one band"),
        (5, Pattern::CrossHatch, "cross-hatch"),
        (6, Pattern::Half, "half"),
        (7, Pattern::Quarters, "quarters"),
        (8, Pattern::Rings, "rings"),
    ];
    assert_eq!(Pattern::ALL.len(), TEAM_ENTRY_COUNT);
    for (index, (entry, pattern, name)) in patterns.into_iter().enumerate() {
        assert_eq!(entry, index + 1, "{name} is the pattern of entry {entry}");
        assert_eq!(Pattern::ALL[index], pattern, "entry {entry}: {name}");
        let first = Pattern::ALL.iter().position(|other| *other == pattern);
        assert_eq!(first, Some(index), "{name} is listed twice");
    }
}

/// Section 12.6, "How they are used": the measures of the eight patterns and
/// of the rim, with r the unit's radius. The values here are the spec's; the
/// test pins the fields, and package 11 compares its table with them.
#[test]
fn section_12_6_the_measures_of_the_patterns_and_the_rim_are_part_of_the_table() {
    let spec = PatternProportions {
        // "The pattern's lines are 1/5 of the unit's radius wide (2/5 with
        // the Team patterns setting on "bold") ... a line that would be
        // thinner than one pixel is drawn one pixel wide."
        line_width: 0.2,
        line_width_bold: 0.4,
        line_min_px: 1.0,
        // "stripes, parallel lines r / 2 apart".
        stripe_spacing: 0.5,
        // "dots, discs of radius 4/25 r on a square grid r / 2 apart, one at
        // the centre".
        dot_radius: 0.16,
        dot_spacing: 0.5,
        // "one band, a single band r / 2 wide through the centre".
        band_width: 0.5,
        // "cross-hatch, two sets of parallel lines at right angles, 3/4 r
        // apart".
        cross_hatch_spacing: 0.75,
        // "rings, two circles about the centre with radii 7/20 r and 3/4 r".
        ring_radii: [0.35, 0.75],
        // "A rim in the team's colour, r / 10 wide and never less than one
        // pixel, runs just inside the shape's edge".
        rim_width: 0.1,
        rim_min_px: 1.0,
    };
    assert_eq!(spec.line_width_bold, 2.0 * spec.line_width);
    assert!(spec.ring_radii[0] < spec.ring_radii[1]);
}

// ---------------------------------------------------------------------------
// Section 5.4, step 5: what `render` is handed each frame.
// ---------------------------------------------------------------------------

/// Section 5.4, step 5: the battle state and the draft plan as `sim` types,
/// the camera and the settings. Nothing in it is a type of `session` or
/// `protocol`; Cargo enforces that, because this crate depends on neither.
#[test]
fn section_5_4_a_frame_is_handed_sim_values_the_camera_and_the_settings() {
    let camera = Camera::default();
    let settings = interface_settings();
    let state = match_state();
    let plan = RoundPlan::default();
    let battle = battle_state();
    let events = [BattleEvent::BarrierBroken { unit: UnitId(5) }];

    // Section 10.5: the build phase. Every player's packs from earlier
    // rounds, which carry no mark; this round's own packs, marked while they
    // can still be moved by an outline and a ground tint in the success
    // colour; the selection; the grid. There is no placement ghost: a
    // bought pack is in the draft at once.
    let planning = Scene::Planning(PlanningScene {
        match_state: &state,
        owner: Slot(0),
        draft: &plan,
        // What the scene's maker works out: the owner as the draft leaves
        // them, and their units' first targets (R17.16).
        owner_after: state.player(Slot(0)),
        first_targets: &[],
        draft_movable: true,
        selection: &[PackId(1)],
        ranges: &[],
        board: None,
        // Section 10.5, "Move": "drag a selected pack; all selected packs
        // move together"; over a spot that would make the plan invalid they
        // "are drawn in the warning colour with a cross" (A93).
        drag: Some(Drag {
            packs: &[PackId(1)],
            delta: Vec2::ZERO,
            valid: false,
        }),
        // Section 20.10: the beacon being drawn, its end not set yet.
        beacon: Some(BeaconPreview {
            centre: Vec2::ZERO,
            bend: Some(Vec2::ZERO),
            end: None,
            valid: true,
        }),
        grid: true,
        // Section 12.12: the success, the warning and the focus ring colour
        // are the interface theme's, so they are handed in, not kept twice.
        colours: PlanningColours {
            movable: Rgb::hex(0x7BD88F),
            invalid: Rgb::hex(0xFF8A80),
            selection: Rgb::hex(0xFFD23F),
        },
    });
    // Sections 6.8 and 10.6: the battle. Each unit is blended between its
    // position at the previous tick and at the current one.
    let fighting = Scene::Battle(BattleScene {
        state: &battle,
        previous_positions: &[(UnitId(5), Vec2::ZERO)],
        tick_fraction: 0.5,
        events: &events,
        carded_units: &[],
    });

    for scene in [planning, fighting] {
        let frame = FrameInput {
            camera: &camera,
            view: ViewRect {
                x: 0.0,
                y: 0.0,
                width: 1280.0,
                height: 720.0,
            },
            scale_factor: 1.0,
            settings: &settings,
            now_ms: 16,
            world: Some(World {
                layout: LayoutId::Duel,
                wall_layout: WallLayoutId(3),
                team_entries: [1, 2, 0, 0, 0, 0, 0, 0],
                outlined_zone: Some(Slot(0)),
                scene,
            }),
            debug: DebugViews::default(),
        };
        assert!(frame.world.is_some());
    }

    // A screen with no arena (the main menu) hands over no world.
    let menu = FrameInput {
        camera: &camera,
        view: ViewRect::default(),
        scale_factor: 1.0,
        settings: &settings,
        now_ms: 0,
        world: None,
        debug: DebugViews::default(),
    };
    assert!(menu.world.is_none());
}

/// Section 13.7, "Debug panel": the distance field of a chosen team, the
/// uniform grid, unit IDs, targets, hit discs. All are off by default.
#[test]
fn section_13_7_the_debug_views() {
    let off = DebugViews::default();
    assert_eq!(
        off,
        DebugViews {
            distance_field: None,
            uniform_grid: false,
            unit_ids: false,
            targets: false,
            hit_discs: false,
        }
    );
    let on = DebugViews {
        distance_field: Some(TeamId(1)),
        uniform_grid: true,
        unit_ids: true,
        targets: true,
        hit_discs: true,
    };
    assert_ne!(on, off);
}

// ---------------------------------------------------------------------------
// The renderer's entry points (section 5.1).
// ---------------------------------------------------------------------------

/// Section 5.1: `render` creates the graphics device and surface for the
/// window `game` hands it. Never called: it passes by compiling.
#[allow(dead_code, reason = "a signature check, never called")]
async fn the_renderer_is_made_for_a_window(
    window: wgpu::SurfaceTarget<'static>,
) -> Result<Renderer, RendererError> {
    Renderer::new(
        window,
        SurfaceSize {
            width: 1280,
            height: 720,
        },
        true,
    )
    .await
}

/// Section 5.4, step 5: `render` draws the arena, `ui` draws the screen on
/// top, and the frame is presented. `game` paints the interface into the
/// frame between the two calls, on the same device.
#[test]
fn section_5_4_the_entry_points_of_a_frame() {
    let _resize: fn(&mut Renderer, SurfaceSize) = Renderer::resize;
    let _vsync: fn(&mut Renderer, bool) = Renderer::set_vsync;
    let _begin: fn(&mut Renderer) -> Result<Option<Frame>, RendererError> = Renderer::begin_frame;
    let _present: fn(&mut Renderer, Frame) = Renderer::present;
    let _device: fn(&Renderer) -> &wgpu::Device = Renderer::device;
    let _queue: fn(&Renderer) -> &wgpu::Queue = Renderer::queue;
    let _format: fn(&Renderer) -> wgpu::TextureFormat = Renderer::surface_format;

    let _painter: fn(&Renderer) -> WorldPainter = WorldPainter::new;
    let _draw: for<'a> fn(&mut WorldPainter, &Renderer, &mut Frame, &FrameInput<'a>) =
        WorldPainter::draw;

    fn what_the_interface_is_painted_into(frame: &mut Frame) {
        let _: &mut wgpu::CommandEncoder = &mut frame.encoder;
        let _: &wgpu::TextureView = &frame.target;
    }
    let _into: fn(&mut Frame) = what_the_interface_is_painted_into;
}
