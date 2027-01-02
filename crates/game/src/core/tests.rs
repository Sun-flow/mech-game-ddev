//! SPECS.md sections 4.1, 4.3, 5.4, 10.2, 10.9, 10.10, 10.12 and 13.1 to
//! 13.3: the frame loop, driven without a window: fake input, a fake clock
//! and a seeded random source.

use std::path::PathBuf;
use std::sync::Arc;

use camera::{Camera, zone_fit};
use egui_winit::egui::{self, accesskit};
use protocol::EventKind;
use protocol::event::{DisplayModeName, DisplayOutcome};
use protocol::match_file::{AttemptStatus, MatchOutcome, decode_match_file};
use protocol::{GameEvent, MatchId};
use render::frame::Scene;
use session::view::{PhaseView, Place};
use settings::{Action, DisplayMode, InputState, Settings};
use sim::{LayoutId, Slot};
use ui::frame::{AppRequest, VideoMode};

use super::{Core, CoreConfig, Effect, WindowInfo};
use crate::display::MonitorInfo;
use crate::input::{KeyPress, KeyRoute};
use crate::logsink::test_support::{Entry, Recording, temp_folder};
use crate::logsink::{FileLog, LogSink, NoLog};
use crate::random::test_support::Seeded;
use crate::scene::camera_scene;
use crate::transport::TransportFactory;
use crate::transport::test_support::{memory_transports, no_transports};

/// One frame at 60 frames a second, in microseconds.
const FRAME_US: u64 = 16_667;

const WINDOW: WindowInfo = WindowInfo {
    width: 1280.0,
    height: 720.0,
    scale_factor: 1.0,
    fullscreen: false,
};

/// A control of the interface, as the accessibility tree describes it.
#[derive(Clone, Debug)]
struct Control {
    id: accesskit::NodeId,
    label: String,
    disabled: bool,
}

/// The settings the tests start from: the defaults, with the name a first
/// start would have drawn.
fn player_one() -> Settings {
    let mut settings = Settings::default();
    settings.network.display_name = "Player 1".to_string();
    settings
}

/// The config the tests start from: this version, no debug tools, no fault,
/// no settings file and no marker. A test names what it changes.
fn test_config(settings: Settings, transports: TransportFactory) -> CoreConfig {
    CoreConfig {
        game_version: env!("CARGO_PKG_VERSION").to_string(),
        debug_tools: false,
        corrupt_tick: None,
        settings,
        file_bindings: None,
        settings_path: None,
        log_dir_custom: false,
        transports,
        unclean_exit: None,
        running_marker: false,
    }
}

/// Adds every text in `shape`, and where it stands, to `texts`.
fn note_texts(shape: &egui::Shape, texts: &mut Vec<(String, egui::Pos2)>) {
    match shape {
        egui::Shape::Text(text) => texts.push((text.galley.text().to_string(), text.pos)),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| note_texts(shape, texts)),
        _ => {}
    }
}

/// The game with a fake window: what the event loop does, without one.
struct Rig {
    core: Core,
    ctx: egui::Context,
    now_us: u64,
    /// The interface library's events for the next frame.
    events: Vec<egui::Event>,
    /// The controls the last frame showed.
    controls: Vec<Control>,
    /// The label of the control that has the keyboard focus, if one has.
    focused: Option<String>,
    /// The texts the last frame showed: the values of its labels.
    texts: Vec<String>,
    /// Every text the last frame painted, and where.
    painted: Vec<(String, egui::Pos2)>,
    window: WindowInfo,
}

impl Rig {
    fn new(log: Arc<dyn LogSink>, settings_path: Option<PathBuf>) -> Rig {
        Rig::with(log, settings_path, player_one(), false)
    }

    fn with(
        log: Arc<dyn LogSink>,
        settings_path: Option<PathBuf>,
        settings: Settings,
        debug_tools: bool,
    ) -> Rig {
        // A network of its own: hosting works, and nobody else is on it.
        let transports = memory_transports(&net::MemoryNetwork::new(7));
        Rig::with_transports(log, settings_path, settings, debug_tools, transports)
    }

    fn with_transports(
        log: Arc<dyn LogSink>,
        settings_path: Option<PathBuf>,
        settings: Settings,
        debug_tools: bool,
        transports: TransportFactory,
    ) -> Rig {
        let config = CoreConfig {
            debug_tools,
            settings_path,
            ..test_config(settings, transports)
        };
        Rig::from_config(config, log)
    }

    /// The game made from `config`, two frames in.
    fn from_config(config: CoreConfig, log: Arc<dyn LogSink>) -> Rig {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut rig = Rig {
            core: Core::new(config, Box::new(Seeded::new(7)), log),
            ctx,
            // The clock starts at an arbitrary time since the program
            // started.
            now_us: 5_000_000,
            events: Vec::new(),
            controls: Vec::new(),
            focused: None,
            texts: Vec::new(),
            painted: Vec::new(),
            window: WINDOW,
        };
        rig.frame();
        rig.frame();
        rig
    }

    /// One frame, `FRAME_US` after the one before.
    fn frame(&mut self) {
        self.frame_after(FRAME_US);
    }

