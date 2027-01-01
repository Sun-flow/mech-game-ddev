//! The log as `game` sees it (SPECS.md sections 5.4, 13.2 and 13.3): where
//! game events, match files and reports are handed over. The real log is
//! `gamelog`'s; a game whose log could not start carries on without one.

use std::io;
use std::path::PathBuf;

use gamelog::feedback::{FeedbackRequest, SavedFeedback};
use gamelog::{DataFolders, Levels};
use protocol::{EventLevel, GameEvent, MatchFile, MatchId, MismatchReport};
use settings::LoggingSettings;

#[cfg(test)]
mod tests;

/// Where `game` hands what is written to the data folder.
pub trait LogSink: Send + Sync {
    /// Writes one game event.
    fn event(&self, event: GameEvent);
    /// Writes a match's file again, under a name the log gives it.
    fn save_match_file(&self, file: MatchFile);
    /// "Save match file": moves a match's file to `matches/kept/` and gives
    /// the file's name, never its path.
    fn keep_match_file(&self, match_id: MatchId) -> Option<String>;
    /// Writes a mismatch report.
    fn save_report(&self, report: MismatchReport);
    /// Applies changed levels.
    fn set_levels(&self, levels: Levels);
    /// The folder that holds `logs`, `matches` and `reports`.
    fn data_folder(&self) -> Option<PathBuf>;
    /// Waits until everything handed over is written.
    fn flush(&self);
    /// The instance name this copy ended up with (section 13.1).
    fn instance(&self) -> String;
    /// The folders of the data folder, when there is one.
    fn folders(&self) -> Option<DataFolders>;
    /// Section 13.10: builds and writes a feedback file on the calling
    /// thread, and writes `feedback_saved`.
    fn save_feedback(&self, request: &FeedbackRequest) -> io::Result<SavedFeedback>;
    /// Section 13.1: writes `logs/INSTANCE.running`; gives what a file left
    /// by a run that did not close cleanly held, if there was one.
    fn mark_running(&self) -> Option<Option<String>>;
    /// Section 13.1: deletes `logs/INSTANCE.running` at a clean close.
    fn clear_running(&self);
}

/// No log: the data folder could not be found or opened.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLog;

/// The log in the data folder.
#[derive(Debug)]
pub struct FileLog(gamelog::GameLog);

/// Section 5.4, step 2: hands the game events and the match files of one
/// update to the log: the events first, in order, then the files. A match's
/// `match_started` therefore reaches the log before its first file, whose
/// start time is when the log was handed that event (section 13.3).
///
/// The `match_file_saved` event of section 13.2 is written by the log
/// itself after each write.
pub fn hand_to_log(log: &dyn LogSink, game_events: Vec<GameEvent>, match_files: Vec<MatchFile>) {
    for event in game_events {
        log.event(event);
    }
    for file in match_files {
        log.save_match_file(file);
    }
}

/// The log's levels for the logging settings (section 12.11).
pub fn levels_of(logging: &LoggingSettings) -> Levels {
    Levels {
        event_level: match logging.event_level {
            settings::EventLevel::Normal => EventLevel::Normal,
            settings::EventLevel::Detail => EventLevel::Detail,
        },
        diag_level: match logging.diag_level {
            settings::DiagLevel::Error => gamelog::DiagLevel::Error,
            settings::DiagLevel::Warn => gamelog::DiagLevel::Warn,
            settings::DiagLevel::Info => gamelog::DiagLevel::Info,
            settings::DiagLevel::Debug => gamelog::DiagLevel::Debug,
        },
        network_diagnostics: logging.network_diagnostics,
    }
}

/// The log folder (section 13.1): `--log-dir`, which wins, else the
/// `log_dir` key of the settings file, else `None` for the default folder.
pub fn log_dir_of(option: Option<&PathBuf>, logging: &LoggingSettings) -> Option<PathBuf> {
    let from_settings = || (!logging.log_dir.is_empty()).then(|| PathBuf::from(&logging.log_dir));
    option.cloned().or_else(from_settings)
}

impl FileLog {
    /// Wraps a running log.
    pub fn new(log: gamelog::GameLog) -> FileLog {
        FileLog(log)
    }
}

