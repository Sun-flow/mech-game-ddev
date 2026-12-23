//! SPECS.md sections 10.2, 10.14, 13.1 and 13.10 through the whole frame:
//! the Feedback screen opened from the main menu, the crash offer and F8,
//! the files it offers, the save and the upload on the worker thread (to a
//! server of the test's own, AC114), the address of a new issue, showing
//! the file, and the marker of a running game.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use egui_winit::egui;
use gamelog::feedback::{FeedbackRequest, feedback_from_json};
use protocol::feedback::{FeedbackForm, FeedbackKind, FeedbackScreen, GraphicsBackend};
use protocol::{EventKind, FeedbackFile, GameEvent};
use sim::UnitKind;

use super::{Effect, Rig, player_one, recording_rig, test_config};
use crate::core::CoreConfig;
use crate::feedback::REPOSITORY;
use crate::logsink::test_support::{Entry, Recording, temp_folder};
use crate::logsink::{FileLog, LogSink};
use crate::transport::test_support::memory_transports;
use crate::upload::Service;
use crate::upload::test_support::{Answer, TestServer};

/// The start time a marker left by a run that did not close held.
const STARTED: &str = "2026-12-10T08:00:00.000Z";

impl Rig {
    /// Runs frames until the last one showed a text that starts with
    /// `start`, and gives it.
    fn wait_for_text(&mut self, start: &str) -> String {
        for _ in 0..3_000 {
            if let Some(text) = self.texts.iter().find(|text| text.starts_with(start)) {
                return text.clone();
            }
            self.frame();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("no text starting {start:?} among {:?}", self.texts);
    }
}

/// A game on a real log in a fresh data folder, with an event written so
/// that today's event log is there to offer.
fn rig_on_disk(name: &str) -> (Rig, Arc<FileLog>, PathBuf) {
    let data = temp_folder(name);
    let log = Arc::new(FileLog::start_in(&data, "main").expect("a log in the test folder"));
    log.event(GameEvent {
        context: protocol::EventContext::default(),
        kind: EventKind::AppStarted {
            version: env!("CARGO_PKG_VERSION").to_string(),
            protocol: protocol::envelope::PROTOCOL_VERSION,
            os: protocol::event::Os::Linux,
        },
    });
    log.flush();
    let rig = Rig::new(log.clone(), None);
    (rig, log, data)
}

/// A game on a recording log, made from a config that `change` adjusts.
fn rig_with(log: Arc<Recording>, change: impl FnOnce(&mut CoreConfig)) -> Rig {
    let mut config = test_config(player_one(), memory_transports(&net::MemoryNetwork::new(7)));
    change(&mut config);
    Rig::from_config(config, log)
}

/// The feedback requests the recording log was handed.
fn requests(log: &Recording) -> Vec<FeedbackRequest> {
    log.entries()
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Feedback(request) => Some(*request),
            _ => None,
        })
        .collect()
}

/// The files in a folder, by name.
fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// A build with no service address (R18.16), whatever the constant holds.
fn no_service() -> Service {
    Service {
        address: String::new(),
        time_limit: Duration::from_secs(20),
    }
}

/// The feedback files of a data folder, by name, with their bytes.
fn feedback_files(data: &Path) -> Vec<(String, Vec<u8>)> {
    let folder = data.join("feedback");
    names_in(&folder)
        .into_iter()
        .map(|name| {
            let bytes = std::fs::read(folder.join(&name)).expect("the feedback file");
            (name, bytes)
        })
        .collect()
}

/// A feedback file's bytes, read as the file they are.
fn file_of(bytes: &[u8]) -> FeedbackFile {
    feedback_from_json(&String::from_utf8_lossy(bytes)).expect("a sound feedback file")
}

/// A game made in a test starts with no service, so a test that sets none
/// cannot send to the game's own (R18.16): Send needs a test's own server.
#[test]
fn r18_16_a_game_in_a_test_starts_with_no_service() {
    let (mut rig, _log) = recording_rig();
    assert!(!rig.core.feedback_service.exists());
    rig.activate("Send feedback");
    rig.wait_for("Save");
    assert!(rig.control("Send").is_none());
}

