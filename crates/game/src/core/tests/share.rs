//! SPECS.md section 22 through the whole frame, with a service of the
//! test's own (AC149 to AC151): the main menu's prompt and its answers,
//! written to the settings file; a match against the AI played to Game
//! over, which the setting off does not send and on sends once, with the
//! player's own name, silently; and the tutorial's match, a match with no counted
//! battle and a game with the debug tools on, which send nothing.

use std::sync::Arc;
use std::time::Duration;

use egui_winit::egui;
use protocol::match_file::{MatchOutcome, decode_match_file};
use protocol::{EventKind, MatchFile, MatchId};
use settings::Settings;
use ui::frame::AppRequest;

use super::{Rig, player_one, remove_folder_of, settings_on_file};
use crate::input::KeyRoute;
use crate::logsink::test_support::{Entry, Recording, temp_folder};
use crate::tutorial::TUTORIAL_MATCH_ID;
use crate::upload::Service;
use crate::upload::test_support::{Answer, TestServer, refused_address};

const QUESTION: &str =
    "Share your finished matches with the game's developers, for improving and balancing the game?";
const NOTE: &str = "A match is sent with the display names of the players who share, and without chat. You can change this in Settings, under Network.";

/// A time limit long enough for a server on this machine.
const SOON: Duration = Duration::from_secs(20);

/// The settings of a player who answered "Share matches".
fn sharing() -> Settings {
    let mut settings = player_one();
    settings.network.share_matches = true;
    settings.network.share_asked = true;
    settings
}

/// The settings of a player who answered "No thanks".
fn declined() -> Settings {
    let mut settings = player_one();
    settings.network.share_asked = true;
    settings
}

/// A game with these settings on a file of its own, whose service is
/// `server`.
fn rig_sending_to(
    name: &str,
    settings: Settings,
    server: &TestServer,
) -> (Rig, Arc<Recording>, std::path::PathBuf) {
    let path = temp_folder(name).join("settings.toml");
    let log = Arc::new(Recording::default());
    let mut rig = Rig::with(log.clone(), Some(path.clone()), settings, false);
    rig.core.set_feedback_service(server.service(SOON));
    (rig, log, path)
}

impl Rig {
    /// A whole match against the AI with an empty plan, to Game over.
    fn lose_a_match_against_the_ai(&mut self) -> MatchId {
        self.start_match_against_the_ai();
        let match_id = self.match_id();
        let mut rounds = 0;
        while self.place() != "game over" {
            rounds += 1;
            assert!(rounds <= 50, "the match never ended");
            self.play_round();
            self.activate("Continue");
        }
        self.frames(2);
        match_id
    }

    /// Waits for the upload that is on its way to end.
    fn wait_for_the_upload(&mut self) {
        self.core.wait_for_match_upload();
        self.frames(2);
    }

    /// R22.7: no screen says that a match is being sent, was sent or could
    /// not be: nothing on this one speaks of sharing.
    fn says_nothing_of_sharing(&self) -> bool {
        let quiet = |words: &str| !words.to_lowercase().contains("shar");
        self.texts.iter().all(|text| quiet(text)) && self.labels().into_iter().all(quiet)
    }
}

/// The last match file the log was handed.
fn last_file(log: &Recording) -> MatchFile {
    log.entries()
        .into_iter()
        .rev()
        .find_map(|entry| match entry {
            Entry::MatchFile(_, bytes) => Some(decode_match_file(&bytes).expect("a match file")),
            _ => None,
        })
        .expect("a match file was written")
}

/// The `match_sent` events of a log: match, bytes, ok.
fn sent_events(log: &Recording) -> Vec<(Option<MatchId>, u64, bool)> {
    log.events()
        .into_iter()
        .filter_map(|event| match event.kind {
            EventKind::MatchSent { bytes, ok } => Some((event.context.match_id, bytes, ok)),
            _ => None,
        })
        .collect()
}

/// AC149: with `share_matches` off and the prompt answered "No thanks"
/// before, nothing is asked and a finished match posts nothing: no event,
/// and no word of it at Game over.
#[test]
fn ac149_with_the_setting_off_nothing_is_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-off", declined(), &server);
    rig.frames(2);
    assert!(!rig.shows(QUESTION));
    rig.lose_a_match_against_the_ai();
    rig.wait_for_the_upload();
    assert!(rig.says_nothing_of_sharing(), "{:?}", rig.texts);
    rig.activate("Main menu");
    rig.frames(2);
    assert_eq!(rig.core.sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
    remove_folder_of(&path);
}

