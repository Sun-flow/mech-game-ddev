//! Match files on disk (SPECS.md section 13.3, A236): the name a match's
//! file gets, which files are match files, when a match started, and the
//! clean-up of `matches/`.
//!
//! A file's name holds the players' display names, so it is shown on the
//! player's own screen only and never written to a log (HR7).

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, TimeZone};
use protocol::match_file::{FileSeat, decode_match_file};
use protocol::message::SeatKind;
use protocol::{MatchFile, MatchId};
use sim::LayoutId;

use crate::log::{clock, files, names};

/// The number of match files kept in `matches/`.
pub(crate) const MATCH_FILES_KEPT: usize = 20;

/// The most bytes of the players' part of a name. Four names of 24 letters
/// and digits, the longest allowed, fit.
const MOST_PLAYERS_BYTES: usize = 100;

/// The most names tried for one match.
const MOST_NAMES: u32 = 1_000;

/// The characters other than control characters that a file name cannot hold
/// on Windows or Linux.
const FORBIDDEN: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

const DUEL: &str = "duel";
const DUEL_VS_AI: &str = "duel-vs-ai";
const FREE_FOR_ALL: &str = "free-for-all";
const ROUND_ROBIN: &str = "round-robin";

/// Every text the mode's part of a name can be.
const MODES: [&str; 4] = [DUEL, DUEL_VS_AI, FREE_FOR_ALL, ROUND_ROBIN];

/// The first millisecond of the year 10000 in UTC: a `started` from there on
/// was written by no game and is taken as not known.
const YEAR_10000_MS: u64 = 253_402_300_800_000;

// ---------------------------------------------------------------------------
// The name.
// ---------------------------------------------------------------------------

/// The first name of a match's file, `PLAYERS_MODE_DATE_vVERSION.mgm`, or the
/// next one after it, with the start time and then a number after the date,
/// that `taken` does not say is taken. The date and the time are those of
/// `zone`. `None` when every name tried is taken or the start is no time.
pub(crate) fn free_name<Z: TimeZone>(
    file: &MatchFile,
    start_ms: u64,
    zone: &Z,
    taken: impl Fn(&str) -> bool,
) -> Option<String> {
    let start = DateTime::from_timestamp_millis(i64::try_from(start_ms).ok()?)?;
    let start = start.with_timezone(zone).naive_local();
    let stem = format!(
        "{}_{}_{}",
        players_of(&file.seats),
        mode_of(file),
        start.format("%Y-%m-%d")
    );
    let timed = format!("{stem}_{}", start.format("%H%M"));
    std::iter::once(stem)
        .chain((1..=MOST_NAMES).map(|number| names::numbered(&timed, number)))
        .map(|stem| format!("{stem}_v{}.mgm", file.game_version))
        .find(|name| !taken(name))
}

/// The people of a match in slot order, joined by `-`; as many as fit, then
/// `+` and how many were left out.
fn players_of(seats: &[FileSeat]) -> String {
    let mut people: Vec<&FileSeat> = seats
        .iter()
        .filter(|seat| seat.kind == SeatKind::Person)
        .collect();
    people.sort_by_key(|seat| seat.slot);
    let people: Vec<String> = people.into_iter().map(player_part).collect();
    if people.is_empty() {
        return "AI".to_string();
    }
    (1..=people.len())
        .rev()
        .map(|shown| {
            let joined = people[..shown].join("-");
            match people.len() - shown {
                0 => joined,
                left_out => format!("{joined}+{left_out}"),
            }
        })
        .find(|text| text.len() <= MOST_PLAYERS_BYTES)
        .unwrap_or_else(|| format!("{} players", people.len()))
}

/// A person's name without what a file name cannot hold.
fn player_part(seat: &FileSeat) -> String {
    let held: String = seat
        .name
        .chars()
        .filter(|character| !character.is_control() && !FORBIDDEN.contains(character))
        .collect();
    let name = held.trim_matches(|character: char| character.is_whitespace() || character == '.');
    if name.is_empty() {
        format!("Player {}", u32::from(seat.slot) + 1)
    } else {
        name.to_string()
    }
}