/// AC69 and AC70 through the game, in a build with no service address:
/// from the main menu the screen offers today's logs, has no Send, and
/// Save writes one feedback file of format 2 on the worker thread with the
/// answers and no display name or path; `feedback_saved` is written; focus
/// is on "Send on GitHub", which asks for the browser on a new issue of
/// the repository; "Send it myself" shows the file; Done returns.
#[test]
fn section_10_14_from_the_main_menu_to_a_saved_file_and_its_issue() {
    let (mut rig, log, data) = rig_on_disk("feedback-main-menu");
    rig.core.set_graphics_backend(GraphicsBackend::Vulkan);
    rig.core.set_feedback_service(no_service());
    rig.activate("Send feedback");
    rig.wait_for("Save");
    assert!(rig.shows("The game sends nothing. It saves a file, and you choose how to send it."));
    assert!(rig.control("Send").is_none(), "no address, no Send");
    assert!(rig.control("Save only").is_none());
    let events_box = rig
        .labels()
        .into_iter()
        .find(|label| label.starts_with("Event log: events-"))
        .map(str::to_string)
        .expect("today's event log is offered");
    assert!(events_box.ends_with("-main.jsonl (1 KB)"), "{events_box}");
    assert!(rig.control("Save").is_some_and(|save| save.disabled));

    rig.activate("Fun: 4");
    // A log starts unticked on the experience form.
    rig.activate(&events_box);
    rig.activate("Save");
    let saved = rig.wait_for_text("Saved as feedback-");
    assert!(saved.ends_with("How do you want to send it?"), "{saved}");
    rig.frames(2);
    assert_eq!(rig.focused.as_deref(), Some("Send on GitHub"));

    // One file in `feedback/`, the one the message names.
    let folder = data.join("feedback");
    let names = names_in(&folder);
    assert_eq!(names.len(), 1, "{names:?}");
    let name = names[0].clone();
    assert!(saved.starts_with(&format!("Saved as {name} (")), "{saved}");
    let text = std::fs::read_to_string(folder.join(&name)).expect("the feedback file");
    let file: FeedbackFile = feedback_from_json(&text).expect("a sound feedback file");
    assert_eq!(file.format, 2);
    assert_eq!(file.form, Some(FeedbackForm::Experience));
    assert_eq!(file.kind, FeedbackKind::Experience);
    assert_eq!(file.severity, None);
    assert_eq!(file.repeats, None);
    assert_eq!(file.screen, FeedbackScreen::MainMenu);
    assert_eq!(file.ratings.fun, Some(4));
    assert_eq!(file.graphics_backend, GraphicsBackend::Vulkan);
    assert_eq!(file.instance, "main");
    assert_eq!(file.match_id, None);
    assert_eq!(file.round, None);
    assert!(!file.after_crash);
    assert!(file.settings.is_some());
    let attached: Vec<&str> = file.files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(
        attached,
        [events_box["Event log: ".len()..]
            .split(' ')
            .next()
            .unwrap_or_default()]
    );
    // AC70: no display name, relay, log folder or path.
    assert!(!text.contains("Player 1"));
    assert!(!text.contains("display_name"));
    assert!(!text.contains("log_dir"));
    assert!(!text.contains("relay"));
    assert!(!text.contains(&data.to_string_lossy().into_owned()));

    // `feedback_saved`, with the file's name; nothing was sent.
    log.flush();
    let events_name = names_in(&data.join("logs"))
        .into_iter()
        .find(|name| name.starts_with("events-"))
        .expect("the event log");
    let events = std::fs::read_to_string(data.join("logs").join(events_name)).unwrap();
    let line = events
        .lines()
        .find(|line| line.contains("\"feedback_saved\""))
        .expect("feedback_saved is written");
    assert!(line.contains(&name), "{line}");
    assert!(!events.contains("\"feedback_sent\""), "Save sends nothing");

    // "Send on GitHub": the browser, on a new issue filled in from the file.
    let _ = rig.core.take_effects();
    rig.activate("Send on GitHub");
    let effects = rig.core.take_effects();
    let address = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::OpenBrowser(address) => Some(address.clone()),
            _ => None,
        })
        .expect("the browser is asked for");
    assert!(address.starts_with(&format!(
        "{REPOSITORY}/issues/new?title=%5BEXP%5D%20main_menu%2C%20version%20{}&body=",
        env!("CARGO_PKG_VERSION")
    )));
    assert!(address.contains("form%20%7C%20experience"), "{address}");
    assert!(address.contains("rating%20fun%20%7C%204"), "{address}");
    assert!(address.len() <= 2_000);
    assert!(!address.contains("Player"));

    // The browser could not be started.
    rig.core.browser_failed();
    rig.frames(2);
    assert!(rig.shows("Could not open the browser."));

    // "Send it myself": the file manager, showing the file.
    rig.activate("Send it myself");
    let effects = rig.core.take_effects();
    assert!(
        effects.contains(&Effect::ShowFile(folder.join(&name))),
        "{effects:?}"
    );

    rig.activate("Done");
    rig.wait_for("Host match");
    assert!(rig.control("Send on GitHub").is_none());
    let _ = std::fs::remove_dir_all(&data);
}

