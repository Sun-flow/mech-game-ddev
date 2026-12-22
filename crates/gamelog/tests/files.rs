//! The files a running log writes (SPECS.md sections 13.1 to 13.4): folder
//! layout, the instance lock, the events file and its lines, the event
//! level, deleting old log files, match files and mismatch reports. Every
//! test writes into a temporary data folder of its own.

mod common;

use std::fs;
use std::path::Path;

use common::{
    civil_date, compact_date, config, diag_path, events_path, file_names, hyphenated_date,
    is_rfc3339_millis_utc, levels, now_seconds, read_events, read_lines, remove_folders,
    seconds_of, temp_folders, today_days,
};
use gamelog::{DiagLevel, GameLog, Levels, data_folders, report_from_json};
use protocol::event::{Os, PhaseName};
use protocol::report::ReportDigest;
use protocol::{
    EventContext, EventKind, EventLevel, GameEvent, MatchId, MismatchReport, StateDigest,
};
use serde_json::{Value, json};
use sim::{Slot, UnitId, UnitKind};

fn match_id(first: u8) -> MatchId {
    let mut bytes = [0x5a; 16];
    bytes[0] = first;
    bytes[1] = 0x01;
    bytes[2] = 0x02;
    bytes[3] = 0x03;
    MatchId(bytes)
}

fn app_started() -> GameEvent {
    GameEvent {
        context: EventContext::default(),
        kind: EventKind::AppStarted {
            version: "0.2.0".into(),
            protocol: 1,
            os: Os::Linux,
        },
    }
}

fn match_started(id: MatchId) -> GameEvent {
    GameEvent {
        context: EventContext {
            match_id: Some(id),
            ..EventContext::default()
        },
        kind: EventKind::MatchStarted {
            layout: 1,
            walls: 0,
            walls_in_use: 0,
            draft_ban: false,
            settings: protocol::message::MatchSettings {
                walls: 0,
                draft_ban: false,
                ..protocol::message::MatchSettings::online_start()
            },
            seats: vec![],
        },
    }
}

fn unit_spawned(unit: u32) -> GameEvent {
    GameEvent {
        context: EventContext {
            match_id: Some(match_id(0)),
            round: Some(1),
            attempt: Some(0),
            tick: Some(3),
        },
        kind: EventKind::UnitSpawned {
            unit: UnitId(unit),
            kind: UnitKind::Chaff,
        },
    }
}

fn events_named<'a>(events: &'a [Value], name: &str) -> Vec<&'a Value> {
    events
        .iter()
        .filter(|event| event["ev"] == json!(name))
        .collect()
}

/// Whether a name is `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm`; gives the
/// seconds since 1970 of its time.
fn match_file_seconds(name: &str, first_hex: &str) -> Option<u64> {
    let rest = name.strip_prefix("match-")?.strip_suffix(".mgm")?;
    let (date, rest) = rest.split_once('-')?;
    let (time, hex) = rest.split_once('-')?;
    if date.len() != 8 || time.len() != 6 || hex != first_hex {
        return None;
    }
    let number = |text: &str| text.parse::<u64>().ok();
    Some(seconds_of(
        number(&date[0..4])?,
        number(&date[4..6])?,
        number(&date[6..8])?,
        number(&time[0..2])?,
        number(&time[2..4])?,
        number(&time[4..6])?,
    ))
}

fn write_file(folder: &Path, name: &str, contents: &[u8]) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join(name), contents).unwrap();
}

/// The independent date helpers of these tests agree with hand
/// calculation: 2026-12-10 is day 20,797 (56 years with 14 leap days, then
/// 343 days), 2000-02-29 is day 11,016.
#[test]
fn the_test_calendar_agrees_with_hand_calculation() {
    assert_eq!(civil_date(0), (1970, 1, 1));
    assert_eq!(civil_date(20_797), (2026, 12, 10));
    assert_eq!(civil_date(11_016), (2000, 2, 29));
    assert_eq!(compact_date(20_797), "20261210");
    assert_eq!(hyphenated_date(20_783), "2026-11-26");
    assert_eq!(seconds_of(2026, 12, 10, 0, 0, 0), 1_796_860_800);
    assert_eq!(seconds_of(2000, 2, 29, 0, 0, 0), 951_782_400);
}

