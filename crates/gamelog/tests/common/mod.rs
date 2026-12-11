//! Helpers shared by the test files: unique temporary folders, the
//! configuration of a log, today's UTC date worked out independently of the
//! crate, and reading the files a log writes.

#![allow(
    dead_code,
    reason = "each test file uses a different part of these helpers"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gamelog::{DataFolders, DiagLevel, Levels, LogConfig};
use protocol::EventLevel;
use serde_json::Value;

static FOLDER_COUNTER: AtomicU32 = AtomicU32::new(0);

/// A data folder of its own under the system's temporary folder, laid out as
/// section 13.1 says, not yet created.
pub fn temp_folders(tag: &str) -> DataFolders {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos())
        .unwrap_or(0);
    let count = FOLDER_COUNTER.fetch_add(1, Ordering::SeqCst);
    let data = std::env::temp_dir().join(format!(
        "gamelog-test-{tag}-{}-{nanos}-{count}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&data);
    let matches = data.join("matches");
    DataFolders {
        logs: data.join("logs"),
        kept: matches.join("kept"),
        matches,
        reports: data.join("reports"),
        feedback: data.join("feedback"),
        data,
    }
}

/// Removes a test's data folder, once its log has been dropped.
pub fn remove_folders(folders: &DataFolders) {
    let _ = fs::remove_dir_all(&folders.data);
}

/// The levels with the given event level, diagnostics at info, network
/// diagnostics off.
pub fn levels(event_level: EventLevel) -> Levels {
    Levels {
        event_level,
        diag_level: DiagLevel::Info,
        network_diagnostics: false,
    }
}

/// A configuration for the instance name, at the normal event level.
pub fn config(instance: &str) -> LogConfig {
    LogConfig {
        instance: instance.to_string(),
        log_dir: None,
        levels: levels(EventLevel::Normal),
    }
}

fn is_leap_year(year: u64) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// The calendar date of a day counted from 1970-01-01, by counting whole
/// years and months: a method independent of the crate's.
pub fn civil_date(mut days: u64) -> (u64, u64, u64) {
    let mut year = 1970;
    loop {
        let year_length = if is_leap_year(year) { 366 } else { 365 };
        if days < year_length {
            break;
        }
        days -= year_length;
        year += 1;
    }
    let february = if is_leap_year(year) { 29 } else { 28 };
    let month_lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut month = 1;
    for length in month_lengths {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    (year, month, days + 1)
}

/// Seconds since 1970-01-01 UTC now.
pub fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Today's day number counted from 1970-01-01, in UTC.
pub fn today_days() -> u64 {
    now_seconds() / 86_400
}

/// A day as `YYYYMMDD`.
pub fn compact_date(days: u64) -> String {
    let (year, month, day) = civil_date(days);
    format!("{year:04}{month:02}{day:02}")
}

/// A day as `YYYY-MM-DD`.
pub fn hyphenated_date(days: u64) -> String {
    let (year, month, day) = civil_date(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The seconds since 1970-01-01 UTC of a date and time, by counting whole
/// days from 1970 the same independent way.
pub fn seconds_of(year: u64, month: u64, day: u64, hour: u64, minute: u64, second: u64) -> u64 {
    let mut days = 0;
    for earlier_year in 1970..year {
        days += if is_leap_year(earlier_year) { 366 } else { 365 };
    }
    let february = if is_leap_year(year) { 29 } else { 28 };
    let month_lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for length in month_lengths
        .iter()
        .take(usize::try_from(month - 1).unwrap())
    {
        days += length;
    }
    days += day - 1;
    days * 86_400 + hour * 3_600 + minute * 60 + second
}

/// The lines of a text file; none when it does not exist.
pub fn read_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .map(|text| text.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The path of today's events file of an instance.
pub fn events_path(folders: &DataFolders, instance: &str) -> PathBuf {
    folders.logs.join(format!(
        "events-{}-{instance}.jsonl",
        compact_date(today_days())
    ))
}

/// The path of today's diagnostics file of an instance.
pub fn diag_path(folders: &DataFolders, instance: &str) -> PathBuf {
    folders.logs.join(format!(
        "diag-{}-{instance}.log",
        compact_date(today_days())
    ))
}

/// Every line of today's events file of an instance, parsed as JSON.
pub fn read_events(folders: &DataFolders, instance: &str) -> Vec<Value> {
    read_lines(&events_path(folders, instance))
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The names of the files (not folders) in a folder, sorted.
pub fn file_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().is_file())
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Whether a text is `YYYY-MM-DDTHH:MM:SS.mmmZ`: RFC 3339 in UTC with
/// milliseconds.
pub fn is_rfc3339_millis_utc(text: &str) -> bool {
    let pattern = "dddd-dd-ddTdd:dd:dd.dddZ";
    text.len() == pattern.len()
        && text.chars().zip(pattern.chars()).all(|(actual, wanted)| {
            if wanted == 'd' {
                actual.is_ascii_digit()
            } else {
                actual == wanted
            }
        })
}
