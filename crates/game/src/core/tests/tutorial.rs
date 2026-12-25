//! SPECS.md sections 10.2, 10.8 and 10.17 (UI26) through the whole frame:
//! the main menu's offer and button start the tutorial's match, a match
//! against the AI at Easy under a match ID that is the same every time;
//! `tutorial_seen` is set as the spec says; and Game over offers "Play
//! against the AI".

use std::sync::Arc;

use egui_winit::egui;
use protocol::match_file::decode_match_file;
use protocol::message::{AiLevel, MatchSettings, SeatKind};
use session::view::{Place, PlayMode};
use settings::Settings;
use sim::{LayoutId, WallLayoutId};
use ui::frame::AppRequest;

use super::{Rig, ai_level_in_the_lobby, player_one, remove_folder_of, settings_on_file};
use crate::input::KeyRoute;
use crate::logsink::test_support::{Entry, Recording, temp_folder};
use crate::tutorial::TUTORIAL_MATCH_ID;

const OFFER: &str = "New here? The tutorial takes about five minutes.";

/// A first start whose settings file remembers a lobby against the AI
/// that is not the tutorial's: Hard, with draft/ban, walls and a timer.
fn remembering() -> Settings {
    let mut settings = player_one();
    settings.lobby.ai_level = settings::AiLevel::Hard;
    settings.lobby.against_ai[0] = Some(ui::screens::lobby::remembered::lobby_table(
        &MatchSettings {
            walls: 1,
            draft_ban: true,
            build_timer_s: 30,
            ..MatchSettings::online_start()
        },
    ));
    settings
}

fn rig_on_file(name: &str, settings: Settings) -> (Rig, Arc<Recording>, std::path::PathBuf) {
    let path = temp_folder(name).join("settings.toml");
    let log = Arc::new(Recording::default());
    let rig = Rig::with(log.clone(), Some(path.clone()), settings, false);
    (rig, log, path)
}

/// Whether the settings file has been written with `tutorial_seen` set.
fn seen_on_file(path: &std::path::Path) -> bool {
    path.exists() && settings_on_file(path).interface.tutorial_seen
}

fn leave_by_the_escape_menu(rig: &mut Rig) {
    assert_eq!(
        rig.press("Escape", egui::Key::Escape, false),
        KeyRoute::Interface(None)
    );
    rig.activate("Leave match");
    assert_eq!(rig.place(), "build", "leaving asks first");
    rig.wait_for("Cancel");
    rig.activate("Leave match");
    rig.frames(2);
    assert_eq!(rig.place(), "menu");
}

