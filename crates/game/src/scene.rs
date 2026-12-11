//! What the other crates are handed from the session's view (SPECS.md
//! section 5.4): the state of the game for the input-action table (step 1),
//! the camera's scene and settings (step 4), and the world for the renderer
//! (step 5). `render` and `camera` do not know `session`; `game` copies the
//! references out of the view.

use camera::{CameraInput, CameraSettings, WorldPoint, WorldRect};
use render::frame::{BattleScene, DebugViews, Drag, Ghost, PlanningColours, PlanningScene, World};
use session::view::{
    BattleView, BuildStage, BuildView, MatchView, PhaseView, Place, PlayMode, ResultView, View,
};
use settings::{InputContext, InputState, Settings};
use sim::data::layout;
use sim::{BattleEvent, Fx, LayoutId, Slot};
use ui::base::theme::COLOURS;
use ui::debug::DebugViewChoices;
use ui::frame::WorldOverlay;

/// The state of the game as the "Active when" column of section 12.10 tells
/// the states apart.
pub fn input_context(view: &View<'_>, debug_tools: bool) -> InputContext {
    let (state, mode) = match &view.place {
        Place::Menu => (InputState::Menu, None),
        Place::Lobby(lobby) => (InputState::Lobby, Some(lobby.mode)),
        Place::Match(in_match) => (match_state(&in_match.phase), Some(in_match.mode)),
    };
    InputContext {
        state,
        online: mode == Some(PlayMode::Online),
        debug_tools,
    }
}

/// The input state of a phase. "Build" ends for the build actions when the
/// local player has locked in; the camera actions stay active in the wait.
fn match_state(phase: &PhaseView<'_>) -> InputState {
    match phase {
        PhaseView::Ban(_) => InputState::Ban,
        PhaseView::Build(build) => match build.stage {
            BuildStage::Planning => InputState::Build,
            BuildStage::LockedIn | BuildStage::WaitingForPlans => InputState::BuildWait,
        },
        PhaseView::Battle(_) => InputState::Battle,
        PhaseView::Result(_) => InputState::Result,
        PhaseView::GameOver(_) => InputState::GameOver,
    }
}

/// What the camera needs to know about the match (section 10.12): the
/// arena, the local player's deploy zone and the seat's starting direction
/// (section 12.5). `None` for a slot the layout has no seat for.
pub fn camera_scene(layout_id: LayoutId, local: Slot) -> Option<camera::Scene> {
    let row = layout(layout_id);
    let seat = row.seats.iter().find(|seat| seat.slot == local)?;
    let point = |point: sim::Vec2| WorldPoint {
        x: world_units(point.x),
        y: world_units(point.y),
    };
    Some(camera::Scene {
        arena: WorldRect {
            min: WorldPoint { x: 0.0, y: 0.0 },
            max: WorldPoint {
                x: world_units(row.arena_width),
                y: world_units(row.arena_height),
            },
        },
        zone: WorldRect {
            min: point(seat.deploy_zone.min),
            max: point(seat.deploy_zone.max),
        },
        up: WorldPoint {
            x: f32::from(seat.camera_up.x),
            y: f32::from(seat.camera_up.y),
        },
    })
}

/// A simulation number in world units, as a float for the camera: outside
/// the simulation, and never handed back to it (CA4).
fn world_units(value: Fx) -> f32 {
    (f64::from(value.raw()) / f64::from(Fx::ONE.raw())) as f32
}

/// The camera's part of the client settings, in the camera's units (section
/// 12.11).
pub fn camera_settings(settings: &Settings) -> CameraSettings {
    let controls = &settings.controls;
    // The settings are small whole numbers, exact in an f32.
    CameraSettings {
        pan_speed: controls.pan_speed as f32 / 100.0,
        zoom_speed: controls.zoom_speed as f32 / 100.0,
        rotation_speed: (controls.rotation_speed as f32).to_radians(),
        easing_s: controls.camera_easing_ms as f32 / 1_000.0,
        edge_scrolling: controls.edge_scrolling,
        reduced_motion: settings.interface.reduced_motion,
    }
}