/// AC149: with `share_matches` on, the match is sent once when Game over
/// writes its file: one `POST /v1/match` whose body unpacks to the match
/// file the log was handed, the player's own name in it (A269: the game
/// found its seat in the match on screen), with `started` 0;
/// `match_sent` with `ok` true; and the Game over screen shows nothing of
/// it (R22.7).
#[test]
fn ac149_with_the_setting_on_the_match_is_sent_once_with_the_players_own_name() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-on", sharing(), &server);
    rig.frames(2);
    assert!(!rig.shows(QUESTION));
    let match_id = rig.lose_a_match_against_the_ai();
    assert!(rig.says_nothing_of_sharing(), "{:?}", rig.texts);
    rig.wait_for_the_upload();
    assert!(rig.says_nothing_of_sharing(), "{:?}", rig.texts);

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/v1/match");
    assert_eq!(
        requests[0].header("x-game-version"),
        Some(env!("CARGO_PKG_VERSION"))
    );
    let bytes = requests[0].file();
    let sent = decode_match_file(&bytes).expect("the body is a match file");
    assert_eq!(sent.match_id, match_id);
    assert_ne!(sent.outcome, MatchOutcome::NotFinished);
    assert!(sent.seats.iter().any(|seat| seat.name == "Player 1"));
    assert_eq!(sent.started, 0);
    // The copy is the file on this machine, but for the clock time: the
    // one person in it is the sender, and the AI's seat keeps its name.
    let mut expected = last_file(&log);
    expected.started = 0;
    assert_eq!(sent, expected);
    assert_eq!(
        sent_events(&log),
        vec![(Some(match_id), bytes.len() as u64, true)]
    );

    // "Save match file" writes nothing new to the service, and neither
    // does going back to the menu.
    rig.activate("Save match file");
    rig.activate("Main menu");
    rig.frames(2);
    assert_eq!(server.requests().len(), 1);
    assert_eq!(sent_events(&log).len(), 1);
    assert_eq!(rig.core.sharing.started(), 1, "one upload for the match");
    remove_folder_of(&path);
}

/// AC150 (R22.2): with both keys off the main menu asks in its prompt,
/// with focus on "No thanks". "Share matches" writes both keys to the
/// settings file at once; the prompt is gone and focus is back on the
/// menu; the next match played to Game over is sent; and the next start
/// does not ask.
#[test]
fn ac150_the_menu_asks_and_share_matches_is_kept() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-asked-yes", player_one(), &server);
    let started_on = rig.focused.clone();
    assert!(started_on.is_some());
    rig.frames(2);
    assert!(rig.shows(QUESTION), "{:?}", rig.texts);
    assert!(rig.shows(NOTE));
    assert!(rig.control("Share matches").is_some());
    assert_eq!(rig.focused.as_deref(), Some("No thanks"));
    assert!(!path.exists(), "nothing is written before the answer");

    rig.activate("Share matches");
    let on_file = settings_on_file(&path);
    assert!(on_file.network.share_matches);
    assert!(on_file.network.share_asked);
    assert!(rig.core.settings().network.share_matches);
    rig.frames(2);
    assert!(!rig.shows(QUESTION));
    assert!(rig.control("No thanks").is_none());
    assert_eq!(rig.focused, started_on, "focus is back on the menu");
    assert_eq!(rig.core.sharing.started(), 0, "there is no match to send");

    let match_id = rig.lose_a_match_against_the_ai();
    rig.wait_for_the_upload();
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let sent = decode_match_file(&requests[0].file()).expect("a match file");
    assert_eq!(sent.match_id, match_id);
    assert_eq!(sent_events(&log).len(), 1);

    // The next start, from the file: no prompt.
    let (mut next, _log, _) = {
        let log = Arc::new(Recording::default());
        let mut rig = Rig::with(log.clone(), Some(path.clone()), on_file, false);
        rig.core.set_feedback_service(server.service(SOON));
        (rig, log, ())
    };
    next.frames(2);
    assert!(!next.shows(QUESTION));
    assert!(next.control("No thanks").is_none());
    remove_folder_of(&path);
}