    fn frame_after(&mut self, microseconds: u64) {
        self.now_us += microseconds;
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                // A minimised window reports no size; the interface keeps
                // the last size it was laid out at, as the shell does.
                if self.window.width >= 1.0 && self.window.height >= 1.0 {
                    egui::vec2(self.window.width, self.window.height)
                } else {
                    egui::vec2(1280.0, 720.0)
                },
            )),
            time: Some(self.now_us as f64 / 1_000_000.0),
            focused: true,
            events: std::mem::take(&mut self.events),
            ..egui::RawInput::default()
        };
        let picture = self.core.frame(self.now_us, &self.ctx, raw, self.window);
        if let Some(update) = &picture.platform_output.accesskit_update {
            self.focused = update
                .nodes
                .iter()
                .find(|(id, _)| *id == update.focus)
                .and_then(|(_, node)| node.label().map(str::to_string));
            self.controls = update
                .nodes
                .iter()
                .filter_map(|(id, node)| {
                    Some(Control {
                        id: *id,
                        label: node.label()?.to_string(),
                        disabled: node.is_disabled(),
                    })
                })
                .collect();
            self.texts = update
                .nodes
                .iter()
                .filter(|(_, node)| node.role() == accesskit::Role::Label)
                .filter_map(|(_, node)| Some(node.value()?.to_string()))
                .collect();
        }
        self.painted.clear();
        for clipped in &picture.shapes {
            note_texts(&clipped.shape, &mut self.painted);
        }
        // Nothing is painted here.
        picture.drop_without_applying_deltas();
    }

    fn frames(&mut self, count: u32) {
        for _ in 0..count {
            self.frame();
        }
    }

    /// Runs frames until a control with this label is shown.
    fn wait_for(&mut self, label: &str) {
        for _ in 0..10 {
            if self.control(label).is_some() {
                return;
            }
            self.frame();
        }
        panic!("no control {label:?} among {:?}", self.labels());
    }

    fn labels(&self) -> Vec<&str> {
        self.controls.iter().map(|c| c.label.as_str()).collect()
    }

    /// Whether the last frame showed this text.
    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown == text)
    }

    fn control(&self, label: &str) -> Option<&Control> {
        self.controls.iter().find(|control| control.label == label)
    }

    /// Activates the control with this label, as Enter on it would, and
    /// runs the frame that sees it and the frame that shows what it caused.
    fn activate(&mut self, label: &str) {
        self.click(label);
        self.frames(2);
    }

    /// Activates the control with this label in the next frame.
    fn click(&mut self, label: &str) {
        // A command is handed to the session in the frame after the one
        // that returned it, and a panel is shown one frame after it is
        // laid out.
        for _ in 0..4 {
            if self.control(label).is_some() {
                break;
            }
            self.frame();
        }
        let controls: Vec<Control> = self
            .controls
            .iter()
            .filter(|control| control.label == label)
            .cloned()
            .collect();
        assert!(
            !controls.is_empty(),
            "no control {label:?} among {:?}",
            self.labels()
        );
        // A dialog's button can carry the label of the button that opened
        // the dialog; only the dialog's takes the click, so both get it.
        for control in controls {
            assert!(!control.disabled, "{label:?} is disabled");
            self.events.push(egui::Event::AccessKitActionRequest(
                accesskit::ActionRequest {
                    action: accesskit::Action::Click,
                    target_tree: accesskit::TreeId::ROOT,
                    target_node: control.id,
                    data: None,
                },
            ));
        }
    }

    /// A key press and its release, handed on in the order of section 5.4:
    /// the interface sees the key only when the input layer says so.
    fn press(&mut self, key: &str, egui_key: egui::Key, ctrl: bool) -> KeyRoute {
        let press = KeyPress {
            key: key.to_string(),
            ctrl,
            alt: false,
            repeat: false,
        };
        let route = self.core.key_pressed(&press);
        let modifiers = egui::Modifiers {
            ctrl,
            command: ctrl,
            ..egui::Modifiers::NONE
        };
        let event = |pressed| egui::Event::Key {
            key: egui_key,
            physical_key: Some(egui_key),
            pressed,
            repeat: false,
            modifiers,
        };
        if matches!(route, KeyRoute::Interface(_)) {
            self.events.push(event(true));
        }
        if self.core.key_released(key) {
            self.events.push(event(false));
        }
        self.frames(2);
        route
    }

    /// A key goes down and stays down: handed on in the order of section
    /// 5.4, with no frame run.
    fn hold(&mut self, key: &str, egui_key: egui::Key) -> KeyRoute {
        let press = KeyPress {
            key: key.to_string(),
            ctrl: false,
            alt: false,
            repeat: false,
        };
        let route = self.core.key_pressed(&press);
        if matches!(route, KeyRoute::Interface(_)) {
            self.events.push(egui::Event::Key {
                key: egui_key,
                physical_key: Some(egui_key),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
        route
    }

    /// A key that [`Rig::hold`] put down goes up.
    fn release(&mut self, key: &str, egui_key: egui::Key) {
        if self.core.key_released(key) {
            self.events.push(egui::Event::Key {
                key: egui_key,
                physical_key: Some(egui_key),
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
    }

    /// Tab until the control with this label has the keyboard focus.
    fn tab_to(&mut self, label: &str) {
        for _ in 0..12 {
            if self.focused.as_deref() == Some(label) {
                return;
            }
            let _ = self.press("Tab", egui::Key::Tab, false);
        }
        panic!(
            "Tab never reached {label:?}; focus is on {:?}",
            self.focused
        );
    }

    /// Where the camera is heading: its target focus, view height and
    /// rotation.
    fn camera_target(&self) -> (camera::WorldPoint, f32, f32) {
        let camera = &self.core.camera;
        (
            camera.focus.target,
            camera.view_height.target,
            camera.rotation.target,
        )
    }

    /// The packs of the local player's draft plan.
    fn draft_packs(&self) -> Vec<sim::PlannedPack> {
        match &self.core.session.view().place {
            Place::Match(in_match) => match &in_match.phase {
                PhaseView::Build(build) => build.plan.packs.clone(),
                _ => panic!("not in a build phase"),
            },
            _ => panic!("not in a match"),
        }
    }

    fn place(&self) -> &'static str {
        match &self.core.session.view().place {
            Place::Menu => "menu",
            Place::Lobby(_) => "lobby",
            Place::Match(in_match) => match &in_match.phase {
                PhaseView::Ban(_) => "ban",
                PhaseView::Build(_) => "build",
                PhaseView::Battle(_) => "battle",
                PhaseView::Result(_) => "result",
                PhaseView::GameOver(_) => "game over",
            },
        }
    }
}

impl Rig {
    /// Main menu, Host match: the lobby opens once the transport answered,
    /// a frame after the command (section 5.4).
    fn host_match(&mut self) {
        self.activate("Host match");
        for _ in 0..4 {
            if self.place() == "lobby" {
                break;
            }
            self.frame();
        }
        assert_eq!(self.place(), "lobby");
        self.frames(2);
    }

    /// The lobby's Leave, and the Leave of its confirmation where it asks.
    fn leave_lobby(&mut self) {
        self.activate("Leave");
        if self.place() == "lobby" {
            self.activate("Leave");
        }
        self.frames(2);
    }

    /// From the main menu into Build 1 of a match against the AI.
    /// As [`Rig::start_match_against_the_ai`], with draft/ban on: the match
    /// opens in the ban phase.
    fn start_match_against_the_ai_with_bans(&mut self) {
        self.activate("Play against the AI");
        assert_eq!(self.place(), "lobby");
        let settings = protocol::message::MatchSettings {
            walls: 0,
            draft_ban: true,
            ..protocol::message::MatchSettings::online_start()
        };
        assert_eq!(
            self.core
                .session
                .command(session::Command::SetMatchSettings(settings)),
            Ok(())
        );
        self.activate("Ready");
        self.activate("Start match");
        assert_eq!(self.place(), "ban");
        self.frames(2);
    }

    fn start_match_against_the_ai(&mut self) {
        self.activate("Play against the AI");
        assert_eq!(self.place(), "lobby");
        self.activate("Ready");
        self.activate("Start match");
        assert_eq!(self.place(), "build");
        // The Build screen is drawn, and the camera started in its view.
        self.frames(2);
    }

    /// Locks in with Ctrl+Enter, watches the battle and stops on the
    /// Result screen. Returns how many frames the battle took.
    fn play_round(&mut self) {
        assert_eq!(self.place(), "build");
        assert_eq!(
            self.press("Enter", egui::Key::Enter, true),
            KeyRoute::Before(Action::BuildLockIn)
        );
        // Against the AI there is no waiting (section 4.3).
        for _ in 0..20_000 {
            if self.place() != "battle" && self.place() != "build" {
                break;
            }
            self.frame();
        }
        assert_eq!(self.place(), "result");
    }

    fn input_state(&self) -> InputState {
        self.core.gate().context.state
    }

    /// What kind of world the renderer is handed.
    fn world(&self) -> &'static str {
        self.core.with_world(|input| match &input.world {
            None => "none",
            Some(world) => match world.scene {
                Scene::Planning(_) => "planning",
                Scene::Battle(_) => "battle",
            },
        })
    }

    fn match_id(&self) -> MatchId {
        match &self.core.session.view().place {
            Place::Match(in_match) => in_match.match_id,
            _ => panic!("not in a match"),
        }
    }

    /// The ban timer: against the AI the build phase has none (section
    /// 4.3), so the tests of the clock read this one.
    fn ban_timer_ms(&self) -> u32 {
        match &self.core.session.view().place {
            Place::Match(in_match) => match &in_match.phase {
                PhaseView::Ban(ban) => ban.timer_left_ms.expect("a ban timer"),
                _ => panic!("not in a ban phase"),
            },
            _ => panic!("not in a match"),
        }
    }

    fn paused(&self) -> bool {
        match &self.core.session.view().place {
            Place::Match(in_match) => in_match.paused,
            _ => false,
        }
    }
}

fn recording_rig() -> (Rig, Arc<Recording>) {
    let log = Arc::new(Recording::default());
    (Rig::new(log.clone(), None), log)
}

fn event_names(events: &[GameEvent]) -> Vec<&'static str> {
    events.iter().map(|event| event.kind.name()).collect()
}

// ---------------------------------------------------------------------------
// A whole match against the AI.
// ---------------------------------------------------------------------------

#[test]
fn a_whole_match_against_the_ai_from_the_main_menu_to_game_over_and_back() {
    let (mut rig, log) = recording_rig();

    // The main menu: no arena, no camera actions.
    assert_eq!(rig.place(), "menu");
    assert_eq!(rig.input_state(), InputState::Menu);
    assert_eq!(rig.world(), "none");
    assert!(log.entries().is_empty(), "nothing is logged at the menu");

    // The lobby, with the AI in the second seat (section 4.3).
    rig.activate("Play against the AI");
    assert_eq!(rig.place(), "lobby");
    assert_eq!(rig.input_state(), InputState::Lobby);
    assert!(!rig.core.gate().context.online);
    assert!(
        rig.control("Start match")
            .expect("the host's button")
            .disabled,
        "Start waits for every player to be ready"
    );
    rig.activate("Ready");
    rig.activate("Start match");

    // Build 1: draft/ban is off against the AI unless it is turned on.
    assert_eq!(rig.place(), "build");
    rig.frames(2);
    assert_eq!(rig.input_state(), InputState::Build);
    assert_eq!(rig.world(), "planning");
    let match_id = rig.match_id();

    // Section 10.12, "Start": focus on the centre of the local player's
    // deploy zone, view height at the zone fit of the arena view the Build
    // screen reported, rotation at the seat's starting direction.
    let scene = camera_scene(LayoutId::Duel, Slot(0)).expect("seat 0 of a duel");
    let arena = rig.core.shown.arena_view;
    assert!(arena.width > 0.0 && arena.height > 0.0);
    assert!(arena.width <= WINDOW.width && arena.height < WINDOW.height);
    let started = Camera::start(&scene, arena);
    assert_eq!(rig.core.camera, started);
    assert_eq!(
        started.focus.current.x,
        (scene.zone.min.x + scene.zone.max.x) / 2.0
    );
    assert_eq!(started.view_height.current, zone_fit(&scene, arena));
    rig.core.with_world(|input| {
        let world = input.world.as_ref().expect("the arena");
        assert_eq!(world.layout, LayoutId::Duel);
        assert_eq!(world.outlined_zone, Some(Slot(0)));
        let Scene::Planning(planning) = &world.scene else {
            panic!("the Build screen shows the packs being planned");
        };
        assert_eq!(planning.owner, Slot(0));
        assert!(planning.draft_movable);
        assert_eq!(input.view, arena);
        assert_eq!(input.camera, &started);
    });

    // A camera key held for a quarter of a second pans the camera.
    let pan = KeyPress {
        key: "KeyD".to_string(),
        ctrl: false,
        alt: false,
        repeat: false,
    };
    assert_eq!(
        rig.core.key_pressed(&pan),
        KeyRoute::Interface(Some(Action::CameraPanRight))
    );
    rig.frames(15);
    assert!(rig.core.key_released("KeyD"));
    rig.frames(30);
    let panned = rig.core.camera;
    assert_ne!(panned.focus.current, started.focus.current);
    assert_eq!(panned.view_height, started.view_height);

    // Round after round with an empty plan: the AI's army wins each
    // battle, and the match ends when the player's life points are gone.
    let mut rounds = 0;
    while rig.place() != "game over" {
        rounds += 1;
        assert!(rounds <= 50, "the match never ended");
        assert_eq!(rig.input_state(), InputState::Build);
        rig.play_round();
        assert_eq!(rig.input_state(), InputState::Result);
        assert_eq!(rig.world(), "battle");
        rig.activate("Continue");
        if rig.place() == "build" {
            rig.frames(2);
            assert_eq!(rig.world(), "planning");
            // "The camera is not reset between rounds."
            assert_eq!(rig.core.camera.focus.target, panned.focus.target);
        }
    }
    assert!(rounds >= 1);
    assert_eq!(rig.input_state(), InputState::GameOver);
    assert_eq!(rig.world(), "none");
    assert_eq!(rig.match_id(), match_id);

    // The log: game events in the session's order, and the match file after
    // every Result screen; `match_started` comes before the first file.
    let entries = log.entries();
    let position = |wanted: &dyn Fn(&Entry) -> bool| entries.iter().position(wanted);
    let started_at = position(
        &|entry| matches!(entry, Entry::Event(event) if event.kind.name() == "match_started"),
    )
    .expect("match_started");
    let first_file_at =
        position(&|entry| matches!(entry, Entry::MatchFile(..))).expect("a match file");
    assert!(started_at < first_file_at);
    let files: Vec<&Vec<u8>> = entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::MatchFile(id, bytes) => {
                assert_eq!(*id, match_id);
                Some(bytes)
            }
            _ => None,
        })
        .collect();
    // "after every Result screen and at Game over; a Result screen that
    // ends in Game over gives one write".
    assert_eq!(files.len(), rounds);
    let last = decode_match_file(files.last().expect("the last write")).expect("a match file");
    assert_eq!(last.game_version, env!("CARGO_PKG_VERSION"));
    assert_eq!(last.match_id, match_id);
    assert_eq!(last.rounds.len(), rounds);
    assert_eq!(last.outcome, MatchOutcome::Won);
    assert_eq!(last.winner_team, 1);
    for round in &last.rounds {
        // Against the AI a finished battle has the status "verified".
        assert_eq!(round.attempts.len(), 1);
        assert_eq!(round.attempts[0].status, AttemptStatus::Verified);
    }

    let events = log.events();
    let names = event_names(&events);
    let count = |name: &str| names.iter().filter(|n| **n == name).count();
    assert_eq!(count("match_started"), 1);
    assert_eq!(count("battle_started"), rounds);
    assert_eq!(count("battle_ended"), rounds);
    assert_eq!(count("round_result"), rounds);
    assert_eq!(count("match_ended"), 1);
    // The log writes `match_file_saved` itself, with the name it gave the
    // file: `game` does not write it a second time.
    assert_eq!(count("match_file_saved"), 0);
    for event in &events {
        assert_eq!(event.context.match_id, Some(match_id), "{event:?}");
    }
    // Nobody asked for a mismatch report, and nothing went to a transport.
    assert!(
        !entries
            .iter()
            .any(|entry| matches!(entry, Entry::Report(_)))
    );

    // Back to the main menu.
    rig.activate("Main menu");
    assert_eq!(rig.place(), "menu");
    assert_eq!(rig.input_state(), InputState::Menu);
    assert_eq!(rig.world(), "none");
    assert_eq!(rig.core.camera_of, None);
    assert!(
        rig.control("Play against the AI").is_some() || {
            rig.frames(2);
            rig.control("Play against the AI").is_some()
        }
    );
    assert_eq!(rig.core.take_effects(), Vec::new());
}

