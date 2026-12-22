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
    Attachment, AttachmentType, Encoding, FORMAT, FeedbackFile, FeedbackForm, FeedbackKind,
    FeedbackScreen, GraphicsBackend, Ratings, Repeats, SettingsTable, Severity,
};
use protocol::hash::to_hex;
use protocol::match_file::{decode_match_file, encode_match_file};
use sim::UnitKind;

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
    /// The form the file is saved from.
    pub form: FeedbackForm,
    /// About, on the problem form; the other forms' kinds are their own
    /// (`EXP`, `BAL`), whatever this holds.
    pub kind: FeedbackKind,
    /// How bad, as chosen; written only for a problem.
    pub severity: Option<Severity>,
    /// Where.
    pub screen: FeedbackScreen,
    /// How often, as chosen; written only for a problem.
    pub repeats: Option<Repeats>,
    /// The ratings; written only for the experience form.
    pub ratings: Ratings,
    /// The match of the offered files.
    pub match_id: Option<MatchId>,
    /// The round in progress, or the last one played, in that match.
    pub round: Option<u32>,
    /// Whether the form was opened from the crash offer.
    pub after_crash: bool,
    /// The text the form writes as `details`, as typed.
    pub details: String,
    /// The text the form writes as `wanted`, as typed.
    pub wanted: String,
    /// The experience form's first text, as typed; written only for that
    /// form.
    pub enjoyed: String,
    /// The experience form's second text, as typed; written only for that
    /// form.
    pub frustrated: String,
    /// The balance form's kinds ticked as too strong; written only for
    /// that form, each once, in the order of section 12.1.
    pub too_strong: Vec<UnitKind>,
    /// The balance form's kinds ticked as too weak; likewise.
    pub too_weak: Vec<UnitKind>,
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
            let digits = match_id.short_hex();
            let path = file.clone().or_else(|| find_match_file(folders, &digits));
            let start = offer_match(&mut offered, folders, path, &digits);
            offered.match_id = Some(*match_id);
            start.unwrap_or(today)
        }
        OfferScope::Recent => match newest_recent_match(folders, now) {
            Some((path, digits)) => {
                offer_match(&mut offered, folders, Some(path), &digits).unwrap_or(today)
            }
            None => today - 1,
        },
        OfferScope::AfterCrash { started } => {
            started.as_deref().and_then(day_of_time).unwrap_or(today)
        }
    };
    let first_day = first_day.clamp(today - (MOST_LOG_DAYS - 1), today);
    offer_logs(&mut offered, &folders.logs, instance, first_day..=today);
    offered
}

/// Adds a match to the offer: its file, if it has one, with the match ID
/// and the last round the file records, then its mismatch reports, found by
/// the 8 digits of their names. Gives the UTC day the file's name says the
/// match started on.
fn offer_match(
    offered: &mut Offer,
    folders: &DataFolders,
    path: Option<PathBuf>,
    digits: &str,
) -> Option<i64> {
    let mut start = None;
    if let Some(path) = path {
        start = start_day_of(&path);
        let recorded = read_match(&path);
        offered.match_id = recorded.map(|(match_id, _)| match_id);
        offered.last_round = recorded.and_then(|(_, round)| round);
        offered.files.extend(source(AttachmentType::Match, path));
    }
    offered.files.extend(reports_of(folders, digits));
    start
}

/// Adds an instance's event and diagnostics logs of each of the days to the
/// offer.
fn offer_logs(
    offered: &mut Offer,
    logs: &Path,
    instance: &str,
    days: std::ops::RangeInclusive<i64>,
) {
    let kinds = [
        (names::EVENTS, AttachmentType::Events),
        (names::DIAG, AttachmentType::Diagnostics),
    ];
    for day in days {
        for (file, kind) in kinds {
            let path = logs.join(file.file_name(day, instance));
            offered.files.extend(source(kind, path));
        }
    }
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
    match_files(folders)
        .into_iter()
        .filter(|(name, _)| {
            names::MatchFileName::parse(name).is_some_and(|parsed| parsed.has_short_id(digits))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, path)| path)
}

/// The start time in a match file's name, in milliseconds since 1970.
fn start_millis_of(name: &str) -> Option<u64> {
    let parsed = names::MatchFileName::parse(name)?;
    let day = u64::try_from(clock::parse_compact_date(parsed.date())?).ok()?;
    let [_, _, _, hour, minute, second] = parsed.start().map(u64::from);
    let seconds = hour * 3_600 + minute * 60 + second;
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
            let digits = names::MatchFileName::parse(&name)?.short_id().to_string();
            Some((path, digits))
        })
}

