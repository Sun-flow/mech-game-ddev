//! The running log (SPECS.md sections 13.2 to 13.4).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 8 fills them"
)]

use std::path::PathBuf;

use protocol::{EventLevel, GameEvent, MatchId, MismatchReport};

use crate::folders::DataFolders;

/// The diagnostics level of our own crates (section 12.11). Output from
/// other crates stays at warn.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum DiagLevel {
    /// "error".
    Error,
    /// "warn".
    Warn,
    /// "info".
    Info,
    /// "debug".
    Debug,
}

/// The logging levels of the settings. A change takes effect when it is
/// applied.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Levels {
    /// The game event level.
    pub event_level: EventLevel,
    /// The diagnostics level of our own crates.
    pub diag_level: DiagLevel,
    /// Network diagnostics: off drops the output of the network library and
    /// the crates it brings in entirely, because their lines can hold
    /// addresses at any level; on logs them at debug.
    pub network_diagnostics: bool,
}

/// What a running copy of the game starts its log with.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct LogConfig {
    /// The instance name asked for with `--instance` (letters, digits and
    /// hyphens; default `main`).
    pub instance: String,
    /// The log folder from the settings or `--log-dir`; `None` is the
    /// default folder.
    pub log_dir: Option<PathBuf>,
    /// The levels.
    pub levels: Levels,
}

/// The log of one running copy: two files in the log folder, the match files
/// and the reports, all written by a background thread (LG1).
///
/// It can be shared between threads: the worker thread of section 5.3 hands
/// it the finished report.
#[derive(Debug)]
pub struct GameLog {
    _private: (),
}

impl GameLog {
    /// Starts the log: finds the folders, takes the lock on
    /// `logs/INSTANCE.lock` (trying `INSTANCE-2`, `INSTANCE-3`, and so on
    /// when another copy holds it), deletes log files whose name carries a
    /// date more than 14 days old, keeps the 20 newest match files, opens
    /// today's event and diagnostics files, and sends `tracing` output and
    /// the dependencies' `log` output to the diagnostics file.
    pub fn start(config: LogConfig) -> std::io::Result<GameLog> {
        todo!()
    }

    /// As [`GameLog::start`], in the folders given instead of the per-user
    /// ones; `config.log_dir` is not read. For tests and the harness, which
    /// must not write into the real data folder.
    pub fn start_in(folders: DataFolders, config: LogConfig) -> std::io::Result<GameLog> {
        todo!()
    }

    /// The instance name this copy ended up with: the one in its file names
    /// and its events (LG4).
    pub fn instance(&self) -> &str {
        todo!()
    }

    /// The folders in use.
    pub fn folders(&self) -> &DataFolders {
        todo!()
    }

    /// Applies changed levels.
    pub fn set_levels(&self, levels: Levels) {
        todo!()
    }

    /// Writes one game event as a line of
    /// `events-YYYYMMDD-INSTANCE.jsonl`, adding `t` (UTC time, RFC 3339 with
    /// milliseconds) and `instance`. A detail event is dropped at the normal
    /// level.
    pub fn event(&self, event: GameEvent) {
        todo!()
    }

    /// Writes the match file of a match: the whole file again, to a
    /// temporary file that then replaces it. `bytes` is the file as
    /// `protocol::match_file::encode_match_file` gives it. The file's name is
    /// `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm`: the UTC start time of the match,
    /// which is when this log was handed that match's `match_started` event,
    /// and the first 8 hexadecimal digits of the match ID. A
    /// `match_file_saved` event follows each write.
    pub fn save_match_file(&self, match_id: MatchId, bytes: Vec<u8>) {
        todo!()
    }

    /// "Save match file": moves the file of a match to `matches/kept/`. A
    /// `match_file_saved` event follows.
    pub fn keep_match_file(&self, match_id: MatchId) {
        todo!()
    }

    /// Writes a mismatch report as
    /// `reports/mismatch-XXXXXXXX-rN-aM.json`
    /// (`protocol::report::report_file_name`).
    pub fn save_report(&self, report: MismatchReport) {
        todo!()
    }

    /// Waits until the background thread has written everything handed to
    /// the log so far. Called before the program exits, and by tests.
    pub fn flush(&self) {
        todo!()
    }
}