#[test]
fn a_second_match_starts_its_camera_again() {
    // Section 10.12: "When a match starts".
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    let first = rig.match_id();
    let started = rig.core.camera;
    let zoom = KeyPress {
        key: "Equal".to_string(),
        ctrl: false,
        alt: false,
        repeat: false,
    };
    assert_eq!(
        rig.core.key_pressed(&zoom),
        KeyRoute::Interface(Some(Action::CameraZoomIn))
    );
    rig.frames(2);
    assert!(rig.core.key_released("Equal"));
    rig.frames(60);
    assert!(rig.core.camera.view_height.current < started.view_height.current);

    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.activate("Leave match");
    assert_eq!(rig.place(), "build", "leaving asks first");
    rig.wait_for("Cancel");
    rig.activate("Leave match");
    assert_eq!(rig.place(), "menu");

    rig.start_match_against_the_ai();
    assert_ne!(rig.match_id(), first);
    assert_eq!(rig.core.camera, started);
}

#[test]
fn the_sessions_clock_is_the_frames_clock() {
    // R5.3: `session.update(now)` takes the time since the program started,
    // in milliseconds, from the clock `game` reads.
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai_with_bans();
    let before = rig.ban_timer_ms();
    rig.frame_after(1_000_000);
    assert_eq!(rig.ban_timer_ms(), before - 1_000);
    rig.frame_after(2_500_000);
    assert_eq!(rig.ban_timer_ms(), before - 3_500);
}

// ---------------------------------------------------------------------------
// The escape menu (sections 4.1 and 10.10).
// ---------------------------------------------------------------------------

#[test]
fn the_escape_menu_pauses_a_match_against_the_ai_and_blocks_the_camera() {
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    assert!(!rig.paused());

    assert_eq!(
        rig.press("Escape", egui::Key::Escape, false),
        KeyRoute::Interface(None)
    );
    rig.frames(2);
    assert!(rig.control("Resume").is_some(), "{:?}", rig.labels());
    assert!(rig.paused(), "against the AI the escape menu pauses");
    assert!(rig.core.gate().menu_open);
    // The game stays visible behind the menu.
    assert_eq!(rig.world(), "planning");

    // The match stands still however long the menu is open. The build
    // phase has no timer against the AI (section 4.3); the session's own
    // tests show the ban timer and the battle pausing.
    rig.frame_after(5_000_000);
    rig.frame_after(5_000_000);
    assert!(rig.paused());
    assert_eq!(rig.place(), "build");

    // No key reaches the game or the camera (W6): nothing fires, and the
    // camera stays where it is.
    let camera = rig.core.camera;
    let pan = KeyPress {
        key: "KeyW".to_string(),
        ctrl: false,
        alt: false,
        repeat: false,
    };
    assert_eq!(rig.core.key_pressed(&pan), KeyRoute::Interface(None));
    let lock_in = KeyPress {
        key: "Enter".to_string(),
        ctrl: true,
        alt: false,
        repeat: false,
    };
    assert_eq!(rig.core.key_pressed(&lock_in), KeyRoute::Interface(None));
    rig.core
        .cursor_moved(Some(camera::ScreenPoint { x: 400.0, y: 300.0 }));
    rig.core.wheel(3.0, false);
    rig.frames(10);
    assert_eq!(rig.core.camera, camera);
    let _ = rig.core.key_released("KeyW");
    let _ = rig.core.key_released("Enter");

    // Resume: the match runs again, still in the build phase, which only
    // locking in ends against the AI.
    rig.activate("Resume");
    assert!(!rig.paused());
    assert!(!rig.core.gate().menu_open);
    rig.frame_after(1_000_000);
    assert_eq!(rig.place(), "build");
}

#[test]
fn the_escape_menu_pauses_the_ban_timer_against_the_ai() {
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai_with_bans();
    rig.press("Escape", egui::Key::Escape, false);
    rig.frames(2);
    assert!(rig.paused(), "against the AI the escape menu pauses");

    // The timer stands still however long the menu is open.
    let timer = rig.ban_timer_ms();
    rig.frame_after(5_000_000);
    rig.frame_after(5_000_000);
    assert_eq!(rig.ban_timer_ms(), timer);

    // Resume: the timer runs again, from where it stood.
    rig.activate("Resume");
    assert!(!rig.paused());
    let resumed = rig.ban_timer_ms();
    assert!(timer - resumed < 200, "{timer} then {resumed}");
    rig.frame_after(1_000_000);
    assert_eq!(rig.ban_timer_ms(), resumed - 1_000);
}

#[test]
fn host_match_opens_the_online_lobby_with_the_invite_and_leave_goes_back() {
    // Section 7.3, "Hosting": one action opens the lobby with the host in
    // seat 0 and shows the invite. (Before package 30 Host match started
    // nothing: this test replaced that one.)
    let (mut rig, log) = recording_rig();
    rig.host_match();
    assert!(rig.core.gate().context.online);
    let invite = rig.core.session.view().online.invite.map(str::to_string);
    let invite = invite.expect("the host's lobby shows the invite");
    assert!(protocol::invite::parse_invite(&invite).is_ok(), "{invite}");
    let events: Vec<GameEvent> = log
        .entries()
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Event(event) => Some(event),
            _ => None,
        })
        .collect();
    assert_eq!(event_names(&events), ["session_hosted"]);

    // Leave, and its confirmation, go back to the main menu, and the game
    // goes on: a match against the AI still starts.
    rig.leave_lobby();
    assert_eq!(rig.place(), "menu");
    rig.start_match_against_the_ai();
}

#[test]
fn hosting_with_no_transport_shows_could_not_start_with_retry() {
    // Section 7.3: "If the session cannot start, the main menu shows 'Could
    // not start a session. Check your connection.' with Retry."
    let mut rig = Rig::with_transports(
        Arc::new(NoLog),
        None,
        Settings::default(),
        false,
        no_transports(),
    );
    rig.activate("Host match");
    rig.frames(2);
    assert_eq!(rig.place(), "menu");
    assert!(
        rig.shows("Could not start a session. Check your connection."),
        "{:?}",
        rig.texts
    );
    rig.activate("Retry");
    rig.frames(2);
    assert_eq!(rig.place(), "menu");
    assert!(rig.control("Retry").is_some(), "{:?}", rig.labels());
    rig.start_match_against_the_ai();
}

// ---------------------------------------------------------------------------
// The log on disk (sections 13.2 and 13.3).
// ---------------------------------------------------------------------------

#[test]
fn the_match_is_written_to_the_event_file_and_its_match_file_is_saved_and_kept() {
    let data = temp_folder("whole-match");
    let log = Arc::new(FileLog::start_in(&data, "frame-test").expect("a log"));
    let mut rig = Rig::new(log.clone(), None);
    rig.start_match_against_the_ai();
    let match_id = rig.match_id();
    let mut rounds = 0;
    while rig.place() != "game over" {
        rounds += 1;
        assert!(rounds <= 50, "the match never ended");
        rig.play_round();
        rig.activate("Continue");
    }
    log.flush();

    let event_file = std::fs::read_dir(data.join("logs"))
        .expect("the log folder")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with("events-") && name.ends_with("-frame-test.jsonl")
                })
        })
        .expect("the event file of this instance");
    let lines = |path: &std::path::Path| -> Vec<serde_line::Line> {
        std::fs::read_to_string(path)
            .expect("the event file")
            .lines()
            .map(serde_line::Line::read)
            .collect()
    };
    let written = lines(&event_file);
    let names: Vec<&str> = written.iter().map(|line| line.event.as_str()).collect();
    let position = |name: &str| names.iter().position(|n| *n == name);
    let started = position("match_started").expect("match_started");
    let first_saved = position("match_file_saved").expect("match_file_saved");
    // The file is dated by the start of the match, so the log must have
    // seen `match_started` first.
    assert!(started < first_saved);
    let saved: Vec<&serde_line::Line> = written
        .iter()
        .filter(|line| line.event == "match_file_saved")
        .collect();
    // One write after every Result screen, each followed by one event:
    // nothing writes `match_file_saved` twice.
    assert_eq!(saved.len(), rounds);
    assert!(saved.iter().all(|line| line.file.is_none()));
    let in_matches: Vec<String> = std::fs::read_dir(data.join("matches"))
        .expect("the matches folder")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".mgm"))
        .collect();
    let [file_name] = in_matches.as_slice() else {
        panic!("one match file: {in_matches:?}");
    };
    let file_name = file_name.clone();
    assert!(file_name.starts_with("Player 1_duel-vs-ai_"), "{file_name}");
    assert!(
        file_name.ends_with(concat!("_v", env!("CARGO_PKG_VERSION"), ".mgm")),
        "{file_name}"
    );
    let bytes = std::fs::read(data.join("matches").join(&file_name)).expect("the match file");
    let file = decode_match_file(&bytes).expect("a match file");
    assert_eq!(file.match_id, match_id);
    assert_eq!(file.rounds.len(), rounds);
    assert_eq!(file.outcome, MatchOutcome::Won);

    // A log never holds a display name (HR7).
    let text = std::fs::read_to_string(&event_file).expect("the event file");
    assert!(!text.contains("Player 1"));

    // Game over, "Save match file": the file moves to `matches/kept/`, and
    // the screen is handed its name, never its path.
    rig.activate("Save match file");
    assert_eq!(
        rig.core.kept_match_file,
        Some((match_id, file_name.clone()))
    );
    assert!(data.join("matches").join("kept").join(&file_name).is_file());
    assert!(!data.join("matches").join(&file_name).exists());
    log.flush();
    let after = lines(&event_file);
    assert_eq!(
        after
            .iter()
            .filter(|line| line.event == "match_file_saved")
            .count(),
        rounds + 1
    );

    drop(rig);
    drop(log);
    let _ = std::fs::remove_dir_all(&data);
}

