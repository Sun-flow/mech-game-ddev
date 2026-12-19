//! SPECS.md sections 9.3, 13.3 and 13.7 through the whole frame: the
//! replay, the bench scene, the sandbox and the fault injection.

use std::sync::Arc;

use egui_winit::egui;
use protocol::EventKind;
use protocol::message::AiBuilder;
use protocol::{MatchFile, StateDigest};
use session::view::{PhaseView, Place, PlayMode};
use session::{Session, SessionConfig};
use settings::{DisplayMode, Settings};
use sim::{TechLevels, UnitKind, WallLayoutId};
use ui::debug::{DebugRequest, SandboxRequest, SandboxSetup, SandboxSide};
use ui::frame::AppRequest;

use super::{
    Effect, Rig, recording_rig, remove_folder_of, rig_with_settings_file, settings_on_file,
};
use crate::core::{Core, CoreConfig};
use crate::logsink::test_support::Recording;
use crate::random::test_support::Seeded;
use crate::tools::current_view;
use crate::transport::test_support::no_transports;

/// A second of real time: a frame that runs the most ticks a frame runs.
pub(super) const LONG_FRAME_US: u64 = 1_000_000;

impl Rig {
    /// The place on screen, from the view shown: a tool's or the session's.
    fn shown(&self) -> (&'static str, Option<PlayMode>) {
        let view = current_view(&self.core.tools, &self.core.session);
        match &view.place {
            Place::Menu => ("menu", None),
            Place::Lobby(_) => ("lobby", None),
            Place::Match(in_match) => (
                match &in_match.phase {
                    PhaseView::Ban(_) => "ban",
                    PhaseView::Build(_) => "build",
                    PhaseView::Battle(_) => "battle",
                    PhaseView::Result(_) => "result",
                    PhaseView::GameOver(_) => "game over",
                },
                Some(in_match.mode),
            ),
        }
    }

    /// The tick of the battle on screen.
    fn tick_shown(&self) -> Option<u32> {
        let view = current_view(&self.core.tools, &self.core.session);
        match &view.place {
            Place::Match(in_match) => match &in_match.phase {
                PhaseView::Battle(battle) => Some(battle.battle.tick),
                _ => None,
            },
            _ => None,
        }
    }

    /// Long frames until the place on screen is no longer `place`.
    fn long_frames_while(&mut self, place: &str) {
        for _ in 0..2_000 {
            if self.shown().0 != place {
                return;
            }
            self.frame_after(LONG_FRAME_US);
        }
        panic!("still on {place}");
    }
}

/// A rig like `Rig::with`, with the debug tools on and `--debug-corrupt`.
fn rig_with_fault(log: Arc<Recording>, corrupt_tick: Option<u32>) -> Rig {
    let mut settings = Settings::default();
    settings.network.display_name = "Player 1".to_string();
    let config = CoreConfig {
        game_version: env!("CARGO_PKG_VERSION").to_string(),
        debug_tools: true,
        corrupt_tick,
        settings,
        file_bindings: None,
        settings_path: None,
        log_dir_custom: false,
        transports: no_transports(),
        unclean_exit: None,
        running_marker: false,
    };
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut rig = Rig {
        core: Core::new(config, Box::new(Seeded::new(7)), log),
        ctx,
        now_us: 5_000_000,
        events: Vec::new(),
        controls: Vec::new(),
        focused: None,
        texts: Vec::new(),
        window: super::WINDOW,
    };
    rig.frames(2);
    rig
}

/// A one-round match between two AI players, as `mech-harness play` plays
/// one, of this game's version in the tests.
pub(super) fn one_round_file() -> MatchFile {
    let config = SessionConfig {
        game_version: env!("CARGO_PKG_VERSION").to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(Seeded::new(21)));
    session
        .start_ai_only_match([AiBuilder::Random, AiBuilder::Random])
        .expect("at the main menu");
    let mut now_ms = 0;
    for _ in 0..100_000 {
        let output = session.update(now_ms, Vec::new());
        now_ms += 1_000;
        if let Some(file) = output.match_files.into_iter().next() {
            assert_eq!(file.rounds.len(), 1);
            return file;
        }
    }
    panic!("no match file");
}

