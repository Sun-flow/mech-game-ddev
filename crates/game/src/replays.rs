//! The Replays screen's part that only `game` holds (SPECS.md section
//! 10.16): the match files of `matches/kept/` (Saved) and `matches/`
//! (Recent), read on the worker thread (section 5.3) and summed up as the
//! list's rows, and Save, which moves a Recent file to `matches/kept/`.
//!
//! Every file and every name in the folders is outside input (R5.5): a
//! file that does not decode is a row that says so, and a name that is not
//! a match file's is not listed.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use gamelog::DataFolders;
use protocol::match_file::{MatchOutcome, read_game_version};
use protocol::message::SeatKind;
use protocol::{EventContext, EventKind, GameEvent, MatchFile, MatchId};
use sim::LayoutId;
use ui::frame::{
    LocalTime, ReplayMode, ReplayName, ReplayPlayers, ReplayResult, ReplayRow, ReplaySummary,
    ReplaysMessage, ReplaysStatus,
};

use crate::logsink::LogSink;
use crate::tools::read_match_file;

#[cfg(test)]
mod tests;

/// What the Replays screen shows of `game`'s work between frames.
#[derive(Debug, Default)]
pub struct Page {
    /// The rows as last read; `None` while they are being read.
    rows: Option<Vec<ReplayRow>>,
    /// How many readings the worker has been handed and not yet answered:
    /// the list shows "Reading matches..." until the last is in.
    pending: u32,
    /// The message line.
    pub message: Option<ReplaysMessage>,
}

impl Page {
    /// What the screen is told this frame. `from_list` is whether the
    /// replay on screen was started from the list.
    pub fn status(&self, from_list: bool) -> ReplaysStatus<'_> {
        ReplaysStatus {
            rows: self.rows.as_deref().filter(|_| self.pending == 0),
            message: self.message,
            from_list,
        }
    }

    /// A reading was handed to the worker.
    pub fn reading(&mut self) {
        self.pending = self.pending.saturating_add(1);
    }

    /// The worker's answer to a reading.
    pub fn read(&mut self, outcome: Read) {
        self.pending = self.pending.saturating_sub(1);
        self.rows = Some(outcome.rows);
        if outcome.saved == Some(false) {
            self.message = Some(ReplaysMessage::NotSaved);
        }
    }

    /// The worker is gone: nothing more will be read.
    pub fn nothing_read(&mut self) {
        self.pending = 0;
        self.rows = Some(Vec::new());
    }
}

/// One job of the worker for the Replays screen: an optional Save, then a
/// reading of both folders.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Job {
    /// This game's version: a file of another is listed, disabled.
    pub game_version: String,
    /// The file name of a Recent file to move to `matches/kept/` first.
    pub save: Option<String>,
}

/// The worker's answer to a [`Job`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Read {
    /// The rows, Saved then Recent.
    pub rows: Vec<ReplayRow>,
    /// Whether the Save asked for succeeded; `None` when none was asked.
    pub saved: Option<bool>,
}

/// Carries out a job on the worker thread: the Save, which writes
/// `match_file_saved` as "Save match file" does (section 13.3), then the
/// reading. Without a data folder nothing is listed and a Save fails.
pub fn work(job: &Job, log: &dyn LogSink) -> Read {
    let Some(folders) = log.folders() else {
        return Read {
            rows: Vec::new(),
            saved: job.save.as_ref().map(|_| false),
        };
    };
    let saved = job.save.as_ref().map(|name| match keep(&folders, name) {
        Ok(match_id) => {
            log.event(GameEvent {
                context: EventContext {
                    match_id,
                    ..EventContext::default()
                },
                kind: EventKind::MatchFileSaved { file: name.clone() },
            });
            true
        }
        Err(_) => {
            tracing::warn!("a match file could not be moved to kept");
            false
        }
    });
    Read {
        rows: list(&folders, &job.game_version, Local),
        saved,
    }
}

/// Section 10.16: the rows of the list: the match files of `matches/kept/`
/// (Saved) and then those of `matches/` (Recent), each group newest first
/// by file name, their start times in the time zone `zone`.
pub fn list<Z: TimeZone>(folders: &DataFolders, game_version: &str, zone: Z) -> Vec<ReplayRow> {
    let mut rows = group(&folders.kept, true, game_version, &zone);
    rows.extend(group(&folders.matches, false, game_version, &zone));
    rows
}

/// The rows of one folder, newest first.
fn group<Z: TimeZone>(folder: &Path, saved: bool, game_version: &str, zone: &Z) -> Vec<ReplayRow> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
                .filter(|name| start_of(name).is_some())
                .collect()
        })
        .unwrap_or_default();
    names.sort_unstable_by(|a, b| b.cmp(a));
    names
        .into_iter()
        .map(|name| {
            let summary = fs::read(folder.join(&name)).map_or(ReplaySummary::Unreadable, |bytes| {
                summary_of(&bytes, game_version)
            });
            ReplayRow {
                played: start_of(&name).map(|start| local_time(start, zone)),
                name,
                saved,
                summary,
            }
        })
        .collect()
}