/// The camera input of a frame: what the interface asks for itself (the
/// arrow keys on the Build screen) together with the keys and the mouse.
pub fn merged_camera_input(interface: CameraInput, game: CameraInput) -> CameraInput {
    CameraInput {
        pan_up: interface.pan_up || game.pan_up,
        pan_down: interface.pan_down || game.pan_down,
        pan_left: interface.pan_left || game.pan_left,
        pan_right: interface.pan_right || game.pan_right,
        rotate_left: interface.rotate_left || game.rotate_left,
        rotate_right: interface.rotate_right || game.rotate_right,
        zoom_in: interface.zoom_in || game.zoom_in,
        zoom_out: interface.zoom_out || game.zoom_out,
        zoom_notches: interface.zoom_notches + game.zoom_notches,
        recentre: interface.recentre || game.recentre,
        reset_rotation: interface.reset_rotation || game.reset_rotation,
        drag: game.drag.or(interface.drag),
        cursor: game.cursor.or(interface.cursor),
    }
}

/// Section 5.4, step 5: the world the renderer draws for the session's
/// view: the packs being planned on the Build screen, the battle on the
/// Battle screen, the final state behind the Result screen, and no arena on
/// any other screen.
pub fn world<'a>(
    view: &View<'a>,
    overlay: &'a WorldOverlay,
    events: &'a [BattleEvent],
) -> Option<World<'a>> {
    let Place::Match(in_match) = &view.place else {
        return None;
    };
    let (scene, outlined_zone) = match &in_match.phase {
        PhaseView::Build(build) => (
            render::frame::Scene::Planning(planning_scene(in_match, build, overlay)),
            Some(in_match.local_slot),
        ),
        PhaseView::Battle(battle) => (
            render::frame::Scene::Battle(battle_scene(battle, events)),
            None,
        ),
        PhaseView::Result(result) => (render::frame::Scene::Battle(final_scene(result)), None),
        PhaseView::Ban(_) | PhaseView::GameOver(_) => return None,
    };
    Some(World {
        layout: in_match.state.layout,
        wall_layout: in_match.state.wall_layout,
        team_entries: team_entries(in_match),
        outlined_zone,
        scene,
    })
}

/// Per slot, the team entry its units are drawn with; 0 for a slot with no
/// player.
fn team_entries(in_match: &MatchView<'_>) -> [u8; Slot::COUNT] {
    let mut entries = [0; Slot::COUNT];
    for player in &in_match.players {
        if let Some(entry) = entries.get_mut(usize::from(player.slot.0)) {
            *entry = player.colour;
        }
    }
    entries
}

/// The arena of the Build screen. This is the one place that turns what the
/// Build screen holds (`ui::frame::WorldOverlay`: the selection, the ghost,
/// the drag and the grid) into the renderer's types.
fn planning_scene<'a>(
    in_match: &MatchView<'a>,
    build: &BuildView<'a>,
    overlay: &'a WorldOverlay,
) -> PlanningScene<'a> {
    PlanningScene {
        match_state: in_match.state,
        owner: in_match.local_slot,
        draft: build.plan,
        draft_movable: build.stage == BuildStage::Planning,
        selection: &overlay.selection,
        ghost: overlay.ghost.map(|ghost| Ghost {
            kind: ghost.kind,
            centre: ghost.centre,
            rotated: ghost.rotated,
            valid: ghost.valid,
        }),
        drag: overlay.drag.as_ref().map(|drag| Drag {
            packs: &drag.packs,
            delta: drag.delta,
            valid: drag.valid,
        }),
        grid: overlay.grid,
        colours: PlanningColours {
            movable: COLOURS.success,
            invalid: COLOURS.warning,
        },
    }
}

/// The arena of the Battle screen, with each unit between its last two tick
/// positions (section 6.8).
fn battle_scene<'a>(battle: &BattleView<'a>, events: &'a [BattleEvent]) -> BattleScene<'a> {
    let fraction = battle.tick_fraction;
    let tick_fraction = if fraction.denominator == 0 {
        0.0
    } else {
        (fraction.numerator as f32 / fraction.denominator as f32).clamp(0.0, 1.0)
    };
    BattleScene {
        state: battle.battle,
        previous_positions: battle.previous_positions,
        tick_fraction,
        events,
    }
}

/// The final state of the battle, which stays visible behind the Result
/// screen: nothing moves any more.
fn final_scene<'a>(result: &ResultView<'a>) -> BattleScene<'a> {
    BattleScene {
        state: result.battle,
        previous_positions: &[],
        tick_fraction: 0.0,
        events: &[],
    }
}

