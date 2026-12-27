//! SPECS.md section 10.16: the match files the Replays screen lists, their
//! rows, and Save.

use std::fs;
use std::path::Path;

use chrono::{DateTime, FixedOffset};
use gamelog::DataFolders;
use protocol::envelope::{Header, encode_header};
use protocol::match_file::{
    FileEndReason, FilePlacing, FileRound, FileSeat, MatchOutcome, NOBODY, encode_match_file,
};
use protocol::message::{AiLevel, SeatKind};
use protocol::situation::FileSituation;
use protocol::{EventKind, MatchFile, MatchId};
use sim::LayoutId;
use sim::rules::situation::Situation;
use ui::frame::{
    LocalTime, ReplayMode, ReplayName, ReplayPlace, ReplayPlayers, ReplayResult, ReplaySummary,
    ReplaysMessage,
};

use super::{Job, Page, Read, keep, list, local_time, path_of, summary_of, work};
use crate::logsink::test_support::{Recording, match_file, temp_folder};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn seat(slot: u8, kind: SeatKind, name: &str) -> FileSeat {
    FileSeat {
        slot,
        team: slot,
        kind,
        colour: slot + 1,
        builder: AiLevel::Random,
        name: name.to_string(),
    }
}

fn round(number: u32) -> FileRound {
    FileRound {
        round: number,
        pairs: Vec::new(),
        plans: Vec::new(),
        attempts: Vec::new(),
        out_at_build: Vec::new(),
    }
}

/// A duel of `rounds` rounds that Kestrel (slot 0) won against Halcyon.
fn duel(rounds: u32) -> MatchFile {
    MatchFile {
        game_version: VERSION.to_string(),
        seats: vec![
            seat(0, SeatKind::Person, "Kestrel"),
            seat(1, SeatKind::Person, "Halcyon"),
        ],
        rounds: (1..=rounds).map(round).collect(),
        outcome: MatchOutcome::Won,
        winner_team: 0,
        reason: FileEndReason::LifePoints,
        out_slot: NOBODY,
        ..match_file(0x0a)
    }
}

fn name_of(slot: u8, name: &str) -> ReplayName {
    ReplayName {
        slot,
        name: name.to_string(),
    }
}

fn folders_in(data: &Path) -> DataFolders {
    let matches = data.join("matches");
    DataFolders {
        data: data.to_path_buf(),
        logs: data.join("logs"),
        kept: matches.join("kept"),
        matches,
        reports: data.join("reports"),
        feedback: data.join("feedback"),
    }
}

/// Folders for one test, with `matches/` and `matches/kept/` made.
fn folders(name: &str) -> DataFolders {
    let folders = folders_in(&temp_folder(name));
    fs::create_dir_all(&folders.kept).unwrap();
    folders
}

const NEWER: &str = "match-20261213-140500-0a0a0a0a.mgm";
const OLDER: &str = "match-20261212-204000-0b0b0b0b.mgm";

/// Milliseconds since 1970 of a time in RFC 3339.
fn at(time: &str) -> u64 {
    let time = DateTime::parse_from_rfc3339(time).unwrap();
    u64::try_from(time.timestamp_millis()).unwrap()
}

/// Section 13.3 (A236): a file with any name that ends in `.mgm` is listed,
/// in the order the matches started, which the file says itself; one the
/// player renamed is watched and saved under its new name.
#[test]
fn section_13_3_a_renamed_file_stays_in_the_list() {
    let folders = folders("replays-renamed");
    let write = |name: &str, started: &str| {
        let file = MatchFile {
            started: at(started),
            ..duel(3)
        };
        fs::write(folders.matches.join(name), encode_match_file(&file)).unwrap();
    };
    write("that time I won.MGM", "2026-12-20T10:00:00Z");
    write(
        "Kestrel-Halcyon_duel_2026-12-21_v0.7.0.mgm",
        "2026-12-21T09:15:00Z",
    );
    // The name of the older form says another time than the file does.
    write(OLDER, "2026-12-22T08:00:00Z");
    let utc = FixedOffset::east_opt(0).unwrap();
    let rows = list(&folders, VERSION, utc);
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        [
            OLDER,
            "Kestrel-Halcyon_duel_2026-12-21_v0.7.0.mgm",
            "that time I won.MGM"
        ]
    );
    assert_eq!(
        rows[2].played,
        Some(LocalTime {
            year: 2026,
            month: 12,
            day: 20,
            hour: 10,
            minute: 0,
        })
    );
    assert!(
        rows.iter()
            .all(|row| matches!(row.summary, ReplaySummary::Match { .. }))
    );
    keep(&folders, "that time I won.MGM").unwrap();
    assert!(folders.kept.join("that time I won.MGM").is_file());
    let _ = fs::remove_dir_all(&folders.data);
}