/// Section 13.3: `--replay FILE` shows the battles on the Battle screen, the
/// Result screen after each with Continue, and Game over with Main menu,
/// which leads to the main menu.
#[test]
fn section_13_3_a_replay_through_the_frame_from_battle_to_the_main_menu() {
    let (mut rig, log) = recording_rig();
    rig.core.start_replay(Some(one_round_file()));
    rig.frame();
    assert_eq!(rig.shown(), ("battle", Some(PlayMode::Replay)));
    // The camera starts for the replay, in the view of slot 0.
    rig.frames(2);
    assert!(rig.core.camera_of.is_some());
    assert_eq!(rig.core.session.view().place, Place::Menu);

    rig.long_frames_while("battle");
    assert_eq!(rig.shown().0, "result");
    rig.activate("Continue");
    assert_eq!(rig.shown().0, "game over");
    rig.wait_for("Main menu");
    assert!(
        rig.control("Rematch").is_none(),
        "Main menu is the only button"
    );
    rig.activate("Main menu");
    assert_eq!(rig.shown(), ("menu", None));
    assert_eq!(rig.core.camera_of, None);
    // A replay plays no match of the session: nothing is logged for it.
    assert!(
        log.events()
            .iter()
            .all(|event| event.kind.name() != "match_started")
    );
}

/// Section 13.3: the escape menu pauses the replay, offers "Leave replay"
/// and no Surrender, and Leave replay goes back to the main menu.
#[test]
fn section_13_3_the_escape_menu_pauses_a_replay_and_leaves_it() {
    let (mut rig, _log) = recording_rig();
    rig.core.start_replay(Some(one_round_file()));
    rig.frames(3);
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Resume");
    let paused_at = rig.tick_shown();
    rig.frame_after(LONG_FRAME_US);
    rig.frame_after(LONG_FRAME_US);
    assert_eq!(rig.tick_shown(), paused_at, "paused while the menu is open");
    assert!(
        rig.control("Surrender").is_none(),
        "no Surrender in a replay"
    );
    rig.activate("Leave replay");
    assert_eq!(rig.shown(), ("menu", None), "at once, with no question");
}

/// Section 13.3: "A file that cannot be read, or whose game_version is not
/// this game's, leads to the main menu with "That match file could not be
/// read.""
#[test]
fn section_13_3_an_unreadable_match_file_leads_to_the_main_menu_with_its_sentence() {
    let (mut rig, _log) = recording_rig();
    rig.core.start_replay(None);
    rig.frames(3);
    assert_eq!(rig.shown(), ("menu", None));
    assert!(rig.core.match_file_unreadable);
    assert!(
        rig.shows("That match file could not be read."),
        "{:?}",
        rig.texts
    );
}

/// Section 13.3: a file that decodes but cannot be replayed to the end (its
/// rounds out of order): the game "shows the battles it can replay, then
/// returns to the main menu with "That match file could not be read.""
/// (Q225).
#[test]
fn section_13_3_a_file_that_breaks_later_is_shown_up_to_the_break() {
    let (mut rig, _log) = recording_rig();
    let mut file = one_round_file();
    let mut out_of_order = file.rounds[0].clone();
    out_of_order.round = 3;
    file.rounds.push(out_of_order);
    rig.core.start_replay(Some(file));
    rig.frame();
    assert_eq!(rig.shown(), ("battle", Some(PlayMode::Replay)));
    assert!(!rig.core.match_file_unreadable);
    rig.long_frames_while("battle");
    assert_eq!(rig.shown().0, "result", "round 1 is shown whole");
    rig.activate("Continue");
    rig.frames(3);
    assert_eq!(rig.shown(), ("menu", None));
    assert!(rig.core.match_file_unreadable);
    assert!(
        rig.shows("That match file could not be read."),
        "{:?}",
        rig.texts
    );
}

/// The tick-0 digest of the first battle the log saw.
fn first_battle_digest(log: &Recording) -> StateDigest {
    log.events()
        .into_iter()
        .find_map(|event| match event.kind {
            EventKind::BattleStarted { digest, .. } => Some(digest),
            _ => None,
        })
        .expect("a battle_started event")
}