impl LogSink for NoLog {
    fn event(&self, _event: GameEvent) {}
    fn save_match_file(&self, _file: MatchFile) {}
    fn keep_match_file(&self, _match_id: MatchId) -> Option<String> {
        None
    }
    fn save_report(&self, _report: MismatchReport) {}
    fn set_levels(&self, _levels: Levels) {}
    fn data_folder(&self) -> Option<PathBuf> {
        None
    }
    fn flush(&self) {}
    /// The instance asked for is not known here: no log, no file names.
    fn instance(&self) -> String {
        "main".to_string()
    }
    fn folders(&self) -> Option<DataFolders> {
        None
    }
    fn save_feedback(&self, _request: &FeedbackRequest) -> io::Result<SavedFeedback> {
        Err(io::Error::new(io::ErrorKind::NotFound, "no data folder"))
    }
    fn mark_running(&self) -> Option<Option<String>> {
        None
    }
    fn clear_running(&self) {}
}

impl LogSink for FileLog {
    fn event(&self, event: GameEvent) {
        self.0.event(event);
    }
    fn save_match_file(&self, file: MatchFile) {
        self.0.save_match_file(file);
    }
    fn keep_match_file(&self, match_id: MatchId) -> Option<String> {
        self.0.keep_match_file(match_id)
    }
    fn save_report(&self, report: MismatchReport) {
        self.0.save_report(report);
    }
    fn set_levels(&self, levels: Levels) {
        self.0.set_levels(levels);
    }
    fn data_folder(&self) -> Option<PathBuf> {
        Some(self.0.folders().data.clone())
    }
    fn flush(&self) {
        self.0.flush();
    }
    fn instance(&self) -> String {
        self.0.instance().to_string()
    }
    fn folders(&self) -> Option<DataFolders> {
        Some(self.0.folders().clone())
    }
    fn save_feedback(&self, request: &FeedbackRequest) -> io::Result<SavedFeedback> {
        self.0.save_feedback(request)
    }
    fn mark_running(&self) -> Option<Option<String>> {
        self.0.mark_running()
    }
    fn clear_running(&self) {
        self.0.clear_running();
    }
}

/// A log that records what it is handed, and folders for tests.
#[cfg(test)]
pub mod test_support {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::SystemTime;

    use gamelog::feedback::{FeedbackRequest, SavedFeedback, build_feedback, feedback_to_json};
    use gamelog::{DataFolders, GameLog, Levels, LogConfig};
    use protocol::match_file::{FileEndReason, MatchOutcome, OutReason, encode_match_file};
    use protocol::message::MatchSettings;
    use protocol::{EventLevel, GameEvent, MatchFile, MatchId, MismatchReport};

    use super::{FileLog, LogSink};

    /// A match file with nothing in it yet, for the tests of the log, the
    /// worker and the Replays list: a duel of the first settings, not
    /// finished, its identifier sixteen bytes of `id`.
    pub fn match_file(id: u8) -> MatchFile {
        MatchFile {
            game_version: "0.2.0".to_string(),
            match_id: MatchId([id; 16]),
            layout: 0,
            settings: MatchSettings {
                walls: 0,
                draft_ban: false,
                ..MatchSettings::online_start()
            },
            walls_in_use: 0,
            seats: Vec::new(),
            bans: Vec::new(),
            rounds: Vec::new(),
            placings: Vec::new(),
            outcome: MatchOutcome::NotFinished,
            winner_team: 255,
            reason: FileEndReason::None,
            out_slot: 255,
            out_reason: OutReason::None,
            out_at_end: Vec::new(),
            started: 0,
            situation: None,
        }
    }

    /// The diagnostics lines this crate writes on this thread while a test
    /// runs: each line's level and its message. The libraries' own lines, which
    /// reach the subscriber when another test has started the log's bridge, are
    /// the log's to judge by its level rules (section 13.2), not this test's.
    #[derive(Clone, Default)]
    pub struct Lines(pub std::sync::Arc<Mutex<Vec<(tracing::Level, String)>>>);

    impl Lines {
        /// The lines caught so far.
        pub fn written(&self) -> Vec<(tracing::Level, String)> {
            self.0.lock().expect("the lines").clone()
        }
    }