/// The mode's part of a name.
fn mode_of(file: &MatchFile) -> &'static str {
    match LayoutId::from_number(file.layout) {
        Some(LayoutId::Duel) if file.seats.iter().any(|seat| seat.kind == SeatKind::Ai) => {
            DUEL_VS_AI
        }
        Some(LayoutId::Duel) => DUEL,
        Some(LayoutId::Rr8) => ROUND_ROBIN,
        // `test-8`, which only tests use, is listed as a free-for-all.
        Some(LayoutId::Ffa4 | LayoutId::Test8) | None => FREE_FOR_ALL,
    }
}

/// Whether the game itself gives names of this form, now or in builds up to
/// 0.6.1: the only files the clean-up may delete. A name the player gave a
/// file is of neither form.
pub(crate) fn is_name_of_the_game(name: &str) -> bool {
    names::MatchFileName::parse(name).is_some() || is_readable_name(name)
}

/// Whether a name is `PLAYERS_MODE_DATE_vVERSION.mgm`, perhaps with `_HHMM`
/// or `_HHMM-N` after the date.
fn is_readable_name(name: &str) -> bool {
    let parts = || {
        let (rest, version) = name.strip_suffix(".mgm")?.rsplit_once("_v")?;
        if !is_version(version) {
            return None;
        }
        let (rest, last) = rest.rsplit_once('_')?;
        if is_date(last) {
            return Some(rest);
        }
        let (rest, date) = rest.rsplit_once('_')?;
        (is_date(date) && is_time(last)).then_some(rest)
    };
    parts()
        .and_then(|rest| rest.rsplit_once('_'))
        .is_some_and(|(players, mode)| !players.is_empty() && MODES.contains(&mode))
}

/// Whether a text is a version of the game: three numbers with full stops
/// between them.
fn is_version(text: &str) -> bool {
    text.split('.').count() == 3 && text.split('.').all(names::is_digits)
}

/// Whether a text is a date as `YYYY-MM-DD`.
fn is_date(text: &str) -> bool {
    let shape = text.len() == 10
        && text
            .bytes()
            .enumerate()
            .all(|(at, byte)| (byte == b'-') == (at == 4 || at == 7));
    shape && clock::parse_compact_date(&text.replace('-', "")).is_some()
}

/// Whether a text is `HHMM`, perhaps with a number from 2 on after a hyphen.
fn is_time(text: &str) -> bool {
    let (time, number) = match text.split_once('-') {
        Some((time, number)) => (time, Some(number)),
        None => (text, None),
    };
    let below = |range: std::ops::Range<usize>, limit: u32| {
        time.get(range)
            .and_then(|digits| digits.parse().ok())
            .is_some_and(|value: u32| value < limit)
    };
    time.len() == 4
        && names::is_digits(time)
        && below(0..2, 24)
        && below(2..4, 60)
        && number.is_none_or(|number| {
            names::is_digits(number) && !number.starts_with('0') && number != "1"
        })
}

// ---------------------------------------------------------------------------
// What is on disk.
// ---------------------------------------------------------------------------

/// Whether a name in `matches/` or `matches/kept/` is a match file's: it ends
/// in `.mgm`, in either letter case. Which match the file holds is read from
/// its contents.
pub fn is_match_file_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mgm"))
}

/// The names of the match files in a folder; none when it cannot be read.
pub fn match_file_names(folder: &Path) -> Vec<String> {
    let mut found = files::entry_names(folder);
    found.retain(|name| is_match_file_name(name));
    found
}

/// Section 10.16, "The player's folders": the names of the folders in
/// `matches/kept/`, letter case aside in alphabetical order. A link to a
/// folder is none of them.
pub fn folder_names(kept: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(kept)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    found.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    found
}

/// Every folder saved match files are in: `matches/kept/` and the player's
/// folders in it.
pub(crate) fn saved_folders(kept: &Path) -> Vec<PathBuf> {
    std::iter::once(kept.to_path_buf())
        .chain(folder_names(kept).iter().map(|name| kept.join(name)))
        .collect()
}