/// R18.20 and R18.21: "Play the tutorial" on the first start's offer line
/// starts a match against the AI at Easy on the duel layout, with the
/// settings a lobby against the AI starts with whatever the file
/// remembers, under the tutorial's fixed match ID, and opens on Build 1
/// with the coach. No lobby is shown and nothing remembered is changed.
/// Leaving the match sets `tutorial_seen`, and the offer is gone.
#[test]
fn the_tutorial_is_a_match_against_the_easy_ai_under_its_fixed_match_id() {
    let (mut rig, log, path) = rig_on_file("tutorial-start", remembering());
    assert_eq!(rig.place(), "menu");
    assert!(rig.shows(OFFER));
    assert_eq!(rig.focused.as_deref(), Some("Play the tutorial"));
    let lobby_before = rig.core.settings().lobby.clone();

    rig.click("Play the tutorial");
    rig.frame();
    rig.frame();
    assert_eq!(rig.place(), "build", "no lobby is shown");
    rig.frames(2);
    assert_eq!(rig.match_id(), TUTORIAL_MATCH_ID);
    assert_eq!(&TUTORIAL_MATCH_ID.0, b"mgd-tutorial-001");
    {
        let view = rig.core.session.view();
        let Place::Match(in_match) = &view.place else {
            panic!("in a match");
        };
        assert_eq!(in_match.mode, PlayMode::AgainstAi);
        assert_eq!(in_match.state.layout, LayoutId::Duel);
        assert_eq!(in_match.state.wall_layout, WallLayoutId::NONE, "no walls");
        assert_eq!(in_match.state.round, 1);
        // Section 10.17: a lobby against the AI's settings, but for the
        // reinforcement cards, which are off.
        assert_eq!(
            in_match.state.rules,
            sim::MatchRules {
                cards: false,
                ..MatchSettings::against_ai_start().rules()
            }
        );
        assert_eq!(in_match.players.len(), 2);
        assert_eq!(in_match.players[0].name, "Player 1");
        assert_eq!(in_match.players[1].kind, SeatKind::Ai);
        let session::view::PhaseView::Build(build) = &in_match.phase else {
            panic!("no draft: Build 1");
        };
        assert_eq!(build.timer_left_ms, None, "the build timer is No limit");
    }
    // The coach is there, on its first step.
    assert!(rig.shows("Tutorial · step 1 of 14"), "{:?}", rig.texts);
    assert!(rig.control("Next").is_some() && rig.control("Leave tutorial").is_some());

    // Nothing remembered is used or written, and nothing is seen yet.
    assert_eq!(rig.core.settings().lobby, lobby_before);
    assert!(!rig.core.settings().interface.tutorial_seen);
    assert!(!seen_on_file(&path));

    // Leaving it, here by the escape menu, sets `tutorial_seen` at once.
    leave_by_the_escape_menu(&mut rig);
    assert!(rig.core.settings().interface.tutorial_seen);
    assert!(seen_on_file(&path));
    assert_eq!(settings_on_file(&path).lobby, lobby_before);
    assert!(!rig.shows(OFFER));
    assert!(rig.control("Play the tutorial").is_none());
    assert!(rig.control("Tutorial").is_some(), "the button stays");

    // The match file is the tutorial's: its ID, the AI at Easy, the
    // settings a lobby against the AI starts with.
    let file = log
        .entries()
        .into_iter()
        .find_map(|entry| match entry {
            Entry::MatchFile(id, bytes) => Some((id, bytes)),
            _ => None,
        })
        .expect("a match file");
    assert_eq!(file.0, TUTORIAL_MATCH_ID);
    let file = decode_match_file(&file.1).expect("a sound match file");
    assert_eq!(file.match_id, TUTORIAL_MATCH_ID);
    assert_eq!(file.layout, LayoutId::Duel as u8);
    assert_eq!(
        file.settings,
        MatchSettings {
            cards: false,
            ..MatchSettings::against_ai_start()
        }
    );
    assert!(!file.settings.draft_ban && file.settings.walls == 0);
    assert_eq!(file.seats[1].kind, SeatKind::Ai);
    assert_eq!(file.seats[1].builder, AiLevel::Easy);

    // The next lobby against the AI is the remembered one again.
    rig.activate("Play against the AI");
    assert_eq!(rig.place(), "lobby");
    assert_eq!(ai_level_in_the_lobby(&rig), AiLevel::Hard);
    let Place::Lobby(lobby) = &rig.core.session.view().place else {
        panic!("in a lobby");
    };
    assert!(lobby.lobby.settings.draft_ban);
    assert_eq!(lobby.lobby.settings.build_timer_s, 30);
    remove_folder_of(&path);
}

/// R18.20: "Not now" sets `tutorial_seen` in the settings file; the line
/// is gone, focus is on Host match, and the next start does not offer.
/// The button Tutorial starts the same match, under the same match ID,
/// every time, with the coach at its first step.
#[test]
fn not_now_dismisses_the_offer_and_the_button_starts_the_tutorial_again() {
    let (mut rig, _log, path) = rig_on_file("tutorial-not-now", player_one());
    assert!(rig.shows(OFFER));
    rig.activate("Not now");
    rig.frames(2);
    assert!(!rig.shows(OFFER));
    assert!(rig.core.settings().interface.tutorial_seen);
    assert!(seen_on_file(&path));
    assert_eq!(rig.focused.as_deref(), Some("Host match"));

    let mut next = Rig::with(
        Arc::new(Recording::default()),
        Some(path.clone()),
        settings_on_file(&path),
        false,
    );
    assert!(!next.shows(OFFER));
    assert_eq!(next.focused.as_deref(), Some("Host match"));

    for run in 1..=2 {
        next.activate("Tutorial");
        next.frames(2);
        assert_eq!(next.place(), "build", "run {run}");
        assert_eq!(next.match_id(), TUTORIAL_MATCH_ID, "run {run}");
        assert!(next.shows("Tutorial · step 1 of 14"), "run {run}");
        // The second run does not start where the first stopped.
        next.activate("Next");
        assert!(next.shows("Tutorial · step 2 of 14"), "run {run}");
        leave_by_the_escape_menu(&mut next);
    }
    remove_folder_of(&path);
}

