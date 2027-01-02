//! What the other crates are handed from the session's view (SPECS.md
//! section 5.4): the state of the game for the input-action table (step 1),
//! the camera's scene and settings (step 4), and the world for the renderer
//! (step 5). `render` and `camera` do not know `session`; `game` copies the
//! references out of the view.

use camera::{CameraInput, CameraSettings, WorldPoint, WorldRect};
use render::frame::{
    BattleScene, BeaconPreview, DebugViews, Drag, PlanningBoard, PlanningColours, PlanningScene,
    World,
};
use session::view::{
    BuildStage, BuildView, MatchView, PhaseView, Place, PlanningPicture, PlayMode, RoundBoard,
    TickFraction, View,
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

/// The input state of a phase. "Build" ends for the build actions that edit
/// when the local player has locked in; the camera actions, the grid toggle
/// and the pack stepping stay active in the wait (section 12.10).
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
    let seat = row.seat(local)?;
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

/// Section 16.8: whether the Battle or Result screen shows `board` turned
/// a half turn from the local player's planning frame, which only a board
/// of a pair can be, so only a round robin's: on
/// "the player's own board it is turned so that their half is at the
/// bottom", which for the player in board seat 1, whose army R16.6 turns,
/// is the half turn of their planning frame; "another board" is shown "as
/// board seat 0 sees it", which is the planning frame itself (every seat of
/// `rr-8` plans in seat 0's place).
pub fn turned_board(in_match: &MatchView<'_>, board: Option<u8>) -> bool {
    if !matches!(in_match.phase, PhaseView::Battle(_) | PhaseView::Result(_)) {
        return false;
    }
    let local = in_match.local_slot;
    if in_match.state.player(local).is_none_or(|player| player.out) {
        return false;
    }
    in_match
        .pairs()
        .iter()
        .find(|pair| Some(pair.board) == board)
        .is_some_and(|pair| pair.is_turned_for(local))
}

/// Section 16.8 (Q323): whether the camera of a match on `layout` has a
/// side view: it starts on the player's side of the field, eases to the
/// whole field for each battle and back to the side for each build. The
/// free-for-all's field is the one too large to plan on as a whole.
///
/// The one place that says so: [`camera_follows`] and the camera's start
/// in `core` ask it.
pub fn has_side_view(layout: LayoutId) -> bool {
    match layout {
        LayoutId::Ffa4 => true,
        LayoutId::Duel | LayoutId::Test8 | LayoutId::Rr8 => false,
    }
}

/// What the camera follows of the screen a match shows, in every mode
/// (sections 10.12 and 16.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CameraFollows {
    /// The number of the board the Battle or Result screen shows, from the
    /// interface's output: only a round robin's boards have one.
    pub board: Option<u8>,
    /// Whether that board is shown turned a half turn from the local
    /// player's planning frame ([`turned_board`]).
    pub turned: bool,
    /// Where the layout has a side view ([`has_side_view`]): whether the
    /// match shows a battle (its Battle and Result screens) rather than a
    /// build. `None` on every other layout, and on the screens the camera
    /// follows nothing of (Ban, Game over).
    pub fighting: Option<bool>,
}

/// What the camera follows of the match's screen this frame, `board` being
/// the board the interface said it shows. `core` asks it once a frame,
/// after the interface, and moves the camera when the answer changed.
pub fn camera_follows(in_match: &MatchView<'_>, board: Option<u8>) -> CameraFollows {
    let fighting = match in_match.phase {
        PhaseView::Battle(_) | PhaseView::Result(_) => Some(true),
        PhaseView::Build(_) => Some(false),
        PhaseView::Ban(_) | PhaseView::GameOver(_) => None,
    };
    CameraFollows {
        board,
        turned: turned_board(in_match, board),
        fighting: fighting.filter(|_| has_side_view(in_match.state.layout)),
    }
}

/// The camera's scene for what the match shows (section 10.12, 16.8): that
/// of [`camera_scene`], turned a half turn about the arena's centre on a
/// board that [`turned_board`] says is turned: the zone the local player's
/// army stands in there, and the opposite starting direction.
pub fn match_camera_scene(in_match: &MatchView<'_>, board: Option<u8>) -> Option<camera::Scene> {
    let scene = camera_scene(in_match.state.layout, in_match.local_slot)?;
    if !turned_board(in_match, board) {
        return Some(scene);
    }
    let turn = |point: WorldPoint| half_turn(&scene, point);
    let (a, b) = (turn(scene.zone.min), turn(scene.zone.max));
    Some(camera::Scene {
        zone: WorldRect {
            min: WorldPoint {
                x: a.x.min(b.x),
                y: a.y.min(b.y),
            },
            max: WorldPoint {
                x: a.x.max(b.x),
                y: a.y.max(b.y),
            },
        },
        up: WorldPoint {
            x: -scene.up.x,
            y: -scene.up.y,
        },
        ..scene
    })
}

