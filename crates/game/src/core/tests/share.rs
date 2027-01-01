//! SPECS.md section 22 through the whole frame: a match against the AI
//! played to Game over, with a service of the test's own (AC149 to AC151):
//! the setting off sends nothing, on sends the copy once, the question is
//! asked once and its answers are written to the settings file, and the
//! tutorial's match, a match with no counted battle and a game with the
//! debug tools on send nothing.

use std::sync::Arc;
use std::time::Duration;

use egui_winit::egui;
use protocol::match_file::{MatchOutcome, decode_match_file};
use protocol::{EventKind, MatchFile, MatchId};
use settings::Settings;
use ui::frame::{AppRequest, MatchShare};

use super::{Rig, player_one, remove_folder_of, settings_on_file};
use crate::input::KeyRoute;
use crate::logsink::test_support::{Entry, Recording, temp_folder};
use crate::tutorial::TUTORIAL_MATCH_ID;
use crate::upload::Service;
use crate::upload::test_support::{Answer, TestServer, refused_address};

const QUESTION: &str = "Share your finished matches with the game's developers? It helps the AI learn from real armies.";
const NOTE: &str =
    "A match is sent without names or chat. You can change this in Settings, under Network.";
const SHARING: &str = "Sharing this match...";
const SHARED: &str = "This match was shared with the developers.";
const NOT_SHARED: &str = "This match could not be shared.";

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

    /// Waits for the upload that is on its way, and shows its answer.
    fn wait_for_the_upload(&mut self) {
        self.core.wait_for_match_upload();
        self.frames(2);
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

/// AC149: with `share_matches` off and the question answered before, a
/// finished match posts nothing: no question, no line, no event.
#[test]
fn ac149_with_the_setting_off_nothing_is_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-off", declined(), &server);
    rig.lose_a_match_against_the_ai();
    rig.wait_for_the_upload();
    assert!(rig.control("Share matches").is_none());
    assert!(!rig.shows(QUESTION));
    assert!(!rig.shows(SHARING) && !rig.shows(SHARED) && !rig.shows(NOT_SHARED));
    rig.activate("Main menu");
    rig.frames(2);
    assert_eq!(rig.core.sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
    remove_folder_of(&path);
}

/// AC149: with `share_matches` on, the match is sent once when Game over
/// writes its file: one `POST /v1/match` whose body unpacks to the match
/// file with every name empty and `started` 0, that reads as the file the
/// log was handed otherwise; `match_sent` with `ok` true; the Game over
/// screen says it was shared and asks nothing.
#[test]
fn ac149_with_the_setting_on_the_match_is_sent_once_without_names() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-on", sharing(), &server);
    let match_id = rig.lose_a_match_against_the_ai();
    rig.wait_for_the_upload();
    assert!(rig.shows(SHARED), "{:?}", rig.texts);
    assert!(!rig.shows(QUESTION));
    assert!(rig.control("Share matches").is_none());
    assert!(rig.control("No thanks").is_none());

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
    assert!(sent.seats.iter().all(|seat| seat.name.is_empty()));
    assert_eq!(sent.started, 0);
    assert!(
        !bytes.windows(8).any(|window| window == b"Player 1"),
        "the display name is not in the bytes"
    );
    // The file on this machine keeps its names; the copy is it otherwise.
    let written = last_file(&log);
    assert!(written.seats.iter().any(|seat| seat.name == "Player 1"));
    let mut expected = written.without_names();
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

/// AC150 (R22.2): a first Game over asks, with focus not on the question; nothing
/// is sent before the answer. "Share matches" writes both keys to the
/// settings file at once and sends this match; the next match is sent
/// without a question.
#[test]
fn ac150_the_question_is_asked_once_and_share_matches_sends_this_match() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-asked-yes", player_one(), &server);
    let first = rig.lose_a_match_against_the_ai();
    assert!(rig.shows(QUESTION), "{:?}", rig.texts);
    assert!(rig.shows(NOTE));
    assert!(rig.control("Share matches").is_some());
    assert!(rig.control("No thanks").is_some());
    assert_ne!(rig.focused.as_deref(), Some("Share matches"));
    assert_ne!(rig.focused.as_deref(), Some("No thanks"));
    assert_eq!(rig.core.sharing.started(), 0, "nothing before the answer");
    assert!(server.requests().is_empty(), "nothing before the answer");
    // The lobby wrote the settings file; the question has not.
    assert!(!settings_on_file(&path).network.share_asked);
    assert!(!settings_on_file(&path).network.share_matches);

    rig.activate("Share matches");
    let on_file = settings_on_file(&path);
    assert!(on_file.network.share_matches);
    assert!(on_file.network.share_asked);
    assert!(rig.core.settings().network.share_matches);
    rig.wait_for_the_upload();
    assert!(rig.shows(SHARED), "{:?}", rig.texts);
    assert!(!rig.shows(QUESTION));
    assert!(rig.control("Share matches").is_none());
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let sent = decode_match_file(&requests[0].file()).expect("a match file");
    assert_eq!(sent.match_id, first);
    assert!(sent.seats.iter().all(|seat| seat.name.is_empty()));
    assert_eq!(sent_events(&log).len(), 1);

    // The next match: no question, sent at Game over.
    rig.activate("Main menu");
    rig.frames(2);
    let second = rig.lose_a_match_against_the_ai();
    assert_ne!(second, first);
    assert!(!rig.shows(QUESTION));
    rig.wait_for_the_upload();
    assert!(rig.shows(SHARED));
    let requests = server.requests();
    assert_eq!(requests.len(), 2);
    let sent = decode_match_file(&requests[1].file()).expect("a match file");
    assert_eq!(sent.match_id, second);
    remove_folder_of(&path);
}

