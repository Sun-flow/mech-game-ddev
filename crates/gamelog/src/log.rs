//! The running log (SPECS.md sections 13.2 to 13.4).
//!
//! Everything a log writes goes through one background thread, in the order
//! it was handed over: event lines, diagnostics lines, match files and
//! reports. The `tracing` subscriber can be installed only once in a
//! process, so it is installed by the first log that starts and sends its
//! lines to the newest log still running (see [`diagnostics`]).

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, PoisonError, RwLock};
use std::thread::{self, JoinHandle};
use std::time::SystemTime;

use chrono::Local;
use protocol::match_file::encode_match_file;
use protocol::report::report_file_name;
use protocol::{
    EventContext, EventKind, EventLevel, GameEvent, MatchFile, MatchId, MismatchReport,
};
use serde_json::Value;

use crate::folders::DataFolders;

use crate::json::{event_to_json, report_to_json};
use crate::matches;
/// The target this crate's own diagnostics lines are written with.
pub(crate) use diagnostics::OWN_TARGET;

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

/// The levels, shared between the log, its writer thread and the
/// diagnostics subscriber.
type SharedLevels = Arc<RwLock<Levels>>;

fn read_levels(levels: &SharedLevels) -> Levels {
    *levels.read().unwrap_or_else(PoisonError::into_inner)
}

/// The log of one running copy: two files in the log folder, the match files
/// and the reports, all written by a background thread (LG1).
///
/// It can be shared between threads: the worker thread of section 5.3 hands
/// it the finished report.
#[derive(Debug)]
pub struct GameLog {
    instance: String,
    folders: DataFolders,
    levels: SharedLevels,
    jobs: Sender<Job>,
    writer: Option<JoinHandle<()>>,
    diagnostics_route: u64,
    /// Holds the lock on `logs/INSTANCE.lock` while the log runs.
    _instance_lock: File,
}

impl GameLog {
    /// Starts the log: finds the folders, takes the lock on
    /// `logs/INSTANCE.lock` (trying `INSTANCE-2`, `INSTANCE-3`, and so on
    /// when another copy holds it), deletes log files whose name carries a
    /// date more than 14 days old, keeps the 20 newest match files, opens
    /// today's event and diagnostics files, and sends `tracing` output and
    /// the dependencies' `log` output to the diagnostics file.
    pub fn start(config: LogConfig) -> std::io::Result<GameLog> {
        let folders = crate::folders::data_folders(config.log_dir.as_deref()).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "the system gives no per-user data folder",
            )
        })?;
        GameLog::start_in(folders, config)
    }

    /// As [`GameLog::start`], in the folders given instead of the per-user
    /// ones; `config.log_dir` is not read. For tests and the harness, which
    /// must not write into the real data folder.
    pub fn start_in(folders: DataFolders, config: LogConfig) -> std::io::Result<GameLog> {
        names::check_instance_name(&config.instance)?;
        for folder in [
            &folders.logs,
            &folders.matches,
            &folders.kept,
            &folders.reports,
        ] {
            fs::create_dir_all(folder)?;
        }
        let (instance, instance_lock) = lock_instance(&folders.logs, &config.instance)?;
        let now = SystemTime::now();
        files::delete_old_log_files(&folders.logs, clock::days_since_epoch(now));
        matches::keep_newest_match_files(&folders.matches, None);

        let levels = Arc::new(RwLock::new(config.levels));
        let writer = Writer::open(&folders, &instance, Arc::clone(&levels), now)?;
        let (jobs, received_jobs) = mpsc::channel();
        if config.levels.network_diagnostics {
            // Section 13.2: the line comes before any line of the network
            // library, which the diagnostics route lets through.
            let _ = jobs.send(diag_job(crate::feedback::NETWORK_DIAGNOSTICS_MESSAGE));
        }
        let writer = thread::Builder::new()
            .name("gamelog".into())
            .spawn(move || writer.run(&received_jobs))?;
        let diagnostics_route = diagnostics::attach(jobs.clone(), Arc::clone(&levels));
        Ok(GameLog {
            instance,
            folders,
            levels,
            jobs,
            writer: Some(writer),
            diagnostics_route,
            _instance_lock: instance_lock,
        })
    }

    /// The instance name this copy ended up with: the one in its file names
    /// and its events (LG4).
    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// The folders in use.
    pub fn folders(&self) -> &DataFolders {
        &self.folders
    }

    /// Applies changed levels.
    pub fn set_levels(&self, levels: Levels) {
        let mut current = self.levels.write().unwrap_or_else(PoisonError::into_inner);
        if levels.network_diagnostics && !current.network_diagnostics {
            // Section 13.2: the line comes before any line of the network
            // library, which the new levels let through.
            self.send(diag_job(crate::feedback::NETWORK_DIAGNOSTICS_MESSAGE));
        }
        *current = levels;
    }

    /// Writes one game event as a line of
    /// `events-YYYYMMDD-INSTANCE.jsonl`, adding `t` (UTC time, RFC 3339 with
    /// milliseconds) and `instance`. A detail event is dropped at the normal
    /// level.
    pub fn event(&self, event: GameEvent) {
        if event.kind.level() > read_levels(&self.levels).event_level {
            return;
        }
        self.send(Job::Event {
            time: SystemTime::now(),
            event,
        });
    }

    /// Writes the match file of a match: the whole file again, to a
    /// temporary file that then replaces it. Its name says who played, the
    /// mode and the local date (section 13.3), and its field `started` is
    /// filled in: the match started when this log was handed its
    /// `match_started` event. A `match_file_saved` event follows each write.
    pub fn save_match_file(&self, file: MatchFile) {
        self.send(Job::SaveMatch {
            file: Box::new(file),
        });
    }

    /// "Save match file": moves the file of a match to `matches/kept/` and
    /// gives its name, once it is there; a `match_file_saved` event follows.
    /// A file already kept gives its name again; `None` when there is no
    /// file or it could not be moved. The name holds display names: it is
    /// for the player's own screen, never for a log (HR7).
    pub fn keep_match_file(&self, match_id: MatchId) -> Option<String> {
        let (done, wait) = mpsc::channel();
        self.send(Job::KeepMatch { match_id, done });
        // An error means the writer has stopped: nothing was kept.
        wait.recv().ok().flatten()
    }

    /// Writes a mismatch report as
    /// `reports/mismatch-XXXXXXXX-rN-aM.json`, or with `-bB` before the
    /// ending for a board of a round robin
    /// (`protocol::report::report_file_name`).
    pub fn save_report(&self, report: MismatchReport) {
        self.send(Job::SaveReport { report });
    }

    /// Section 13.1, "Did the last run close cleanly": writes
    /// `logs/INSTANCE.running`, holding the UTC start time in the format of
    /// section 13.2. If the file was already there, the previous run of
    /// this instance did not close cleanly: gives back what it held, the
    /// start time when it held one (`Some(None)` when it held none), after
    /// writing the file afresh. `None` when there was no such file.
    pub fn mark_running(&self) -> Option<Option<String>> {
        let path = self.running_path();
        let left = fs::read(&path).ok().map(|bytes| {
            let text = String::from_utf8_lossy(&bytes).trim().to_string();
            crate::feedback::is_log_time(&text).then_some(text)
        });
        let started = clock::rfc3339_millis(SystemTime::now());
        if fs::write(&path, started).is_err() {
            self.warn("the marker of a running game could not be written");
        }
        left
    }

    /// Deletes `logs/INSTANCE.running`: the game closes through Quit or the
    /// window's close button.
    pub fn clear_running(&self) {
        let _ = fs::remove_file(self.running_path());
    }

    /// Section 13.10: builds the feedback file from the answers and the
    /// chosen files and writes it in `feedback/`, on the calling thread (the
    /// worker thread of section 5.3), then writes `feedback_saved`. A file
    /// that cannot be read, or a feedback file that cannot be written, gives
    /// a warn line, with no path in it.
    pub fn save_feedback(
        &self,
        request: &crate::feedback::FeedbackRequest,
    ) -> io::Result<crate::feedback::SavedFeedback> {
        let now = SystemTime::now();
        let (file, unreadable) = crate::feedback::build_feedback_noting(request, now);
        for name in unreadable {
            self.warn(&crate::feedback::unreadable_line(&name));
        }
        let (name, path, bytes) =
            match crate::feedback::write_feedback(&self.folders.feedback, &file, now) {
                Ok(written) => written,
                Err(error) => {
                    self.warn("a feedback file could not be written");
                    return Err(error);
                }
            };
        self.event(GameEvent {
            context: EventContext::default(),
            kind: EventKind::FeedbackSaved {
                file: name.clone(),
                kind: file.kind,
                severity: file.severity,
                screen: file.screen,
                attachments: u32::try_from(file.files.len()).unwrap_or(u32::MAX),
            },
        });
        Ok(crate::feedback::SavedFeedback {
            name,
            path,
            bytes,
            file,
        })
    }

    /// `logs/INSTANCE.running`.
    fn running_path(&self) -> PathBuf {
        self.folders.logs.join(format!("{}.running", self.instance))
    }

    /// Writes a warning of this crate to this log's diagnostics file, if the
    /// diagnostics level lets it through. It names no path.
    fn warn(&self, message: &str) {
        if own_warnings_allowed(&self.levels) {
            self.send(diag_job(message));
        }
    }

    /// Waits until the background thread has written everything handed to
    /// the log so far. Called before the program exits, and by tests.
    pub fn flush(&self) {
        let (done, wait) = mpsc::channel();
        self.send(Job::Flush { done });
        // An error means the writer has stopped: there is nothing to wait for.
        let _ = wait.recv();
    }

    /// Hands a job to the writer thread. A writer that has stopped can do
    /// nothing with it, and a log has nowhere to report that.
    fn send(&self, job: Job) {
        let _ = self.jobs.send(job);
    }
}