/// Section 10.17, "Leave tutorial": the coach's own way out asks first and
/// leads to the main menu, and that sets `tutorial_seen` too.
#[test]
fn leave_tutorial_leads_to_the_main_menu() {
    let (mut rig, _log, path) = rig_on_file("tutorial-leave", player_one());
    rig.activate("Play the tutorial");
    rig.frames(2);
    assert_eq!(rig.place(), "build");
    rig.activate("Leave tutorial");
    rig.wait_for("Keep playing");
    assert!(rig.shows("Leave the tutorial?"), "{:?}", rig.texts);
    assert_eq!(rig.focused.as_deref(), Some("Keep playing"));
    assert!(!rig.core.settings().interface.tutorial_seen);
    rig.activate("Keep playing");
    assert_eq!(rig.place(), "build");
    assert!(!rig.shows("Leave the tutorial?"));

    rig.activate("Leave tutorial");
    rig.wait_for("Keep playing");
    rig.activate("Leave");
    rig.frames(2);
    assert_eq!(rig.place(), "menu");
    assert!(seen_on_file(&path));
    assert!(!rig.shows(OFFER));
    remove_folder_of(&path);
}

/// Section 10.17, "The setting": the coach reaching step 14 asks `game` to
/// set `tutorial_seen` while the match goes on; and an Apply of settings
/// staged before that does not bring the offer back.
#[test]
fn finishing_the_tutorial_sets_tutorial_seen_and_apply_keeps_it() {
    let (mut rig, _log, path) = rig_on_file("tutorial-finished", player_one());
    rig.activate("Play the tutorial");
    rig.frames(2);
    let staged_before = rig.core.settings().clone();
    assert!(!staged_before.interface.tutorial_seen);

    rig.core.request(AppRequest::TutorialSeen);
    assert_eq!(rig.place(), "build", "the match goes on");
    assert!(rig.core.settings().interface.tutorial_seen);
    assert!(seen_on_file(&path));

    let mut staged = staged_before;
    staged.display.vsync = !staged.display.vsync;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(rig.core.settings().interface.tutorial_seen);
    assert!(seen_on_file(&path));
    remove_folder_of(&path);
}

/// R18.24: on Game over of the tutorial's match "Play against the AI"
/// stands where Rematch stands, and opens the lobby against the AI, as
/// remembered; that leaves the tutorial, so `tutorial_seen` is set.
#[test]
fn game_over_of_the_tutorial_offers_play_against_the_ai() {
    let (mut rig, _log, path) = rig_on_file("tutorial-game-over", remembering());
    rig.activate("Play the tutorial");
    rig.frames(2);
    assert_eq!(
        rig.press("Escape", egui::Key::Escape, false),
        KeyRoute::Interface(None)
    );
    rig.activate("Surrender");
    rig.wait_for("Cancel");
    rig.activate("Surrender");
    for _ in 0..600 {
        if rig.place() == "game over" {
            break;
        }
        rig.frame();
    }
    assert_eq!(rig.place(), "game over");
    rig.frames(2);
    assert!(
        rig.control("Play against the AI").is_some(),
        "{:?}",
        rig.labels()
    );
    assert!(rig.control("Rematch").is_none());
    assert!(rig.control("Leave tutorial").is_none(), "no coach");
    assert!(!rig.shows("Tutorial complete"), "step 14 was not reached");
    assert!(!rig.core.settings().interface.tutorial_seen);

    rig.activate("Play against the AI");
    rig.frames(2);
    assert_eq!(rig.place(), "lobby");
    assert_eq!(ai_level_in_the_lobby(&rig), AiLevel::Hard, "as remembered");
    assert!(seen_on_file(&path));
    remove_folder_of(&path);
}