/// Section 10.16, Played: "in the computer's local time".
#[test]
fn section_10_16_the_start_time_in_local_time() {
    let start = at("2026-12-31T23:30:00Z");
    let east = FixedOffset::east_opt(2 * 3_600).unwrap();
    assert_eq!(
        local_time(start, &east),
        Some(LocalTime {
            year: 2027,
            month: 1,
            day: 1,
            hour: 1,
            minute: 30,
        })
    );
    let west = FixedOffset::west_opt(5 * 3_600 + 1_800).unwrap();
    assert_eq!(
        local_time(start, &west),
        Some(LocalTime {
            year: 2026,
            month: 12,
            day: 31,
            hour: 18,
            minute: 0,
        })
    );
    assert_eq!(local_time(u64::MAX, &west), None);
}

/// Section 10.16: Mode, Players, Rounds and Result of a duel.
#[test]
fn section_10_16_the_row_of_a_duel() {
    let summary = summary_of(&encode_match_file(&duel(6)), VERSION);
    assert_eq!(
        summary,
        ReplaySummary::Match {
            mode: ReplayMode::Duel,
            players: ReplayPlayers::Duel([name_of(0, "Kestrel"), name_of(1, "Halcyon")]),
            rounds: 6,
            first_round: 1,
            result: ReplayResult::Won(name_of(0, "Kestrel")),
        }
    );

    // Started from a situation in round 3 (section 13.11).
    let mut later = duel(6);
    later.rounds.drain(..2);
    let rules = later.settings.rules();
    let situation = Situation::new(LayoutId::Duel, &rules, 3);
    later.situation = Some(FileSituation::from(&situation));
    assert!(matches!(
        summary_of(&encode_match_file(&later), VERSION),
        ReplaySummary::Match {
            rounds: 4,
            first_round: 3,
            ..
        }
    ));

    // With an AI seat, slot order kept whatever the file's order; the AI
    // won; the seat with no name is passed on empty.
    let mut file = duel(1);
    file.seats = vec![
        seat(1, SeatKind::Ai, ""),
        seat(0, SeatKind::Person, "Kestrel"),
    ];
    file.winner_team = 1;
    let ReplaySummary::Match {
        mode,
        players,
        rounds,
        result,
        ..
    } = summary_of(&encode_match_file(&file), VERSION)
    else {
        panic!("a row of a match");
    };
    assert_eq!(mode, ReplayMode::DuelAgainstAi);
    assert_eq!(
        players,
        ReplayPlayers::Duel([name_of(0, "Kestrel"), name_of(1, "")])
    );
    assert_eq!(rounds, 1);
    assert_eq!(result, ReplayResult::Won(name_of(1, "")));
}

