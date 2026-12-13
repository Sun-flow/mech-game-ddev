//! SPECS.md section 10.16 through the whole frame: the Replays screen reads
//! the data folder, watches a match from it, comes back to it after the
//! replay, and saves a recent match.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui_winit::egui;
use protocol::EventKind;
use protocol::match_file::encode_match_file;
use session::view::{Place, PlayMode};

use super::Rig;
use super::tools::{LONG_FRAME_US, one_round_file};
use crate::logsink::test_support::{Recording, temp_folder};

/// The name a match file of the tests has in `matches/`.
const FILE: &str = "match-20261213-140500-0a0a0a0a.mgm";

/// A game on a recording log whose data folder holds one recent match.
fn rig_with_a_recent_match(name: &str) -> (Rig, Arc<Recording>, gamelog::DataFolders) {
    let data = temp_folder(name);
    let matches = data.join("matches");
    let folders = gamelog::DataFolders {
        data: data.clone(),
        logs: data.join("logs"),
        kept: matches.join("kept"),
        matches,
        reports: data.join("reports"),
        feedback: data.join("feedback"),
    };
    std::fs::create_dir_all(&folders.matches).expect("matches/ in the test folder");
    std::fs::write(
        folders.matches.join(FILE),
        encode_match_file(&one_round_file()),
    )
    .expect("a match file in the test folder");
    let log = Arc::new(Recording {
        folders: Some(folders.clone()),
        ..Recording::default()
    });
    (Rig::new(log.clone(), None), log, folders)
}

impl Rig {
    /// The label of the first control whose label holds `part`.
    fn label_holding(&self, part: &str) -> Option<String> {
        self.controls
            .iter()
            .find(|control| control.label.contains(part))
            .map(|control| control.label.clone())
    }

    /// Frames until a control whose label holds `part` is shown, as the
    /// worker thread reads the folder.
    fn wait_for_label_holding(&mut self, part: &str) -> String {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            if let Some(label) = self.label_holding(part) {
                return label;
            }
            self.frame();
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("no control holding {part:?} among {:?}", self.labels());
    }

    /// Frames until the text is shown.
    fn wait_for_shown(&mut self, text: &str) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            if self.shows(text) {
                return;
            }
            self.frame();
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("no text {text:?} among {:?}", self.texts);
    }

    /// Main menu, Replays, and frames until the recent match is listed.
    fn open_replays(&mut self) -> String {
        self.activate("Replays");
        self.wait_for("Watch");
        self.wait_for_label_holding("Player 1 vs Player 2")
    }

    /// Whether the replay is on screen.
    fn in_replay(&self) -> bool {
        matches!(
            &crate::tools::current_view(&self.core.tools, &self.core.session).place,
            Place::Match(in_match) if in_match.mode == PlayMode::Replay
        )
    }

    /// Whether the Replays screen is on screen: its Watch, and not the main
    /// menu's Host match under it.
    fn on_replays(&self) -> bool {
        self.control("Watch").is_some() && self.control("Host match").is_none()
    }
}

fn remove(folders: &gamelog::DataFolders) {
    let _ = std::fs::remove_dir_all(&folders.data);
}

fn kept_path(folders: &gamelog::DataFolders) -> PathBuf {
    folders.kept.join(FILE)
}

/// Section 10.16: the screen lists `matches/` with the match's row; Watch
/// plays it, and Game over's "Back to replays" returns to the screen,
/// whose Back leads to the main menu.
#[test]
fn section_10_16_watch_a_listed_match_and_come_back_to_the_list() {
    let (mut rig, log, folders) = rig_with_a_recent_match("replays-watch");
    let row = rig.open_replays();
    assert!(row.contains("1 round"), "{row}");
    assert!(rig.shows("Recent"), "{:?}", rig.texts);

    rig.activate("Watch");
    assert!(rig.in_replay());
    assert!(rig.core.tools.replay_from_list());
    for _ in 0..2_000 {
        if rig.control("Continue").is_some() {
            break;
        }
        rig.frame_after(LONG_FRAME_US);
    }
    rig.activate("Continue");
    rig.wait_for("Back to replays");
    assert!(rig.control("Main menu").is_none());
    rig.activate("Back to replays");
    assert!(!rig.in_replay());
    rig.wait_for("Watch");
    assert!(rig.on_replays(), "{:?}", rig.labels());
    assert!(!rig.core.match_file_unreadable);

    rig.activate("Back");
    rig.wait_for("Host match");
    // Watching plays no match of the session: nothing is logged for it.
    assert!(
        log.events()
            .iter()
            .all(|event| event.kind.name() != "match_started")
    );
    remove(&folders);
}