impl Drop for GameLog {
    /// Stops sending diagnostics here, writes what is left and stops the
    /// writer; the instance lock is released with the lock file.
    fn drop(&mut self) {
        diagnostics::detach(self.diagnostics_route);
        self.send(Job::Stop);
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

/// Whether the diagnostics level lets a warning of this crate through.
fn own_warnings_allowed(levels: &SharedLevels) -> bool {
    let levels = read_levels(levels);
    diagnostics::allows(&levels, diagnostics::OWN_TARGET, &tracing::Level::WARN)
}

/// A warn line of this crate for the diagnostics file, made now: its time
/// and its text.
fn own_warn_line(message: &str) -> (SystemTime, String) {
    let time = SystemTime::now();
    let line = diagnostics::line(
        time,
        &tracing::Level::WARN,
        diagnostics::OWN_TARGET,
        message,
    );
    (time, line)
}

/// [`own_warn_line`] as a job for the writer.
fn diag_job(message: &str) -> Job {
    let (time, line) = own_warn_line(message);
    Job::Diag { time, line }
}

/// The highest number tried after an instance name that is in use.
const MAX_INSTANCE_NUMBER: u32 = 1_000;

/// Takes the lock on `INSTANCE.lock`, or on `INSTANCE-2.lock`,
/// `INSTANCE-3.lock` and so on when another copy holds it. Gives the name
/// it ended up with and the locked file, which holds the lock while it is
/// open.
fn lock_instance(logs: &Path, wanted: &str) -> io::Result<(String, File)> {
    for number in 1..=MAX_INSTANCE_NUMBER {
        let instance = names::numbered(wanted, number);
        let lock_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(logs.join(format!("{instance}.lock")))?;
        match lock_file.try_lock() {
            Ok(()) => return Ok((instance, lock_file)),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "every instance name tried is in use",
    ))
}

/// The work handed to the writer thread.
enum Job {
    /// A game event, with the time it was handed over.
    Event {
        time: SystemTime,
        event: GameEvent,
    },
    /// A finished diagnostics line, with the time it was made.
    Diag {
        time: SystemTime,
        line: String,
    },
    SaveMatch {
        file: Box<MatchFile>,
    },
    /// Answers on `done` with the name of the file in `matches/kept/`.
    KeepMatch {
        match_id: MatchId,
        done: Sender<Option<String>>,
    },
    SaveReport {
        report: MismatchReport,
    },
    /// Answers on `done` once everything before it is written.
    Flush {
        done: Sender<()>,
    },
    Stop,
}

/// The match file of one match.
struct MatchRecord {
    /// When the match started.
    start: SystemTime,
    /// The file's name, chosen at its first write. It holds display names:
    /// no line of a log may carry it.
    name: Option<String>,
    /// Whether it has been moved to `matches/kept/`.
    kept: bool,
}

impl MatchRecord {
    /// A match that started at `start`, with no file yet.
    fn new(start: SystemTime) -> MatchRecord {
        MatchRecord {
            start,
            name: None,
            kept: false,
        }
    }
}

/// The writer thread's state: the two dated files and the names of the
/// match files of this run.
struct Writer {
    instance: String,
    folders: DataFolders,
    levels: SharedLevels,
    events: files::DatedFile,
    diag: files::DatedFile,
    matches: HashMap<MatchId, MatchRecord>,
}

impl Writer {
    /// Opens today's event and diagnostics files.
    fn open(
        folders: &DataFolders,
        instance: &str,
        levels: SharedLevels,
        now: SystemTime,
    ) -> io::Result<Writer> {
        let mut events = files::DatedFile::new(&folders.logs, names::EVENTS, instance);
        let mut diag = files::DatedFile::new(&folders.logs, names::DIAG, instance);
        events.open_for(now)?;
        diag.open_for(now)?;
        Ok(Writer {
            instance: instance.to_string(),
            folders: folders.clone(),
            levels,
            events,
            diag,
            matches: HashMap::new(),
        })
    }

    /// Does the jobs in order until `Stop`, or until every log handle is
    /// gone. The files are flushed whenever no job is waiting.
    fn run(mut self, jobs: &Receiver<Job>) {
        while let Ok(job) = jobs.recv() {
            let mut running = self.handle(job);
            while running && let Ok(job) = jobs.try_recv() {
                running = self.handle(job);
            }
            self.flush_files();
            if !running {
                return;
            }
        }
        self.flush_files();
    }

    /// Does one job; false for `Stop`.
    fn handle(&mut self, job: Job) -> bool {
        match job {
            Job::Event { time, event } => {
                self.note_match_start(time, &event);
                self.write_event(time, &event);
            }
            Job::Diag { time, line } => self.write_diag(time, &line),
            Job::SaveMatch { file } => self.save_match_file(*file),
            Job::KeepMatch { match_id, done } => {
                let _ = done.send(self.keep_match_file(match_id));
            }
            Job::SaveReport { report } => self.save_report(&report),
            Job::Flush { done } => {
                self.flush_files();
                let _ = done.send(());
            }
            Job::Stop => return false,
        }
        true
    }

    fn flush_files(&mut self) {
        self.events.flush();
        self.diag.flush();
    }

    /// A match started when its `match_started` event was handed to the
    /// log. Each such event begins a file of its own, also
    /// for a match ID this log has met: every run of the tutorial has the
    /// same one (SPECS.md section 10.17), and a later run is not written
    /// over an earlier one's file, kept or not.
    fn note_match_start(&mut self, time: SystemTime, event: &GameEvent) {
        if let (EventKind::MatchStarted { .. }, Some(match_id)) =
            (&event.kind, event.context.match_id)
        {
            self.matches.insert(match_id, MatchRecord::new(time));
        }
    }

    fn write_event(&mut self, time: SystemTime, event: &GameEvent) {
        let line = event_line(time, &self.instance, event);
        if self.events.write_line(time, &line).is_err() {
            self.note_problem("an event line could not be written");
        }
    }

    fn write_diag(&mut self, time: SystemTime, line: &str) {
        // A diagnostics file that cannot be written has nowhere to say so.
        let _ = self.diag.write_line(time, line);
    }

    /// Writes a warning of this crate to the diagnostics file, if the
    /// diagnostics level lets it through. It names no path.
    fn note_problem(&mut self, message: &str) {
        if own_warnings_allowed(&self.levels) {
            let (time, line) = own_warn_line(message);
            self.write_diag(time, &line);
        }
    }

    /// Writes `match_file_saved` for a match file, which the event names by
    /// its match only: the file's name holds display names (HR7).
    fn write_match_file_saved(&mut self, match_id: MatchId, kept: bool) {
        let event = GameEvent {
            context: EventContext {
                match_id: Some(match_id),
                ..EventContext::default()
            },
            kind: EventKind::MatchFileSaved { kept },
        };
        self.write_event(SystemTime::now(), &event);
    }

    /// A match this log has not met yet starts now.
    fn save_match_file(&mut self, mut file: MatchFile) {
        let match_id = file.match_id;
        let record = self
            .matches
            .entry(match_id)
            .or_insert_with(|| MatchRecord::new(SystemTime::now()));
        file.started = clock::millis_since_epoch(record.start);
        if record.name.is_none() {
            let mut folders = matches::saved_folders(&self.folders.kept);
            folders.push(self.folders.matches.clone());
            record.name = matches::free_name(&file, file.started, &Local, |name| {
                folders.iter().any(|folder| folder.join(name).exists())
            });
        }
        let (name, kept) = (record.name.clone(), record.kept);
        let folder = if kept {
            &self.folders.kept
        } else {
            &self.folders.matches
        };
        let written = name.filter(|name| {
            files::write_replacing(&folder.join(name), &encode_match_file(&file)).is_ok()
        });
        match written {
            Some(name) => {
                self.write_match_file_saved(match_id, kept);
                matches::keep_newest_match_files(&self.folders.matches, Some(&name));
            }
            None => self.note_problem("a match file could not be written"),
        }
    }

    /// Gives the name of the file in `matches/kept/`.
    fn keep_match_file(&mut self, match_id: MatchId) -> Option<String> {
        let folders = &self.folders;
        let record = self.matches.get_mut(&match_id);
        let Some((record, name)) = record.and_then(|record| {
            let name = record.name.clone()?;
            Some((record, name))
        }) else {
            self.note_problem("a match file to keep was never written");
            return None;
        };
        if record.kept {
            return Some(name);
        }
        let from = folders.matches.join(&name);
        // The name was free in every folder when the match began to be
        // written; should a file of that name have come to `matches/kept/`
        // since, it is not written over.
        let saved = matches::saved_folders(&folders.kept);
        let free = if folders.kept.join(&name).exists() {
            matches::read(&from).and_then(|file| {
                matches::free_name(&file, file.started, &Local, |name| {
                    saved.iter().any(|folder| folder.join(name).exists())
                })
            })
        } else {
            Some(name)
        };
        let moved = free.filter(|name| {
            fs::create_dir_all(&folders.kept)
                .and_then(|()| fs::rename(&from, folders.kept.join(name)))
                .is_ok()
        });
        if moved.is_some() {
            record.kept = true;
            record.name.clone_from(&moved);
            self.write_match_file_saved(match_id, true);
        } else {
            self.note_problem("a match file could not be moved to kept");
        }
        moved
    }

    fn save_report(&mut self, report: &MismatchReport) {
        let name = report_file_name(&report.match_id, report.round, report.attempt, report.board);
        let text = report_to_json(report).to_string();
        let written = fs::create_dir_all(&self.folders.reports).and_then(|()| {
            files::write_replacing(&self.folders.reports.join(name), text.as_bytes())
        });
        if written.is_err() {
            self.note_problem("a mismatch report could not be written");
        }
    }
}

/// The fields that come first in an event line, after `t`, `ev` and
/// `instance`, so that a person reading the file finds the joining fields
/// in one place.
const LEADING_FIELDS: [&str; 6] = ["ev", "match", "round", "attempt", "tick", "player"];

/// One line of the events file, without its line break: `t`, `ev`,
/// `instance`, the context fields, `player`, then the event's other fields.
fn event_line(time: SystemTime, instance: &str, event: &GameEvent) -> String {
    let mut fields = event_to_json(event);
    let mut line = String::from("{");
    push_json_field(&mut line, "t", &Value::String(clock::rfc3339_millis(time)));
    for (index, name) in LEADING_FIELDS.iter().enumerate() {
        if let Some(value) = fields.remove(*name) {
            push_json_field(&mut line, name, &value);
        }
        if index == 0 {
            push_json_field(&mut line, "instance", &Value::String(instance.to_string()));
        }
    }
    for (name, value) in &fields {
        push_json_field(&mut line, name, value);
    }
    line.push('}');
    line
}

/// Appends `"name":value` to a JSON object being written, after a comma
/// unless it is the first field.
fn push_json_field(line: &mut String, name: &str, value: &Value) {
    if line.len() > 1 {
        line.push(',');
    }
    line.push_str(&Value::String(name.to_string()).to_string());
    line.push(':');
    line.push_str(&value.to_string());
}

/// UTC calendar arithmetic from the wall clock. There is no date library:
/// days are counted from 1970-01-01 with the civil-calendar algorithm of
/// Howard Hinnant (proleptic Gregorian, eras of 400 years).
pub(crate) mod clock {
    use std::time::{SystemTime, UNIX_EPOCH};

    const MILLIS_PER_DAY: u64 = 86_400_000;
    /// Days from 0000-03-01 to 1970-01-01.
    const EPOCH_SHIFT: i64 = 719_468;
    const DAYS_PER_ERA: i64 = 146_097;

    /// A UTC date and time to the millisecond.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) struct UtcTime {
        pub year: i64,
        pub month: i64,
        pub day: i64,
        pub hour: u64,
        pub minute: u64,
        pub second: u64,
        pub millisecond: u64,
    }

    /// Milliseconds since 1970-01-01 UTC; a clock set before then reads 0.
    pub(crate) fn millis_since_epoch(time: SystemTime) -> u64 {
        time.duration_since(UNIX_EPOCH)
            .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or(0)
    }

    /// The UTC day number, counted from 1970-01-01.
    pub(crate) fn days_since_epoch(time: SystemTime) -> i64 {
        i64::try_from(millis_since_epoch(time) / MILLIS_PER_DAY).unwrap_or(i64::MAX)
    }

    /// The year, month and day of a day number.
    pub(crate) fn civil_from_days(days: i64) -> (i64, i64, i64) {
        let shifted = days + EPOCH_SHIFT;
        let era = shifted.div_euclid(DAYS_PER_ERA);
        let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        // Months counted from March, so that February comes last.
        let march_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * march_month + 2) / 5 + 1;
        let month = if march_month < 10 {
            march_month + 3
        } else {
            march_month - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        (year, month, day)
    }

    fn is_leap_year(year: i64) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    fn days_in_month(year: i64, month: i64) -> i64 {
        match month {
            2 if is_leap_year(year) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// The day number of a date, or `None` when it is no date.
    pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> Option<i64> {
        if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        let march_year = if month <= 2 { year - 1 } else { year };
        let era = march_year.div_euclid(400);
        let year_of_era = march_year.rem_euclid(400);
        let march_month = if month > 2 { month - 3 } else { month + 9 };
        let day_of_year = (153 * march_month + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        Some(era * DAYS_PER_ERA + day_of_era - EPOCH_SHIFT)
    }

    /// The UTC date and time of a moment.
    pub(crate) fn utc(time: SystemTime) -> UtcTime {
        utc_of(millis_since_epoch(time))
    }

    /// The UTC date and time of a number of milliseconds since 1970.
    fn utc_of(millis: u64) -> UtcTime {
        let days = i64::try_from(millis / MILLIS_PER_DAY).unwrap_or(i64::MAX);
        let millis_of_day = millis % MILLIS_PER_DAY;
        let (year, month, day) = civil_from_days(days);
        UtcTime {
            year,
            month,
            day,
            hour: millis_of_day / 3_600_000,
            minute: millis_of_day / 60_000 % 60,
            second: millis_of_day / 1_000 % 60,
            millisecond: millis_of_day % 1_000,
        }
    }

    /// `YYYYMMDD` of a day number.
    pub(crate) fn compact_date(days: i64) -> String {
        let (year, month, day) = civil_from_days(days);
        format!("{year:04}{month:02}{day:02}")
    }

    /// `YYYYMMDD-HHMMSS` in UTC.
    pub(crate) fn compact_date_time(time: SystemTime) -> String {
        compact_date_time_of(millis_since_epoch(time))
    }

    /// `YYYYMMDD-HHMMSS` in UTC of a number of milliseconds since 1970.
    pub(crate) fn compact_date_time_of(millis: u64) -> String {
        let utc = utc_of(millis);
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            utc.year, utc.month, utc.day, utc.hour, utc.minute, utc.second
        )
    }

    /// RFC 3339 in UTC with milliseconds: `YYYY-MM-DDTHH:MM:SS.mmmZ`.
    pub(crate) fn rfc3339_millis(time: SystemTime) -> String {
        let utc = utc(time);
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
            utc.year, utc.month, utc.day, utc.hour, utc.minute, utc.second, utc.millisecond
        )
    }

    /// The day number of a `YYYYMMDD` text, or `None` when it is not eight
    /// digits making a date.
    pub(crate) fn parse_compact_date(text: &str) -> Option<i64> {
        if text.len() != 8 || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
        days_from_civil(number(0..4)?, number(4..6)?, number(6..8)?)
    }
}

/// The names of instances and files.
pub(crate) mod names {
    use std::io;

    use super::clock;

    /// Whether a name is an instance name: letters, digits and hyphens.
    pub(crate) fn is_instance_name(name: &str) -> bool {
        !name.is_empty()
            && name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-')
    }

    /// An instance name goes into file names, so any other name is refused.
    pub(crate) fn check_instance_name(name: &str) -> io::Result<()> {
        if is_instance_name(name) {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "an instance name has letters, digits and hyphens only",
            ))
        }
    }

