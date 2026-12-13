//! The feedback file (SPECS.md sections 10.14 and 13.10): which files the
//! Feedback screen offers, and building and writing the file from the
//! answers.
//!
//! What is offered and what is read are files of the data folder: their
//! names and contents are outside input, and nothing here may panic on them
//! (R5.5). A diagnostics line names a file by its file name only (HR7).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use protocol::MatchId;
use protocol::event::Os;
use protocol::feedback::{
    Attachment, AttachmentType, Encoding, FORMAT, FeedbackFile, FeedbackKind, FeedbackScreen,
    GraphicsBackend, Ratings, Repeats, SettingsTable, Severity,
};
use protocol::hash::to_hex;
use protocol::match_file::{decode_match_file, encode_match_file};

use crate::folders::DataFolders;
use crate::log::{OWN_TARGET, clock, files, names};

/// The number of feedback files kept in `feedback/`, checked after each
/// save.
pub const FEEDBACK_FILES_KEPT: usize = 20;

/// An event or diagnostics log longer than this is cut to its last 4 MiB.
pub const LOG_TAIL_BYTES: usize = 4 * 1024 * 1024;

/// The message of the diagnostics line that marks a diagnostics file as one
/// that holds network addresses (section 13.2).
pub(crate) const NETWORK_DIAGNOSTICS_MESSAGE: &str = "network_diagnostics on";

/// How long a match file found from the main menu is offered: its start
/// time must be less than 24 hours old, in milliseconds.
pub(crate) const RECENT_MATCH_MS: u64 = 24 * 60 * 60 * 1_000;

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

/// The most days of logs offered: the log files kept (section 13.2) and
/// today.
const MOST_LOG_DAYS: i64 = 15;

/// The most names tried for one second's feedback file.
const MOST_NAME_NUMBERS: u32 = 1_000;

/// Section 10.14, "Which files are offered": the match file, the mismatch
/// reports whose names carry the match's 8 digits, and this instance's
/// event and diagnostics logs for each UTC day from the match's start to
/// today, or with no match for today and the day before; from the crash
/// offer, from the first day of the run that did not close. Only files that
/// exist are offered.
pub fn offer(folders: &DataFolders, instance: &str, scope: &OfferScope, now: SystemTime) -> Offer {
    let today = clock::days_since_epoch(now);
    let mut offered = Offer::default();
    let first_day = match scope {
        OfferScope::Match { match_id, file } => {
            offered.match_id = Some(*match_id);
            let path = file
                .clone()
                .or_else(|| find_match_file(folders, &match_id.short_hex()));
            let start = path.as_deref().and_then(start_day_of);
            if let Some(path) = path {
                offered.last_round = last_round_of(&path).map(|(_, round)| round);
                offered.files.extend(source(AttachmentType::Match, path));
            }
            offered
                .files
                .extend(reports_of(folders, &match_id.short_hex()));
            start.unwrap_or(today)
        }
        OfferScope::Recent => match newest_recent_match(folders, now) {
            Some((path, digits)) => {
                let start = start_day_of(&path).unwrap_or(today);
                if let Some((match_id, round)) = last_round_of(&path) {
                    offered.match_id = Some(match_id);
                    offered.last_round = Some(round);
                } else {
                    offered.match_id = decoded_id(&path);
                }
                offered.files.extend(source(AttachmentType::Match, path));
                offered.files.extend(reports_of(folders, &digits));
                start
            }
            None => today - 1,
        },
        OfferScope::AfterCrash { started } => {
            started.as_deref().and_then(day_of_time).unwrap_or(today)
        }
    };
    let first_day = first_day.clamp(today - (MOST_LOG_DAYS - 1), today);
    for day in first_day..=today {
        for (prefix, extension, kind) in [
            ("events", "jsonl", AttachmentType::Events),
            ("diag", "log", AttachmentType::Diagnostics),
        ] {
            let name = names::dated_file_name(prefix, day, instance, extension);
            offered.files.extend(source(kind, folders.logs.join(name)));
        }
    }
    offered
}

/// A file as the form offers it, if it is there.
fn source(kind: AttachmentType, path: PathBuf) -> Option<OfferedSource> {
    let metadata = fs::metadata(&path).ok().filter(fs::Metadata::is_file)?;
    let name = file_name_of(&path);
    let holds_addresses = kind == AttachmentType::Diagnostics
        && fs::read(&path).is_ok_and(|text| holds_network_addresses(&text));
    Some(OfferedSource {
        kind,
        name,
        path,
        bytes: metadata.len(),
        holds_addresses,
    })
}