/// Section 13.7: `--debug-corrupt TICK` reaches every battle on this
/// client: the session's (and through it the mismatch report's re-run,
/// whose request carries the tick), a replay's and the sandbox's.
#[test]
fn section_13_7_the_fault_injection_reaches_every_battle_on_this_client() {
    let digest_with = |corrupt_tick| {
        let log = Arc::new(Recording::default());
        let mut rig = rig_with_fault(log.clone(), corrupt_tick);
        rig.start_match_against_the_ai();
        rig.play_round();
        first_battle_digest(&log)
    };
    assert_ne!(
        digest_with(Some(0)),
        digest_with(None),
        "the session's battle"
    );

    let replay_digest = |corrupt_tick| {
        let mut rig = rig_with_fault(Arc::new(Recording::default()), corrupt_tick);
        rig.core.start_replay(Some(one_round_file()));
        rig.frame();
        let view = current_view(&rig.core.tools, &rig.core.session);
        match &view.place {
            Place::Match(in_match) => in_match.last_digest,
            _ => None,
        }
    };
    assert_ne!(
        replay_digest(Some(0)),
        replay_digest(None),
        "a replay's battle"
    );

    let sandbox_digest = |corrupt_tick| {
        let mut rig = rig_with_fault(Arc::new(Recording::default()), corrupt_tick);
        rig.core.request(AppRequest::Debug(DebugRequest::Sandbox(
            SandboxRequest::Run(Box::new(small_setup())),
        )));
        let view = current_view(&rig.core.tools, &rig.core.session);
        match &view.place {
            Place::Match(in_match) => in_match.last_digest,
            _ => None,
        }
    };
    assert_ne!(
        sandbox_digest(Some(0)),
        sandbox_digest(None),
        "the sandbox's battle"
    );
}

fn small_setup() -> SandboxSetup {
    let mut sides = [SandboxSide {
        packs: [0; UnitKind::COUNT],
        techs: [TechLevels::NONE; UnitKind::COUNT],
    }; 2];
    sides[0].packs[UnitKind::Striker as usize] = 2;
    sides[1].packs[UnitKind::Sentinel as usize] = 2;
    SandboxSetup {
        sides,
        seed: 3,
        wall_layout: WallLayoutId::NONE,
    }
}

/// Section 13.7: the sandbox's battle is shown on the Battle screen's view
/// with `PlayMode::Sandbox`, runs, steps, pauses, and Back returns to the
/// session's view.
#[test]
fn section_13_7_the_sandbox_battle_runs_through_the_frame() {
    let mut rig = rig_with_fault(Arc::new(Recording::default()), None);
    let sandbox = |request| AppRequest::Debug(DebugRequest::Sandbox(request));
    rig.core
        .request(sandbox(SandboxRequest::Run(Box::new(small_setup()))));
    rig.frame();
    assert_eq!(rig.shown(), ("battle", Some(PlayMode::Sandbox)));
    rig.frames(30);
    let running = rig.tick_shown().expect("a battle");
    assert!(running > 0);

    rig.core.request(sandbox(SandboxRequest::Step));
    rig.frame_after(LONG_FRAME_US);
    assert_eq!(
        rig.tick_shown(),
        Some(running + 1),
        "Step pauses and runs one"
    );
    rig.core.request(sandbox(SandboxRequest::SetSpeed(
        ui::debug::SandboxSpeed::X16,
    )));
    rig.core.request(sandbox(SandboxRequest::Pause));
    rig.frame_after(LONG_FRAME_US);
    assert_eq!(rig.tick_shown(), Some(running + 1 + 32), "16x, 32 a frame");

    rig.core.request(sandbox(SandboxRequest::Back));
    rig.frame();
    assert_eq!(rig.shown(), ("menu", None));
}