/// Reading a line of the event file, as far as these tests look at it.
mod serde_line {
    /// The `ev` and, where there is one, the `file` of a line.
    pub struct Line {
        pub event: String,
        pub file: Option<String>,
    }

    impl Line {
        pub fn read(line: &str) -> Line {
            Line {
                event: text_field(line, "ev").expect("every line has an event name"),
                file: text_field(line, "file"),
            }
        }
    }

    /// The value of a text field of a JSON object written on one line,
    /// for values that hold no quote.
    fn text_field(line: &str, key: &str) -> Option<String> {
        let start = line.find(&format!("\"{key}\":\""))? + key.len() + 4;
        let rest = line.get(start..)?;
        Some(rest.get(..rest.find('"')?)?.to_string())
    }
}

// ---------------------------------------------------------------------------
// What the screens ask of `game` (sections 10.2, 10.9 and 13.1).
// ---------------------------------------------------------------------------

/// A rig whose settings file is in a folder of its own.
fn rig_with_settings_file(name: &str) -> (Rig, Arc<Recording>, PathBuf) {
    let folder = temp_folder(name);
    let path = folder.join("settings.toml");
    let log = Arc::new(Recording::default());
    (Rig::new(log.clone(), Some(path.clone())), log, path)
}

fn settings_on_file(path: &std::path::Path) -> Settings {
    settings::file::load(path).settings
}

fn remove_folder_of(path: &std::path::Path) {
    if let Some(folder) = path.parent() {
        let _ = std::fs::remove_dir_all(folder);
    }
}

const FULL_HD: VideoMode = VideoMode {
    width: 1920,
    height: 1080,
    refresh_mhz: 60_000,
};

fn one_monitor() -> Vec<MonitorInfo> {
    vec![MonitorInfo {
        name: "Desk".to_string(),
        primary: true,
        width: FULL_HD.width,
        height: FULL_HD.height,
        refresh_mhz: Some(FULL_HD.refresh_mhz),
        modes: vec![FULL_HD],
    }]
}

fn display_events(log: &Recording) -> Vec<(DisplayModeName, u32, u32, DisplayOutcome)> {
    log.events()
        .into_iter()
        .filter_map(|event| match event.kind {
            EventKind::DisplayChanged {
                mode,
                width,
                height,
                outcome,
            } => Some((mode, width, height, outcome)),
            _ => None,
        })
        .collect()
}

#[test]
fn quit_closes_the_game() {
    let (mut rig, _log) = recording_rig();
    rig.activate("Quit");
    assert_eq!(rig.core.take_effects(), vec![Effect::Quit]);
}

#[test]
fn the_display_name_is_saved_in_the_settings_file_at_once() {
    let (mut rig, _log, path) = rig_with_settings_file("save-name");
    rig.core
        .request(AppRequest::SaveDisplayName("Player 2".to_string()));
    assert_eq!(rig.core.settings().network.display_name, "Player 2");
    assert_eq!(settings_on_file(&path).network.display_name, "Player 2");
    // Never longer than 24 characters (section 12.11).
    rig.core
        .request(AppRequest::SaveDisplayName("N".repeat(30)));
    assert_eq!(rig.core.settings().network.display_name, "N".repeat(24));
    assert_eq!(settings_on_file(&path).network.display_name, "N".repeat(24));
    remove_folder_of(&path);
}

/// The level of the AI in seat 1 of the lobby the rig is in.
fn ai_level_in_the_lobby(rig: &Rig) -> protocol::message::AiLevel {
    match &rig.core.session.view().place {
        Place::Lobby(lobby) => lobby.lobby.seats[1].level,
        _ => panic!("not in a lobby"),
    }
}

/// R19.2 and section 12.11: an AI seat starts at Medium; the level the
/// player gives it on its seat is written to the settings file at once as
/// `ai_level`, and the next start's "Play against the AI" opens with it.
#[test]
fn r19_2_the_level_given_to_an_ai_seat_is_kept_in_the_settings_file() {
    use protocol::message::AiLevel;
    let (mut rig, _log, path) = rig_with_settings_file("ai-level");
    rig.activate("Play against the AI");
    assert_eq!(rig.place(), "lobby");
    assert_eq!(ai_level_in_the_lobby(&rig), AiLevel::Medium);
    rig.activate("Level of Anvil");
    assert_eq!(ai_level_in_the_lobby(&rig), AiLevel::Hard);
    assert_eq!(rig.core.settings().lobby.ai_level, settings::AiLevel::Hard);
    assert_eq!(
        settings_on_file(&path).lobby.ai_level,
        settings::AiLevel::Hard
    );
    rig.activate("Level of Anvil");
    assert_eq!(ai_level_in_the_lobby(&rig), AiLevel::Easy);
    assert_eq!(
        settings_on_file(&path).lobby.ai_level,
        settings::AiLevel::Easy
    );

    // The next start reads the file.
    let mut next = Rig::with(
        Arc::new(Recording::default()),
        Some(path.clone()),
        settings_on_file(&path),
        false,
    );
    next.activate("Play against the AI");
    assert_eq!(ai_level_in_the_lobby(&next), AiLevel::Easy);
    remove_folder_of(&path);
}

#[test]
fn the_clipboard_is_copied_to_and_read_through_the_event_loop() {
    let (mut rig, _log) = recording_rig();
    rig.core
        .request(AppRequest::CopyToClipboard("an invite".to_string()));
    rig.core.request(AppRequest::ReadClipboard);
    assert_eq!(
        rig.core.take_effects(),
        vec![
            Effect::CopyToClipboard("an invite".to_string()),
            Effect::ReadClipboard
        ]
    );
    assert_eq!(rig.core.clipboard, None);
    rig.core.clipboard_read(Some("pasted".to_string()));
    assert_eq!(rig.core.clipboard.as_deref(), Some("pasted"));
    // It stays for the frames that follow, until it is read again.
    rig.frames(3);
    assert_eq!(rig.core.clipboard.as_deref(), Some("pasted"));
    // A clipboard with no text reads as empty text.
    rig.core.clipboard_read(None);
    assert_eq!(rig.core.clipboard.as_deref(), Some(""));
}

#[test]
fn clipboard_text_is_untrusted_and_is_cut_to_a_limit() {
    // R5.5: whatever the clipboard holds, nothing panics; the text is cut
    // between characters.
    let (mut rig, _log) = recording_rig();
    let long: String = "é\u{0}\u{7}🙂".repeat(5_000);
    rig.core.clipboard_read(Some(long.clone()));
    let kept = rig.core.clipboard.clone().expect("the text");
    assert_eq!(kept.chars().count(), 4_096);
    assert!(long.starts_with(&kept));
    rig.frames(2);
}

#[test]
fn open_data_folder_asks_the_file_manager_for_the_data_folder() {
    let (mut rig, log) = recording_rig();
    rig.core.request(AppRequest::OpenDataFolder);
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::OpenFolder(
            log.data_folder().expect("the recording's folder")
        )]
    );
    // With no log there is no folder, and nothing happens.
    let mut rig = Rig::new(Arc::new(NoLog), None);
    rig.core.request(AppRequest::OpenDataFolder);
    assert_eq!(rig.core.take_effects(), Vec::new());
}

#[test]
fn a_key_is_captured_only_after_the_controls_page_asked() {
    let (mut rig, _log) = recording_rig();
    let key = KeyPress {
        key: "KeyK".to_string(),
        ctrl: false,
        alt: true,
        repeat: false,
    };
    assert_eq!(rig.core.key_pressed(&key), KeyRoute::Interface(None));
    assert!(rig.core.key_released("KeyK"));
    rig.core.request(AppRequest::CaptureKey);
    assert_eq!(rig.core.key_pressed(&key), KeyRoute::Swallowed);
    assert!(!rig.core.key_released("KeyK"));
    rig.frame();
    // Escape cancels the wait (the Cancel button's request).
    rig.core.request(AppRequest::CaptureKey);
    rig.core.request(AppRequest::CancelKeyCapture);
    assert_eq!(rig.core.key_pressed(&key), KeyRoute::Interface(None));
}

#[test]
fn the_notice_of_an_unreadable_match_file_is_dismissed() {
    let (mut rig, _log) = recording_rig();
    rig.core.match_file_unreadable = true;
    rig.core.request(AppRequest::DismissNotice);
    assert!(!rig.core.match_file_unreadable);
}

#[test]
fn apply_puts_the_settings_into_effect_and_writes_the_file() {
    let (mut rig, log, path) = rig_with_settings_file("apply");
    rig.window = WindowInfo {
        width: 1500.0,
        height: 800.0,
        ..WINDOW
    };
    rig.frame();
    let mut staged = rig.core.settings().clone();
    staged.display.vsync = false;
    staged.display.frame_cap = 120;
    staged.display.interface_scale = 150;
    staged.controls.pan_speed = 200;
    staged.logging.diag_level = settings::DiagLevel::Debug;
    staged.logging.network_diagnostics = true;
    // The screen's copy of what is not a control is stale.
    staged.display.window_width = 1280;
    staged.display.window_height = 720;
    staged.logging.log_dir = "somewhere-else".to_string();
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged.clone())));

    let in_effect = rig.core.settings().clone();
    assert!(!in_effect.display.vsync);
    assert_eq!(in_effect.display.frame_cap, 120);
    assert_eq!(in_effect.display.interface_scale, 150);
    assert_eq!(in_effect.controls.pan_speed, 200);
    // "Apply keeps the window size and the log folder as they are in
    // effect" (Q121); the window's size is written at every Apply.
    assert_eq!(
        (
            in_effect.display.window_width,
            in_effect.display.window_height
        ),
        (1500, 800)
    );
    assert_eq!(in_effect.logging.log_dir, "");
    assert_eq!(settings_on_file(&path), in_effect);
    // The logging levels take effect at once.
    assert_eq!(
        log.entries(),
        vec![Entry::Levels(gamelog::Levels {
            event_level: protocol::EventLevel::Normal,
            diag_level: gamelog::DiagLevel::Debug,
            network_diagnostics: true,
        })]
    );
    // No display change: no dialog, no event, nothing for the window.
    assert_eq!(rig.core.confirmation, None);
    assert_eq!(rig.core.take_effects(), Vec::new());
    remove_folder_of(&path);
}