/// A path's file name, the only part of it a log or a screen may show.
fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The match files in `matches/` and `matches/kept/`, with their folders.
fn match_files(folders: &DataFolders) -> Vec<(String, PathBuf)> {
    [&folders.matches, &folders.kept]
        .into_iter()
        .flat_map(|folder| {
            files::entry_names(folder)
                .into_iter()
                .filter(|name| names::is_match_file_name(name))
                .map(move |name| {
                    let path = folder.join(&name);
                    (name, path)
                })
        })
        .collect()
}

/// The newest file of a match, by name, in `matches/` or `matches/kept/`.
fn find_match_file(folders: &DataFolders, digits: &str) -> Option<PathBuf> {
    let ending = format!("-{digits}.mgm");
    match_files(folders)
        .into_iter()
        .filter(|(name, _)| name.ends_with(&ending))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, path)| path)
}

/// The start time in a match file's name, in milliseconds since 1970.
fn start_millis_of(name: &str) -> Option<u64> {
    if !names::is_match_file_name(name) {
        return None;
    }
    let date = name.get(6..14)?;
    let time = name.get(15..21)?;
    let day = u64::try_from(clock::parse_compact_date(date)?).ok()?;
    let part = |range: std::ops::Range<usize>| time.get(range)?.parse::<u64>().ok();
    let seconds = part(0..2)? * 3_600 + part(2..4)? * 60 + part(4..6)?;
    Some((day * 86_400 + seconds) * 1_000)
}

/// The UTC day a match file's name says the match started on.
fn start_day_of(path: &Path) -> Option<i64> {
    let millis = start_millis_of(&file_name_of(path))?;
    i64::try_from(millis / 86_400_000).ok()
}

/// The day of a time in the format of section 13.2,
/// `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn day_of_time(time: &str) -> Option<i64> {
    if !is_log_time(time) {
        return None;
    }
    let date: String = time.get(0..10)?.chars().filter(|c| *c != '-').collect();
    clock::parse_compact_date(&date)
}

/// Whether a text is a time in the format of section 13.2.
pub(crate) fn is_log_time(text: &str) -> bool {
    const PATTERN: &str = "dddd-dd-ddTdd:dd:dd.dddZ";
    text.len() == PATTERN.len()
        && text.chars().zip(PATTERN.chars()).all(|(actual, wanted)| {
            if wanted == 'd' {
                actual.is_ascii_digit()
            } else {
                actual == wanted
            }
        })
}