/// A point turned a half turn about the centre of the scene's arena: R16.6's
/// (x, y) to (2,000 - x, 3,500 - y) on the duel arena.
fn half_turn(scene: &camera::Scene, point: WorldPoint) -> WorldPoint {
    WorldPoint {
        x: scene.arena.min.x + scene.arena.max.x - point.x,
        y: scene.arena.min.y + scene.arena.max.y - point.y,
    }
}

/// Turns the camera a half turn about the arena's centre at once, current
/// and target alike: the picture stays as it was while the frame it shows
/// turns, as between a round robin's Build screen and the player's own
/// board when they are in board seat 1 (section 16.8, R16.6).
pub fn half_turn_camera(camera: &mut camera::Camera, scene: &camera::Scene) {
    camera.focus.current = half_turn(scene, camera.focus.current);
    camera.focus.target = half_turn(scene, camera.focus.target);
    camera.rotation.current += std::f32::consts::PI;
    camera.rotation.target += std::f32::consts::PI;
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

/// What the interface chose that the world follows (section 16.8): the
/// number of the board the Battle or Result screen shows, which only a
/// round robin's boards have, and the board as the player is planning it
/// ([`PlanningPicture`]).
#[derive(Clone, Copy, Default, Debug)]
pub struct Shown<'a> {
    /// The board in view, from the interface's output; `None` for the one
    /// battle of a duel or a free-for-all.
    pub board: Option<u8>,
    /// The planning picture of the build phase on screen: the match state
    /// its field shows, the player as the draft leaves them and their
    /// units' first targets. `None` leaves the field the match's own state
    /// with no first targets.
    pub planning: Option<&'a PlanningPicture>,
}

/// Section 5.4, step 5: the world the renderer draws for the session's
/// view: the packs being planned on the Build screen, the battle on the
/// Battle screen, the final state behind the Result screen, and no arena on
/// any other screen.
///
/// In every mode the Battle and Result screens show the board the view
/// gives for `shown.board` ([`MatchView::board_shown`]): the one battle of
/// a duel or a free-for-all, or the board a round robin's tabs chose, with
/// the battle events only on the board they are of
/// ([`MatchView::events_are_of`], section 16.8). The Build screen's field
/// is the match's own state, or in a round robin the player's own board in
/// their planning frame, `shown.planning`.
pub fn world<'a>(
    view: &View<'a>,
    overlay: &'a WorldOverlay,
    events: &'a [BattleEvent],
    shown: Shown<'a>,
) -> Option<World<'a>> {
    let Place::Match(in_match) = &view.place else {
        return None;
    };
    let (scene, outlined_zone) = match &in_match.phase {
        PhaseView::Build(build) => {
            let mut planning = planning_scene(in_match, build, overlay);
            if let Some(picture) = shown.planning {
                planning.match_state = picture.shown(in_match.state);
                planning.board = picture.pair.map(|pair| PlanningBoard {
                    opponent: pair.opponent,
                    local_seat_1: pair.local_seat_1,
                });
                planning.owner_after = picture.after.as_ref();
                planning.first_targets = picture.first_targets(in_match.state);
            }
            (
                render::frame::Scene::Planning(planning),
                Some(in_match.local_slot),
            )
        }
        PhaseView::Battle(battle) => {
            let board = in_match
                .board_shown(shown.board)
                .unwrap_or_else(|| battle.into());
            let events = if in_match.events_are_of(board.pair.as_ref()) {
                events
            } else {
                &[]
            };
            let scene = battle_scene(&board, battle.tick_fraction, events, overlay);
            (render::frame::Scene::Battle(scene), None)
        }
        PhaseView::Result(result) => {
            let board = in_match
                .board_shown(shown.board)
                .unwrap_or_else(|| result.into());
            (render::frame::Scene::Battle(final_scene(&board)), None)
        }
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
/// Build screen holds (`ui::frame::WorldOverlay`: the selection, the drag
/// and the grid) into the renderer's types.
fn planning_scene<'a>(
    in_match: &MatchView<'a>,
    build: &BuildView<'a>,
    overlay: &'a WorldOverlay,
) -> PlanningScene<'a> {
    PlanningScene {
        match_state: in_match.state,
        owner: in_match.local_slot,
        draft: build.plan,
        owner_after: in_match.state.player(in_match.local_slot),
        first_targets: &[],
        draft_movable: build.stage == BuildStage::Planning,
        selection: &overlay.selection,
        ranges: &overlay.ranges,
        board: None,
        drag: overlay.drag.as_ref().map(|drag| Drag {
            packs: &drag.packs,
            delta: drag.delta,
            valid: drag.valid,
        }),
        beacon: overlay.beacon.map(|beacon| BeaconPreview {
            centre: beacon.centre,
            bend: beacon.bend,
            end: beacon.end,
            valid: beacon.valid,
        }),
        grid: overlay.grid,
        colours: PlanningColours {
            movable: COLOURS.success,
            invalid: COLOURS.warning,
            selection: COLOURS.focus_ring,
        },
    }
}