/// Applies a change of Mode to borderless, with a change of the frame-rate
/// cap in the same Apply, on a rig with one monitor.
fn apply_borderless(rig: &mut Rig) {
    rig.core.set_monitors(one_monitor(), true);
    let mut staged = rig.core.settings().clone();
    staged.display.mode = DisplayMode::Borderless;
    staged.display.frame_cap = 90;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
}

#[test]
fn a_display_change_takes_effect_and_waits_10_seconds_for_keep() {
    let (mut rig, log, path) = rig_with_settings_file("apply-display");
    apply_borderless(&mut rig);

    // In effect at once.
    let plan = rig.core.display_plan();
    assert_eq!(plan.mode, DisplayMode::Borderless);
    assert_eq!(plan.monitor, Some(0));
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::SetDisplay {
            plan,
            centre: false
        }]
    );
    assert_eq!(
        display_events(&log),
        vec![(
            DisplayModeName::Borderless,
            1920,
            1080,
            DisplayOutcome::Applied
        )]
    );
    // The countdown runs from the Apply.
    let confirmation = rig.core.confirmation.clone().expect("Keep these settings?");
    assert_eq!(confirmation.seconds_left(rig.core.now_ms), 10);
    // Written at once: the other change. Not yet: the mode.
    let on_file = settings_on_file(&path);
    assert_eq!(on_file.display.frame_cap, 90);
    assert_eq!(on_file.display.mode, DisplayMode::Windowed);

    // Keep.
    rig.frame_after(3_000_000);
    rig.core.request(AppRequest::KeepDisplay);
    assert_eq!(rig.core.confirmation, None);
    assert_eq!(
        settings_on_file(&path).display.mode,
        DisplayMode::Borderless
    );
    assert_eq!(
        display_events(&log).last(),
        Some(&(
            DisplayModeName::Borderless,
            1920,
            1080,
            DisplayOutcome::Kept
        ))
    );
    assert_eq!(rig.core.take_effects(), Vec::new());
    // Nothing reverts later.
    rig.frame_after(20_000_000);
    assert_eq!(rig.core.display_plan().mode, DisplayMode::Borderless);
    assert_eq!(rig.core.take_effects(), Vec::new());
    remove_folder_of(&path);
}

#[test]
fn revert_goes_back_to_the_display_from_before_the_apply() {
    let (mut rig, log, path) = rig_with_settings_file("revert-display");
    apply_borderless(&mut rig);
    let _ = rig.core.take_effects();
    rig.core.request(AppRequest::RevertDisplay);

    assert_eq!(rig.core.confirmation, None);
    let plan = rig.core.display_plan();
    assert_eq!(plan.mode, DisplayMode::Windowed);
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::SetDisplay {
            plan,
            centre: false
        }]
    );
    assert_eq!(rig.core.settings().display.mode, DisplayMode::Windowed);
    // The other change of the same Apply stays, in effect and on file.
    assert_eq!(rig.core.settings().display.frame_cap, 90);
    let on_file = settings_on_file(&path);
    assert_eq!(on_file.display.mode, DisplayMode::Windowed);
    assert_eq!(on_file.display.frame_cap, 90);
    assert_eq!(
        display_events(&log),
        vec![
            (
                DisplayModeName::Borderless,
                1920,
                1080,
                DisplayOutcome::Applied
            ),
            (
                DisplayModeName::Windowed,
                1280,
                720,
                DisplayOutcome::Reverted
            ),
        ]
    );
    // A second Revert has nothing to revert.
    rig.core.request(AppRequest::RevertDisplay);
    assert_eq!(rig.core.take_effects(), Vec::new());
    remove_folder_of(&path);
}

#[test]
fn no_answer_reverts_after_10_seconds() {
    let (mut rig, log, path) = rig_with_settings_file("timeout-display");
    apply_borderless(&mut rig);
    let _ = rig.core.take_effects();
    // The dialog's number counts down each second.
    for seconds_left in (1..=9).rev() {
        rig.frame_after(1_000_000);
        let confirmation = rig.core.confirmation.as_ref().expect("still waiting");
        assert_eq!(confirmation.seconds_left(rig.core.now_ms), seconds_left);
        assert_eq!(rig.core.take_effects(), Vec::new());
    }
    rig.frame_after(999_000);
    assert!(rig.core.confirmation.is_some());
    rig.frame_after(1_000);
    assert_eq!(rig.core.confirmation, None);
    let plan = rig.core.display_plan();
    assert_eq!(plan.mode, DisplayMode::Windowed);
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::SetDisplay {
            plan,
            centre: false
        }]
    );
    assert_eq!(settings_on_file(&path).display.mode, DisplayMode::Windowed);
    assert_eq!(
        display_events(&log).last().map(|event| event.3),
        Some(DisplayOutcome::Reverted)
    );
    remove_folder_of(&path);
}

#[test]
fn a_change_of_monitor_moves_the_window_to_it_centred() {
    let (mut rig, _log, path) = rig_with_settings_file("monitor-change");
    let mut monitors = one_monitor();
    monitors.push(MonitorInfo {
        name: "Side".to_string(),
        primary: false,
        ..one_monitor().remove(0)
    });
    rig.core.set_monitors(monitors, true);
    let mut staged = rig.core.settings().clone();
    staged.display.monitor = "Side".to_string();
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    let plan = rig.core.display_plan();
    assert_eq!(plan.mode, DisplayMode::Windowed);
    assert_eq!(plan.monitor, Some(1));
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::SetDisplay { plan, centre: true }]
    );
    // Monitor is one of the three: it waits for Keep.
    assert!(rig.core.confirmation.is_some());
    assert_eq!(settings_on_file(&path).display.monitor, "");
    remove_folder_of(&path);
}

#[test]
fn toggle_fullscreen_switches_at_once_without_the_dialog_and_saves_the_mode() {
    let (mut rig, log, path) = rig_with_settings_file("toggle");
    rig.core.set_monitors(one_monitor(), true);
    assert_eq!(
        rig.press("F11", egui::Key::F11, false),
        KeyRoute::Interface(Some(Action::DisplayToggleFullscreen))
    );
    let plan = rig.core.display_plan();
    assert_eq!(plan.mode, DisplayMode::Borderless);
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::SetDisplay {
            plan,
            centre: false
        }]
    );
    assert_eq!(rig.core.confirmation, None);
    assert_eq!(
        settings_on_file(&path).display.mode,
        DisplayMode::Borderless
    );

    let _ = rig.press("F11", egui::Key::F11, false);
    assert_eq!(rig.core.display_plan().mode, DisplayMode::Windowed);
    assert_eq!(settings_on_file(&path).display.mode, DisplayMode::Windowed);
    assert_eq!(
        display_events(&log),
        vec![
            (
                DisplayModeName::Borderless,
                1920,
                1080,
                DisplayOutcome::Applied
            ),
            (
                DisplayModeName::Windowed,
                1280,
                720,
                DisplayOutcome::Applied
            ),
        ]
    );
    remove_folder_of(&path);
}

#[test]
fn toggle_fullscreen_leaves_exclusive_for_windowed() {
    let (mut rig, _log, path) = rig_with_settings_file("toggle-exclusive");
    rig.core.set_monitors(one_monitor(), true);
    rig.core.settings.display.mode = DisplayMode::Exclusive;
    assert_eq!(rig.core.start_display().mode, DisplayMode::Exclusive);
    let _ = rig.press("F11", egui::Key::F11, false);
    assert_eq!(rig.core.display_plan().mode, DisplayMode::Windowed);
    assert_eq!(settings_on_file(&path).display.mode, DisplayMode::Windowed);
    remove_folder_of(&path);
}

#[test]
fn toggle_fullscreen_works_while_a_menu_is_open() {
    let (mut rig, _log) = recording_rig();
    rig.core.set_monitors(one_monitor(), true);
    rig.start_match_against_the_ai();
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Resume");
    assert!(rig.core.gate().menu_open);
    assert_eq!(
        rig.press("F11", egui::Key::F11, false),
        KeyRoute::Interface(Some(Action::DisplayToggleFullscreen))
    );
    assert_eq!(rig.core.display_plan().mode, DisplayMode::Borderless);
    // The menu is still open, and the match still paused.
    assert!(rig.core.gate().menu_open);
    assert!(rig.paused());
}

#[test]
fn a_saved_exclusive_mode_starts_borderless_where_there_is_no_exclusive_mode() {
    let (mut rig, _log) = recording_rig();
    rig.core.settings.display.mode = DisplayMode::Exclusive;
    rig.core.set_monitors(one_monitor(), false);
    let plan = rig.core.start_display();
    assert_eq!(plan.mode, DisplayMode::Borderless);
    // The setting itself is left as it was saved.
    assert_eq!(rig.core.settings().display.mode, DisplayMode::Exclusive);
}

#[test]
fn the_window_size_follows_the_window_in_windowed_mode_and_is_written_at_close() {
    let (mut rig, _log, path) = rig_with_settings_file("window-size");
    rig.core.set_monitors(one_monitor(), true);
    rig.window = WindowInfo {
        width: 1600.0,
        height: 900.0,
        ..WINDOW
    };
    rig.frame();
    assert_eq!(rig.core.settings().display.window_width, 1600);
    assert_eq!(rig.core.settings().display.window_height, 900);

    // A minimised window has no size to remember.
    rig.window = WindowInfo {
        width: 0.0,
        height: 0.0,
        ..WINDOW
    };
    rig.frame();
    assert_eq!(rig.core.settings().display.window_width, 1600);

    // Nor is a fullscreen window's size the windowed size.
    let _ = rig.press("F11", egui::Key::F11, false);
    rig.window = WindowInfo {
        width: 1920.0,
        height: 1080.0,
        fullscreen: true,
        ..WINDOW
    };
    rig.frames(2);
    assert_eq!(rig.core.settings().display.window_width, 1600);
    assert_eq!(rig.core.settings().display.window_height, 900);

    rig.core.closing();
    let on_file = settings_on_file(&path);
    assert_eq!(
        (on_file.display.window_width, on_file.display.window_height),
        (1600, 900)
    );
    remove_folder_of(&path);
}

