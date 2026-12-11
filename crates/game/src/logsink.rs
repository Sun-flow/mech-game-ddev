//! The log as `game` sees it (SPECS.md sections 5.4, 13.2 and 13.3): where
//! game events, match files and reports are handed over. The real log is
//! `gamelog`'s; a game whose log could not start carries on without one.

use std::path::{Path, PathBuf};

use gamelog::Levels;
use protocol::{GameEvent, MatchFile, MatchId, MismatchReport};
use settings::LoggingSettings;

#[cfg(test)]
mod tests;

/// Where `game` hands what is written to the data folder.
pub trait LogSink: Send + Sync {
    /// Writes one game event.
    fn event(&self, event: GameEvent);
    /// Writes a match's file again.
    fn save_match_file(&self, match_id: MatchId, bytes: Vec<u8>);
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
}

/// No log: the data folder could not be found or opened.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLog;

/// The log in the data folder.
#[derive(Debug)]
pub struct FileLog(gamelog::GameLog);

/// Section 5.4, step 2: hands the game events and the match files of one
/// update to the log.
pub fn hand_to_log(log: &dyn LogSink, game_events: Vec<GameEvent>, match_files: Vec<MatchFile>) {
    let _ = (log, game_events, match_files);
    todo!()
}

/// The log's levels for the logging settings.
pub fn levels_of(logging: &LoggingSettings) -> Levels {
    let _ = logging;
    todo!()
}

/// The log folder: `--log-dir`, else the `log_dir` setting, else the default.
pub fn log_dir_of(option: Option<&PathBuf>, logging: &LoggingSettings) -> Option<PathBuf> {
    let _ = (option, logging);
    todo!()
}

/// The name of the kept file of a match in the `kept` folder.
pub fn kept_file_name(kept: &Path, match_id: &MatchId) -> Option<String> {
    let _ = (kept, match_id);
    todo!()
}

impl FileLog {
    /// Wraps a running log.
    pub fn new(log: gamelog::GameLog) -> FileLog {
        FileLog(log)
    }
}

impl LogSink for NoLog {
    fn event(&self, _event: GameEvent) {}
    fn save_match_file(&self, _match_id: MatchId, _bytes: Vec<u8>) {}
    fn keep_match_file(&self, _match_id: MatchId) -> Option<String> {
        None
    }
    fn save_report(&self, _report: MismatchReport) {}
    fn set_levels(&self, _levels: Levels) {}
    fn data_folder(&self) -> Option<PathBuf> {
        None
    }
    fn flush(&self) {}
}

impl LogSink for FileLog {
    fn event(&self, event: GameEvent) {
        self.0.event(event);
    }
    fn save_match_file(&self, match_id: MatchId, bytes: Vec<u8>) {
        self.0.save_match_file(match_id, bytes);
    }
    fn keep_match_file(&self, match_id: MatchId) -> Option<String> {
        let _ = match_id;
        todo!()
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
}

/// A log that records what it is handed, and folders for tests.
#[cfg(test)]
pub mod test_support {
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering};

    use gamelog::{DataFolders, GameLog, Levels, LogConfig};
    use protocol::{EventLevel, GameEvent, MatchId, MismatchReport};

    use super::{FileLog, LogSink};

    /// One thing a log was handed.
    #[derive(Clone, PartialEq, Eq, Debug)]
    pub enum Entry {
        Event(GameEvent),
        MatchFile(MatchId, Vec<u8>),
        Kept(MatchId),
        Report(MismatchReport),
        Levels(Levels),
    }

    /// A log that keeps what it is handed, in order.
    #[derive(Debug, Default)]
    pub struct Recording {
        entries: Mutex<Vec<Entry>>,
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
        fn save_match_file(&self, match_id: MatchId, bytes: Vec<u8>) {
            self.push(Entry::MatchFile(match_id, bytes));
        }
        fn keep_match_file(&self, match_id: MatchId) -> Option<String> {
            self.push(Entry::Kept(match_id));
            Some("match-20261211-101500-00000000.mgm".to_string())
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
        fn flush(&self) {}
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
