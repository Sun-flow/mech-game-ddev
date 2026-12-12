//! SPECS.md sections 10.2, 10.14, 13.1 and 13.10 through the whole frame:
//! the Feedback screen opened from the main menu, the crash offer and F8,
//! the files it offers, the save on the worker thread, the address of a new
//! issue, showing the file, and the marker of a running game.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui_winit::egui;
use gamelog::feedback::{FeedbackRequest, feedback_from_json};
use protocol::feedback::{FeedbackKind, FeedbackScreen, GraphicsBackend};
use protocol::{EventKind, FeedbackFile, GameEvent};
use settings::Settings;

use super::{Effect, Rig, recording_rig};
use crate::core::CoreConfig;
use crate::feedback::REPOSITORY;
use crate::logsink::test_support::{Entry, Recording, temp_folder};
use crate::logsink::{FileLog, LogSink};
use crate::transport::test_support::memory_transports;

/// The start time a marker left by a run that did not close held.
const STARTED: &str = "2026-12-10T08:00:00.000Z";

impl Rig {
    /// Runs frames until the last one showed a text that starts with
    /// `start`, and gives it.
    fn wait_for_text(&mut self, start: &str) -> String {
        for _ in 0..300 {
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
    let mut settings = Settings::default();
    settings.network.display_name = "Player 1".to_string();
    let mut config = CoreConfig {
        game_version: env!("CARGO_PKG_VERSION").to_string(),
        debug_tools: false,
        corrupt_tick: None,
        settings,
        file_bindings: None,
        settings_path: None,
        log_dir_custom: false,
        transports: memory_transports(&net::MemoryNetwork::new(7)),
        unclean_exit: None,
        running_marker: false,
    };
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

/// AC69 and AC70 through the game: from the main menu the form offers
/// today's logs, Save writes one feedback file on the worker thread with
/// the answers and no display name or path, `feedback_saved` is written,
/// focus is on "Send on GitHub", which asks for the browser on a new issue
/// of the repository; "Send it myself" shows the file; Done returns.
#[test]
fn section_10_14_from_the_main_menu_to_a_saved_file_and_its_issue() {
    let (mut rig, log, data) = rig_on_disk("feedback-main-menu");
    rig.core.set_graphics_backend(GraphicsBackend::Vulkan);
    rig.activate("Send feedback");
    rig.wait_for("Save");
    assert!(rig.shows("The game sends nothing. It saves a file, and you choose how to send it."));
    let events_box = rig
        .labels()
        .into_iter()
        .find(|label| label.starts_with("Event log: events-"))
        .map(str::to_string)
        .expect("today's event log is offered");
    assert!(events_box.ends_with("-main.jsonl (1 KB)"), "{events_box}");
    assert!(rig.control("Save").is_some_and(|save| save.disabled));

    rig.activate("Idea");
    rig.activate("Balance: 4");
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
    assert_eq!(file.kind, FeedbackKind::Idea);
    assert_eq!(file.severity, None);
    assert_eq!(file.repeats, None);
    assert_eq!(file.screen, FeedbackScreen::MainMenu);
    assert_eq!(file.ratings.balance, Some(4));
    assert_eq!(file.graphics_backend, GraphicsBackend::Vulkan);
    assert_eq!(file.instance, "main");
    assert_eq!(file.match_id, None);
    assert_eq!(file.round, None);
    assert!(!file.after_crash);
    assert!(file.settings.is_some());
    assert!(file.files.iter().any(|attached| {
        attached.name
            == events_box["Event log: ".len()..]
                .split(' ')
                .next()
                .unwrap_or_default()
    }));
    // AC70: no display name, relay, log folder or path.
    assert!(!text.contains("Player 1"));
    assert!(!text.contains("display_name"));
    assert!(!text.contains("log_dir"));
    assert!(!text.contains("relay"));
    assert!(!text.contains(&data.to_string_lossy().into_owned()));

    // `feedback_saved`, with the file's name.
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
        "{REPOSITORY}/issues/new?title=%5BIDEA%5D%20main_menu%2C%20version%20{}&body=",
        env!("CARGO_PKG_VERSION")
    )));
    assert!(address.contains("rating%20balance%20%7C%204"), "{address}");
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

/// Section 10.14, Not saved: "The file could not be saved."; with no file
/// to offer, "No logs to attach."
#[test]
fn section_10_14_a_file_that_cannot_be_saved() {
    let log = Arc::new(Recording {
        feedback_fails: true,
        ..Recording::default()
    });
    let mut rig = rig_with(log.clone(), |_| {});
    rig.activate("Send feedback");
    rig.wait_for("Save");
    assert!(rig.shows("No logs to attach."));
    rig.activate("General");
    rig.activate("Save");
    rig.wait_for_text("The file could not be saved.");
    assert!(rig.control("Save").is_some_and(|save| !save.disabled));
    assert_eq!(requests(&log).len(), 1);
}

/// AC71, section 13.1 (Q230): after a run that did not close cleanly the
/// main menu says so, and its "Send feedback" opens the form with About
/// "Crash or freeze" for that run; the offer goes once the player leaves
/// the main menu. A clean close deletes the marker, once.
#[test]
fn section_10_2_the_crash_offer_and_the_marker() {
    let log = Arc::new(Recording::default());
    let mut rig = rig_with(log.clone(), |config| {
        config.unclean_exit = Some(Some(STARTED.to_string()));
        config.running_marker = true;
    });
    assert!(rig.shows("The game closed unexpectedly last time."));
    // Both "Send feedback" buttons get the click; the crash offer's, above,
    // is carried out first.
    rig.activate("Send feedback");
    rig.wait_for("Save");
    assert!(rig.control("Save").is_some_and(|save| !save.disabled));
    rig.activate("Save");
    rig.wait_for_text("Saved as ");
    let request = requests(&log).pop().expect("a save");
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

/// Section 10.14 (Q229): F8 opens the form in a match against the AI, which
/// keeps running; Where is the screen it was opened over and the file is of
/// that match and round. Under the escape menu F8 opens it too, and Cancel
/// returns to the menu.
#[test]
fn section_10_14_f8_in_a_match() {
    let (mut rig, log) = recording_rig();
    rig.start_match_against_the_ai();
    let match_id = rig.match_id();
    let _ = rig.press("F8", egui::Key::F8, false);
    rig.wait_for("Save");
    assert!(!rig.paused(), "the match keeps running");
    rig.activate("Bug");
    rig.activate("Save");
    rig.wait_for_text("Saved as ");
    let request = requests(&log).pop().expect("a save");
    assert_eq!(request.screen, FeedbackScreen::Build);
    assert_eq!(request.match_id, Some(match_id));
    assert_eq!(request.round, Some(1));
    assert!(!request.after_crash);
    rig.activate("Done");
    rig.frames(2);
    assert!(rig.control("Save").is_none());

    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Resume");
    let _ = rig.press("F8", egui::Key::F8, false);
    rig.wait_for("Save");
    assert!(rig.control("Resume").is_none());
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Resume");
    assert!(rig.paused(), "the escape menu still pauses the match");
}