// ---------------------------------------------------------------------------
// The order of a frame (section 5.4, steps 4 and 5).
// ---------------------------------------------------------------------------

#[test]
fn the_interface_is_laid_out_with_the_camera_the_world_is_drawn_with() {
    // Section 5.4: "4. Camera", then "5. Draw": `render` draws the arena
    // and `ui` draws the screen on top, so what the interface puts on the
    // arena (pack labels, battle markers) goes through the same camera.
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    let pan = KeyPress {
        key: "KeyW".to_string(),
        ctrl: false,
        alt: false,
        repeat: false,
    };
    assert_eq!(
        rig.core.key_pressed(&pan),
        KeyRoute::Interface(Some(Action::CameraPanUp))
    );
    let mut moved = 0;
    for _ in 0..10 {
        let before = rig.core.camera;
        rig.frame();
        moved += u32::from(rig.core.camera != before);
        let drawn_with = rig.core.with_world(|input| (*input.camera, input.view));
        assert_eq!(rig.core.interface_saw, Some(drawn_with));
    }
    assert!(moved >= 8, "the camera pans while the key is held");
}

#[test]
fn the_first_frame_of_a_match_is_laid_out_with_the_started_camera() {
    // Section 10.12, "When a match starts": the interface never projects
    // through the camera of an earlier match or through none.
    let (mut rig, _log) = recording_rig();
    for round in 0..2 {
        rig.activate("Play against the AI");
        rig.activate("Ready");
        rig.wait_for("Start match");
        rig.click("Start match");
        let mut first_frame = false;
        for _ in 0..4 {
            rig.frame();
            if rig.place() == "build" {
                first_frame = true;
                break;
            }
        }
        assert!(first_frame, "the match starts");
        // The frame that reached Build shows it: the update comes before
        // the interface.
        assert_eq!(rig.world(), "planning");
        let Place::Match(in_match) = &rig.core.session.view().place else {
            panic!("not in a match");
        };
        let scene = camera_scene(in_match.state.layout, in_match.local_slot).expect("a scene");
        let (camera, view) = rig.core.interface_saw.expect("the interface ran");
        assert!(view.width > 0.0 && view.height > 0.0);
        assert_eq!(camera, Camera::start(&scene, view));
        assert_eq!(
            rig.core.with_world(|input| (*input.camera, input.view)),
            (camera, view)
        );

        if round == 0 {
            // Move the camera, so that the second match would show a camera
            // that was left over.
            rig.core
                .cursor_moved(Some(camera::ScreenPoint { x: 400.0, y: 300.0 }));
            rig.core.wheel(3.0, false);
            rig.frames(30);
            assert_ne!(rig.core.camera, camera);
            let _ = rig.press("Escape", egui::Key::Escape, false);
            rig.activate("Leave match");
            rig.wait_for("Cancel");
            rig.activate("Leave match");
            assert_eq!(rig.place(), "menu");
        }
    }
}

#[test]
fn a_tap_of_a_zoom_key_between_two_frames_zooms_one_step() {
    // Section 10.12: "A zoom key steps at once when pressed."
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    let started = rig.core.camera.view_height.target;
    let zoom = KeyPress {
        key: "Equal".to_string(),
        ctrl: false,
        alt: false,
        repeat: false,
    };
    assert_eq!(
        rig.core.key_pressed(&zoom),
        KeyRoute::Interface(Some(Action::CameraZoomIn))
    );
    assert!(rig.core.key_released("Equal"));
    rig.frame();
    assert_eq!(rig.core.camera.view_height.target, started * (4.0 / 5.0));
    rig.frames(30);
    assert_eq!(rig.core.camera.view_height.target, started * (4.0 / 5.0));
}

// ---------------------------------------------------------------------------
// Monitors that come and go (section 10.9).
// ---------------------------------------------------------------------------

fn desk_and_side() -> Vec<MonitorInfo> {
    let side = MonitorInfo {
        name: "Side".to_string(),
        primary: false,
        width: 2560,
        height: 1440,
        ..one_monitor().remove(0)
    };
    // The side monitor is listed first.
    vec![side, one_monitor().remove(0)]
}

#[test]
fn a_fullscreen_window_whose_monitor_is_gone_moves_to_the_primary_monitor() {
    // Section 10.9: "If the saved monitor is gone, the primary monitor is
    // used."
    let (mut rig, log, path) = rig_with_settings_file("monitor-gone");
    rig.core.set_monitors(desk_and_side(), true);
    let mut staged = rig.core.settings().clone();
    staged.display.mode = DisplayMode::Borderless;
    staged.display.monitor = "Side".to_string();
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    rig.core.request(AppRequest::KeepDisplay);
    assert_eq!(rig.core.display_plan().monitor, Some(0));
    let _ = rig.core.take_effects();

    // The same monitors in another order: nothing moves, and the plan
    // names the monitor where it now is in the list.
    let mut swapped = desk_and_side();
    swapped.reverse();
    rig.core.set_monitors(swapped, true);
    assert_eq!(rig.core.take_effects(), vec![]);
    assert_eq!(rig.core.display_plan().monitor, Some(1));
    assert_eq!(
        rig.core.display_plan().size(&rig.core.monitors),
        (2560, 1440)
    );

    // The side monitor is unplugged.
    rig.core.set_monitors(one_monitor(), true);
    let plan = rig.core.display_plan();
    assert_eq!(plan.mode, DisplayMode::Borderless);
    assert_eq!(plan.monitor, Some(0));
    assert_eq!(
        rig.core.take_effects(),
        vec![Effect::SetDisplay {
            plan,
            centre: false
        }]
    );
    assert_eq!(
        display_events(&log).last(),
        Some(&(
            DisplayModeName::Borderless,
            1920,
            1080,
            DisplayOutcome::Applied
        ))
    );
    // The setting is kept: the window goes back when the monitor is there
    // at a later start.
    assert_eq!(rig.core.settings().display.monitor, "Side");
    remove_folder_of(&path);
}

#[test]
fn a_window_in_windowed_mode_is_left_where_the_system_put_it() {
    let (mut rig, _log, path) = rig_with_settings_file("monitor-gone-windowed");
    rig.core.set_monitors(desk_and_side(), true);
    let mut staged = rig.core.settings().clone();
    staged.display.monitor = "Side".to_string();
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    rig.core.request(AppRequest::KeepDisplay);
    let _ = rig.core.take_effects();
    rig.core.set_monitors(one_monitor(), true);
    assert_eq!(rig.core.take_effects(), vec![]);
    assert_eq!(rig.core.display_plan().monitor, Some(0));
    remove_folder_of(&path);
}

#[test]
fn the_monitors_read_at_start_move_nothing() {
    let mut settings = Settings::default();
    settings.display.mode = DisplayMode::Borderless;
    let mut rig = Rig::with(Arc::new(NoLog), None, settings, false);
    rig.core.set_monitors(one_monitor(), true);
    assert_eq!(rig.core.take_effects(), vec![]);
    let plan = rig.core.start_display();
    assert_eq!(plan.monitor, Some(0));
}

// ---------------------------------------------------------------------------
// The debug tools' change of the bindings at start (section 12.10, Q75).
// ---------------------------------------------------------------------------

#[test]
fn a_debug_key_emptied_at_start_is_not_written_until_the_player_applies_settings() {
    // The settings file does not hold whether the debug tools are on, so
    // what a start with them changes in the bindings stays out of it.
    let folder = temp_folder("core-debug-keys");
    let path = folder.join("settings.toml");
    let chord = |key: &str| settings::KeyChord {
        key: key.to_string(),
        ctrl: false,
        alt: false,
    };
    let mut on_file = player_one();
    on_file
        .controls
        .bindings
        .set(Action::CameraRecentre, 1, Some(chord("F3")), false)
        .expect("F3 is free while the debug tools are off");
    settings::file::save(&on_file, &path).expect("a settings file");

    let start = crate::startup::load_settings(Some(&path), true, &mut Seeded::new(7));
    assert_ne!(start.settings.controls.bindings, on_file.controls.bindings);
    let config = CoreConfig {
        debug_tools: true,
        file_bindings: start.file_bindings,
        settings_path: Some(path.clone()),
        ..test_config(start.settings, no_transports())
    };
    let mut core = Core::new(config, Box::new(Seeded::new(7)), Arc::new(NoLog));
    let in_effect = core.settings().controls.bindings.clone();
    assert_eq!(in_effect.of(Action::DebugOverlay)[0], None);

    // Every write of the file keeps the bindings it held: a saved name, a
    // toggled display mode, the close of the game.
    core.request(AppRequest::SaveDisplayName("Nova".to_string()));
    let written = settings_on_file(&path);
    assert_eq!(written.network.display_name, "Nova");
    assert_eq!(written.controls.bindings, on_file.controls.bindings);
    core.closing();
    assert_eq!(
        settings_on_file(&path).controls.bindings,
        on_file.controls.bindings
    );
    // In effect they stay as the start made them.
    assert_eq!(core.settings().controls.bindings, in_effect);

    // Apply: what the player applied is written.
    let mut staged = core.settings().clone();
    staged.controls.pan_speed = 150;
    core.request(AppRequest::ApplySettings(Box::new(staged)));
    let written = settings_on_file(&path);
    assert_eq!(written.controls.pan_speed, 150);
    assert_eq!(written.controls.bindings, in_effect);
    core.closing();
    assert_eq!(settings_on_file(&path).controls.bindings, in_effect);
    let _ = std::fs::remove_dir_all(&folder);
}

// ---------------------------------------------------------------------------
// Space and the arrow keys: the interface's first where a focused control
// uses them (section 12.10, Q153, Q156, Q216 and Q222; section 5.4, step 1).
// ---------------------------------------------------------------------------

/// How far the camera's target focus moves in one frame, measured while a
/// pan is held.
fn pan_step(rig: &mut Rig) -> f32 {
    let (before, ..) = rig.camera_target();
    rig.frame();
    let (after, ..) = rig.camera_target();
    (after.x - before.x).hypot(after.y - before.y)
}

/// Where `camera.recentre` puts the camera's target (section 10.12): the
/// centre of the arena and the arena fit.
fn recentre_target(rig: &Rig) -> (camera::WorldPoint, f32) {
    let Place::Match(in_match) = &rig.core.session.view().place else {
        panic!("not in a match");
    };
    let scene = camera_scene(in_match.state.layout, in_match.local_slot).expect("a scene");
    let centre = camera::WorldPoint {
        x: (scene.arena.min.x + scene.arena.max.x) / 2.0,
        y: (scene.arena.min.y + scene.arena.max.y) / 2.0,
    };
    (centre, camera::arena_fit(&scene, rig.core.shown.arena_view))
}