    /// `NAME` for the first number, then `NAME-2`, `NAME-3` and so on: an
    /// instance name whose lock another copy holds, and a feedback file
    /// whose second is taken.
    pub(crate) fn numbered(name: &str, number: u32) -> String {
        if number <= 1 {
            name.to_string()
        } else {
            format!("{name}-{number}")
        }
    }

    /// Whether a text is one or more digits and nothing else.
    pub(crate) fn is_digits(text: &str) -> bool {
        !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
    }

    /// Whether a text has the form of the first 8 hex digits of a match ID,
    /// as the names of match files and mismatch reports carry them.
    pub(crate) fn is_short_id(text: &str) -> bool {
        text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
    }

    /// One of the two dated files of the log folder: the `PREFIX` and the
    /// `EXTENSION` of its name, `PREFIX-YYYYMMDD-INSTANCE.EXTENSION`.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) struct DatedName {
        pub prefix: &'static str,
        pub extension: &'static str,
    }

    /// The event log, `events-YYYYMMDD-INSTANCE.jsonl`.
    pub(crate) const EVENTS: DatedName = DatedName {
        prefix: "events",
        extension: "jsonl",
    };

    /// The diagnostics log, `diag-YYYYMMDD-INSTANCE.log`.
    pub(crate) const DIAG: DatedName = DatedName {
        prefix: "diag",
        extension: "log",
    };

    impl DatedName {
        /// The file's name for a day and an instance.
        pub(crate) fn file_name(self, days: i64, instance: &str) -> String {
            let DatedName { prefix, extension } = self;
            format!(
                "{prefix}-{}-{instance}.{extension}",
                clock::compact_date(days)
            )
        }

        /// The day in a name of this file; `None` for any other name.
        fn day_of(self, name: &str) -> Option<i64> {
            let dated = name
                .strip_prefix(self.prefix)?
                .strip_prefix('-')?
                .strip_suffix(self.extension)?
                .strip_suffix('.')?;
            let (date, instance) = dated.split_once('-')?;
            if !is_instance_name(instance) {
                return None;
            }
            clock::parse_compact_date(date)
        }
    }

    /// The day in the name of one of our log files,
    /// `events-YYYYMMDD-INSTANCE.jsonl` or `diag-YYYYMMDD-INSTANCE.log`;
    /// `None` for any other name.
    pub(crate) fn log_file_day(name: &str) -> Option<i64> {
        EVENTS.day_of(name).or_else(|| DIAG.day_of(name))
    }

    /// A match file's name of the older form, taken apart (SPECS.md section
    /// 13.3, Q390): `match-`, the 8 digits of a date, `-`, the 6 digits of a
    /// time of day, `-`, 8 hexadecimal digits in either letter case, and
    /// `.mgm`. Builds up to 0.6.1 named match files so, and a match file
    /// inside a feedback file still is (section 13.10).
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) struct MatchFileName<'a> {
        date: &'a str,
        time: &'a str,
        id: &'a str,
    }

    impl<'a> MatchFileName<'a> {
        /// The parts of `name`; `None` for a name of any other form.
        pub(crate) fn parse(name: &'a str) -> Option<MatchFileName<'a>> {
            let stem = name.strip_prefix("match-")?.strip_suffix(".mgm")?;
            let mut parts = stem.split('-');
            let (date, time, id) = (parts.next()?, parts.next()?, parts.next()?);
            let parsed = MatchFileName { date, time, id };
            let well_formed = parts.next().is_none()
                && clock::parse_compact_date(date).is_some()
                && time.len() == 6
                && is_digits(time)
                && is_short_id(id);
            let [_, _, _, hour, minute, second] = well_formed.then(|| parsed.start())?;
            (hour < 24 && minute < 60 && second < 60).then_some(parsed)
        }

        /// The UTC start time the name gives: year, month, day, hour,
        /// minute and second, a real date and time of day.
        pub(crate) fn start(&self) -> [u32; 6] {
            let number = |text: &str, from: usize, to: usize| {
                text.get(from..to)
                    .and_then(|digits| digits.parse().ok())
                    .unwrap_or(0)
            };
            let (date, time) = (self.date, self.time);
            [
                number(date, 0, 4),
                number(date, 4, 6),
                number(date, 6, 8),
                number(time, 0, 2),
                number(time, 2, 4),
                number(time, 4, 6),
            ]
        }

        /// The start time the name gives, in milliseconds since 1970.
        pub(crate) fn start_ms(&self) -> Option<u64> {
            let day = u64::try_from(clock::parse_compact_date(self.date)?).ok()?;
            let [_, _, _, hour, minute, second] = self.start().map(u64::from);
            let seconds = hour * 3_600 + minute * 60 + second;
            Some((day * 86_400 + seconds) * 1_000)
        }

        /// The 8 digits of the match ID, as the name has them.
        pub(crate) fn short_id(&self) -> &'a str {
            self.id
        }
    }
}