/// The arena of the Battle screen: the battle of `board`, with each unit
/// between its last two tick positions (section 6.8), `fraction` of the
/// way from the one to the other.
fn battle_scene<'a>(
    board: &RoundBoard<'a>,
    fraction: TickFraction,
    events: &'a [BattleEvent],
    overlay: &'a WorldOverlay,
) -> BattleScene<'a> {
    let tick_fraction = if fraction.denominator == 0 {
        0.0
    } else {
        (fraction.numerator as f32 / fraction.denominator as f32).clamp(0.0, 1.0)
    };
    BattleScene {
        state: board.battle,
        previous_positions: board.previous_positions,
        tick_fraction,
        events,
        carded_units: &overlay.carded_units,
    }
}

/// The final state of the battle of `board`, which stays visible behind
/// the Result screen: nothing moves any more.
fn final_scene<'a>(board: &RoundBoard<'a>) -> BattleScene<'a> {
    BattleScene {
        state: board.battle,
        previous_positions: &[],
        tick_fraction: 0.0,
        events: &[],
        carded_units: &[],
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

/// Section 16.8: what the world and the camera follow of a round robin.
#[cfg(test)]
mod round_robin_tests {
    use camera::{Camera, Eased, ViewRect, WorldPoint, world_to_screen};
    use protocol::event::PairingBoard;
    use protocol::message::{BattleSpeed, SeatKind};
    use render::frame::Scene;
    use session::view::{
        BattleView, BoardView, EscapeOptions, MatchView, OnlineView, PhaseView, Place, PlayMode,
        PlayerView, RoundRobinView, TickFraction, View,
    };
    use sim::{BattleEvent, BattleState, LayoutId, MatchState, Slot, TeamId, UnitId, WallLayoutId};
    use ui::frame::WorldOverlay;

    use super::{Shown, camera_scene, half_turn_camera, match_camera_scene, turned_board, world};

    fn state() -> MatchState {
        MatchState {
            layout: LayoutId::Rr8,
            wall_layout: WallLayoutId::NONE,
            banned: Vec::new(),
            round: 2,
            players: (0..8)
                .map(|slot| sim::PlayerState {
                    slot: Slot(slot),
                    team: TeamId(slot),
                    lp: 3000,
                    gold: 300,
                    out: false,
                    packs: Vec::new(),
                    techs: Vec::new(),
                    next_unit_counter: 1,
                    cards: Vec::new(),
                    bulk_count: 0,
                    beacon: None,
                    spent: sim::GoldSpent::default(),
                    gold_from_cards: 0,
                })
                .collect(),
            pack_totals: Vec::new(),
            rules: sim::MatchRules::standard(),
            offer: None,
        }
    }

    fn pair(board: u8, seat0: u8, seat1: u8, copy: bool) -> PairingBoard {
        PairingBoard {
            board,
            seat0: Slot(seat0),
            seat1: Slot(seat1),
            copy,
        }
    }

    /// Board 1: slots 2 and 3; board 2: slots 0 and 1; board 3: slots 4 and
    /// 5; board 4: slot 6 against a copy of slot 1.
    fn pairs() -> Vec<PairingBoard> {
        vec![
            pair(1, 2, 3, false),
            pair(2, 0, 1, false),
            pair(3, 4, 5, false),
            pair(4, 6, 1, true),
        ]
    }

    struct Fixture {
        state: MatchState,
        pairs: Vec<PairingBoard>,
        battles: Vec<BattleState>,
    }

    impl Fixture {
        fn new() -> Fixture {
            let state = state();
            let battles = (0..4)
                .map(|seed| {
                    let mut battle = sim::state::create_battle(&state, seed);
                    battle.tick = 10 + seed as u32;
                    battle
                })
                .collect();
            Fixture {
                state,
                pairs: pairs(),
                battles,
            }
        }

        fn view(&self, local: u8, battle: bool) -> View<'_> {
            let phase = if battle {
                PhaseView::Battle(BattleView {
                    round: 2,
                    attempt: 0,
                    battle: &self.battles[1],
                    previous_positions: &[],
                    tick_fraction: TickFraction {
                        numerator: 0,
                        denominator: 1,
                    },
                    speed_in_use: BattleSpeed::X1,
                })
            } else {
                PhaseView::GameOver(session::view::GameOverView {
                    end: session::view::MatchEnd {
                        outcome: protocol::match_file::MatchOutcome::Draw,
                        winner_team: None,
                        reason: protocol::match_file::FileEndReason::LifePoints,
                        out_slot: None,
                        out_reason: protocol::match_file::OutReason::None,
                        round: 2,
                    },
                    rounds: &[],
                    statistics: &[],
                    rematch_available: false,
                    placings: &[],
                })
            };
            View {
                place: Place::Match(MatchView {
                    mode: PlayMode::Online,
                    match_id: protocol::MatchId([3; 16]),
                    local_slot: Slot(local),
                    players: self
                        .state
                        .players
                        .iter()
                        .map(|player| PlayerView {
                            slot: player.slot,
                            team: player.team,
                            kind: SeatKind::Person,
                            name: "",
                            colour: player.slot.0 + 1,
                            speed: BattleSpeed::X1,
                            wants_rematch: false,
                            gone: false,
                            points: 0,
                            went_out: None,
                            shares: false,
                        })
                        .collect(),
                    state: &self.state,
                    phase,
                    escape: EscapeOptions {
                        surrender: Ok(()),
                        leaving_forfeits: true,
                    },
                    paused: false,
                    last_digest: None,
                    last_round: None,
                    match_check: None,
                    round_robin: Some(Box::new(RoundRobinView {
                        pairs: &self.pairs,
                        board_in_view: Some(2),
                        boards: self
                            .pairs
                            .iter()
                            .zip(&self.battles)
                            .map(|(pair, battle)| BoardView {
                                pair: *pair,
                                seed: 1,
                                battle,
                                previous_positions: &[],
                                result: None,
                                damage: None,
                            })
                            .collect(),
                        rounds: &[],
                    })),
                }),
                online: OnlineView::default(),
            }
        }
    }

    fn in_match<'a>(view: &'a View<'a>) -> &'a MatchView<'a> {
        match &view.place {
            Place::Match(in_match) => in_match,
            _ => unreachable!("a match"),
        }
    }

    /// Section 16.8 with R16.6: only the player's own board, when they are in
    /// board seat 1 (and not a copy), is turned from their planning frame;
    /// another board is shown as board seat 0 sees it; nothing is turned
    /// outside the Battle and Result screens.
    #[test]
    fn section_16_8_the_own_board_of_board_seat_1_is_turned() {
        let fixture = Fixture::new();
        let halcyon = fixture.view(1, true);
        assert!(turned_board(in_match(&halcyon), Some(2)));
        assert!(!turned_board(in_match(&halcyon), Some(1)));
        assert!(!turned_board(in_match(&halcyon), Some(4)), "a copy of them");
        let kestrel = fixture.view(0, true);
        assert!(!turned_board(in_match(&kestrel), Some(2)));
        let over = fixture.view(1, false);
        assert!(!turned_board(in_match(&over), Some(2)));

        let scene = match_camera_scene(in_match(&halcyon), Some(2)).expect("a scene");
        let planning = camera_scene(LayoutId::Rr8, Slot(1)).expect("a seat");
        assert_eq!(scene.arena, planning.arena);
        assert_eq!((scene.up.x, scene.up.y), (-planning.up.x, -planning.up.y));
        assert_eq!(scene.zone.min.x, 2000.0 - planning.zone.max.x);
        assert_eq!(scene.zone.max.x, 2000.0 - planning.zone.min.x);
        assert_eq!(scene.zone.min.y, 3500.0 - planning.zone.max.y);
        assert_eq!(
            match_camera_scene(in_match(&halcyon), Some(1)),
            Some(planning)
        );
    }

    /// The half turn between the Build screen and the own board of board
    /// seat 1 leaves the picture as it was: a point turned by R16.6 is drawn
    /// where it stood.
    #[test]
    fn r16_6_the_half_turn_keeps_the_picture() {
        let scene = camera_scene(LayoutId::Rr8, Slot(1)).expect("a seat");
        let view = ViewRect {
            x: 0.0,
            y: 40.0,
            width: 1280.0,
            height: 600.0,
        };
        let mut camera = Camera::start(&scene, view);
        camera.focus = Eased {
            current: WorldPoint { x: 300.0, y: 700.0 },
            target: WorldPoint { x: 320.0, y: 690.0 },
        };
        let before = camera;
        half_turn_camera(&mut camera, &scene);
        assert_eq!(
            camera.focus.target,
            WorldPoint {
                x: 1680.0,
                y: 2810.0
            }
        );
        for (x, y) in [(100.0, 200.0), (480.0, 840.0), (900.0, 1500.0)] {
            let point = WorldPoint { x, y };
            let turned = WorldPoint {
                x: 2000.0 - x,
                y: 3500.0 - y,
            };
            let a = world_to_screen(&before, view, point);
            let b = world_to_screen(&camera, view, turned);
            assert!(
                (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01,
                "{a:?} {b:?}"
            );
        }
    }

    /// Section 16.8: the world of a round robin's battle is the board in
    /// view, and only the session's own board, which the battle events are
    /// of, gets them.
    #[test]
    fn section_16_8_the_world_shows_the_board_in_view() {
        let fixture = Fixture::new();
        let view = fixture.view(0, true);
        let overlay = WorldOverlay::default();
        let events = [BattleEvent::Attacked {
            attacker: UnitId(1),
            target: UnitId(2),
        }];
        let scene_of = |board| {
            let shown = Shown {
                board,
                planning: None,
            };
            match world(&view, &overlay, &events, shown).map(|world| world.scene) {
                Some(Scene::Battle(scene)) => (scene.state.tick, scene.events.len()),
                _ => panic!("a battle"),
            }
        };
        assert_eq!(scene_of(Some(2)), (11, 1), "the own board, with its events");
        assert_eq!(scene_of(Some(1)), (10, 0), "board 1, without them");
        assert_eq!(scene_of(Some(4)), (13, 0));
        assert_eq!(scene_of(None), (11, 1), "the session's battle");
    }

    /// Sections 16.8 and 20.10, R17.16: the Build screen's world is drawn
    /// from the planning picture: its board, its pair, the player as the
    /// draft leaves them and their units' first targets. Nothing of it is
    /// worked out here.
    #[test]
    fn the_build_screens_world_is_the_planning_picture() {
        let fixture = Fixture::new();
        let plan = sim::RoundPlan::default();
        let mut view = fixture.view(0, true);
        let Place::Match(in_match) = &mut view.place else {
            panic!("a match");
        };
        let build = session::view::BuildView {
            round: 2,
            timer_left_ms: None,
            stage: session::view::BuildStage::Planning,
            plan: &plan,
            skip_clicked: false,
            own_sold: 0,
            can_undo: false,
            sells_left: 0,
            moves_left: 0,
            planning: None,
        };
        in_match.phase = PhaseView::Build(build);
        let picture = in_match.planning(&build);
        let state = in_match.state;
        let overlay = WorldOverlay::default();
        let planning_of = |planning| {
            let shown = Shown {
                board: None,
                planning,
            };
            match world(&view, &overlay, &[], shown).map(|world| world.scene) {
                Some(Scene::Planning(scene)) => scene,
                _ => panic!("a build phase"),
            }
        };

        let scene = planning_of(Some(&*picture));
        let board = picture.board.as_ref().expect("a round robin's board");
        assert_eq!(scene.match_state, board);
        let pair = picture.pair.expect("the local player's pair");
        let shown = scene.board.expect("the board of the pair");
        assert_eq!(
            (shown.opponent, shown.local_seat_1),
            (pair.opponent, pair.local_seat_1)
        );
        assert_eq!(scene.owner_after, picture.after.as_ref());
        assert_eq!(scene.first_targets, picture.first_targets(state));

        // Without a picture the field is the match's own state.
        let bare = planning_of(None);
        assert_eq!(bare.match_state, state);
        assert!(bare.board.is_none() && bare.first_targets.is_empty());
        assert_eq!(bare.owner_after, state.player(Slot(0)));
    }
}