/// From the main menu: the newest match file whose start time, read from
/// its name, is less than 24 hours old, and the 8 digits in its name.
fn newest_recent_match(folders: &DataFolders, now: SystemTime) -> Option<(PathBuf, String)> {
    let now_ms = clock::millis_since_epoch(now);
    match_files(folders)
        .into_iter()
        .filter(|(name, _)| {
            start_millis_of(name)
                .is_some_and(|start| now_ms.saturating_sub(start) < RECENT_MATCH_MS)
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .and_then(|(name, path)| {
            let digits = name.strip_suffix(".mgm")?.rsplit('-').next()?.to_string();
            Some((path, digits))
        })
}

/// The match ID and the last round a match file records, when it can be
/// read and records a round.
fn last_round_of(path: &Path) -> Option<(MatchId, u32)> {
    let file = decode_match_file(&fs::read(path).ok()?).ok()?;
    Some((file.match_id, file.rounds.last()?.round))
}

/// The match ID of a match file, when it can be read.
fn decoded_id(path: &Path) -> Option<MatchId> {
    Some(decode_match_file(&fs::read(path).ok()?).ok()?.match_id)
}

/// The mismatch reports of a match, by round, then attempt, then board.
fn reports_of(folders: &DataFolders, digits: &str) -> Vec<OfferedSource> {
    let mut reports: Vec<((u32, u32, u32), String)> = files::entry_names(&folders.reports)
        .into_iter()
        .filter_map(|name| {
            let (id, round, attempt, board) = report_parts(&name)?;
            (id == digits).then_some(((round, attempt, board), name))
        })
        .collect();
    reports.sort();
    reports
        .into_iter()
        .filter_map(|(_, name)| source(AttachmentType::Report, folders.reports.join(name)))
        .collect()
}

/// The 8 digits, the round, the attempt and the board of a report's name:
/// `mismatch-XXXXXXXX-rN-aM.json`, whose board is 0, or
/// `mismatch-XXXXXXXX-rN-aM-bB.json` for a board of a round robin (section
/// 16.9).
fn report_parts(name: &str) -> Option<(&str, u32, u32, u32)> {
    let stem = name.strip_prefix("mismatch-")?.strip_suffix(".json")?;
    let mut parts = stem.split('-');
    let (id, round, attempt) = (parts.next()?, parts.next()?, parts.next()?);
    let board = parts.next();
    if parts.next().is_some() || id.len() != 8 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let number = |text: &str, prefix: char| {
        let digits = text.strip_prefix(prefix)?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits.parse::<u32>().ok()
    };
    let board = match board {
        Some(text) => number(text, 'b')?,
        None => 0,
    };
    Some((id, number(round, 'r')?, number(attempt, 'a')?, board))
}

/// Whether the text of a diagnostics file holds the line that marks network
/// addresses: one at warn level with the target `gamelog` and the message
/// `network_diagnostics on` (section 13.2).
pub fn holds_network_addresses(diagnostics: &[u8]) -> bool {
    let wanted = format!("WARN {OWN_TARGET}: {NETWORK_DIAGNOSTICS_MESSAGE}");
    diagnostics.split(|&byte| byte == b'\n').any(|line| {
        let line = String::from_utf8_lossy(line);
        line.trim_end_matches('\r')
            .split_once(' ')
            .is_some_and(|(_, rest)| rest.trim_start() == wanted)
    })
}

/// Section 13.10: an event or diagnostics log longer than 4 MiB is cut to
/// its last 4 MiB, starting after the first line break of what is kept.
/// Gives what is kept and whether it was cut. A last 4 MiB with no line
/// break is kept whole.
pub fn log_tail(bytes: &[u8]) -> (&[u8], bool) {
    let Some(start) = bytes
        .len()
        .checked_sub(LOG_TAIL_BYTES)
        .filter(|&start| start > 0)
    else {
        return (bytes, false);
    };
    let window = &bytes[start..];
    let kept = match window.iter().position(|&byte| byte == b'\n') {
        Some(line_break) => &window[line_break + 1..],
        None => window,
    };
    (kept, true)
}

/// Whether a name is a file name of section 13.1 that a feedback file may
/// hold: an event log, a diagnostics log, a match file or a mismatch report.
pub fn is_attachable_name(name: &str) -> bool {
    names::log_file_day(name).is_some()
        || names::is_match_file_name(name)
        || report_parts(name).is_some()
}

/// `feedback-YYYYMMDD-HHMMSS.json` for the UTC time of a save, with `-N`
/// added before `.json` for a number above 1.
pub fn feedback_file_name(time: SystemTime, number: u32) -> String {
    let stamp = clock::compact_date_time(time);
    if number <= 1 {
        format!("feedback-{stamp}.json")
    } else {
        format!("feedback-{stamp}-{number}.json")
    }
}

/// The time and number of a feedback file's name, which order it among the
/// others; `None` for any other name.
fn feedback_name_order(name: &str) -> Option<(String, u32)> {
    let stem = name.strip_prefix("feedback-")?.strip_suffix(".json")?;
    let stamp = stem.get(..15)?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let (date, time) = stamp.split_once('-')?;
    if date.len() != 8 || time.len() != 6 || !digits(date) || !digits(time) {
        return None;
    }
    let number = match stem.get(15..)? {
        "" => 1,
        rest => {
            let number = rest.strip_prefix('-').filter(|text| digits(text))?;
            number.parse().ok()?
        }
    };
    Some((stamp.to_string(), number))
}

/// Deletes all but the 20 newest feedback files in `folder`, newest by the
/// time and number in their name. `written`, the file just written, is
/// never deleted. Other files are left alone.
pub fn keep_newest_feedback_files(folder: &Path, written: &str) {
    let mut feedback: Vec<((String, u32), String)> = files::entry_names(folder)
        .into_iter()
        .filter_map(|name| Some((feedback_name_order(&name)?, name)))
        .collect();
    feedback.sort();
    let excess = feedback.len().saturating_sub(FEEDBACK_FILES_KEPT);
    for (_, name) in feedback
        .iter()
        .filter(|(_, name)| name != written)
        .take(excess)
    {
        let _ = fs::remove_file(folder.join(name));
    }
}

/// A text of the form as the file holds it: control characters other than
/// line breaks removed.
pub fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|&character| character == '\n' || !character.is_control())
        .collect()
}