/// The match ID of a match file and the last round it records, if it
/// records one; `None` when the file cannot be read.
fn read_match(path: &Path) -> Option<(MatchId, Option<u32>)> {
    let file = decode_match_file(&fs::read(path).ok()?).ok()?;
    Some((file.match_id, file.rounds.last().map(|round| round.round)))
}

/// The mismatch reports of a match, by round, then attempt, then board.
fn reports_of(folders: &DataFolders, digits: &str) -> Vec<OfferedSource> {
    let mut reports: Vec<((u32, u32, u32), String)> = files::entry_names(&folders.reports)
        .into_iter()
        .filter_map(|name| {
            let (id, round, attempt, board) = report_parts(&name)?;
            id.eq_ignore_ascii_case(digits)
                .then_some(((round, attempt, board), name))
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
    if parts.next().is_some() || !names::is_short_id(id) {
        return None;
    }
    let number = |text: &str, prefix: char| {
        let digits = text.strip_prefix(prefix)?;
        names::is_digits(digits)
            .then_some(digits)?
            .parse::<u32>()
            .ok()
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
    let stem = names::numbered(&format!("feedback-{stamp}"), number);
    format!("{stem}.json")
}

/// The time and number of a feedback file's name, which order it among the
/// others; `None` for any other name.
fn feedback_name_order(name: &str) -> Option<(String, u32)> {
    let stem = name.strip_prefix("feedback-")?.strip_suffix(".json")?;
    let stamp = stem.get(..15)?;
    let (date, time) = stamp.split_once('-')?;
    if date.len() != 8 || time.len() != 6 || !names::is_digits(date) || !names::is_digits(time) {
        return None;
    }
    let number = match stem.get(15..)? {
        "" => 1,
        rest => {
            let number = rest
                .strip_prefix('-')
                .filter(|text| names::is_digits(text))?;
            number.parse().ok()?
        }
    };
    Some((stamp.to_string(), number))
}

/// Deletes all but the 20 newest feedback files in `folder`, newest by the
/// time and number in their name. `written`, the file just written, is
/// never deleted. Other files are left alone.
pub fn keep_newest_feedback_files(folder: &Path, written: &str) {
    files::keep_newest(
        folder,
        FEEDBACK_FILES_KEPT,
        Some(written),
        feedback_name_order,
    );
}

/// A text of the form as the file holds it: control characters other than
/// line breaks removed.
pub fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|&character| character == '\n' || !character.is_control())
        .collect()
}

/// Builds the feedback file, of format 2: the answers the request's form
/// writes (section 13.10: `severity` and `repeats` only for a problem, the
/// ratings, `enjoyed` and `frustrated` only for the experience form,
/// `too_strong` and `too_weak` only for the balance form), and the chosen
/// files read now. A file that cannot be read is left out, with a warn line
/// naming its file name only.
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
    let form = request.form;
    let problem = form == FeedbackForm::Problem;
    let experience = form == FeedbackForm::Experience;
    let kind = match form {
        FeedbackForm::Experience => FeedbackKind::Experience,
        FeedbackForm::Balance => FeedbackKind::Balance,
        FeedbackForm::Problem => request.kind,
    };
    let experience_text = |text: &str| {
        if experience {
            clean_text(text)
        } else {
            String::new()
        }
    };
    // Each kind once, in the order of section 12.1; none off the balance
    // form.
    let kinds = |ticked: &[UnitKind]| -> Vec<UnitKind> {
        UnitKind::ALL
            .into_iter()
            .filter(|kind| form == FeedbackForm::Balance && ticked.contains(kind))
            .collect()
    };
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
        form: Some(form),
        created: clock::rfc3339_millis(created),
        os: request.os,
        graphics_backend: request.graphics_backend,
        instance: request.instance.clone(),
        kind,
        severity: request.severity.filter(|_| problem),
        screen: request.screen,
        repeats: request.repeats.filter(|_| problem),
        ratings: if experience {
            request.ratings
        } else {
            Ratings::default()
        },
        match_id: request.match_id,
        round: request.round,
        after_crash: request.after_crash,
        details: clean_text(&request.details),
        wanted: clean_text(&request.wanted),
        enjoyed: experience_text(&request.enjoyed),
        frustrated: experience_text(&request.frustrated),
        too_strong: kinds(&request.too_strong),
        too_weak: kinds(&request.too_weak),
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