/// The settings of a rig with the setting "Arrow keys move packs" on.
fn arrows_move_packs_on() -> Settings {
    let mut settings = player_one();
    settings.controls.arrows_move_packs = true;
    settings
}

/// A key alone, as a binding holds it.
fn alone(key: &str) -> settings::KeyChord {
    settings::KeyChord {
        key: key.to_string(),
        ctrl: false,
        alt: false,
    }
}

/// From Build 1 onto the Result screen of round 1, with focus on Continue
/// and the camera away from where a recentre puts it.
fn onto_the_result_screen(rig: &mut Rig) {
    rig.start_match_against_the_ai();
    rig.play_round();
    rig.frames(2);
    assert_eq!(rig.focused.as_deref(), Some("Continue"));
    assert_eq!(rig.input_state(), InputState::Result);
    let (focus, height, _) = rig.camera_target();
    assert_ne!(
        (focus, height),
        recentre_target(rig),
        "a recentre would show"
    );
}

/// The camera's target focus and view height.
fn camera_heading(rig: &Rig) -> (camera::WorldPoint, f32) {
    let (focus, height, _) = rig.camera_target();
    (focus, height)
}

/// The local player's choice of battle speed.
fn own_speed(rig: &Rig) -> protocol::message::BattleSpeed {
    let Place::Match(in_match) = &rig.core.session.view().place else {
        panic!("not in a match");
    };
    in_match
        .players
        .iter()
        .find(|player| player.slot == in_match.local_slot)
        .expect("the local player")
        .speed
}

#[test]
fn the_build_screen_opens_with_focus_on_the_field() {
    // Section 10.1 (W2): "the Build screen opens with focus on the field
    // (section 10.5; Q216)", in every round.
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    assert_eq!(rig.focused.as_deref(), Some("Field"));
    rig.play_round();
    rig.frames(2);
    let _ = rig.press("Enter", egui::Key::Enter, false);
    rig.frames(4);
    assert_eq!(rig.place(), "build");
    assert_eq!(rig.focused.as_deref(), Some("Field"));
}

#[test]
fn space_on_the_result_screen_recentres_and_does_not_continue() {
    // Section 12.10 (Q216): "On the Build, Battle and Result screens Space
    // activates nothing: it never presses, toggles or steps the focused
    // control there, and its binding fires whatever has focus, so with the
    // default keys Space always recentres the camera there; Enter still
    // activates". The Result screen "opens with focus on Continue".
    let (mut rig, _log) = recording_rig();
    onto_the_result_screen(&mut rig);

    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert_eq!(rig.place(), "result", "Space did not press Continue");
    assert_eq!(camera_heading(&rig), recentre_target(&rig), "it recentred");

    let _ = rig.press("Enter", egui::Key::Enter, false);
    rig.frames(4);
    assert_eq!(rig.place(), "build", "Enter pressed Continue");
}

#[test]
fn space_presses_continue_and_does_not_recentre_with_arrow_keys_move_packs_on() {
    // Section 12.10: "With the setting "Arrow keys move packs" on (section
    // 12.11), Space activates on those three screens too, as everywhere
    // else": it "presses a focused button ... and its binding fires only
    // while no such control has focus (Q156)".
    let mut rig = Rig::with(Arc::new(NoLog), None, arrows_move_packs_on(), false);
    onto_the_result_screen(&mut rig);
    let before = rig.camera_target();

    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert_eq!(rig.place(), "build", "Space pressed Continue");
    assert_eq!(rig.camera_target(), before, "and did not recentre");
}

#[test]
fn space_on_a_focused_shop_item_recentres_and_buys_nothing() {
    // Section 10.5: "Space activates nothing on this screen, outside a
    // menu or dialog open over it, while the setting "Arrow keys move
    // packs" is off: its binding fires wherever focus is, so by default it
    // recentres the camera". "Enter activates the focused control, such as
    // a shop item".
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    rig.tab_to("Chaff");
    assert_eq!(rig.draft_packs(), Vec::new());
    assert_ne!(camera_heading(&rig), recentre_target(&rig));

    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert_eq!(rig.draft_packs(), Vec::new(), "Space bought nothing");
    assert_eq!(camera_heading(&rig), recentre_target(&rig), "it recentred");
    assert_eq!(rig.focused.as_deref(), Some("Chaff"));

    let _ = rig.press("Enter", egui::Key::Enter, false);
    rig.frames(4);
    assert_eq!(rig.draft_packs().len(), 1, "Enter bought the pack");
}

#[test]
fn space_buys_from_the_focused_shop_and_does_not_recentre_with_arrow_keys_move_packs_on() {
    // Section 10.5: "with the setting on, Space activates the focused
    // control as Enter does and recentres only while no control it
    // activates has focus".
    let mut rig = Rig::with(Arc::new(NoLog), None, arrows_move_packs_on(), false);
    rig.start_match_against_the_ai();
    rig.tab_to("Chaff");
    let before = rig.camera_target();
    assert_ne!(camera_heading(&rig), recentre_target(&rig));

    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert_eq!(rig.draft_packs().len(), 1, "Space bought the pack");
    assert_eq!(rig.camera_target(), before, "and did not recentre");

    // The field does not use Space: from it Space recentres.
    rig.tab_to("Field");
    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert_eq!(rig.draft_packs().len(), 1);
    assert_eq!(camera_heading(&rig), recentre_target(&rig));
}

#[test]
fn space_on_a_focused_speed_button_recentres_and_does_not_press_it() {
    // Section 10.6, "Controls": "the speed buttons ..., a focused button
    // pressed with Enter; Space recentres the camera also while a button
    // has focus, unless the setting "Arrow keys move packs" is on".
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    // A pack of the player's own, so that the battle lasts.
    rig.tab_to("Chaff");
    let _ = rig.press("Enter", egui::Key::Enter, false);
    assert_eq!(rig.draft_packs().len(), 1);
    assert_eq!(
        rig.press("Enter", egui::Key::Enter, true),
        KeyRoute::Before(Action::BuildLockIn)
    );
    rig.frames(4);
    assert_eq!(rig.place(), "battle");
    use protocol::message::BattleSpeed;
    assert_eq!(own_speed(&rig), BattleSpeed::X1);

    // The speed buttons are one stop, on the player's choice; Right steps
    // to 2x.
    rig.tab_to("1x");
    let _ = rig.press("ArrowRight", egui::Key::ArrowRight, false);
    assert_eq!(rig.focused.as_deref(), Some("2x"));
    assert_ne!(camera_heading(&rig), recentre_target(&rig));

    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert_eq!(rig.place(), "battle");
    assert_eq!(own_speed(&rig), BattleSpeed::X1, "Space pressed nothing");
    assert_eq!(camera_heading(&rig), recentre_target(&rig), "it recentred");

    let _ = rig.press("Enter", egui::Key::Enter, false);
    rig.frames(4);
    assert_eq!(own_speed(&rig), BattleSpeed::X2, "Enter pressed 2x");
}

#[test]
fn space_in_the_escape_menu_over_build_presses_the_focused_button() {
    // Section 12.10: Space activates "in menus, the lobby, dialogs and on
    // every screen but Build, Battle and Result; a dialog or the escape
    // menu open over one of those three screens counts as a menu". And no
    // action fires while a menu is open (W6), so it does not recentre.
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    let before = rig.camera_target();
    assert_ne!(camera_heading(&rig), recentre_target(&rig));
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.frames(2);
    assert!(rig.core.gate().menu_open);
    assert_eq!(rig.focused.as_deref(), Some("Resume"));

    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(4);
    assert!(!rig.core.gate().menu_open, "Space pressed Resume");
    assert_eq!(rig.place(), "build");
    assert_eq!(rig.camera_target(), before, "and did not recentre");
}

#[test]
fn space_bound_to_another_action_fires_it_on_build_whatever_has_focus() {
    // Section 12.10 (Q216): "The rule belongs to the key Space, not to the
    // action: `camera.recentre` stays rebindable, and whatever action
    // Space is bound to fires on those screens."
    let mut settings = player_one();
    let bindings = &mut settings.controls.bindings;
    bindings
        .set(Action::CameraRecentre, 0, None, false)
        .expect("a slot can be emptied");
    bindings
        .set(Action::BuildToggleGrid, 1, Some(alone("Space")), false)
        .expect("Space is accepted alone");
    let mut rig = Rig::with(Arc::new(NoLog), None, settings, false);
    rig.start_match_against_the_ai();
    rig.tab_to("Chaff");
    let before = rig.camera_target();
    assert!(!rig.core.shown.world.grid);

    assert_eq!(
        rig.press("Space", egui::Key::Space, false),
        KeyRoute::Interface(Some(Action::BuildToggleGrid))
    );
    rig.frames(4);
    assert!(rig.core.shown.world.grid, "Space toggled the grid");
    assert_eq!(rig.draft_packs(), Vec::new(), "and bought nothing");
    assert_eq!(rig.camera_target(), before, "and did not recentre");
}

#[test]
fn space_on_the_field_recentres_the_camera_once() {
    // Section 12.10 (Q156, Q216): the field of the Build screen has focus
    // as the screen opens, and does not use Space. Section 10.12:
    // "`camera.recentre` shows the whole field: focus = the centre of the
    // arena, view height = the arena fit, rotation unchanged."
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    assert_eq!(rig.focused.as_deref(), Some("Field"));
    let (start_focus, start_height, start_rotation) = rig.camera_target();

    assert_eq!(
        rig.press("Space", egui::Key::Space, false),
        KeyRoute::Interface(Some(Action::CameraRecentre))
    );
    let Place::Match(in_match) = &rig.core.session.view().place else {
        panic!("not in a match");
    };
    let scene = camera_scene(in_match.state.layout, in_match.local_slot).expect("a scene");
    let centre = camera::WorldPoint {
        x: (scene.arena.min.x + scene.arena.max.x) / 2.0,
        y: (scene.arena.min.y + scene.arena.max.y) / 2.0,
    };
    let fit = camera::arena_fit(&scene, rig.core.shown.arena_view);
    assert_ne!((start_focus, start_height), (centre, fit));
    assert_eq!(rig.camera_target(), (centre, fit, start_rotation));
    assert_eq!(rig.draft_packs(), Vec::new(), "Space bought nothing");

    // Once: the camera, moved away, is not brought back.
    let _ = rig.hold("KeyW", egui::Key::W);
    rig.frames(10);
    rig.release("KeyW", egui::Key::W);
    rig.frames(2);
    let moved = rig.camera_target();
    assert_ne!(moved.0, centre);
    rig.frames(10);
    assert_eq!(rig.camera_target(), moved);
}