/// Builds the feedback file: the answers, with `severity` and `repeats`
/// `null` for what is not a problem, and the chosen files read now. A file
/// that cannot be read is left out, with a warn line naming its file name
/// only.
pub fn build_feedback(request: &FeedbackRequest, created: SystemTime) -> FeedbackFile {
    let (file, unreadable) = build_feedback_noting(request, created);
    for name in unreadable {
        tracing::warn!("{}", unreadable_line(&name));
    }
    file
}

/// The warning for a chosen file that could not be read.
pub(crate) fn unreadable_line(name: &str) -> String {
    format!("a file chosen for feedback could not be read: {name}")
}

/// [`build_feedback`], giving the names of the files that could not be read
/// instead of writing a line for each.
pub(crate) fn build_feedback_noting(
    request: &FeedbackRequest,
    created: SystemTime,
) -> (FeedbackFile, Vec<String>) {
    let problem = request.kind.is_problem();
    let mut unreadable = Vec::new();
    let mut attached = Vec::new();
    for chosen in &request.files {
        match attachment(chosen) {
            Some(file) => attached.push(file),
            None => unreadable.push(file_name_of(&chosen.path)),
        }
    }
    let file = FeedbackFile {
        format: FORMAT,
        game_version: request.game_version.clone(),
        created: clock::rfc3339_millis(created),
        os: request.os,
        graphics_backend: request.graphics_backend,
        instance: request.instance.clone(),
        kind: request.kind,
        severity: request.severity.filter(|_| problem),
        screen: request.screen,
        repeats: request.repeats.filter(|_| problem),
        ratings: request.ratings,
        match_id: request.match_id,
        round: request.round,
        after_crash: request.after_crash,
        details: clean_text(&request.details),
        wanted: clean_text(&request.wanted),
        settings: request.settings.clone(),
        files: attached,
    };
    (file, unreadable)
}

/// One chosen file, read now; `None` when it cannot be read.
fn attachment(chosen: &FeedbackSource) -> Option<Attachment> {
    let bytes = fs::read(&chosen.path).ok()?;
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let (encoding, content, truncated) = match chosen.kind {
        // Section 13.10: a match file is written with every seat's name
        // emptied (A133). One that does not decode cannot be emptied, so it
        // is left out like a file that cannot be read.
        AttachmentType::Match => {
            let file = decode_match_file(&bytes).ok()?.without_names();
            (Encoding::Hex, to_hex(&encode_match_file(&file)), false)
        }
        AttachmentType::Report => (
            Encoding::Text,
            String::from_utf8_lossy(&bytes).into_owned(),
            false,
        ),
        AttachmentType::Events | AttachmentType::Diagnostics => {
            let (kept, truncated) = log_tail(&bytes);
            (
                Encoding::Text,
                String::from_utf8_lossy(kept).into_owned(),
                truncated,
            )
        }
    };
    Some(Attachment {
        name: file_name_of(&chosen.path),
        kind: chosen.kind,
        bytes: size,
        truncated,
        encoding,
        content,
    })
}

/// The feedback file as one JSON object, its fields in the order of section
/// 13.10.
pub fn feedback_to_json(file: &FeedbackFile) -> String {
    // Plain data with text keys: serialising it cannot fail.
    serde_json::to_string(file).unwrap_or_default()
}

/// Reads a feedback file back; `None` when it is not one (section 13.10:
/// "a feedback file that cannot be read").
pub fn feedback_from_json(text: &str) -> Option<FeedbackFile> {
    serde_json::from_str::<FeedbackFile>(text)
        .ok()
        .filter(FeedbackFile::is_sound)
}

/// Writes the feedback file into `folder` (created if needed) under the
/// name of the save's time, as `NAME.tmp` renamed over the real name, then
/// keeps the 20 newest. Gives its name, path and size.
pub fn write_feedback(
    folder: &Path,
    file: &FeedbackFile,
    time: SystemTime,
) -> io::Result<(String, PathBuf, u64)> {
    fs::create_dir_all(folder)?;
    let name = (1..=MOST_NAME_NUMBERS)
        .map(|number| feedback_file_name(time, number))
        .find(|name| !folder.join(name).exists())
        .ok_or_else(|| io::Error::new(io::ErrorKind::AlreadyExists, "every name is taken"))?;
    let path = folder.join(&name);
    let text = feedback_to_json(file);
    files::write_replacing(&path, text.as_bytes())?;
    keep_newest_feedback_files(folder, &name);
    Ok((name, path, u64::try_from(text.len()).unwrap_or(u64::MAX)))
}