/// AC114 through the game: the experience form saves a file of format 2
/// with `form` `experience`, `kind` `EXP` and the four texts; Send posts
/// exactly the saved file's bytes to `/v1/feedback` of a local test server
/// and shows "Sent" on 201, with focus on Done. With no press nothing is
/// posted.
#[test]
fn ac114_send_posts_the_saved_experience_file_and_shows_sent() {
    let (mut rig, log, data) = rig_on_disk("feedback-send");
    let server = TestServer::start(vec![Answer::Status(201)]);
    rig.core
        .set_feedback_service(server.service(Duration::from_secs(20)));
    rig.activate("Send feedback");
    rig.wait_for("Send");
    assert!(rig.shows(
        "Send uploads your answers and the files you tick to the game's developers. Nothing is sent until you press Send."
    ));
    assert!(rig.control("Send").is_some_and(|send| send.disabled));
    assert!(rig.control("Save only").is_some_and(|save| save.disabled));

    rig.activate("Fun: 5, Great");
    // The four texts follow the ratings in the Tab order; a text field
    // is the one control here with no name of its own.
    for text in ["Enjoyed", "Frustrated", "Specific", "Wanted"] {
        for _ in 0..10 {
            let _ = rig.press("Tab", egui::Key::Tab, false);
            rig.frames(2);
            if rig.focused.is_none() {
                break;
            }
        }
        assert_eq!(rig.focused, None, "a text field has focus");
        rig.events.push(egui::Event::Text(text.to_string()));
        rig.frames(2);
    }
    rig.frames(20);
    // With no press nothing is posted, and nothing is saved.
    assert!(server.requests().is_empty());
    assert!(feedback_files(&data).is_empty());

    rig.activate("Send");
    let sent = rig.wait_for_text("Sent. Thank you. A copy is saved as feedback-");
    rig.frames(2);
    assert_eq!(rig.focused.as_deref(), Some("Done"));
    for gone in ["Send", "Save only", "Cancel", "Try again", "Send on GitHub"] {
        assert!(rig.control(gone).is_none(), "{gone}");
    }

    let files = feedback_files(&data);
    assert_eq!(files.len(), 1, "one file is saved");
    let (name, bytes) = &files[0];
    assert_eq!(sent, format!("Sent. Thank you. A copy is saved as {name}."));
    let file = file_of(bytes);
    assert_eq!(file.format, 2);
    assert_eq!(file.form, Some(FeedbackForm::Experience));
    assert_eq!(file.kind, FeedbackKind::Experience);
    assert_eq!(file.ratings.fun, Some(5));
    assert_eq!(file.enjoyed, "Enjoyed");
    assert_eq!(file.frustrated, "Frustrated");
    assert_eq!(file.details, "Specific");
    assert_eq!(file.wanted, "Wanted");
    assert_eq!(file.screen, FeedbackScreen::MainMenu);

    let requests = server.requests();
    assert_eq!(requests.len(), 1, "one press, one request");
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/v1/feedback");
    assert_eq!(&requests[0].file(), bytes, "exactly the saved file's bytes");
    assert_eq!(requests[0].header("content-type"), Some("application/gzip"));
    assert_eq!(
        requests[0].header("x-game-version"),
        Some(env!("CARGO_PKG_VERSION"))
    );

    log.flush();
    let events_name = names_in(&data.join("logs"))
        .into_iter()
        .find(|name| name.starts_with("events-"))
        .expect("the event log");
    let events = std::fs::read_to_string(data.join("logs").join(events_name)).unwrap();
    let line = events
        .lines()
        .find(|line| line.contains("\"feedback_sent\""))
        .expect("feedback_sent is written");
    assert!(
        line.contains(name) && line.contains("\"ok\":true"),
        "{line}"
    );

    rig.activate("Done");
    rig.wait_for("Host match");
    rig.frames(20);
    assert_eq!(server.requests().len(), 1, "nothing more is posted");
    let _ = std::fs::remove_dir_all(&data);
}