/// Section 13.3, "When a match started", in milliseconds since 1970: the
/// field `started` of the file, `None` for one that cannot be read; the time
/// in a name of the older form; the time the file at `path` was last changed.
pub fn start_ms(path: &Path, file: Option<&MatchFile>) -> Option<u64> {
    let recorded = file
        .map(|file| file.started)
        .filter(|&started| started != 0 && started < YEAR_10000_MS);
    let named = || names::MatchFileName::parse(path.file_name()?.to_str()?)?.start_ms();
    let changed = || {
        Some(clock::millis_since_epoch(
            path.metadata().ok()?.modified().ok()?,
        ))
    };
    recorded.or_else(named).or_else(changed)
}

/// A match file as found on disk, with what tells it from the others.
#[derive(Clone, Debug)]
pub(crate) struct Found {
    pub name: String,
    pub path: PathBuf,
    /// When the match started, in milliseconds since 1970.
    pub start_ms: u64,
    /// The first 8 hexadecimal digits of the match ID the file holds, or for
    /// a file that cannot be read those in a name of the older form.
    pub short_id: Option<String>,
}

impl Found {
    /// The match file at a path; `None` for a path with no name of text.
    pub(crate) fn at(path: PathBuf) -> Option<Found> {
        let name = path.file_name()?.to_str()?.to_string();
        let file = read(&path);
        let short_id = match &file {
            Some(file) => Some(file.match_id.short_hex()),
            None => names::MatchFileName::parse(&name).map(|old| old.short_id().to_string()),
        };
        Some(Found {
            start_ms: start_ms(&path, file.as_ref()).unwrap_or(0),
            short_id,
            name,
            path,
        })
    }

    /// Whether the file is of the match whose ID begins with `digits`, in
    /// either letter case.
    pub(crate) fn is_of(&self, digits: &str) -> bool {
        self.short_id
            .as_ref()
            .is_some_and(|id| id.eq_ignore_ascii_case(digits))
    }

    /// What orders match files from the oldest to the newest.
    pub(crate) fn order(&self) -> (u64, &str) {
        (self.start_ms, &self.name)
    }
}

/// The match files of a folder.
pub(crate) fn found_in(folder: &Path) -> Vec<Found> {
    match_file_names(folder)
        .into_iter()
        .filter_map(|name| Found::at(folder.join(name)))
        .collect()
}

/// A match file; `None` when it cannot be read.
pub(crate) fn read(path: &Path) -> Option<MatchFile> {
    decode_match_file(&fs::read(path).ok()?).ok()
}

/// Deletes all but the 20 newest of the match files in `matches/` that have a
/// name the game gave them, newest by start time. `written` is never deleted:
/// it is the file just written. Files with other names, and `matches/kept/`,
/// are left alone.
pub(crate) fn keep_newest_match_files(matches: &Path, written: Option<&str>) {
    let start_of = |name: &str| {
        is_name_of_the_game(name)
            .then(|| Found::at(matches.join(name)))?
            .map(|found| found.start_ms)
    };
    files::keep_newest(matches, MATCH_FILES_KEPT, written, start_of);
}