/// AC150 (R22.2): "No thanks" writes `share_asked` alone and sends nothing
/// of the matches that follow; an Apply of settings staged before the
/// answer does not bring the prompt back (R22.1), and the next start does
/// not ask.
#[test]
fn ac150_no_thanks_is_kept_and_nothing_is_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-asked-no", player_one(), &server);
    let staged_before = rig.core.settings().clone();
    rig.frames(2);
    assert!(rig.shows(QUESTION));

    rig.activate("No thanks");
    let on_file = settings_on_file(&path);
    assert!(!on_file.network.share_matches);
    assert!(on_file.network.share_asked);
    rig.frames(2);
    assert!(!rig.shows(QUESTION));
    assert!(rig.control("No thanks").is_none());

    // Settings staged before the answer, applied after it.
    let mut staged = staged_before;
    staged.display.vsync = !staged.display.vsync;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(rig.core.settings().network.share_asked);
    assert!(settings_on_file(&path).network.share_asked);
    rig.frames(2);
    assert!(!rig.shows(QUESTION));

    rig.lose_a_match_against_the_ai();
    rig.wait_for_the_upload();
    assert!(rig.says_nothing_of_sharing(), "{:?}", rig.texts);
    assert_eq!(rig.core.sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());

    // The next start, from the file: no prompt.
    let mut next = Rig::with(
        Arc::new(Recording::default()),
        Some(path.clone()),
        settings_on_file(&path),
        false,
    );
    next.core.set_feedback_service(server.service(SOON));
    next.frames(2);
    assert!(!next.shows(QUESTION));
    remove_folder_of(&path);
}

/// AC150 (R22.2): Escape answers "No thanks", and so does Enter on the
/// prompt as it opens: a key pressed to get on does not give consent.
#[test]
fn ac150_escape_and_enter_answer_no_thanks() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    for (name, key_name, key) in [
        ("share-asked-escape", "Escape", egui::Key::Escape),
        ("share-asked-enter", "Enter", egui::Key::Enter),
    ] {
        let (mut rig, _log, path) = rig_sending_to(name, player_one(), &server);
        rig.frames(2);
        assert!(rig.shows(QUESTION), "{name}");
        rig.press(key_name, key, false);
        rig.frames(2);
        assert!(!rig.shows(QUESTION), "{name}");
        let on_file = settings_on_file(&path);
        assert!(!on_file.network.share_matches, "{name}");
        assert!(on_file.network.share_asked, "{name}");
        remove_folder_of(&path);
    }
    assert!(server.requests().is_empty());
}

/// AC150 (R22.2): the prompt is not shown with the debug tools on or in a
/// build with no service, which send nothing, or once a key is on; there
/// an answer changes no setting.
#[test]
fn ac150_no_prompt_with_the_debug_tools_on_or_without_a_service() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let mut tools = Rig::with(Arc::new(Recording::default()), None, player_one(), true);
    tools.core.set_feedback_service(server.service(SOON));
    // A build with no service (a test build starts with none).
    let alone = Rig::with(Arc::new(Recording::default()), None, player_one(), false);
    // `share_matches` set by hand in the file, with `share_asked` off: the
    // player shares already, and "No thanks" must not turn that off.
    let mut by_hand = player_one();
    by_hand.network.share_matches = true;
    let mut set = Rig::with(Arc::new(Recording::default()), None, by_hand, false);
    set.core.set_feedback_service(server.service(SOON));
    for (name, mut rig) in [
        ("debug tools", tools),
        ("no service", alone),
        ("set by hand", set),
    ] {
        rig.frames(3);
        assert!(!rig.shows(QUESTION), "{name}");
        assert!(rig.control("No thanks").is_none(), "{name}");
        let before = rig.core.settings().network.clone();
        for share in [true, false] {
            rig.core.request(AppRequest::AnswerShareMatches { share });
            rig.frames(2);
            assert_eq!(rig.core.settings().network, before, "{name}");
        }
    }
    assert!(server.requests().is_empty());
}