    /// Keeps a line's message.
    struct Message<'a>(&'a mut String);

    impl tracing::field::Visit for Message<'_> {
        fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
            if field.name() == "message" {
                *self.0 = format!("{value:?}");
            } else {
                // A field would be part of the line too: keep it in sight.
                self.0.push_str(&format!(" {}={value:?}", field.name()));
            }
        }
    }

    impl tracing::Subscriber for Lines {
        fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
            let own = module_path!().split("::").next();
            metadata.target().split("::").next() == own
        }

        fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            tracing::span::Id::from_u64(1)
        }

        fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

        fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

        fn event(&self, event: &tracing::Event<'_>) {
            let mut message = String::new();
            event.record(&mut Message(&mut message));
            let line = (*event.metadata().level(), message);
            self.0.lock().expect("the lines").push(line);
        }

        fn enter(&self, _span: &tracing::span::Id) {}

        fn exit(&self, _span: &tracing::span::Id) {}
    }

    /// One thing a log was handed.
    #[derive(Clone, PartialEq, Eq, Debug)]
    pub enum Entry {
        Event(GameEvent),
        MatchFile(MatchId, Vec<u8>),
        Kept(MatchId),
        Report(MismatchReport),
        Levels(Levels),
        Feedback(Box<FeedbackRequest>),
        MarkedRunning,
        ClearedRunning,
    }

    /// A log that keeps what it is handed, in order.
    #[derive(Debug, Default)]
    pub struct Recording {
        pub entries: Mutex<Vec<Entry>>,
        /// What `mark_running` gives: a marker left by a run that did not
        /// close cleanly.
        pub leftover_marker: Option<Option<String>>,
        /// The folders it reports; none by default.
        pub folders: Option<DataFolders>,
        /// Whether a feedback file fails to be written.
        pub feedback_fails: bool,
        /// How many times `flush` was called.
        pub flushes: AtomicU32,
    }

    impl Recording {
        pub fn entries(&self) -> Vec<Entry> {
            self.entries.lock().expect("the recording").clone()
        }

        pub fn events(&self) -> Vec<GameEvent> {
            self.entries()
                .into_iter()
                .filter_map(|entry| match entry {
                    Entry::Event(event) => Some(event),
                    _ => None,
                })
                .collect()
        }

        fn push(&self, entry: Entry) {
            self.entries.lock().expect("the recording").push(entry);
        }
    }

    impl LogSink for Recording {
        fn event(&self, event: GameEvent) {
            self.push(Entry::Event(event));
        }
        fn save_match_file(&self, file: MatchFile) {
            self.push(Entry::MatchFile(file.match_id, encode_match_file(&file)));
        }
        fn keep_match_file(&self, match_id: MatchId) -> Option<String> {
            self.push(Entry::Kept(match_id));
            Some("Kestrel_duel-vs-ai_2026-12-11_v0.7.0.mgm".to_string())
        }
        fn save_report(&self, report: MismatchReport) {
            self.push(Entry::Report(report));
        }
        fn set_levels(&self, levels: Levels) {
            self.push(Entry::Levels(levels));
        }
        fn data_folder(&self) -> Option<PathBuf> {
            Some(PathBuf::from("data-folder"))
        }
        fn flush(&self) {
            self.flushes.fetch_add(1, Ordering::Relaxed);
        }
        fn instance(&self) -> String {
            "main".to_string()
        }
        fn folders(&self) -> Option<DataFolders> {
            self.folders.clone()
        }
        /// Builds the file as the real log does, and names it
        /// `feedback-20261211-101500.json` in `data-folder/feedback`,
        /// without writing it.
        fn save_feedback(&self, request: &FeedbackRequest) -> io::Result<SavedFeedback> {
            self.push(Entry::Feedback(Box::new(request.clone())));
            if self.feedback_fails {
                return Err(io::Error::other("the test's log fails"));
            }
            let file = build_feedback(request, SystemTime::UNIX_EPOCH);
            let name = "feedback-20261211-101500.json".to_string();
            Ok(SavedFeedback {
                path: PathBuf::from("data-folder").join("feedback").join(&name),
                bytes: u64::try_from(feedback_to_json(&file).len()).unwrap_or(u64::MAX),
                name,
                file,
            })
        }
        fn mark_running(&self) -> Option<Option<String>> {
            self.push(Entry::MarkedRunning);
            self.leftover_marker.clone()
        }
        fn clear_running(&self) {
            self.push(Entry::ClearedRunning);
        }
    }

    /// A fresh, empty folder for one test.
    pub fn temp_folder(name: &str) -> PathBuf {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!(
            "mech-game-test-{}-{}-{name}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the test");
        folder
    }

    impl FileLog {
        /// A real log whose data folder is `data`.
        pub fn start_in(data: &Path, instance: &str) -> std::io::Result<FileLog> {
            let matches = data.join("matches");
            let folders = DataFolders {
                data: data.to_path_buf(),
                logs: data.join("logs"),
                kept: matches.join("kept"),
                matches,
                reports: data.join("reports"),
                feedback: data.join("feedback"),
            };
            let config = LogConfig {
                instance: instance.to_string(),
                log_dir: None,
                levels: Levels {
                    event_level: EventLevel::Normal,
                    diag_level: gamelog::DiagLevel::Warn,
                    network_diagnostics: false,
                },
            };
            GameLog::start_in(folders, config).map(FileLog::new)
        }
    }
}