/// Files in the log and match folders.
pub(crate) mod files {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, BufWriter, Write};
    use std::path::{Path, PathBuf};
    use std::time::SystemTime;

    use super::{clock, names};

    /// Log files are kept while their date is at most this many days old.
    pub(crate) const LOG_FILE_DAYS: i64 = 14;

    /// A file named by the UTC date, which starts a new file at each UTC
    /// midnight: `PREFIX-YYYYMMDD-INSTANCE.EXTENSION`, appended to.
    pub(crate) struct DatedFile {
        folder: PathBuf,
        name: names::DatedName,
        instance: String,
        open: Option<(i64, BufWriter<File>)>,
    }

    impl DatedFile {
        pub(crate) fn new(folder: &Path, name: names::DatedName, instance: &str) -> DatedFile {
            DatedFile {
                folder: folder.to_path_buf(),
                name,
                instance: instance.to_string(),
                open: None,
            }
        }

        /// Opens the file of the day of `time`, unless it is open already.
        pub(crate) fn open_for(&mut self, time: SystemTime) -> io::Result<&mut BufWriter<File>> {
            let day = clock::days_since_epoch(time);
            if self
                .open
                .as_ref()
                .is_some_and(|(open_day, _)| *open_day != day)
            {
                self.flush();
                self.open = None;
            }
            if self.open.is_none() {
                let name = self.name.file_name(day, &self.instance);
                let file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.folder.join(name))?;
                self.open = Some((day, BufWriter::new(file)));
            }
            match &mut self.open {
                Some((_, writer)) => Ok(writer),
                None => Err(io::Error::other("the file is not open")),
            }
        }

        /// Appends one line, in the file of the day of `time`.
        pub(crate) fn write_line(&mut self, time: SystemTime, line: &str) -> io::Result<()> {
            let writer = self.open_for(time)?;
            writer.write_all(line.as_bytes())?;
            writer.write_all(b"\n")
        }

        pub(crate) fn flush(&mut self) {
            if let Some((_, writer)) = &mut self.open {
                let _ = writer.flush();
            }
        }
    }

    /// The names of the entries of a folder that are text; none when the
    /// folder cannot be read.
    pub(crate) fn entry_names(folder: &Path) -> Vec<String> {
        fs::read_dir(folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
                    .filter_map(|entry| entry.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Deletes our log files whose name carries a date more than 14 days
    /// before `today`. Other files are left alone.
    pub(crate) fn delete_old_log_files(logs: &Path, today: i64) {
        for name in entry_names(logs) {
            if names::log_file_day(&name).is_some_and(|day| today - day > LOG_FILE_DAYS) {
                let _ = fs::remove_file(logs.join(name));
            }
        }
    }

    /// Deletes all but the `kept` newest files of one kind in a folder, for
    /// the match files and the feedback files. `order_of` gives a name's
    /// place among the files of that kind, oldest first, with the name
    /// itself deciding between equals, or `None` for any other file, which
    /// is left alone. `written` is never deleted: it is the file just
    /// written.
    pub(crate) fn keep_newest<K: Ord>(
        folder: &Path,
        kept: usize,
        written: Option<&str>,
        order_of: impl Fn(&str) -> Option<K>,
    ) {
        let mut ours: Vec<(K, String)> = entry_names(folder)
            .into_iter()
            .filter_map(|name| Some((order_of(&name)?, name)))
            .collect();
        ours.sort();
        let excess = ours.len().saturating_sub(kept);
        for (_, name) in ours
            .iter()
            .filter(|(_, name)| Some(name.as_str()) != written)
            .take(excess)
        {
            let _ = fs::remove_file(folder.join(name));
        }
    }

    /// Writes a whole file to a temporary file beside it, which then
    /// replaces it, so the file is never seen half written.
    pub fn write_replacing(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut temporary_name = path.as_os_str().to_os_string();
        temporary_name.push(".tmp");
        let temporary = PathBuf::from(temporary_name);
        let written = fs::write(&temporary, bytes).and_then(|()| fs::rename(&temporary, path));
        if written.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        written
    }
}

/// The diagnostics file's subscriber. `tracing` and `log` each take one
/// global subscriber per process, so the first log to start installs it,
/// and every log that starts adds a route to itself. Lines go to the newest
/// log still running; when it stops, they go to the one before.
mod diagnostics {
    use std::fmt::{self, Write as _};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc::Sender;
    use std::sync::{Arc, Mutex, Once, PoisonError};
    use std::time::SystemTime;

    use tracing::field::{Field, Visit};
    use tracing::level_filters::LevelFilter;
    use tracing::subscriber::Interest;
    use tracing::{Event, Level, Metadata, Subscriber};
    use tracing_log::NormalizeEvent;
    use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

    use super::{DiagLevel, Job, Levels, SharedLevels, clock, read_levels};

    /// The target this crate's own lines are written with.
    pub(crate) const OWN_TARGET: &str = "gamelog";

    /// Our crates, by the first part of a `tracing` target: the library
    /// crates and the three programs. They log at the diagnostics level.
    const OUR_CRATES: [&str; 16] = [
        "sim",
        "protocol",
        "net",
        "ai",
        "session",
        "gamelog",
        "settings",
        "camera",
        "render",
        "ui",
        "game",
        "harness",
        "bench",
        "mech_game",
        "mech_harness",
        "mech_bench",
    ];

    /// The network library and the crates it brings in that log: every
    /// crate in its dependency tree (Cargo.lock) that depends on `tracing`
    /// or `log`. Their lines can hold addresses at any level.
    const NETWORK_CRATES: [&str; 27] = [
        "iroh",
        "iroh_base",
        "iroh_dns",
        "iroh_metrics",
        "iroh_relay",
        "noq",
        "noq_proto",
        "noq_udp",
        "netwatch",
        "portmapper",
        "n0_dns_resolver",
        "netlink_packet_route",
        "netlink_proto",
        "netlink_sys",
        "igd_next",
        "h2",
        "hyper_util",
        "reqwest",
        "rustls",
        "rustls_platform_verifier",
        "wmi",
        "ws_stream_wasm",
        "cordyceps",
        "generator",
        "loom",
        "iana_time_zone",
        "jni",
    ];

    /// Where a line comes from, for its level rule.
    enum Source {
        Ours,
        NetworkLibrary,
        OtherDependency,
    }

    fn source_of(target: &str) -> Source {
        let crate_name = target.split("::").next().unwrap_or(target);
        if OUR_CRATES.contains(&crate_name) {
            Source::Ours
        } else if NETWORK_CRATES.contains(&crate_name) {
            Source::NetworkLibrary
        } else {
            Source::OtherDependency
        }
    }

    /// How verbose a level is: 0 for error up to 4 for trace.
    fn verbosity(level: &Level) -> u8 {
        if *level == Level::ERROR {
            0
        } else if *level == Level::WARN {
            1
        } else if *level == Level::INFO {
            2
        } else if *level == Level::DEBUG {
            3
        } else {
            4
        }
    }

    fn diag_verbosity(level: DiagLevel) -> u8 {
        match level {
            DiagLevel::Error => verbosity(&Level::ERROR),
            DiagLevel::Warn => verbosity(&Level::WARN),
            DiagLevel::Info => verbosity(&Level::INFO),
            DiagLevel::Debug => verbosity(&Level::DEBUG),
        }
    }

    /// Section 13.2: our crates at the diagnostics level; the network
    /// library and its crates dropped, or at debug with network diagnostics
    /// on; other dependencies at warn.
    pub(crate) fn allows(levels: &Levels, target: &str, level: &Level) -> bool {
        let most_verbose = match source_of(target) {
            Source::Ours => Some(diag_verbosity(levels.diag_level)),
            Source::NetworkLibrary => levels.network_diagnostics.then(|| verbosity(&Level::DEBUG)),
            Source::OtherDependency => Some(verbosity(&Level::WARN)),
        };
        most_verbose.is_some_and(|most| verbosity(level) <= most)
    }

    /// One line of the diagnostics file, without its line break.
    pub(crate) fn line(time: SystemTime, level: &Level, target: &str, message: &str) -> String {
        format!(
            "{} {level:>5} {target}: {message}",
            clock::rfc3339_millis(time)
        )
    }

    /// The route to one running log.
    struct Route {
        id: u64,
        jobs: Sender<Job>,
        levels: SharedLevels,
    }

    static ROUTES: Mutex<Vec<Route>> = Mutex::new(Vec::new());
    static NEXT_ROUTE: AtomicU64 = AtomicU64::new(1);
    static INSTALL: Once = Once::new();

    /// Sends diagnostics to a log from now on; gives the route's number.
    pub(crate) fn attach(jobs: Sender<Job>, levels: SharedLevels) -> u64 {
        INSTALL.call_once(install);
        let id = NEXT_ROUTE.fetch_add(1, Ordering::Relaxed);
        lock_routes().push(Route { id, jobs, levels });
        id
    }

    /// Stops sending diagnostics to a log.
    pub(crate) fn detach(id: u64) {
        lock_routes().retain(|route| route.id != id);
    }

    fn lock_routes() -> std::sync::MutexGuard<'static, Vec<Route>> {
        ROUTES.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The newest log's levels, if a log is running.
    fn current_levels() -> Option<Levels> {
        lock_routes().last().map(|route| read_levels(&route.levels))
    }

    /// The newest log's channel and levels, if a log is running.
    fn current_route() -> Option<(Sender<Job>, SharedLevels)> {
        lock_routes()
            .last()
            .map(|route| (route.jobs.clone(), Arc::clone(&route.levels)))
    }

    /// Installs the subscriber and passes `log` records to it. Either can
    /// fail only because the program installed one of its own already; the
    /// program's own then stays.
    fn install() {
        let _ = tracing_log::LogTracer::init();
        let subscriber = tracing_subscriber::registry().with(DiagLayer);
        let _ = tracing::subscriber::set_global_default(subscriber);
    }

    /// Writes events to the newest log's diagnostics file. Spans are not
    /// recorded: their fields could carry what a log may not hold.
    struct DiagLayer;

    impl<S: Subscriber> Layer<S> for DiagLayer {
        /// Asks again at every event, because the levels can change.
        fn register_callsite(&self, _metadata: &'static Metadata<'static>) -> Interest {
            Interest::sometimes()
        }

        fn enabled(&self, metadata: &Metadata<'_>, _context: Context<'_, S>) -> bool {
            metadata.is_event()
                && current_levels()
                    .is_some_and(|levels| allows(&levels, metadata.target(), metadata.level()))
        }

        /// No rule of section 13.2 lets a trace line through, so `tracing`
        /// can skip them before asking.
        fn max_level_hint(&self) -> Option<LevelFilter> {
            Some(LevelFilter::DEBUG)
        }

        fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
            let Some((jobs, levels)) = current_route() else {
                return;
            };
            // A `log` record arrives under a target of its own; its real
            // target and level are in its fields.
            let normalized = event.normalized_metadata();
            let metadata = normalized.as_ref().unwrap_or_else(|| event.metadata());
            if !allows(&read_levels(&levels), metadata.target(), metadata.level()) {
                return;
            }
            let mut fields = LineFields::default();
            event.record(&mut fields);
            let time = SystemTime::now();
            let message = fields.message + &fields.others;
            let line = line(time, metadata.level(), metadata.target(), &message);
            let _ = jobs.send(Job::Diag { time, line });
        }
    }

    /// The message of an event and its other fields as ` name=value`.
    #[derive(Default)]
    struct LineFields {
        message: String,
        others: String,
    }

    impl Visit for LineFields {
        fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
            let name = field.name();
            if name == "message" {
                let _ = write!(self.message, "{value:?}");
            } else if !name.starts_with("log.") {
                let _ = write!(self.others, " {name}={value:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    /// 2026-12-10T00:00:00Z: 20,797 days after 1970-01-01 (56 years with 14
    /// leap days, then 334 days to December 1 and 9 more), times 86,400.
    const DECEMBER_10_2026: u64 = 1_796_860_800;

    fn at_millis(millis: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(millis)
    }

    fn temp_folder(tag: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!(
            "gamelog-unit-{tag}-{}-{}",
            std::process::id(),
            clock::millis_since_epoch(SystemTime::now())
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn sorted_names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn times_are_rfc3339_in_utc_with_milliseconds() {
        assert_eq!(
            clock::rfc3339_millis(at_millis(0)),
            "1970-01-01T00:00:00.000Z"
        );
        assert_eq!(
            clock::rfc3339_millis(at_millis(DECEMBER_10_2026 * 1_000 + 45_296_789)),
            "2026-12-10T12:34:56.789Z"
        );
        assert_eq!(
            clock::rfc3339_millis(at_millis(DECEMBER_10_2026 * 1_000 - 1)),
            "2026-12-09T23:59:59.999Z"
        );
        // 2000-02-29: 10,957 days to 2000-01-01, then 31 + 28.
        assert_eq!(
            clock::rfc3339_millis(at_millis(951_782_400_000 + 5)),
            "2000-02-29T00:00:00.005Z"
        );
        // A clock set before 1970 reads as 1970.
        let before_1970 = UNIX_EPOCH - Duration::from_secs(10);
        assert_eq!(
            clock::rfc3339_millis(before_1970),
            "1970-01-01T00:00:00.000Z"
        );
    }

    #[test]
    fn day_numbers_and_dates_agree() {
        assert_eq!(clock::civil_from_days(0), (1970, 1, 1));
        assert_eq!(clock::civil_from_days(20_797), (2026, 12, 10));
        assert_eq!(clock::civil_from_days(11_016), (2000, 2, 29));
        // 2025-01-01 is 55 years with 14 leap days: 20,089.
        assert_eq!(clock::civil_from_days(20_088), (2024, 12, 31));
        assert_eq!(clock::civil_from_days(20_089), (2025, 1, 1));
        assert_eq!(clock::days_from_civil(2026, 12, 10), Some(20_797));
        assert_eq!(clock::days_from_civil(2000, 2, 29), Some(11_016));
        assert_eq!(clock::days_from_civil(2026, 2, 29), None);
        assert_eq!(clock::days_from_civil(2026, 13, 1), None);
        assert_eq!(clock::days_from_civil(2026, 4, 31), None);
        assert_eq!(clock::days_from_civil(2026, 1, 0), None);
        assert_eq!(clock::compact_date(20_797), "20261210");
    }

    #[test]
    fn compact_dates_parse_only_when_they_are_dates() {
        assert_eq!(clock::parse_compact_date("20261210"), Some(20_797));
        assert_eq!(clock::parse_compact_date("19700101"), Some(0));
        for text in [
            "2026121",
            "202612100",
            "2026121a",
            "20260230",
            "20261301",
            "+2026121",
            "",
        ] {
            assert_eq!(clock::parse_compact_date(text), None, "{text}");
        }
    }

    /// Section 13.3 (Q390): the older form of a match file's name, with the
    /// 8 digits of the match ID in either letter case.
    #[test]
    fn section_13_3_the_older_form_of_a_match_file_name() {
        for name in [
            "match-20261210-123456-abcd0123.mgm",
            "match-20261210-123456-ABCD0123.mgm",
            "match-20261210-123456-aBcD0123.mgm",
        ] {
            let parsed = names::MatchFileName::parse(name).expect(name);
            assert_eq!(parsed.start(), [2026, 12, 10, 12, 34, 56], "{name}");
            assert_eq!(
                parsed.start_ms(),
                Some((DECEMBER_10_2026 + 45_296) * 1_000),
                "{name}"
            );
            assert!(parsed.short_id().eq_ignore_ascii_case("abcd0123"));
        }
        let last = names::MatchFileName::parse("match-20240229-235959-00000000.mgm");
        assert_eq!(
            last.map(|name| name.start()),
            Some([2024, 2, 29, 23, 59, 59])
        );
        for other in [
            "match-20261210-123456-abcd0123.mgm.tmp",
            "match-20261210-123456-abcd012.mgm",
            "match-2026121-123456-abcd0123.mgm",
            "match-20261210-123456-abcd0123-x.mgm",
            "match-20261210-12345x-abcd0123.mgm",
            "match-20261210-123456-abcd012g.mgm",
            "match-20261310-123456-abcd0123.mgm",
            "match-20260230-123456-abcd0123.mgm",
            "match-20261210-243456-abcd0123.mgm",
            "match-20261210-126056-abcd0123.mgm",
            "match-20261210-123460-abcd0123.mgm",
            "match--0261210-123456-abcd0123.mgm",
            "match-20261210-+23456-abcd0123.mgm",
            "Match-20261210-123456-abcd0123.mgm",
            "match-20261210-123456-abcd0123.MGM",
            "../match-20261210-123456-abcd0123.mgm",
            "notes.mgm",
        ] {
            assert_eq!(names::MatchFileName::parse(other), None, "{other}");
        }
    }

    #[test]
    fn log_file_days_are_read_from_our_names_only() {
        assert_eq!(
            names::log_file_day("events-20261210-main.jsonl"),
            Some(20_797)
        );
        assert_eq!(
            names::log_file_day("diag-20261210-main-2.log"),
            Some(20_797)
        );
        for other in [
            "events-20261210-main.log",
            "diag-20261210-main.jsonl",
            "events-20261210.jsonl",
            "events-20261210-.jsonl",
            "events-20261210-a b.jsonl",
            "events-20261310-main.jsonl",
            "main.lock",
        ] {
            assert_eq!(names::log_file_day(other), None, "{other}");
        }
    }

    #[test]
    fn log_files_more_than_14_days_old_are_deleted() {
        let folder = temp_folder("retention");
        // Today is 2026-12-10, day 20,797. 14 days before is 2026-11-26,
        // 15 days before is 2026-11-25.
        let names = [
            "events-20261126-main.jsonl",
            "diag-20261126-main.log",
            "events-20261125-main.jsonl",
            "diag-20261125-host.log",
            "events-20251231-main.jsonl",
            "events-20261211-main.jsonl",
            "notes-20200101.txt",
        ];
        for name in names {
            fs::write(folder.join(name), b"").unwrap();
        }
        files::delete_old_log_files(&folder, 20_797);
        assert_eq!(
            sorted_names(&folder),
            vec![
                "diag-20261126-main.log",
                "events-20261126-main.jsonl",
                "events-20261211-main.jsonl",
                "notes-20200101.txt",
            ]
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_new_file_starts_at_utc_midnight() {
        let folder = temp_folder("midnight");
        let mut file = files::DatedFile::new(&folder, names::EVENTS, "main");
        let midnight = DECEMBER_10_2026 * 1_000;
        file.write_line(at_millis(midnight - 1), "before").unwrap();
        file.write_line(at_millis(midnight), "after").unwrap();
        file.write_line(at_millis(midnight + 86_399_999), "same day")
            .unwrap();
        file.flush();
        assert_eq!(
            sorted_names(&folder),
            vec!["events-20261209-main.jsonl", "events-20261210-main.jsonl"]
        );
        assert_eq!(
            fs::read_to_string(folder.join("events-20261209-main.jsonl")).unwrap(),
            "before\n"
        );
        assert_eq!(
            fs::read_to_string(folder.join("events-20261210-main.jsonl")).unwrap(),
            "after\nsame day\n"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_newest_20_match_files_stay_and_the_one_just_written_too() {
        let folder = temp_folder("newest");
        for day in 1..=23 {
            fs::write(
                folder.join(format!("match-202001{day:02}-000000-00000000.mgm")),
                b"",
            )
            .unwrap();
        }
        fs::write(folder.join("other.txt"), b"").unwrap();
        // The file just written is the oldest by name: it stays, and one
        // more of the others goes instead.
        matches::keep_newest_match_files(&folder, Some("match-20200101-000000-00000000.mgm"));
        let names = sorted_names(&folder);
        assert_eq!(names.len(), 21);
        assert!(names.contains(&"match-20200101-000000-00000000.mgm".to_string()));
        assert!(!names.contains(&"match-20200104-000000-00000000.mgm".to_string()));
        assert!(names.contains(&"match-20200105-000000-00000000.mgm".to_string()));
        assert!(names.contains(&"other.txt".to_string()));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn writing_replaces_and_leaves_no_temporary_file() {
        let folder = temp_folder("replace");
        let path = folder.join("match-20261210-123456-abcd0123.mgm");
        files::write_replacing(&path, b"long first contents").unwrap();
        files::write_replacing(&path, b"short").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"short");
        assert_eq!(
            sorted_names(&folder),
            vec!["match-20261210-123456-abcd0123.mgm"]
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_event_line_starts_with_t_ev_and_instance_then_the_context() {
        let event = GameEvent {
            context: EventContext {
                match_id: Some(MatchId([0; 16])),
                round: Some(2),
                attempt: Some(0),
                tick: Some(9),
            },
            kind: EventKind::Surrender {
                player: sim::Slot(1),
            },
        };
        let line = event_line(at_millis(DECEMBER_10_2026 * 1_000), "main", &event);
        assert_eq!(
            line,
            format!(
                "{{\"t\":\"2026-12-10T00:00:00.000Z\",\"ev\":\"surrender\",\"instance\":\"main\",\
                 \"match\":\"{}\",\"round\":2,\"attempt\":0,\"tick\":9,\"player\":1}}",
                "0".repeat(32)
            )
        );
    }

    #[test]
    fn instance_names_are_letters_digits_and_hyphens() {
        for name in ["main", "NAME-2", "a", "0"] {
            assert!(names::is_instance_name(name), "{name}");
        }
        for name in ["", "a b", "a/b", "a\\b", "a.b", "é"] {
            assert!(!names::is_instance_name(name), "{name}");
        }
        assert_eq!(names::numbered("main", 1), "main");
        assert_eq!(names::numbered("main", 3), "main-3");
    }

    #[test]
    fn diagnostics_levels_follow_section_13_2() {
        let levels = Levels {
            event_level: EventLevel::Normal,
            diag_level: DiagLevel::Info,
            network_diagnostics: false,
        };
        let allows = diagnostics::allows;
        assert!(allows(&levels, "session::online", &tracing::Level::INFO));
        assert!(!allows(&levels, "session::online", &tracing::Level::DEBUG));
        assert!(allows(&levels, "mech_game", &tracing::Level::INFO));
        assert!(allows(&levels, "wgpu_core::device", &tracing::Level::WARN));
        assert!(!allows(&levels, "wgpu_core::device", &tracing::Level::INFO));
        assert!(!allows(&levels, "iroh::socket", &tracing::Level::ERROR));
        assert!(!allows(&levels, "iroh_relay", &tracing::Level::ERROR));
        // Only the whole crate name counts: "simple" is not "sim".
        assert!(!allows(&levels, "simple::thing", &tracing::Level::INFO));
        let network_on = Levels {
            network_diagnostics: true,
            diag_level: DiagLevel::Error,
            ..levels
        };
        assert!(allows(&network_on, "iroh::socket", &tracing::Level::DEBUG));
        assert!(!allows(&network_on, "iroh::socket", &tracing::Level::TRACE));
        assert!(!allows(&network_on, "session", &tracing::Level::WARN));
        assert!(allows(&network_on, "session", &tracing::Level::ERROR));
        assert!(allows(&network_on, "winit", &tracing::Level::WARN));
    }
}