/// Section 10.16: Enter on a row watches it, and the escape menu's "Leave
/// replay" also returns to the Replays screen.
#[test]
fn section_10_16_leave_replay_returns_to_the_list() {
    let (mut rig, _log, folders) = rig_with_a_recent_match("replays-leave");
    let row = rig.open_replays();
    // An accessibility Click is a keyboard activation: it watches the row.
    rig.activate(&row);
    assert!(rig.in_replay());
    rig.frames(2);
    let _ = rig.press("Escape", egui::Key::Escape, false);
    rig.wait_for("Leave replay");
    rig.activate("Leave replay");
    assert!(!rig.in_replay());
    rig.wait_for("Watch");
    assert!(rig.on_replays(), "{:?}", rig.labels());
    remove(&folders);
}

/// Section 10.16: a file that cannot be read when Watch is pressed leaves
/// the player on the Replays screen with "That match file could not be
/// read.", not on the main menu.
#[test]
fn section_10_16_a_file_gone_since_the_list_was_read() {
    let (mut rig, _log, folders) = rig_with_a_recent_match("replays-gone");
    rig.open_replays();
    std::fs::remove_file(folders.matches.join(FILE)).expect("the file to remove");
    rig.activate("Watch");
    assert!(!rig.in_replay());
    rig.wait_for_shown("That match file could not be read.");
    assert!(rig.on_replays(), "{:?}", rig.labels());
    assert!(!rig.core.match_file_unreadable);
    // The list is read again, without the file.
    rig.wait_for_shown("No recent matches yet.");
    remove(&folders);
}

/// Section 10.16: Save moves a recent match to `matches/kept/`, writes
/// `match_file_saved`, and the row is then listed under Saved.
#[test]
fn section_10_16_save_keeps_a_recent_match() {
    let (mut rig, log, folders) = rig_with_a_recent_match("replays-save");
    rig.open_replays();
    rig.activate("Save");
    let start = Instant::now();
    while !kept_path(&folders).exists() && start.elapsed() < Duration::from_secs(20) {
        rig.frame();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(kept_path(&folders).exists());
    assert!(!folders.matches.join(FILE).exists());
    // The list is read again: the match is under Saved, and Recent is empty.
    rig.wait_for_shown("No recent matches yet.");
    assert!(!rig.shows("No saved matches yet."), "{:?}", rig.texts);
    rig.wait_for_label_holding("Player 1 vs Player 2");
    // A saved row has no Save.
    rig.frames(2);
    assert!(
        rig.control("Save").is_none_or(|save| save.disabled),
        "{:?}",
        rig.labels()
    );
    let saved: Vec<String> = log
        .events()
        .into_iter()
        .filter_map(|event| match event.kind {
            EventKind::MatchFileSaved { file } => Some(file),
            _ => None,
        })
        .collect();
    assert_eq!(saved, vec![FILE.to_string()]);
    remove(&folders);
}

/// Section 10.16: with no data folder the screen lists nothing and still
/// returns to the main menu.
#[test]
fn section_10_16_no_data_folder_lists_nothing() {
    let (mut rig, _log) = super::recording_rig();
    rig.activate("Replays");
    rig.wait_for_shown("No recent matches yet.");
    assert!(rig.shows("No saved matches yet."), "{:?}", rig.texts);
    assert!(rig.control("Watch").is_none_or(|watch| watch.disabled));
    rig.activate("Back");
    rig.wait_for("Host match");
}