/// Section 10.16, Result: "Draw", "Not finished" (`outcome` 0) and "Could
/// not be completed" (`outcome` 3); a won match whose winner the file does
/// not name reads as the last.
#[test]
fn section_10_16_the_results() {
    let result_of = |file: &MatchFile| match summary_of(&encode_match_file(file), VERSION) {
        ReplaySummary::Match { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let mut file = duel(2);
    file.outcome = MatchOutcome::Draw;
    file.winner_team = NOBODY;
    file.reason = FileEndReason::BothOut;
    assert_eq!(result_of(&file), ReplayResult::Draw);
    file.outcome = MatchOutcome::NotFinished;
    file.reason = FileEndReason::None;
    assert_eq!(result_of(&file), ReplayResult::NotFinished);
    file.outcome = MatchOutcome::NotVerified;
    assert_eq!(result_of(&file), ReplayResult::NotCompleted);
    file.outcome = MatchOutcome::Won;
    file.reason = FileEndReason::LifePoints;
    assert_eq!(result_of(&file), ReplayResult::NotCompleted);
}

/// Section 10.16: a larger match gives its player count, and its winner is
/// the player placed first.
#[test]
fn section_10_16_the_row_of_a_larger_match() {
    let mut file = duel(9);
    file.layout = 2;
    file.seats = (0..4)
        .map(|slot| seat(slot, SeatKind::Person, &format!("P{slot}")))
        .collect();
    file.placings = [(0, 3), (1, 2), (2, 1), (3, 4)]
        .into_iter()
        .map(|(player, place)| FilePlacing { player, place })
        .collect();
    file.winner_team = 2;
    assert_eq!(
        summary_of(&encode_match_file(&file), VERSION),
        ReplaySummary::Match {
            mode: ReplayMode::FreeForAll,
            players: ReplayPlayers::Count(4),
            rounds: 9,
            first_round: 1,
            result: ReplayResult::Won(name_of(2, "P2")),
        }
    );
    file.layout = 3;
    file.seats = (0..8)
        .map(|slot| seat(slot, SeatKind::Person, ""))
        .collect();
    let ReplaySummary::Match { mode, players, .. } = summary_of(&encode_match_file(&file), VERSION)
    else {
        panic!("a row of a match");
    };
    assert_eq!(mode, ReplayMode::RoundRobin);
    assert_eq!(players, ReplayPlayers::Count(8));
}

/// Section 10.16: a file of another version names it, even when the rest
/// of it is of another layout; a file that cannot be read says so.
#[test]
fn section_10_16_other_versions_and_unreadable_files() {
    let mut file = duel(1);
    file.game_version = "0.2.0".to_string();
    assert_eq!(
        summary_of(&encode_match_file(&file), VERSION),
        ReplaySummary::OtherVersion("0.2.0".to_string())
    );

    // A file of protocol version 1, whose fields after the first differ.
    let mut payload = vec![5];
    payload.extend_from_slice(b"0.1.0");
    payload.extend_from_slice(&[0xFF; 9]);
    let mut bytes = encode_header(Header {
        version: 1,
        message_type: 100,
        payload_len: u32::try_from(payload.len()).unwrap(),
    })
    .to_vec();
    bytes.extend_from_slice(&payload);
    assert_eq!(
        summary_of(&bytes, VERSION),
        ReplaySummary::OtherVersion("0.1.0".to_string())
    );

    // This version's text, but the rest does not decode.
    let mut broken = encode_match_file(&duel(1));
    broken.truncate(broken.len() - 2);
    assert_eq!(summary_of(&broken, VERSION), ReplaySummary::Unreadable);
    assert_eq!(
        summary_of(b"not a match file", VERSION),
        ReplaySummary::Unreadable
    );
}

/// Section 10.16: Saved (`matches/kept/`) and then Recent (`matches/`), each
/// newest first by start time; what is not a match file is not listed.
#[test]
fn section_10_16_the_list_of_both_folders() {
    let folders = folders("replays-list");
    let bytes = encode_match_file(&duel(3));
    fs::write(folders.matches.join(OLDER), &bytes).unwrap();
    fs::write(folders.matches.join(NEWER), b"broken").unwrap();
    fs::write(folders.matches.join("notes.txt"), b"mine").unwrap();
    let kept = "match-20261201-090000-0c0c0c0c.mgm";
    fs::write(folders.kept.join(kept), &bytes).unwrap();
    let utc = FixedOffset::east_opt(0).unwrap();
    let rows = list(&folders, VERSION, utc);
    let names: Vec<(&str, bool)> = rows
        .iter()
        .map(|row| (row.name.as_str(), row.place.is_saved()))
        .collect();
    assert_eq!(names, [(kept, true), (NEWER, false), (OLDER, false)]);
    assert_eq!(rows[1].summary, ReplaySummary::Unreadable);
    assert_eq!(
        rows[1].played,
        Some(LocalTime {
            year: 2026,
            month: 12,
            day: 13,
            hour: 14,
            minute: 5,
        })
    );
    assert!(matches!(rows[2].summary, ReplaySummary::Match { .. }));
    let _ = fs::remove_dir_all(&folders.data);

    // No folders at all: nothing is listed.
    let missing = folders_in(&std::env::temp_dir().join("mech-game-test-no-such-folder"));
    assert!(list(&missing, VERSION, utc).is_empty());
}

/// Section 10.16 (A246): the match files in folders the player made in
/// `matches/kept/` are listed after those in none, folder by folder, each
/// newest first; a folder with none, one inside another and one in
/// `matches/` give no rows, and a place never leads out of `matches/kept/`.
#[test]
fn section_10_16_the_players_folders() {
    let folders = folders("replays-folders");
    let bytes = encode_match_file(&duel(3));
    let write = |folder: &Path, name: &str| {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join(name), &bytes).unwrap();
    };
    let kept = &folders.kept;
    write(&kept.join("playtest 3"), OLDER);
    write(&kept.join("playtest 3"), NEWER);
    write(&kept.join("Playtest 2"), OLDER);
    write(&kept.join("Playtest 2").join("deeper"), NEWER);
    write(&folders.matches.join("elsewhere"), NEWER);
    write(&folders.matches, NEWER);
    write(kept, OLDER);
    fs::create_dir_all(kept.join("empty")).unwrap();
    fs::write(kept.join("playtest 3").join("notes.txt"), b"mine").unwrap();
    let own = |name: &str| ReplayPlace::SavedFolder(name.to_string());
    let rows = list(&folders, VERSION, FixedOffset::east_opt(0).unwrap());
    let found: Vec<(ReplayPlace, &str)> = rows
        .iter()
        .map(|row| (row.place.clone(), row.name.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (ReplayPlace::Saved, OLDER),
            (own("Playtest 2"), OLDER),
            (own("playtest 3"), NEWER),
            (own("playtest 3"), OLDER),
            (ReplayPlace::Recent, NEWER),
        ]
    );
    for row in &rows {
        assert!(path_of(&folders, &row.name, &row.place).unwrap().is_file());
    }
    for name in ["..", ".", "", "a/b", "../kept", "/"] {
        assert_eq!(path_of(&folders, OLDER, &own(name)), None, "{name}");
    }
    let _ = fs::remove_dir_all(&folders.data);
}

/// Section 10.16, Save: the file moves to `matches/kept/` under the same
/// name; a name that is not a match file's, a file that is gone and a name
/// already kept are refused.
#[test]
fn section_10_16_save_moves_the_file_to_kept() {
    let folders = folders("replays-keep");
    let bytes = encode_match_file(&duel(2));
    fs::write(folders.matches.join(NEWER), &bytes).unwrap();
    assert_eq!(keep(&folders, NEWER).unwrap(), Some(MatchId([0x0a; 16])));
    assert!(!folders.matches.join(NEWER).exists());
    assert_eq!(fs::read(folders.kept.join(NEWER)).unwrap(), bytes);
    assert!(keep(&folders, NEWER).is_err(), "gone from matches/");
    assert!(keep(&folders, "../settings.toml").is_err());
    fs::write(folders.matches.join(NEWER), &bytes).unwrap();
    assert!(keep(&folders, NEWER).is_err(), "already kept");
    assert!(folders.matches.join(NEWER).exists());
    assert_eq!(
        path_of(&folders, OLDER, &ReplayPlace::Saved),
        Some(folders.kept.join(OLDER))
    );
    for name in ["notes.txt", "../a.mgm", "kept/a.mgm", "/a.mgm", ".mgm", ""] {
        assert_eq!(
            path_of(&folders, name, &ReplayPlace::Recent),
            None,
            "{name}"
        );
    }
    let _ = fs::remove_dir_all(&folders.data);
}

/// Section 10.16: the worker's job: a Save writes `match_file_saved` as
/// "Save match file" does, and the list read after it holds the match under
/// Saved; a Save that fails says so and writes nothing.
#[test]
fn section_10_16_the_workers_job() {
    let folders = folders("replays-work");
    fs::write(folders.matches.join(OLDER), encode_match_file(&duel(2))).unwrap();
    let log = Recording {
        folders: Some(folders.clone()),
        ..Recording::default()
    };
    let read = work(
        &Job {
            game_version: VERSION.to_string(),
            save: Some(OLDER.to_string()),
        },
        &log,
    );
    assert_eq!(read.saved, Some(true));
    assert_eq!(read.rows.len(), 1);
    assert_eq!(read.rows[0].place, ReplayPlace::Saved);
    let events = log.events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].context.match_id, Some(MatchId([0x0a; 16])));
    assert_eq!(events[0].kind, EventKind::MatchFileSaved { kept: true });

    let read = work(
        &Job {
            game_version: VERSION.to_string(),
            save: Some(NEWER.to_string()),
        },
        &log,
    );
    assert_eq!(read.saved, Some(false));
    assert_eq!(log.events().len(), 1);
    let _ = fs::remove_dir_all(&folders.data);

    // No data folder: nothing listed, and a Save fails.
    let read = work(
        &Job {
            game_version: VERSION.to_string(),
            save: Some(OLDER.to_string()),
        },
        &Recording::default(),
    );
    assert_eq!(
        read,
        Read {
            rows: Vec::new(),
            saved: Some(false)
        }
    );
}

/// Section 10.16: "until they are read the list shows "Reading
/// matches..."": the rows are given only once the last reading asked for
/// is in; a failed Save sets the message line.
#[test]
fn section_10_16_the_page_until_the_files_are_read() {
    let mut page = Page::default();
    assert_eq!(page.status(false).rows, None);
    page.reading();
    page.reading();
    page.read(Read {
        rows: Vec::new(),
        saved: None,
    });
    assert_eq!(page.status(false).rows, None, "one reading still out");
    page.read(Read {
        rows: Vec::new(),
        saved: Some(false),
    });
    assert_eq!(page.status(true).rows.map(<[_]>::len), Some(0));
    assert_eq!(page.status(true).message, Some(ReplaysMessage::NotSaved));
    assert!(page.status(true).from_list);
    page.reading();
    page.nothing_read();
    assert!(page.status(false).rows.is_some());
}