/// AC114 through the game: the balance form saves a file of format 2 with
/// `form` `balance`, `kind` `BAL` and the kinds ticked; on 500 and on no
/// answer the screen shows "Could not send it", the file being saved in
/// each case, with focus on "Try again", which posts the same file again.
#[test]
fn ac114_not_sent_on_500_and_on_no_answer_and_try_again() {
    let (mut rig, _log, data) = rig_on_disk("feedback-not-sent");
    let server = TestServer::start(vec![
        Answer::Status(500),
        Answer::Silent,
        Answer::Status(201),
    ]);
    rig.core
        .set_feedback_service(server.service(Duration::from_millis(600)));
    rig.activate("Send feedback");
    rig.wait_for("Send");
    rig.activate("Balance and units");
    rig.activate("Too strong: Sniper");
    rig.activate("Too strong: Echo");
    rig.activate("Too weak: Chaff");
    rig.activate("Too weak: Echo");
    rig.activate("Send");

    // 500.
    let message = rig.wait_for_text("Could not send it. It is saved as feedback-");
    rig.frames(2);
    assert_eq!(rig.focused.as_deref(), Some("Try again"));
    for shown in ["Try again", "Send on GitHub", "Send it myself", "Done"] {
        assert!(
            rig.control(shown).is_some_and(|control| !control.disabled),
            "{shown}"
        );
    }
    let files = feedback_files(&data);
    assert_eq!(files.len(), 1, "the file is saved all the same");
    let (name, bytes) = files[0].clone();
    assert_eq!(
        message,
        format!("Could not send it. It is saved as {name}.")
    );
    let file = file_of(&bytes);
    assert_eq!(file.format, 2);
    assert_eq!(file.form, Some(FeedbackForm::Balance));
    assert_eq!(file.kind, FeedbackKind::Balance);
    assert_eq!(file.too_strong, [UnitKind::Sniper, UnitKind::Echo]);
    assert_eq!(file.too_weak, [UnitKind::Chaff, UnitKind::Echo]);
    assert_eq!(server.requests().len(), 1);
    assert_eq!(server.requests()[0].file(), bytes);

    // "Try again", and no answer: through Sending, then not sent again.
    rig.activate("Try again");
    assert!(rig.shows("Sending..."));
    assert!(rig.control("Try again").is_none());
    assert!(rig.control("Cancel").is_some_and(|cancel| cancel.disabled));
    assert_eq!(rig.wait_for_text("Could not send it."), message);
    rig.wait_for("Try again");
    assert_eq!(server.requests().len(), 2);

    // "Try again", and 201: the same file, sent.
    rig.activate("Try again");
    rig.wait_for_text("Sent. Thank you. A copy is saved as feedback-");
    let requests = server.requests();
    assert_eq!(requests.len(), 3);
    assert!(requests.iter().all(|request| request.file() == bytes));
    assert_eq!(feedback_files(&data), [(name, bytes)], "still the one file");
    let _ = std::fs::remove_dir_all(&data);
}