/// R22.1: a choice made on the Settings screen is an answer: the setting
/// turned on there, in a run that does not ask, is what the next Game over
/// goes by, and the player is not asked afterwards, also once it is off
/// again. An Apply of something else is no choice.
#[test]
fn r22_1_the_setting_applied_in_settings_is_an_answer() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let path = temp_folder("share-applied").join("settings.toml");
    let log = Arc::new(Recording::default());
    // No service yet, so no prompt stands over the menu.
    let mut rig = Rig::with(log.clone(), Some(path.clone()), player_one(), false);
    let mut staged = rig.core.settings().clone();
    staged.display.vsync = !staged.display.vsync;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(!rig.core.settings().network.share_asked);

    let mut staged = rig.core.settings().clone();
    staged.network.share_matches = true;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(settings_on_file(&path).network.share_matches);
    assert!(settings_on_file(&path).network.share_asked);

    rig.core.set_feedback_service(server.service(SOON));
    rig.frames(2);
    assert!(!rig.shows(QUESTION));
    let match_id = rig.lose_a_match_against_the_ai();
    rig.wait_for_the_upload();
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let sent = decode_match_file(&requests[0].file()).expect("a match file");
    assert_eq!(sent.match_id, match_id);

    // Off again on the Settings screen: nothing is sent, nothing is asked.
    let mut staged = rig.core.settings().clone();
    staged.network.share_matches = false;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(!settings_on_file(&path).network.share_matches);
    assert!(settings_on_file(&path).network.share_asked);
    rig.activate("Main menu");
    rig.frames(2);
    assert!(!rig.shows(QUESTION));
    rig.lose_a_match_against_the_ai();
    assert_eq!(rig.core.sharing.started(), 1, "only the one from before");
    assert_eq!(server.requests().len(), 1);
    remove_folder_of(&path);
}

/// AC151: a service that answers 500, one that does not answer within the
/// time limit and one that is not there each leave the Game over screen
/// usable and as it is without sharing, and write `match_sent` with `ok`
/// false; nothing is tried again.
#[test]
fn ac151_a_failed_upload_is_silent_and_is_not_tried_again() {
    let failing = TestServer::start(vec![Answer::Status(500), Answer::Status(201)]);
    let silent = TestServer::start(vec![Answer::Silent]);
    let cases = [
        ("share-failed-500", failing.service(SOON), Some(&failing)),
        (
            "share-failed-silent",
            silent.service(Duration::from_millis(300)),
            Some(&silent),
        ),
        (
            "share-failed-nowhere",
            Service {
                address: refused_address(),
                time_limit: SOON,
            },
            None,
        ),
    ];
    for (name, service, server) in cases {
        let path = temp_folder(name).join("settings.toml");
        let log = Arc::new(Recording::default());
        let mut rig = Rig::with(log.clone(), Some(path.clone()), sharing(), false);
        rig.core.set_feedback_service(service);
        let match_id = rig.lose_a_match_against_the_ai();
        rig.wait_for_the_upload();
        assert!(rig.says_nothing_of_sharing(), "{name}: {:?}", rig.texts);
        let events = sent_events(&log);
        assert_eq!(events.len(), 1, "{name}");
        assert_eq!(events[0].0, Some(match_id));
        assert!(!events[0].2, "{name}");
        // The screen is usable, and nothing is tried again.
        rig.activate("Save match file");
        rig.frames(30);
        assert!(rig.says_nothing_of_sharing(), "{name}");
        assert_eq!(rig.core.sharing.started(), 1, "{name}: one attempt");
        if let Some(server) = server {
            assert_eq!(server.requests().len(), 1, "{name}");
        }
        assert_eq!(sent_events(&log).len(), 1, "{name}");
        rig.activate("Main menu");
        rig.frames(2);
        assert_eq!(rig.place(), "menu", "{name}");
        remove_folder_of(&path);
    }
}

/// R22.6 and R22.7: while the service does not answer, the frames go on,
/// the screen says nothing of it, and leaving the screen and starting the
/// next match wait for nothing.
#[test]
fn r22_6_the_game_does_not_wait_for_the_service() {
    let server = TestServer::start(vec![Answer::Silent]);
    let (mut rig, log, path) = rig_sending_to("share-silent", sharing(), &server);
    rig.lose_a_match_against_the_ai();
    assert_eq!(rig.core.sharing.started(), 1);
    rig.frames(30);
    assert!(rig.says_nothing_of_sharing(), "{:?}", rig.texts);
    rig.activate("Main menu");
    rig.frames(2);
    assert_eq!(rig.place(), "menu");
    rig.start_match_against_the_ai();
    assert_eq!(rig.place(), "build");
    assert!(sent_events(&log).is_empty(), "the answer is not in yet");
    remove_folder_of(&path);
}