/// AC150 (R22.2): "No thanks" writes `share_asked` alone, sends nothing, and no
/// later Game over asks again; an Apply of settings staged before the
/// answer does not bring the question back (R22.1).
#[test]
fn ac150_no_thanks_is_kept_and_nothing_is_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, log, path) = rig_sending_to("share-asked-no", player_one(), &server);
    let staged_before = rig.core.settings().clone();
    rig.lose_a_match_against_the_ai();
    assert!(rig.shows(QUESTION));

    let opened_on = rig.focused.clone();
    assert!(opened_on.is_some());
    rig.tab_to("No thanks");
    rig.activate("No thanks");
    let on_file = settings_on_file(&path);
    assert!(!on_file.network.share_matches);
    assert!(on_file.network.share_asked);
    assert!(!rig.shows(QUESTION));
    assert!(rig.control("No thanks").is_none());
    assert!(!rig.shows(SHARING) && !rig.shows(SHARED) && !rig.shows(NOT_SHARED));
    // R22.2: focus is where the screen started it, on its first control.
    assert_eq!(rig.focused, opened_on);

    // Settings staged before the answer, applied after it.
    let mut staged = staged_before;
    staged.display.vsync = !staged.display.vsync;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(rig.core.settings().network.share_asked);
    assert!(settings_on_file(&path).network.share_asked);

    rig.activate("Main menu");
    rig.frames(2);
    rig.lose_a_match_against_the_ai();
    assert!(!rig.shows(QUESTION));
    assert!(rig.control("Share matches").is_none());
    assert_eq!(rig.core.sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
    remove_folder_of(&path);
}

/// R22.1: the setting turned on on the Settings screen is what the next
/// Game over goes by, without a question; nothing already played is sent.
/// Turned off again there, the player has chosen and is not asked.
#[test]
fn r22_1_the_setting_applied_in_settings_is_what_game_over_goes_by() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, _log, path) = rig_sending_to("share-applied", player_one(), &server);
    // An Apply of something else is no choice.
    let mut staged = rig.core.settings().clone();
    staged.display.vsync = !staged.display.vsync;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(!rig.core.settings().network.share_asked);

    // A match is played, and its Game over asks; the player goes to
    // Settings instead and turns sharing on there.
    rig.lose_a_match_against_the_ai();
    assert!(rig.shows(QUESTION));
    let mut staged = rig.core.settings().clone();
    staged.network.share_matches = true;
    rig.core
        .request(AppRequest::ApplySettings(Box::new(staged)));
    assert!(settings_on_file(&path).network.share_matches);
    assert!(settings_on_file(&path).network.share_asked);
    rig.frames(2);
    assert!(!rig.shows(QUESTION), "the question is taken back");
    assert!(rig.control("Share matches").is_none());
    assert_eq!(rig.core.sharing.started(), 0, "no earlier match is sent");
    assert!(server.requests().is_empty(), "no earlier match is sent");
    rig.activate("Main menu");
    rig.frames(2);

    let match_id = rig.lose_a_match_against_the_ai();
    assert!(!rig.shows(QUESTION));
    rig.wait_for_the_upload();
    assert!(rig.shows(SHARED));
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
    rig.lose_a_match_against_the_ai();
    assert!(!rig.shows(QUESTION));
    assert_eq!(rig.core.sharing.started(), 1, "only the one from before");
    assert_eq!(server.requests().len(), 1);
    remove_folder_of(&path);
}