/// The name a match file has inside a feedback file (section 13.10):
/// `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm`, the form that holds no display name.
pub(crate) fn nameless(start_ms: u64, match_id: &MatchId) -> String {
    format!(
        "match-{}-{}.mgm",
        clock::compact_date_time_of(start_ms),
        match_id.short_hex()
    )
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;
    use protocol::match_file::{FileEndReason, MatchOutcome, OutReason};
    use protocol::message::{AiLevel, MatchSettings};

    use super::*;

    /// 2026-12-21 04:36:15 UTC, in milliseconds since 1970: day 20,808.
    const START: u64 = (20_808 * 86_400 + 4 * 3_600 + 36 * 60 + 15) * 1_000;

    fn file(layout: u8, seats: &[(SeatKind, &str)]) -> MatchFile {
        MatchFile {
            game_version: "0.7.0".to_string(),
            match_id: MatchId([0xab; 16]),
            layout,
            settings: MatchSettings::online_start(),
            walls_in_use: 0,
            seats: (0u8..)
                .zip(seats)
                .map(|(slot, &(kind, name))| FileSeat {
                    slot,
                    team: slot,
                    kind,
                    colour: slot + 1,
                    builder: AiLevel::Random,
                    name: name.to_string(),
                })
                .collect(),
            bans: Vec::new(),
            rounds: Vec::new(),
            outcome: MatchOutcome::NotFinished,
            placings: Vec::new(),
            winner_team: 255,
            reason: FileEndReason::None,
            out_slot: 255,
            out_reason: OutReason::None,
            out_at_end: Vec::new(),
            started: 0,
            situation: None,
        }
    }

    fn people(layout: u8, names: &[&str]) -> MatchFile {
        let seats: Vec<_> = names.iter().map(|name| (SeatKind::Person, *name)).collect();
        file(layout, &seats)
    }

    fn hours(hours: i32) -> FixedOffset {
        FixedOffset::east_opt(hours * 3_600).unwrap()
    }

    fn first_name(file: &MatchFile) -> String {
        let name = free_name(file, START, &hours(0), |_| false).unwrap();
        assert!(is_name_of_the_game(&name), "{name}");
        assert!(is_match_file_name(&name), "{name}");
        name
    }

    #[test]
    fn section_13_3_the_players_and_the_mode_of_each_layout() {
        assert_eq!(
            first_name(&people(0, &["rikuriku", "Zob"])),
            "rikuriku-Zob_duel_2026-12-21_v0.7.0.mgm"
        );
        let ai = SeatKind::Ai;
        let person = SeatKind::Person;
        assert_eq!(
            first_name(&file(0, &[(person, "Zob"), (ai, "Halcyon")])),
            "Zob_duel-vs-ai_2026-12-21_v0.7.0.mgm"
        );
        assert_eq!(
            first_name(&file(
                2,
                &[
                    (ai, "Halcyon"),
                    (person, "Zob"),
                    (ai, "Wren"),
                    (person, "Bo B")
                ]
            )),
            "Zob-Bo B_free-for-all_2026-12-21_v0.7.0.mgm"
        );
        assert_eq!(
            first_name(&people(3, &["a", "b", "c", "d", "e", "f", "g", "h"])),
            "a-b-c-d-e-f-g-h_round-robin_2026-12-21_v0.7.0.mgm"
        );
        assert_eq!(
            first_name(&file(2, &[(ai, "Wren")])),
            "AI_free-for-all_2026-12-21_v0.7.0.mgm"
        );
        // Slot order, whatever the file's.
        let mut turned = people(0, &["rikuriku", "Zob"]);
        turned.seats.reverse();
        assert_eq!(
            first_name(&turned),
            "rikuriku-Zob_duel_2026-12-21_v0.7.0.mgm"
        );
    }

    #[test]
    fn section_13_3_names_a_file_name_cannot_hold() {
        for (name, part) in [
            ("a/b\\c:d*e?f\"g<h>i|j", "abcdefghij"),
            ("..\u{7}/..", "Player 1"),
            (" .hidden. ", "hidden"),
            ("", "Player 1"),
            ("under_score-and.dot", "under_score-and.dot"),
            ("Zoë 機", "Zoë 機"),
        ] {
            assert_eq!(
                first_name(&people(0, &[name, "Zob"])),
                format!("{part}-Zob_duel_2026-12-21_v0.7.0.mgm")
            );
        }
    }

    #[test]
    fn section_13_3_the_players_part_is_at_most_100_bytes() {
        let long = "abcdefghijklmnopqrstuvwx";
        // Four of the longest names: 4 x 24 and 3 hyphens are 99 bytes.
        assert_eq!(
            first_name(&people(2, &[long; 4])),
            format!("{long}-{long}-{long}-{long}_free-for-all_2026-12-21_v0.7.0.mgm")
        );
        // Of eight, three and "+5" fit: 76 bytes; four and "+4" are 101.
        assert_eq!(
            first_name(&people(3, &[long; 8])),
            format!("{long}-{long}-{long}+5_round-robin_2026-12-21_v0.7.0.mgm")
        );
        // 24 characters of 4 bytes each: one name and "+7" are 98.
        let wide = "𝄞".repeat(24);
        assert_eq!(
            first_name(&people(3, &[wide.as_str(); 8])),
            format!("{wide}+7_round-robin_2026-12-21_v0.7.0.mgm")
        );
    }

    #[test]
    fn section_13_3_the_date_is_local_and_a_taken_name_gets_the_time() {
        let file = people(0, &["rikuriku", "Zob"]);
        let base = "rikuriku-Zob_duel_2026-12-2";
        let name = |zone: i32, taken: &[&str]| {
            free_name(&file, START, &hours(zone), |name| taken.contains(&name)).unwrap()
        };
        // 04:36 UTC is 20:36 of the day before, eight hours west.
        assert_eq!(name(-8, &[]), format!("{base}0_v0.7.0.mgm"));
        let first = name(0, &[]);
        assert_eq!(first, format!("{base}1_v0.7.0.mgm"));
        let second = name(0, &[&first]);
        assert_eq!(second, format!("{base}1_0436_v0.7.0.mgm"));
        let third = name(0, &[&first, &second]);
        assert_eq!(third, format!("{base}1_0436-2_v0.7.0.mgm"));
        let fourth = name(0, &[&first, &second, &third]);
        assert_eq!(fourth, format!("{base}1_0436-3_v0.7.0.mgm"));
        for name in [first, second, third, fourth] {
            assert!(is_name_of_the_game(&name), "{name}");
        }
        assert_eq!(free_name(&file, START, &hours(0), |_| true), None);
        assert_eq!(free_name(&file, u64::MAX, &hours(0), |_| false), None);
    }

    /// Only names of the game's own two forms may be deleted by the clean-up.
    #[test]
    fn section_13_3_a_name_of_the_players_own_is_not_the_games() {
        assert!(is_name_of_the_game("match-20261210-123456-abcd0123.mgm"));
        for own in [
            "my best match.mgm",
            "Zob_duel_v0.7.0.mgm",
            "Zob_duel_2026-12-21_v0.7.0 the good one.mgm",
            "Zob_duel_2026-12-21_final_v0.7.0.mgm",
            "Zob_duel_2026-12-21_2436_v0.7.0.mgm",
            "Zob_duel_2026-12-21_0436-1_v0.7.0.mgm",
            "Zob_duel_2026-12-21_0436-_v0.7.0.mgm",
            "Zob_duel_2026-12-32_v0.7.0.mgm",
            "Zob_duel_20261221_v0.7.0.mgm",
            "Zob_ranked_2026-12-21_v0.7.0.mgm",
            "_duel_2026-12-21_v0.7.0.mgm",
            "duel_2026-12-21_v0.7.0.mgm",
            "Zob_duel_2026-12-21_v0.7.0.mgm.tmp",
            "Zob_duel_2026-12-21_v0.7.0.json",
            "Zob_duel_2026-12-21.mgm",
            "Zob_duel_2026-12-21_0.7.0.mgm",
            "Zob_duel_2026-12-21_v0.7.mgm",
            "Zob_duel_2026-12-21_v0.7.0.1.mgm",
            "Zob_duel_2026-12-21_v0..0.mgm",
            "Zob_duel_2026-12-21_vfinal.mgm",
        ] {
            assert!(!is_name_of_the_game(own), "{own}");
        }
        assert!(is_match_file_name("my best match.mgm"));
        assert!(is_match_file_name("CAPITALS.MGM"));
        for other in ["notes.txt", "a.mgm.tmp", "mgm", ".mgm"] {
            assert!(!is_match_file_name(other), "{other}");
        }
    }

    #[test]
    fn section_13_3_when_a_match_started() {
        let old = Path::new("match-20261210-000001-abcd0123.mgm");
        let named = (20_797 * 86_400 + 1) * 1_000;
        let mut file = people(0, &["rikuriku", "Zob"]);
        assert_eq!(start_ms(old, None), Some(named));
        assert_eq!(start_ms(old, Some(&file)), Some(named), "0 is not known");
        file.started = START;
        assert_eq!(start_ms(old, Some(&file)), Some(START));
        file.started = u64::MAX;
        assert_eq!(start_ms(old, Some(&file)), Some(named));
        // Neither: the time the file was last changed.
        let path = std::env::temp_dir().join(format!("mgd-start-{}.mgm", std::process::id()));
        fs::write(&path, b"x").unwrap();
        let changed = path.metadata().unwrap().modified().unwrap();
        assert_eq!(
            start_ms(&path, None),
            Some(clock::millis_since_epoch(changed))
        );
        fs::remove_file(&path).unwrap();
        assert_eq!(start_ms(&path, None), None);
    }
}