/// AC114 and section 10.14, Too large: a saved file that packs to more
/// than 8 MiB is not posted; the screen says so and keeps Send, and after a log is unticked
/// Send saves a new file and sends that (P60.5).
#[test]
fn ac114_a_saved_file_that_packs_to_over_8_mib_is_not_posted() {
    let (mut rig, log, data) = rig_on_disk("feedback-too-large");
    // A match of the last day with a mismatch report of 12 MiB that
    // hardly packs, which a feedback file holds whole.
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    std::fs::write(
        data.join("matches")
            .join(format!("match-{stamp}-0a010203.mgm")),
        b"not a match file",
    )
    .unwrap();
    std::fs::create_dir_all(data.join("reports")).unwrap();
    std::fs::write(
        data.join("reports").join("mismatch-0a010203-r1-a0.json"),
        crate::upload::test_support::noise(12 * 1024 * 1024),
    )
    .unwrap();
    let server = TestServer::start(vec![Answer::Status(201)]);
    rig.core
        .set_feedback_service(server.service(Duration::from_secs(20)));
    rig.activate("Send feedback");
    rig.wait_for("Send");
    rig.activate("Report a problem");
    rig.activate("Bug");
    let report_box = rig
        .labels()
        .into_iter()
        .find(|label| label.starts_with("Mismatch report: mismatch-0a010203-r1-a0.json"))
        .map(str::to_string)
        .expect("the report is offered");
    rig.activate("Send");
    let message = rig.wait_for_text("Saved as feedback-");
    assert!(
        message.ends_with(
            ", but it is too large to send. Send it yourself, or untick a log and send again."
        ),
        "{message}"
    );
    for shown in ["Send", "Send on GitHub", "Send it myself", "Done"] {
        assert!(
            rig.control(shown).is_some_and(|control| !control.disabled),
            "{shown}"
        );
    }
    assert!(rig.control("Save only").is_none());
    assert!(rig.control("Cancel").is_none());
    assert!(
        server.requests().is_empty(),
        "a file that packs to over 8 MiB is not posted"
    );
    let files = feedback_files(&data);
    assert_eq!(files.len(), 1);
    assert!(files[0].1.len() > 8 * 1024 * 1024);
    // No event for a file that was not sent.
    log.flush();
    let events_name = names_in(&data.join("logs"))
        .into_iter()
        .find(|name| name.starts_with("events-"))
        .expect("the event log");
    let events = std::fs::read_to_string(data.join("logs").join(&events_name)).unwrap();
    assert!(!events.contains("\"feedback_sent\""));

    // Untick the report and send again: a new file, which is sent.
    rig.activate(&report_box);
    rig.activate("Send");
    rig.wait_for_text("Sent. Thank you. A copy is saved as feedback-");
    let files = feedback_files(&data);
    assert_eq!(files.len(), 2, "Send saved a new file");
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let small = files
        .iter()
        .find(|(_, bytes)| bytes.len() < 8 * 1024 * 1024)
        .expect("the new file");
    assert_eq!(requests[0].file(), small.1);
    assert_eq!(file_of(&small.1).kind, FeedbackKind::Bug);
    let _ = std::fs::remove_dir_all(&data);
}

/// Section 10.14, "Save only": the file is saved and nothing is posted,
/// though the build has a service.
#[test]
fn section_10_14_save_only_posts_nothing() {
    let (mut rig, _log, data) = rig_on_disk("feedback-save-only");
    let server = TestServer::start(vec![Answer::Status(201)]);
    rig.core
        .set_feedback_service(server.service(Duration::from_secs(20)));
    rig.activate("Send feedback");
    rig.wait_for("Save only");
    rig.activate("Look: 2");
    rig.activate("Save only");
    rig.wait_for_text("Saved as feedback-");
    rig.frames(2);
    assert_eq!(rig.focused.as_deref(), Some("Send on GitHub"));
    assert!(rig.control("Try again").is_none());
    rig.frames(20);
    assert!(server.requests().is_empty());
    assert_eq!(feedback_files(&data).len(), 1);
    rig.activate("Done");
    rig.wait_for("Host match");
    assert!(server.requests().is_empty());
    let _ = std::fs::remove_dir_all(&data);
}

/// Section 10.14, Not saved: "The file could not be saved.", and nothing
/// is uploaded; with no file to offer, "No logs to attach."
#[test]
fn section_10_14_a_file_that_cannot_be_saved() {
    let log = Arc::new(Recording {
        feedback_fails: true,
        ..Recording::default()
    });
    let server = TestServer::start(vec![Answer::Status(201)]);
    let mut rig = rig_with(log.clone(), |_| {});
    rig.core
        .set_feedback_service(server.service(Duration::from_secs(20)));
    rig.activate("Send feedback");
    rig.wait_for("Send");
    assert!(rig.shows("No logs to attach."));
    rig.activate("Fun: 1, Poor");
    rig.activate("Send");
    rig.wait_for_text("The file could not be saved.");
    assert!(rig.control("Send").is_some_and(|send| !send.disabled));
    assert_eq!(requests(&log).len(), 1);
    assert!(server.requests().is_empty());
    assert!(
        !log.events()
            .iter()
            .any(|event| matches!(event.kind, EventKind::FeedbackSent { .. }))
    );
}