/// R22.3: a match that ended with no counted battle is not sent: here a
/// surrender in Build 1.
#[test]
fn r22_3_a_match_with_no_counted_battle_is_not_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-no-battle", sharing(), &server);
    rig.start_match_against_the_ai();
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
    assert_ne!(last_file(&log).outcome, MatchOutcome::NotFinished);
    assert_eq!(rig.core.sharing.started(), 0, "no upload was started");
    assert!(sent_events(&log).is_empty());
    assert!(server.requests().is_empty());
    remove_folder_of(&path);
}

/// R22.4: a match the player leaves after a counted battle is written when
/// the session is back at the menu; its copy still holds the player's own
/// name, as the game remembers its seat in that match.
#[test]
fn r22_4_a_match_the_player_left_is_sent_with_their_own_name() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-left", sharing(), &server);
    rig.start_match_against_the_ai();
    let match_id = rig.match_id();
    rig.play_round();
    // On the Result screen of round 1, whose battle counted.
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.frames(2);
    rig.activate("Leave match");
    rig.wait_for("Cancel");
    rig.activate("Leave match");
    rig.frames(3);
    assert_eq!(rig.place(), "menu");
    let written = last_file(&log);
    assert_eq!(written.match_id, match_id);
    assert_ne!(written.outcome, MatchOutcome::NotFinished);
    rig.wait_for_the_upload();
    let requests = server.requests();
    assert_eq!(
        requests.len(),
        1,
        "a left match with a counted battle is sent"
    );
    let sent = decode_match_file(&requests[0].file()).expect("a match file");
    assert_eq!(sent.match_id, match_id);
    assert!(sent.seats.iter().any(|seat| seat.name == "Player 1"));
    remove_folder_of(&path);
}

/// R22.3: nothing is sent while the debug tools are on, for the tutorial's
/// match, or in a build with no service; the same file from a plain game
/// is sent.
#[test]
fn r22_3_debug_tools_the_tutorial_and_a_build_with_no_service_send_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    // A finished match's file, from a game that shares nothing.
    let (mut rig, log, path) = rig_sending_to("share-source", declined(), &server);
    rig.lose_a_match_against_the_ai();
    let file = last_file(&log);
    remove_folder_of(&path);

    // The debug tools are on.
    let log = Arc::new(Recording::default());
    let mut tools = Rig::with(log.clone(), None, sharing(), true);
    tools.core.set_feedback_service(server.service(SOON));
    tools.core.share_match_file(&file);
    assert_eq!(tools.core.sharing.started(), 0);

    // The tutorial's match.
    let mut plain = Rig::with(log.clone(), None, sharing(), false);
    plain.core.set_feedback_service(server.service(SOON));
    let tutorial = MatchFile {
        match_id: TUTORIAL_MATCH_ID,
        ..file.clone()
    };
    plain.core.share_match_file(&tutorial);
    assert_eq!(plain.core.sharing.started(), 0);

    // A build with no service (a test build starts with none).
    let mut alone = Rig::with(log.clone(), None, sharing(), false);
    alone.core.share_match_file(&file);
    assert_eq!(alone.core.sharing.started(), 0);
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());

    // The same file in a plain game that shares its matches is sent. That
    // game is at its menu and cannot tell which seat was its own, so no
    // person's name is in the copy (R22.4).
    let (mut rig, log, path) = rig_sending_to("share-plain", sharing(), &server);
    rig.core.share_match_file(&file);
    rig.core.wait_for_match_upload();
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let sent = decode_match_file(&requests[0].file()).expect("a match file");
    assert!(file.seats.iter().any(|seat| seat.name == "Player 1"));
    assert!(sent.seats.iter().all(|seat| seat.name != "Player 1"));
    assert_eq!(sent_events(&log).len(), 1);
    remove_folder_of(&path);
}

/// R22.2: an answer when nothing is asked changes no setting and writes no
/// file: here from a player who answered "No thanks" before.
#[test]
fn r22_2_an_answer_when_nothing_is_asked_changes_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, _log, path) = rig_sending_to("share-no-question", declined(), &server);
    rig.core
        .request(AppRequest::AnswerShareMatches { share: true });
    rig.frames(2);
    assert!(!rig.core.settings().network.share_matches);
    assert!(rig.core.settings().network.share_asked);
    assert!(!path.exists());
    assert!(server.requests().is_empty());
    remove_folder_of(&path);
}