/// The debug views that are switched on, as the renderer takes them
/// (section 13.7). "In an online match only the overlay, the fault injection
/// and the verification texts work": there none is drawn, whatever the
/// panel says. The renderer draws the unit IDs as the full number of each ID
/// (Q211) and takes the colours from its own world colours; `game` only
/// hands on the choices.
pub fn debug_views(view: &View<'_>, choices: DebugViewChoices) -> DebugViews {
    let online = match &view.place {
        Place::Menu => false,
        Place::Lobby(lobby) => lobby.mode == PlayMode::Online,
        Place::Match(in_match) => in_match.mode == PlayMode::Online,
    };
    let choices = if online {
        DebugViewChoices::default()
    } else {
        choices
    };
    DebugViews {
        distance_field: choices.distance_field,
        uniform_grid: choices.uniform_grid,
        unit_ids: choices.unit_ids,
        targets: choices.targets,
        hit_discs: choices.hit_discs,
    }
}

#[cfg(test)]
mod tests {
    use camera::{CameraInput, ScreenPoint};
    use settings::Settings;
    use sim::{LayoutId, Slot};

    use super::{camera_scene, camera_settings, merged_camera_input};

    #[test]
    fn the_camera_settings_are_in_the_cameras_units() {
        // The defaults of section 12.11: 100%, 100%, 90 degrees a second,
        // 100 ms, edge scrolling off, reduced motion off.
        let defaults = camera_settings(&Settings::default());
        assert_eq!(defaults.pan_speed, 1.0);
        assert_eq!(defaults.zoom_speed, 1.0);
        assert!((defaults.rotation_speed - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((defaults.easing_s - 0.1).abs() < 1e-6);
        assert!(!defaults.edge_scrolling);
        assert!(!defaults.reduced_motion);

        let mut settings = Settings::default();
        settings.controls.pan_speed = 300;
        settings.controls.zoom_speed = 25;
        settings.controls.rotation_speed = 180;
        settings.controls.camera_easing_ms = 0;
        settings.controls.edge_scrolling = true;
        settings.interface.reduced_motion = true;
        let changed = camera_settings(&settings);
        assert_eq!(changed.pan_speed, 3.0);
        assert_eq!(changed.zoom_speed, 0.25);
        assert!((changed.rotation_speed - std::f32::consts::PI).abs() < 1e-6);
        assert_eq!(changed.easing_s, 0.0);
        assert!(changed.edge_scrolling);
        assert!(changed.reduced_motion);
    }

    #[test]
    fn each_seat_of_a_duel_looks_up_its_own_half() {
        // Section 10.12, "Start": "so the player's own half is at the
        // bottom": the two seats of a duel look opposite ways, each from
        // its own deploy zone, over the same arena.
        let first = camera_scene(LayoutId::Duel, Slot(0)).expect("seat 0");
        let second = camera_scene(LayoutId::Duel, Slot(1)).expect("seat 1");
        assert_eq!(first.arena, second.arena);
        assert_ne!(first.zone, second.zone);
        assert_eq!(first.up.x, -second.up.x);
        assert_eq!(first.up.y, -second.up.y);
        for scene in [first, second] {
            assert_eq!(scene.arena.min.x, 0.0);
            assert_eq!(scene.arena.min.y, 0.0);
            assert!(scene.zone.min.x >= 0.0 && scene.zone.max.x <= scene.arena.max.x);
            assert!(scene.zone.min.y >= 0.0 && scene.zone.max.y <= scene.arena.max.y);
        }
        assert_eq!(camera_scene(LayoutId::Duel, Slot(2)), None);
    }

    #[test]
    fn the_interfaces_camera_actions_join_the_keys_and_the_mouse() {
        let interface = CameraInput {
            pan_left: true,
            zoom_notches: 0.5,
            ..CameraInput::default()
        };
        let cursor = ScreenPoint { x: 3.0, y: 4.0 };
        let game = CameraInput {
            pan_up: true,
            zoom_notches: 1.0,
            recentre: true,
            drag: Some(cursor),
            cursor: Some(cursor),
            ..CameraInput::default()
        };
        assert_eq!(
            merged_camera_input(interface, game),
            CameraInput {
                pan_up: true,
                pan_left: true,
                zoom_notches: 1.5,
                recentre: true,
                drag: Some(cursor),
                cursor: Some(cursor),
                ..CameraInput::default()
            }
        );
    }
}