/// The start time a match file's name gives, in UTC: the name is
/// `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm` (section 13.3). `None` for any
/// other name.
pub fn start_of(name: &str) -> Option<NaiveDateTime> {
    let rest = name.strip_prefix("match-")?.strip_suffix(".mgm")?;
    let bytes = rest.as_bytes();
    let well_formed = bytes.len() == 24
        && bytes[8] == b'-'
        && bytes[15] == b'-'
        && bytes[..8]
            .iter()
            .chain(&bytes[9..15])
            .all(u8::is_ascii_digit)
        && bytes[16..]
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte));
    if !well_formed {
        return None;
    }
    let number = |range: std::ops::Range<usize>| rest.get(range)?.parse::<u32>().ok();
    let year = i32::try_from(number(0..4)?).ok()?;
    NaiveDate::from_ymd_opt(year, number(4..6)?, number(6..8)?)?.and_hms_opt(
        number(9..11)?,
        number(11..13)?,
        number(13..15)?,
    )
}

/// A UTC time in the time zone `zone`, to the minute.
pub fn local_time<Z: TimeZone>(utc: NaiveDateTime, zone: &Z) -> LocalTime {
    let local = zone.from_utc_datetime(&utc).naive_local();
    let small = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
    LocalTime {
        year: local.year(),
        month: small(local.month()),
        day: small(local.day()),
        hour: small(local.hour()),
        minute: small(local.minute()),
    }
}

/// What a match file's bytes hold, as its row shows it: a file of this
/// version is summed up; one that names another version, even if the rest
/// does not decode, is "Made by version N"; anything else cannot be read.
pub fn summary_of(bytes: &[u8], game_version: &str) -> ReplaySummary {
    if let Some(file) = read_match_file(bytes, game_version) {
        return summed_up(&file);
    }
    match read_game_version(bytes) {
        Some(version) if version != game_version => ReplaySummary::OtherVersion(version),
        _ => ReplaySummary::Unreadable,
    }
}

/// The columns Mode, Players, Rounds and Result of a file of this version.
fn summed_up(file: &MatchFile) -> ReplaySummary {
    let mut seats: Vec<_> = file.seats.iter().collect();
    seats.sort_by_key(|seat| seat.slot);
    let name_of = |slot: u8| {
        seats
            .iter()
            .find(|seat| seat.slot == slot)
            .map(|seat| ReplayName {
                slot,
                name: seat.name.clone(),
            })
    };
    let duel = LayoutId::from_number(file.layout) == Some(LayoutId::Duel);
    let mode = match LayoutId::from_number(file.layout) {
        Some(LayoutId::Duel) if seats.iter().any(|seat| seat.kind == SeatKind::Ai) => {
            ReplayMode::DuelAgainstAi
        }
        Some(LayoutId::Duel) => ReplayMode::Duel,
        Some(LayoutId::Rr8) => ReplayMode::RoundRobin,
        // `test-8`, which only tests use, is listed as a free-for-all.
        Some(LayoutId::Ffa4 | LayoutId::Test8) | None => ReplayMode::FreeForAll,
    };
    let players = match seats.as_slice() {
        [first, second] if duel => ReplayPlayers::Duel([
            ReplayName {
                slot: first.slot,
                name: first.name.clone(),
            },
            ReplayName {
                slot: second.slot,
                name: second.name.clone(),
            },
        ]),
        _ => ReplayPlayers::Count(u8::try_from(seats.len()).unwrap_or(u8::MAX)),
    };
    let by_team = || {
        seats
            .iter()
            .find(|seat| seat.team == file.winner_team)
            .and_then(|seat| name_of(seat.slot))
    };
    let first_placed = || {
        file.placings
            .iter()
            .find(|placing| placing.place == 1)
            .and_then(|placing| name_of(placing.player))
    };
    let result = match file.outcome {
        MatchOutcome::Won => {
            let winner = if duel {
                by_team()
            } else {
                first_placed().or_else(by_team)
            };
            // A won match whose winner the file does not name (an
            // `outcome` 1 with `winner_team` 255 is not refused, section
            // 13.3) reads as one that could not be completed.
            winner.map_or(ReplayResult::NotCompleted, ReplayResult::Won)
        }
        MatchOutcome::Draw => ReplayResult::Draw,
        MatchOutcome::NotFinished => ReplayResult::NotFinished,
        MatchOutcome::NotVerified => ReplayResult::NotCompleted,
    };
    ReplaySummary::Match {
        mode,
        players,
        rounds: u32::try_from(file.rounds.len()).unwrap_or(u32::MAX),
        result,
    }
}

/// The path of a listed file: in `matches/kept/` when it is listed under
/// Saved, otherwise in `matches/`. `None` for a name that is not a match
/// file's, so the interface's text never names another file.
pub fn path_of(folders: &DataFolders, name: &str, saved: bool) -> Option<PathBuf> {
    start_of(name)?;
    let folder = if saved {
        &folders.kept
    } else {
        &folders.matches
    };
    Some(folder.join(name))
}

/// Save: moves the Recent file `name` to `matches/kept/` under the same
/// name (section 10.16). Gives the match ID the file holds, when it can be
/// read, for the `match_file_saved` event.
pub fn keep(folders: &DataFolders, name: &str) -> io::Result<Option<MatchId>> {
    let from = path_of(folders, name, false)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a match file name"))?;
    let to = folders.kept.join(name);
    if to.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a kept file has that name",
        ));
    }
    let match_id = fs::read(&from)
        .ok()
        .and_then(|bytes| protocol::match_file::decode_match_file(&bytes).ok())
        .map(|file| file.match_id);
    fs::create_dir_all(&folders.kept)?;
    fs::rename(&from, &to)?;
    Ok(match_id)
}