#[test]
fn an_arrow_key_the_focused_shop_uses_does_not_pan() {
    // Section 12.10: "in Build, Battle and Result they pan the camera
    // unless the focused control is a group that uses them (such as the
    // shop or the chat panel's list)". Section 10.5: "While focus is on a
    // control outside the field that uses the arrow keys, such as the
    // shop, they belong to that control".
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    rig.tab_to("Chaff");
    let before = rig.camera_target();

    assert_eq!(
        rig.hold("ArrowDown", egui::Key::ArrowDown),
        KeyRoute::Interface(Some(Action::CameraPanDown))
    );
    rig.frames(10);
    assert_ne!(
        rig.focused.as_deref(),
        Some("Chaff"),
        "the shop moved to its next item"
    );
    assert_eq!(rig.camera_target(), before, "and the camera did not pan");
    rig.release("ArrowDown", egui::Key::ArrowDown);
    rig.frames(3);
    assert_eq!(rig.camera_target(), before);

    // The same key from the field, which does not use it, pans.
    rig.tab_to("Field");
    let _ = rig.hold("ArrowDown", egui::Key::ArrowDown);
    rig.frames(10);
    assert_ne!(rig.camera_target(), before);
}

#[test]
fn the_arrow_keys_pan_from_the_field_only_through_their_bindings() {
    // Section 10.5 (Q222): "The field does not use the arrow keys itself:
    // while it has focus the camera pans only through the bindings of the
    // pan actions, whose second slots hold the arrow keys by default, so a
    // player who rebinds or clears the arrow keys pans with the keys they
    // chose". Section 12.10: "there they act only through their bindings".
    let on_the_field = |settings: Settings, key: &str, egui_key: egui::Key| {
        let mut rig = Rig::with(Arc::new(NoLog), None, settings, false);
        rig.start_match_against_the_ai();
        assert_eq!(rig.focused.as_deref(), Some("Field"));
        let _ = rig.hold(key, egui_key);
        rig.frames(5);
        let step = pan_step(&mut rig);
        (step, rig.core.shown.world.grid)
    };
    let settings = player_one();

    // By default W and the Up arrow are both keys of `camera.pan_up`: one
    // speed, whichever is held.
    let (by_w, _) = on_the_field(settings.clone(), "KeyW", egui::Key::W);
    assert!(by_w > 0.0);
    let (by_arrow, _) = on_the_field(settings.clone(), "ArrowUp", egui::Key::ArrowUp);
    assert!(
        (by_arrow - by_w).abs() < by_w * 1e-4,
        "{by_arrow} and {by_w}"
    );

    // The Up arrow cleared from its slot: it pans no more.
    let mut cleared = settings.clone();
    cleared
        .controls
        .bindings
        .set(Action::CameraPanUp, 1, None, false)
        .expect("a slot can be emptied");
    let (by_cleared, _) = on_the_field(cleared.clone(), "ArrowUp", egui::Key::ArrowUp);
    assert_eq!(by_cleared, 0.0, "a cleared arrow key does not pan");

    // The slot rebound to I: I pans, at the same speed, and the Up arrow
    // does not.
    let mut rebound = cleared.clone();
    rebound
        .controls
        .bindings
        .set(Action::CameraPanUp, 1, Some(alone("KeyI")), false)
        .expect("I is free");
    let (by_i, _) = on_the_field(rebound.clone(), "KeyI", egui::Key::I);
    assert!((by_i - by_w).abs() < by_w * 1e-4, "{by_i} and {by_w}");
    let (by_old_arrow, _) = on_the_field(rebound, "ArrowUp", egui::Key::ArrowUp);
    assert_eq!(by_old_arrow, 0.0);

    // The Up arrow bound to another action: from the field it does that,
    // and does not pan.
    let mut other = cleared;
    other
        .controls
        .bindings
        .set(Action::BuildToggleGrid, 1, Some(alone("ArrowUp")), false)
        .expect("the Up arrow is free");
    let (by_other, grid) = on_the_field(other, "ArrowUp", egui::Key::ArrowUp);
    assert_eq!(by_other, 0.0);
    assert!(grid, "the Up arrow toggled the grid");
}

#[test]
fn arrow_keys_that_move_packs_do_so_whatever_they_are_bound_to() {
    // Section 12.10 (Q148, Q222): "With the setting "Arrow keys move
    // packs" on (section 12.11), the arrow keys in the field of the Build
    // screen move the selected packs by 10 instead, whatever they are
    // bound to, and act through their bindings while no selected pack can
    // be moved". Here the Left arrow is bound to `build.toggle_grid`.
    let mut settings = arrows_move_packs_on();
    let bindings = &mut settings.controls.bindings;
    bindings
        .set(Action::CameraPanLeft, 1, None, false)
        .expect("a slot can be emptied");
    bindings
        .set(Action::BuildToggleGrid, 1, Some(alone("ArrowLeft")), false)
        .expect("the Left arrow is free");
    let mut rig = Rig::with(Arc::new(NoLog), None, settings, false);
    rig.start_match_against_the_ai();
    assert_eq!(rig.focused.as_deref(), Some("Field"));

    // Nothing is selected: the Left arrow acts through its binding.
    let start = rig.camera_target();
    let _ = rig.press("ArrowLeft", egui::Key::ArrowLeft, false);
    rig.frames(2);
    assert!(rig.core.shown.world.grid, "it toggled the grid");
    assert_eq!(rig.camera_target(), start, "and did not pan");

    // With a pack of this round selected it moves the pack, and its
    // binding does not fire.
    rig.tab_to("Chaff");
    let _ = rig.press("Enter", egui::Key::Enter, false);
    rig.tab_to("Field");
    let bought = rig.draft_packs();
    assert_eq!(bought.len(), 1);
    let _ = rig.press("ArrowLeft", egui::Key::ArrowLeft, false);
    rig.frames(3);
    let moved = rig.draft_packs();
    assert_ne!(moved[0].centre, bought[0].centre, "the pack moved");
    assert!(rig.core.shown.world.grid, "the grid was not toggled again");
    assert_eq!(rig.camera_target(), start);
}

#[test]
fn arrow_keys_that_move_packs_do_not_pan_the_camera() {
    // Section 12.10 (Q148): "With the setting "Arrow keys move packs" on
    // (section 12.11), the arrow keys in the field of the Build screen
    // move the selected packs by 10 instead, whatever they are bound to,
    // and pan the camera through their bindings while no selected pack can
    // be moved".
    let mut settings = player_one();
    settings.controls.arrows_move_packs = true;
    let mut rig = Rig::with(Arc::new(NoLog), None, settings, false);
    rig.start_match_against_the_ai();

    // Nothing is selected yet: from the field, where the screen opens,
    // the arrow keys pan through their bindings.
    assert_eq!(rig.focused.as_deref(), Some("Field"));
    let start = rig.camera_target();
    let _ = rig.hold("ArrowLeft", egui::Key::ArrowLeft);
    rig.frames(5);
    rig.release("ArrowLeft", egui::Key::ArrowLeft);
    rig.frames(2);
    let before = rig.camera_target();
    assert_ne!(before, start);

    // Buy a pack, which drops into the zone selected, and go back to the
    // field: now the arrow keys are the pack's.
    rig.tab_to("Chaff");
    let _ = rig.press("Space", egui::Key::Space, false);
    rig.tab_to("Field");
    let bought = rig.draft_packs();
    assert_eq!(bought.len(), 1);
    assert_eq!(rig.camera_target(), before);

    let _ = rig.hold("ArrowLeft", egui::Key::ArrowLeft);
    rig.frames(10);
    rig.release("ArrowLeft", egui::Key::ArrowLeft);
    rig.frames(3);
    let moved = rig.draft_packs();
    assert_eq!(moved.len(), 1);
    assert_ne!(moved[0].centre, bought[0].centre, "the pack moved");
    assert_eq!(rig.camera_target(), before, "and the camera did not pan");
}

mod buttons;
mod feedback;
mod online;
mod replays;
mod share;
mod share_online;
mod tools;
mod tutorial;

#[test]
fn a123_the_wheel_over_the_pack_panel_does_not_zoom() {
    // Section 10.12, "Whose the mouse is" (A123): the info box
    // of the Build screen covers part of the arena view; there the wheel
    // scrolls the panel and the camera does not zoom, nor does the right
    // button drag it. Over open arena both still work.
    let (mut rig, _log) = recording_rig();
    rig.start_match_against_the_ai();
    let chaff = rig
        .labels()
        .into_iter()
        .find(|label| label.starts_with("Chaff"))
        .map(str::to_string)
        .expect("the shop offers Chaff");
    rig.activate(&chaff);
    rig.frames(2);
    let cover = *rig
        .core
        .shown
        .arena_covers
        .first()
        .expect("the panel shows");
    let view = rig.core.shown.arena_view;
    let started = rig.core.camera.view_height.target;
    let on_panel = camera::ScreenPoint {
        x: cover.x + cover.width / 2.0,
        y: cover.y + cover.height / 2.0,
    };
    rig.core.cursor_moved(Some(on_panel));
    rig.core.wheel(3.0, false);
    rig.core.right_button(true, false);
    rig.frames(5);
    assert_eq!(rig.core.camera.view_height.target, started);
    rig.core.right_button(false, false);

    let open = camera::ScreenPoint {
        x: view.x + 20.0,
        y: view.y + view.height / 2.0,
    };
    assert!(open.x < cover.x);
    rig.core.cursor_moved(Some(open));
    rig.core.wheel(1.0, false);
    rig.frame();
    assert!(rig.core.camera.view_height.target < started);
    let focus = rig.core.camera.focus.target;
    rig.core.right_button(true, false);
    rig.frame();
    rig.core.cursor_moved(Some(camera::ScreenPoint {
        x: open.x + 40.0,
        y: open.y,
    }));
    rig.frame();
    rig.core.right_button(false, false);
    assert_ne!(rig.core.camera.focus.target, focus);
}