/// AC151: a service that answers 500, one that does not answer within the
/// time limit and one that is not there each leave the Game over screen
/// usable, show that the match could not be shared and write `match_sent`
/// with `ok` false; nothing is tried again.
#[test]
fn ac151_a_failed_upload_shows_its_line_and_is_not_tried_again() {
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
        assert!(rig.shows(NOT_SHARED), "{name}: {:?}", rig.texts);
        let events = sent_events(&log);
        assert_eq!(events.len(), 1, "{name}");
        assert_eq!(events[0].0, Some(match_id));
        assert!(!events[0].2, "{name}");
        // The screen is usable, and nothing is tried again.
        rig.activate("Save match file");
        rig.frames(30);
        assert!(rig.shows(NOT_SHARED), "{name}");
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
/// the screen says the match is being shared, and leaving the screen and
/// starting the next match wait for nothing.
#[test]
fn r22_6_the_game_does_not_wait_for_the_service() {
    let server = TestServer::start(vec![Answer::Silent]);
    let (mut rig, log, path) = rig_sending_to("share-silent", sharing(), &server);
    rig.lose_a_match_against_the_ai();
    assert!(rig.shows(SHARING), "{:?}", rig.texts);
    rig.frames(30);
    assert!(rig.shows(SHARING));
    rig.activate("Main menu");
    rig.frames(2);
    assert_eq!(rig.place(), "menu");
    rig.start_match_against_the_ai();
    assert_eq!(rig.place(), "build");
    assert!(sent_events(&log).is_empty(), "the answer is not in yet");
    remove_folder_of(&path);
}

/// AC150 (R22.3): a match that ended with no counted battle is not sent and not
/// asked about: here a surrender in Build 1.
#[test]
fn ac150_a_match_with_no_counted_battle_is_not_sent_or_asked_about() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    for (name, settings) in [
        ("share-no-battle-on", sharing()),
        ("share-no-battle-new", player_one()),
    ] {
        let (mut rig, log, path) = rig_sending_to(name, settings, &server);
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
        assert!(!rig.shows(QUESTION), "{:?}", rig.texts);
        assert!(rig.control("Share matches").is_none());
        assert!(!rig.shows(SHARING) && !rig.shows(SHARED));
        assert!(sent_events(&log).is_empty());
        remove_folder_of(&path);
    }
    assert!(server.requests().is_empty());
}

/// AC150 (R22.3): nothing is sent or asked while the debug tools are on, for the
/// tutorial's match, or in a build with no service; the same file from a
/// plain game is sent.
#[test]
fn ac150_debug_tools_the_tutorial_and_a_build_with_no_service_send_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    // A finished match's file, from a game that shares nothing.
    let (mut rig, log, path) = rig_sending_to("share-source", declined(), &server);
    rig.lose_a_match_against_the_ai();
    let file = last_file(&log);
    remove_folder_of(&path);

    for settings in [sharing(), player_one()] {
        // The debug tools are on.
        let log = Arc::new(Recording::default());
        let mut tools = Rig::with(log.clone(), None, settings.clone(), true);
        tools.core.set_feedback_service(server.service(SOON));
        tools.core.share_match_file(&file);
        assert_eq!(
            tools.core.sharing.status(Some(file.match_id)),
            MatchShare::Nothing
        );
        assert_eq!(tools.core.sharing.started(), 0);

        // The tutorial's match.
        let mut plain = Rig::with(log.clone(), None, settings.clone(), false);
        plain.core.set_feedback_service(server.service(SOON));
        let tutorial = MatchFile {
            match_id: TUTORIAL_MATCH_ID,
            ..file.clone()
        };
        plain.core.share_match_file(&tutorial);
        assert_eq!(
            plain.core.sharing.status(Some(TUTORIAL_MATCH_ID)),
            MatchShare::Nothing
        );
        assert_eq!(plain.core.sharing.started(), 0);

        // A build with no service (a test build starts with none).
        let mut alone = Rig::with(log.clone(), None, settings, false);
        alone.core.share_match_file(&file);
        assert_eq!(
            alone.core.sharing.status(Some(file.match_id)),
            MatchShare::Nothing
        );
        let before = alone.core.settings().network.clone();
        alone
            .core
            .request(AppRequest::AnswerShareMatches { share: true });
        assert_eq!(alone.core.settings().network, before);
        assert_eq!(alone.core.sharing.started(), 0);
        assert!(server.requests().is_empty());
        assert!(sent_events(&log).is_empty());
    }

    // The same file in a plain game that shares its matches is sent.
    let (mut rig, _log, path) = rig_sending_to("share-plain", sharing(), &server);
    rig.core.share_match_file(&file);
    rig.core.wait_for_match_upload();
    assert_eq!(
        rig.core.sharing.status(Some(file.match_id)),
        MatchShare::Sent
    );
    assert_eq!(server.requests().len(), 1);
    remove_folder_of(&path);
}

/// R22.2: an answer when nothing was asked changes no setting and writes
/// no file.
#[test]
fn r22_2_an_answer_to_no_question_changes_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (mut rig, _log, path) = rig_sending_to("share-no-question", player_one(), &server);
    rig.core
        .request(AppRequest::AnswerShareMatches { share: true });
    rig.frames(2);
    assert!(!rig.core.settings().network.share_matches);
    assert!(!rig.core.settings().network.share_asked);
    assert!(!path.exists());
    assert!(server.requests().is_empty());
    remove_folder_of(&path);
}