#[test]
fn data_folders_follow_section_13_1() {
    let moved = Path::new("NAME-logs");
    if let Some(folders) = data_folders(Some(moved)) {
        assert_eq!(folders.logs, moved);
        assert_eq!(folders.matches, folders.data.join("matches"));
        assert_eq!(folders.kept, folders.matches.join("kept"));
        assert_eq!(folders.reports, folders.data.join("reports"));
        assert!(
            folders
                .data
                .components()
                .any(|part| part.as_os_str() == "mech-game"),
            "the data folder is found by the application name mech-game"
        );
    }
    if let Some(folders) = data_folders(None) {
        assert_eq!(folders.logs, folders.data.join("logs"));
    }
}

#[test]
fn starting_creates_the_folders_and_todays_files() {
    let folders = temp_folders("start");
    let mut log_config = config("main");
    // start_in does not read log_dir.
    log_config.log_dir = Some(folders.data.join("elsewhere"));
    let log = GameLog::start_in(folders.clone(), log_config).unwrap();
    assert_eq!(log.instance(), "main");
    assert_eq!(log.folders(), &folders);
    log.flush();
    for folder in [
        &folders.logs,
        &folders.matches,
        &folders.kept,
        &folders.reports,
    ] {
        assert!(folder.is_dir(), "{} exists", folder.display());
    }
    assert!(events_path(&folders, "main").is_file());
    assert!(diag_path(&folders, "main").is_file());
    assert!(!folders.data.join("elsewhere").exists());
    drop(log);
    remove_folders(&folders);
}

#[test]
fn an_instance_name_with_other_characters_is_refused() {
    let folders = temp_folders("bad-instance");
    for name in ["", "a/b", "..", "main copy", "a\\b"] {
        assert!(
            GameLog::start_in(folders.clone(), config(name)).is_err(),
            "{name:?}"
        );
    }
    remove_folders(&folders);
}

#[test]
fn a_held_lock_moves_the_next_copy_to_instance_2_then_3() {
    let folders = temp_folders("lock");
    let first = GameLog::start_in(folders.clone(), config("main")).unwrap();
    let second = GameLog::start_in(folders.clone(), config("main")).unwrap();
    let third = GameLog::start_in(folders.clone(), config("main")).unwrap();
    assert_eq!(first.instance(), "main");
    assert_eq!(second.instance(), "main-2");
    assert_eq!(third.instance(), "main-3");
    assert!(folders.logs.join("main.lock").is_file());
    assert!(folders.logs.join("main-2.lock").is_file());

    // A different instance name has its own lock.
    let other = GameLog::start_in(folders.clone(), config("host")).unwrap();
    assert_eq!(other.instance(), "host");

    second.event(app_started());
    second.flush();
    let events = read_events(&folders, "main-2");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["instance"], json!("main-2"));
    assert!(read_events(&folders, "main").is_empty());

    // Once the first copy has stopped, its name is free again.
    drop(first);
    let fourth = GameLog::start_in(folders.clone(), config("main")).unwrap();
    assert_eq!(fourth.instance(), "main");
    drop((second, third, other, fourth));
    remove_folders(&folders);
}

#[test]
fn each_event_line_has_t_ev_and_instance() {
    let folders = temp_folders("lines");
    let log = GameLog::start_in(folders.clone(), config("NAME-1")).unwrap();
    let before = now_seconds();
    log.event(app_started());
    log.event(match_started(match_id(0xab)));
    log.flush();
    let after = now_seconds();

    let path = events_path(&folders, "NAME-1");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.ends_with('\n'));
    let lines = read_lines(&path);
    assert_eq!(lines.len(), 2);
    for line in &lines {
        let value: Value = serde_json::from_str(line).unwrap();
        let t = value["t"].as_str().unwrap();
        assert!(is_rfc3339_millis_utc(t), "{t}");
        let seconds = seconds_of(
            t[0..4].parse().unwrap(),
            t[5..7].parse().unwrap(),
            t[8..10].parse().unwrap(),
            t[11..13].parse().unwrap(),
            t[14..16].parse().unwrap(),
            t[17..19].parse().unwrap(),
        );
        assert!(before <= seconds && seconds <= after, "{t}");
        assert_eq!(value["instance"], json!("NAME-1"));
    }
    let first: Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(
        first,
        json!({
            "t": first["t"],
            "ev": "app_started",
            "instance": "NAME-1",
            "version": "0.2.0",
            "protocol": 1,
            "os": "linux",
        })
    );
    let second: Value = serde_json::from_str(&lines[1]).unwrap();
    assert_eq!(second["ev"], json!("match_started"));
    assert_eq!(second["match"], json!("ab0102035a5a5a5a5a5a5a5a5a5a5a5a"));
    drop(log);
    remove_folders(&folders);
}