/// AC71, sections 10.2 and 13.1 (Q230): after a run that did not close
/// cleanly the main menu says so, and its "Send feedback" opens the screen
/// on "Report a problem" with About "Crash or freeze" for that run; the
/// offer goes once the player leaves the main menu. A clean close deletes
/// the marker, once.
#[test]
fn section_10_2_the_crash_offer_and_the_marker() {
    let log = Arc::new(Recording::default());
    let mut rig = rig_with(log.clone(), |config| {
        config.unclean_exit = Some(Some(STARTED.to_string()));
        config.running_marker = true;
    });
    rig.core.set_feedback_service(no_service());
    assert!(rig.shows("The game closed unexpectedly last time."));
    // Both "Send feedback" buttons get the click; the crash offer's, above,
    // is carried out first.
    rig.activate("Send feedback");
    rig.wait_for("Save");
    assert!(rig.shows("What happened"), "the problem form");
    assert!(rig.control("Save").is_some_and(|save| !save.disabled));
    rig.activate("Save");
    rig.wait_for_text("Saved as ");
    let request = requests(&log).pop().expect("a save");
    assert_eq!(request.form, FeedbackForm::Problem);
    assert_eq!(request.kind, FeedbackKind::Crash);
    assert_eq!(request.screen, FeedbackScreen::Other);
    assert!(request.after_crash);
    assert_eq!(request.match_id, None);
    assert_eq!(request.graphics_backend, GraphicsBackend::None);

    rig.core.close_cleanly();
    rig.core.close_cleanly();
    let cleared = log
        .entries()
        .into_iter()
        .filter(|entry| *entry == Entry::ClearedRunning)
        .count();
    assert_eq!(cleared, 1);

    // The offer stays until the player leaves the main menu.
    let mut rig = rig_with(Arc::new(Recording::default()), |config| {
        config.unclean_exit = Some(None);
    });
    assert!(rig.shows("The game closed unexpectedly last time."));
    rig.start_match_against_the_ai();
    assert!(!rig.core.crash_offer);
}

/// Without a marker written (a replay, the bench scene), a clean close
/// deletes nothing.
#[test]
fn section_13_1_no_marker_nothing_to_delete() {
    let (mut rig, log) = recording_rig();
    assert!(!rig.shows("The game closed unexpectedly last time."));
    rig.core.close_cleanly();
    assert!(!log.entries().contains(&Entry::ClearedRunning));
}

/// Section 10.14 (Q229): F8 opens the screen in a match against the AI,
/// which keeps running; a form's `screen` is the screen it was opened over
/// and the file is of that match and round. Under the escape menu F8 opens
/// it too, and Cancel returns to the menu.
#[test]
fn section_10_14_f8_in_a_match() {
    let (mut rig, log) = recording_rig();
    rig.core.set_feedback_service(no_service());
    rig.start_match_against_the_ai();
    let match_id = rig.match_id();
    let _ = rig.press("F8", egui::Key::F8, false);
    rig.wait_for("Save");
    assert!(!rig.paused(), "the match keeps running");
    rig.activate("Report a problem");
    rig.activate("Bug");
    rig.activate("Save");
    rig.wait_for_text("Saved as ");
    let request = requests(&log).pop().expect("a save");
    assert_eq!(request.form, FeedbackForm::Problem);
    assert_eq!(request.screen, FeedbackScreen::Build);
    assert_eq!(request.match_id, Some(match_id));
    assert_eq!(request.round, Some(1));
    assert!(!request.after_crash);
    rig.activate("Done");
    rig.frames(2);
    assert!(rig.control("Save").is_none());

    // The experience form is of the screen it was opened over too.
    let _ = rig.press("F8", egui::Key::F8, false);
    rig.wait_for("Save");
    rig.activate("Fun: 3");
    rig.activate("Save");
    rig.wait_for_text("Saved as ");
    let request = requests(&log).pop().expect("a save");
    assert_eq!(request.form, FeedbackForm::Experience);
    assert_eq!(request.screen, FeedbackScreen::Build);
    assert_eq!(request.match_id, Some(match_id));
    rig.activate("Done");
    rig.frames(2);

    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Resume");
    let _ = rig.press("F8", egui::Key::F8, false);
    rig.wait_for("Save");
    assert!(rig.control("Resume").is_none());
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Resume");
    assert!(rig.paused(), "the escape menu still pauses the match");
}
