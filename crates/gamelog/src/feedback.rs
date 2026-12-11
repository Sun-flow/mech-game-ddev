//! The feedback file (SPECS.md sections 10.14 and 13.10): which files the
//! Feedback screen offers, and building and writing the file from the
//! answers.
//!
//! What is offered and what is read are files of the data folder: their
//! names and contents are outside input, and nothing here may panic on them
//! (R5.5). A diagnostics line names a file by its file name only (HR7).

#![expect(unused_variables, reason = "bodies follow the interface commit")]

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use protocol::MatchId;
use protocol::event::Os;
use protocol::feedback::{
    AttachmentType, FeedbackFile, FeedbackKind, FeedbackScreen, GraphicsBackend, Ratings, Repeats,
    SettingsTable, Severity,
};

use crate::folders::DataFolders;

/// The number of feedback files kept in `feedback/`, checked after each
/// save.
pub const FEEDBACK_FILES_KEPT: usize = 20;

/// An event or diagnostics log longer than this is cut to its last 4 MiB.
pub const LOG_TAIL_BYTES: usize = 4 * 1024 * 1024;

/// The message of the diagnostics line that marks a diagnostics file as one
/// that holds network addresses (section 13.2).
pub const NETWORK_DIAGNOSTICS_MESSAGE: &str = "network_diagnostics on";

/// How long a match file found from the main menu is offered: its start
/// time must be less than 24 hours old, in milliseconds.
pub const RECENT_MATCH_MS: u64 = 24 * 60 * 60 * 1_000;

/// Which match the files are offered for (section 10.14, "Which files are
/// offered").
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum OfferScope {
    /// The match the form was opened in, or the one being replayed. `file`
    /// is the replayed file; for a match being played it is `None` and the
    /// file is looked for in `matches/` and `matches/kept/` by the match
    /// ID's first 8 digits.
    Match {
        /// The match.
        match_id: MatchId,
        /// The replayed file, if this is a replay.
        file: Option<PathBuf>,
    },
    /// From the main menu: the newest match file whose start time is less
    /// than 24 hours old, and otherwise none.
    Recent,
    /// From the crash offer: no match; the logs from the first day of the
    /// run that did not close, the start time its marker held.
    AfterCrash {
        /// The start time `INSTANCE.running` held, if it held one.
        started: Option<String>,
    },
}

/// One file the form offers.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OfferedSource {
    /// What kind of file it is.
    pub kind: AttachmentType,
    /// Its file name.
    pub name: String,
    /// Where it is. The path holds the user's name: it is never logged or
    /// shown.
    pub path: PathBuf,
    /// Its size on disk.
    pub bytes: u64,
    /// For a diagnostics log: whether it holds the line that marks network
    /// addresses (section 13.2).
    pub holds_addresses: bool,
}

/// What the form offers: the match the files are of, and the files, in the
/// order the form lists them.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Offer {
    /// The match of the offered files.
    pub match_id: Option<MatchId>,
    /// The last round the match file records, when one was read.
    pub last_round: Option<u32>,
    /// The match file, the mismatch reports, then the event and diagnostics
    /// logs by date.
    pub files: Vec<OfferedSource>,
}

/// A file chosen on the form.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FeedbackSource {
    /// What kind of file it is.
    pub kind: AttachmentType,
    /// Where it is.
    pub path: PathBuf,
}

/// The answers of the form and what `game` adds to them: everything a
/// feedback file is built from but the files' contents.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FeedbackRequest {
    /// The game version.
    pub game_version: String,
    /// The operating system.
    pub os: Os,
    /// The graphics interface in use.
    pub graphics_backend: GraphicsBackend,
    /// The instance name.
    pub instance: String,
    /// About.
    pub kind: FeedbackKind,
    /// How bad, as chosen; written only for a problem.
    pub severity: Option<Severity>,
    /// Where.
    pub screen: FeedbackScreen,
    /// How often, as chosen; written only for a problem.
    pub repeats: Option<Repeats>,
    /// The ratings.
    pub ratings: Ratings,
    /// The match of the offered files.
    pub match_id: Option<MatchId>,
    /// The round in progress, or the last one played, in that match.
    pub round: Option<u32>,
    /// Whether the form was opened from the crash offer.
    pub after_crash: bool,
    /// The first text, as typed.
    pub details: String,
    /// The second text, as typed.
    pub wanted: String,
    /// The settings, when "Settings" is ticked: already without
    /// `display_name`, `relay` and `log_dir`.
    pub settings: Option<SettingsTable>,
    /// The ticked files, in the order shown on the form.
    pub files: Vec<FeedbackSource>,
}