#[test]
fn detail_events_follow_the_event_level() {
    let folders = temp_folders("detail");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    log.event(unit_spawned(1));
    log.set_levels(levels(EventLevel::Detail));
    log.event(unit_spawned(2));
    log.set_levels(levels(EventLevel::Normal));
    log.event(unit_spawned(3));
    log.event(app_started());
    log.flush();
    let events = read_events(&folders, "main");
    let spawned = events_named(&events, "unit_spawned");
    assert_eq!(spawned.len(), 1);
    assert_eq!(spawned[0]["unit"], json!(2));
    assert_eq!(spawned[0]["tick"], json!(3));
    assert_eq!(events_named(&events, "app_started").len(), 1);
    drop(log);
    remove_folders(&folders);

    let detail_config = gamelog::LogConfig {
        levels: levels(EventLevel::Detail),
        ..config("main")
    };
    let folders = temp_folders("detail-start");
    let log = GameLog::start_in(folders.clone(), detail_config).unwrap();
    log.event(unit_spawned(4));
    log.flush();
    assert_eq!(
        events_named(&read_events(&folders, "main"), "unit_spawned").len(),
        1
    );
    drop(log);
    remove_folders(&folders);
}

#[test]
fn log_files_more_than_14_days_old_are_deleted_at_start() {
    let folders = temp_folders("retention");
    let today = today_days();
    let day_14 = compact_date(today - 14);
    let day_15 = compact_date(today - 15);
    let day_40 = compact_date(today - 40);
    let kept = [
        format!("events-{day_14}-main.jsonl"),
        format!("diag-{day_14}-host-2.log"),
        format!("events-{}-main.jsonl", compact_date(today - 1)),
        // Not ours: other names, extensions, dates that are not dates.
        "notes.txt".to_string(),
        "main.lock".to_string(),
        format!("events-{day_15}-main.txt"),
        format!("events-{day_15}.jsonl"),
        format!("match-{day_15}-000000-00000000.mgm"),
        "events-2020130-main.jsonl".to_string(),
        "events-20201301-main.jsonl".to_string(),
        "diag-20200230-main.log".to_string(),
        "events-2020013a-main.jsonl".to_string(),
        format!("events-{day_15}-a b.jsonl"),
    ];
    let deleted = [
        format!("events-{day_15}-main.jsonl"),
        format!("diag-{day_15}-main.log"),
        format!("events-{day_40}-NAME-2.jsonl"),
        format!("diag-{day_40}-other.log"),
        "events-20200101-main.jsonl".to_string(),
    ];
    for name in kept.iter().chain(&deleted) {
        write_file(&folders.logs, name, b"{}\n");
    }
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    log.flush();
    let names = file_names(&folders.logs);
    for name in &kept {
        assert!(names.contains(name), "{name} is kept");
    }
    for name in &deleted {
        assert!(!names.contains(name), "{name} is deleted");
    }
    drop(log);
    remove_folders(&folders);
}

#[test]
fn a_match_file_is_named_by_its_start_and_replaced_on_each_write() {
    let folders = temp_folders("match-file");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    let id = match_id(0xc4);
    let before = now_seconds();
    log.event(match_started(id));
    let after = now_seconds();
    log.save_match_file(id, b"first version".to_vec());
    log.flush();

    let names = file_names(&folders.matches);
    assert_eq!(names.len(), 1, "{names:?}");
    let name = names[0].clone();
    let seconds = match_file_seconds(&name, "c4010203").unwrap();
    assert!(before <= seconds && seconds <= after, "{name}");
    assert_eq!(
        fs::read(folders.matches.join(&name)).unwrap(),
        b"first version"
    );

    log.save_match_file(id, b"second, longer version".to_vec());
    log.save_match_file(id, b"third".to_vec());
    log.flush();
    assert_eq!(file_names(&folders.matches), vec![name.clone()]);
    assert_eq!(fs::read(folders.matches.join(&name)).unwrap(), b"third");

    let events = read_events(&folders, "main");
    let saved = events_named(&events, "match_file_saved");
    assert_eq!(saved.len(), 3);
    for event in saved {
        assert_eq!(event["file"], json!(name));
        assert_eq!(event["match"], json!("c40102035a5a5a5a5a5a5a5a5a5a5a5a"));
    }
    drop(log);
    remove_folders(&folders);
}