/// Section 9.3: the bench scene runs with a borderless window on the primary
/// monitor, vertical sync and the frame-rate cap off, whatever the settings
/// say, which stay as the file holds them; the whole arena is in view; after
/// 60 s the report and the exit status come back as an effect.
#[test]
fn section_9_3_the_bench_scene_through_the_frame() {
    let (mut rig, _log, path) = rig_with_settings_file("bench");
    rig.core.closing();
    let before = settings_on_file(&path);
    rig.core.start_bench(false);
    let display = &rig.core.settings().display;
    assert_eq!(display.mode, DisplayMode::Borderless);
    assert!(display.monitor.is_empty(), "the primary monitor");
    assert!(!display.vsync);
    assert_eq!(display.frame_cap, 0, "the cap off");
    assert_eq!(rig.core.start_display().mode, DisplayMode::Borderless);

    rig.frames(3);
    assert_eq!(rig.shown(), ("battle", Some(PlayMode::Sandbox)));
    let scene = crate::scene::camera_scene(sim::LayoutId::Duel, sim::Slot(0)).expect("seat 0");
    let arena = rig.core.shown.arena_view;
    let camera = rig.core.camera;
    assert_eq!(
        camera.focus.current,
        camera::WorldPoint {
            x: (scene.arena.min.x + scene.arena.max.x) / 2.0,
            y: (scene.arena.min.y + scene.arena.max.y) / 2.0,
        },
        "the whole arena in view"
    );
    assert_eq!(camera.view_height.current, camera::arena_fit(&scene, arena));
    assert_eq!(camera.rotation.current, camera::start_rotation(&scene));

    rig.core.bench_frame_presented(9_000, (1920, 1080), None);
    assert!(
        !rig.core
            .take_effects()
            .iter()
            .any(|effect| matches!(effect, Effect::BenchFinished { .. }))
    );
    rig.frame_after(61 * LONG_FRAME_US);
    rig.core.bench_frame_presented(9_000, (1920, 1080), None);
    let finished: Vec<(String, u8)> = rig
        .core
        .take_effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::BenchFinished { report, status } => Some((report, status)),
            _ => None,
        })
        .collect();
    let [(report, status)] = finished.as_slice() else {
        panic!("one report: {finished:?}");
    };
    assert!(report.starts_with("bench-scene duel-2000\nwindow 1920 x 1080 pixels\n"));
    assert_eq!(*status, 1, "fewer than 121 frames: no percentile");

    rig.core.closing();
    assert_eq!(settings_on_file(&path), before, "the file is not written");
    remove_folder_of(&path);
}

/// Section 9.3 (Q293): "outside the bench scene no frame is timed this way":
/// the stopwatch of a frame's phases starts in the bench scene only, and
/// there the frame marks the phases it runs.
#[test]
fn section_9_3_only_the_bench_scene_times_the_phases_of_a_frame() {
    let mut rig = rig_with_fault(Arc::new(Recording::default()), None);
    rig.core.bench_frame_started();
    rig.frame();
    assert!(rig.core.take_bench_watch().is_none(), "at the main menu");
    // Nothing to mark, and nothing to report.
    rig.core.bench_mark(crate::tools::Phase::Interface);
    rig.core.bench_frame_presented(9_000, (1920, 1080), None);
    assert!(rig.core.take_effects().is_empty());

    let mut rig = rig_with_fault(Arc::new(Recording::default()), None);
    rig.core.start_bench(false);
    rig.frame();
    assert!(
        rig.core.take_bench_watch().is_none(),
        "no watch until a frame starts one"
    );
    rig.core.bench_frame_started();
    rig.frame_after(LONG_FRAME_US);
    let watch = rig.core.take_bench_watch().expect("the bench scene's");
    // The frame is over: the watch was handed on, once.
    assert!(rig.core.take_bench_watch().is_none());
    rig.core
        .bench_frame_presented(9_000, (1920, 1080), Some(watch));
}

/// Section 13.7: "In an online match only the overlay, the fault injection
/// and the verification texts work": the debug views are not drawn there.
#[test]
fn section_13_7_no_debug_view_is_drawn_in_an_online_match() {
    let state = sim::rules::new_match(sim::LayoutId::Duel, WallLayoutId::NONE);
    let choices = ui::debug::DebugViewChoices {
        distance_field: Some(sim::TeamId(1)),
        uniform_grid: true,
        unit_ids: true,
        targets: true,
        hit_discs: true,
    };
    let view_in = |mode| session::view::View {
        place: Place::Match(session::view::MatchView {
            mode,
            match_id: protocol::MatchId([1; 16]),
            local_slot: sim::Slot(0),
            players: Vec::new(),
            state: &state,
            phase: PhaseView::Ban(session::view::BanView {
                timer_left_ms: Some(0),
                picks: &[],
                stage: session::view::BanStage::Choosing,
            }),
            escape: session::view::EscapeOptions {
                surrender: Ok(()),
                leaving_forfeits: true,
            },
            paused: false,
            last_digest: None,
            last_round: None,
            match_check: None,
            round_robin: None,
        }),
        online: session::view::OnlineView::default(),
    };
    let drawn = |mode| crate::scene::debug_views(&view_in(mode), choices);
    let none = crate::scene::debug_views(&view_in(PlayMode::Online), Default::default());
    assert_eq!(drawn(PlayMode::Online), none);
    for mode in [PlayMode::AgainstAi, PlayMode::Replay, PlayMode::Sandbox] {
        let views = drawn(mode);
        assert_eq!(views.distance_field, Some(sim::TeamId(1)));
        assert!(views.uniform_grid && views.unit_ids && views.targets && views.hit_discs);
    }
}