/// A feedback file that was written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SavedFeedback {
    /// Its file name: `feedback-YYYYMMDD-HHMMSS.json`, perhaps with `-2`
    /// and so on before `.json`.
    pub name: String,
    /// Where it is. The path holds the user's name: it is never logged or
    /// shown.
    pub path: PathBuf,
    /// Its size on disk.
    pub bytes: u64,
    /// What it holds.
    pub file: FeedbackFile,
}

/// Section 10.14, "Which files are offered": the match file, the mismatch
/// reports whose names carry the match's 8 digits, and this instance's
/// event and diagnostics logs for each UTC day from the match's start to
/// today, or with no match for today and the day before; from the crash
/// offer, from the first day of the run that did not close. Only files that
/// exist are offered.
pub fn offer(folders: &DataFolders, instance: &str, scope: &OfferScope, now: SystemTime) -> Offer {
    todo!()
}

/// Whether the text of a diagnostics file holds the line that marks network
/// addresses: one at warn level with the target `gamelog` and the message
/// `network_diagnostics on` (section 13.2).
pub fn holds_network_addresses(diagnostics: &[u8]) -> bool {
    todo!()
}

/// Section 13.10: an event or diagnostics log longer than 4 MiB is cut to
/// its last 4 MiB, starting after the first line break of what is kept.
/// Gives what is kept and whether it was cut.
pub fn log_tail(bytes: &[u8]) -> (&[u8], bool) {
    todo!()
}

/// Whether a name is a file name of section 13.1 that a feedback file may
/// hold: an event log, a diagnostics log, a match file or a mismatch report.
pub fn is_attachable_name(name: &str) -> bool {
    todo!()
}

/// `feedback-YYYYMMDD-HHMMSS.json` for the UTC time of a save, with `-N`
/// added before `.json` for a number above 1.
pub fn feedback_file_name(time: SystemTime, number: u32) -> String {
    todo!()
}

/// Deletes all but the 20 newest feedback files in `folder`, newest by the
/// time and number in their name. `written`, the file just written, is
/// never deleted. Other files are left alone.
pub fn keep_newest_feedback_files(folder: &Path, written: &str) {
    todo!()
}

/// A text of the form as the file holds it: control characters other than
/// line breaks removed.
pub fn clean_text(text: &str) -> String {
    todo!()
}

/// Builds the feedback file: the answers, with `severity` and `repeats`
/// `null` for what is not a problem, and the chosen files read now. A file
/// that cannot be read is left out, with a warn line naming its file name
/// only.
pub fn build_feedback(request: &FeedbackRequest, created: SystemTime) -> FeedbackFile {
    todo!()
}

/// The feedback file as one JSON object, its fields in the order of section
/// 13.10.
pub fn feedback_to_json(file: &FeedbackFile) -> String {
    todo!()
}

/// Reads a feedback file back; `None` when it is not one (section 13.10:
/// "a feedback file that cannot be read").
pub fn feedback_from_json(text: &str) -> Option<FeedbackFile> {
    todo!()
}

/// Writes the feedback file into `folder` (created if needed) under the
/// name of the save's time, as `NAME.tmp` renamed over the real name, then
/// keeps the 20 newest. Gives its name, path and size.
pub fn write_feedback(
    folder: &Path,
    file: &FeedbackFile,
    time: SystemTime,
) -> io::Result<(String, PathBuf, u64)> {
    todo!()
}