/// SPECS.md section 10.17: every run of the tutorial has the same match ID,
/// and each writes a match file of its own. A match that starts again under
/// an ID this log has met begins a new file: it is not written into
/// `matches/kept/` over the file the player saved of the first.
#[test]
fn a_match_started_again_under_the_same_id_begins_a_file_of_its_own() {
    let folders = temp_folders("match-twice");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    let id = match_id(0x7d);
    log.event(match_started(id));
    log.save_match_file(id, b"the first run".to_vec());
    log.keep_match_file(id);
    log.flush();
    let kept = file_names(&folders.kept);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert!(file_names(&folders.matches).is_empty());

    log.event(match_started(id));
    log.save_match_file(id, b"the second run".to_vec());
    log.flush();
    assert_eq!(file_names(&folders.kept), kept, "the saved file stays");
    assert_eq!(
        fs::read(folders.kept.join(&kept[0])).unwrap(),
        b"the first run"
    );
    let recent = file_names(&folders.matches);
    assert_eq!(recent.len(), 1, "{recent:?}");
    assert_eq!(
        fs::read(folders.matches.join(&recent[0])).unwrap(),
        b"the second run"
    );

    // Keeping now keeps the second run's file.
    log.keep_match_file(id);
    log.flush();
    assert!(file_names(&folders.matches).is_empty());
    let both = file_names(&folders.kept);
    assert!(both.contains(&recent[0]), "{both:?}");
    drop(log);
    remove_folders(&folders);
}

#[test]
fn the_20_newest_match_files_are_kept_at_start_and_after_each_match() {
    let folders = temp_folders("match-count");
    let old_names: Vec<String> = (1..=22)
        .map(|day| format!("match-202001{day:02}-000000-0000000a.mgm"))
        .collect();
    for name in &old_names {
        write_file(&folders.matches, name, b"old");
    }
    write_file(&folders.matches, "readme.txt", b"not a match file");
    write_file(&folders.kept, "match-20190101-000000-aaaaaaaa.mgm", b"kept");

    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    log.flush();
    let names = file_names(&folders.matches);
    assert_eq!(names.len(), 21, "20 match files and the readme: {names:?}");
    assert!(!names.contains(&old_names[0]));
    assert!(!names.contains(&old_names[1]));
    assert!(names.contains(&old_names[2]));
    assert!(names.contains(&"readme.txt".to_string()));

    // One more match: the oldest left goes.
    let id = match_id(0x10);
    log.event(match_started(id));
    log.save_match_file(id, b"new".to_vec());
    log.flush();
    let names = file_names(&folders.matches);
    assert_eq!(names.len(), 21, "{names:?}");
    assert!(!names.contains(&old_names[2]));
    assert!(names.contains(&old_names[3]));

    // Keeping moves the file; a kept file is never deleted.
    log.keep_match_file(id);
    log.flush();
    let kept_names = file_names(&folders.kept);
    assert_eq!(kept_names.len(), 2, "{kept_names:?}");
    let kept_name = kept_names
        .iter()
        .find(|name| name.ends_with("-10010203.mgm"))
        .unwrap()
        .clone();
    assert!(!file_names(&folders.matches).contains(&kept_name));
    assert_eq!(fs::read(folders.kept.join(&kept_name)).unwrap(), b"new");
    let events = read_events(&folders, "main");
    let saved = events_named(&events, "match_file_saved");
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[1]["file"], json!(kept_name));

    for first in 0x20..0x35 {
        let id = match_id(first);
        log.event(match_started(id));
        log.save_match_file(id, vec![first]);
    }
    log.flush();
    let names = file_names(&folders.matches);
    assert_eq!(names.len(), 21, "{names:?}");
    assert!(names.iter().all(|name| !name.starts_with("match-2020")));
    assert_eq!(file_names(&folders.kept).len(), 2);
    drop(log);

    // Starting again leaves kept files alone too.
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    log.flush();
    assert_eq!(file_names(&folders.kept).len(), 2);
    drop(log);
    remove_folders(&folders);
}

fn report() -> MismatchReport {
    MismatchReport {
        match_id: match_id(0xde),
        round: 4,
        attempt: 1,
        board: 0,
        player: Slot(0),
        match_file: vec![1, 2, 3],
        first_bad_tick: 7,
        digests: vec![ReportDigest {
            player: Slot(1),
            tick: 7,
            last: false,
            digest: StateDigest([9; 16]),
        }],
        self_consistent: true,
        window: vec![],
    }
}

#[test]
fn a_mismatch_report_is_written_as_its_file_name() {
    let folders = temp_folders("report");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    log.save_report(report());
    log.flush();
    assert_eq!(
        file_names(&folders.reports),
        vec!["mismatch-de010203-r4-a1.json".to_string()]
    );
    let text = fs::read_to_string(folders.reports.join("mismatch-de010203-r4-a1.json")).unwrap();
    assert_eq!(report_from_json(&text), Ok(report()));
    drop(log);
    remove_folders(&folders);
}

/// Section 16.9: "one report is written for each board that differs ... In
/// a round robin its file name gains the board ... so that two boards of one
/// round do not write the same file."
#[test]
fn section_16_9_two_boards_of_one_round_write_two_reports() {
    let folders = temp_folders("report-boards");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    for board in [2, 4] {
        log.save_report(MismatchReport { board, ..report() });
    }
    log.flush();
    assert_eq!(
        file_names(&folders.reports),
        vec![
            "mismatch-de010203-r4-a1-b2.json".to_string(),
            "mismatch-de010203-r4-a1-b4.json".to_string(),
        ]
    );
    for board in [2, 4] {
        let name = format!("mismatch-de010203-r4-a1-b{board}.json");
        let text = fs::read_to_string(folders.reports.join(name)).unwrap();
        assert_eq!(
            report_from_json(&text),
            Ok(MismatchReport { board, ..report() })
        );
    }
    drop(log);
    remove_folders(&folders);
}

#[test]
fn no_event_line_holds_a_path() {
    let folders = temp_folders("no-paths");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    let id = match_id(0x77);
    log.event(app_started());
    log.event(match_started(id));
    log.save_match_file(id, b"bytes".to_vec());
    log.keep_match_file(id);
    log.save_report(report());
    log.event(GameEvent {
        context: EventContext {
            match_id: Some(id),
            ..EventContext::default()
        },
        kind: EventKind::PhaseStarted {
            phase: PhaseName::GameOver,
        },
    });
    log.flush();
    let lines = read_lines(&events_path(&folders, "main"));
    assert!(lines.len() >= 5, "{lines:?}");
    let data_folder = folders.data.to_string_lossy().to_string();
    let temp_folder = std::env::temp_dir().to_string_lossy().to_string();
    for line in &lines {
        assert!(!line.contains(&data_folder), "{line}");
        assert!(!line.contains(&temp_folder), "{line}");
        let value: Value = serde_json::from_str(line).unwrap();
        if let Some(file) = value.get("file").and_then(Value::as_str) {
            assert!(!file.contains('/') && !file.contains('\\'), "{file}");
        }
    }
    drop(log);
    remove_folders(&folders);
}

#[test]
fn set_levels_accepts_every_diagnostics_level() {
    let folders = temp_folders("set-levels");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    for diag_level in [
        DiagLevel::Error,
        DiagLevel::Warn,
        DiagLevel::Info,
        DiagLevel::Debug,
    ] {
        for network_diagnostics in [false, true] {
            log.set_levels(Levels {
                event_level: EventLevel::Normal,
                diag_level,
                network_diagnostics,
            });
        }
    }
    log.event(app_started());
    log.flush();
    assert_eq!(read_events(&folders, "main").len(), 1);
    drop(log);
    remove_folders(&folders);
}
