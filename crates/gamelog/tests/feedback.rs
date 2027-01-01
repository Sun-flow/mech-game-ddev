//! The feedback file (SPECS.md sections 10.14 and 13.10), the line that
//! marks a diagnostics file as holding network addresses (section 13.2) and
//! the clean-close marker (section 13.1). Every test writes into a temporary
//! data folder of its own.

mod common;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use common::{
    compact_date, config, diag_path, file_names, is_rfc3339_millis_utc, levels, read_events,
    remove_folders, seconds_of, temp_folders, today_days,
};
use gamelog::feedback::{
    FEEDBACK_FILES_KEPT, FeedbackRequest, FeedbackSource, LOG_TAIL_BYTES, OfferScope,
    build_feedback, clean_text, feedback_file_name, feedback_from_json, feedback_to_json,
    holds_network_addresses, is_attachable_name, keep_newest_feedback_files, log_tail, offer,
    write_feedback,
};
use gamelog::{DataFolders, GameLog, Levels, event_to_json};
use protocol::event::Os;
use protocol::feedback::{
    AttachmentType, Encoding, FeedbackForm, FeedbackKind, FeedbackScreen, GraphicsBackend, Ratings,
    Repeats, SettingValue, SettingsTable, Severity,
};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FileRound, FileSeat, MatchOutcome, OutReason,
    decode_match_file, encode_match_file,
};
use protocol::message::{AiLevel, MatchSettings, SeatKind};
use protocol::{EventContext, EventKind, EventLevel, GameEvent, MatchFile, MatchId, StateDigest};
use serde_json::{Value, json};
use sim::UnitKind;

const DAY: u64 = 86_400;

fn at_seconds(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

fn match_id() -> MatchId {
    let mut bytes = [0x77; 16];
    bytes[..4].copy_from_slice(&[0x0a, 0x01, 0x02, 0x03]);
    MatchId(bytes)
}

fn match_file(id: MatchId, rounds: &[u32]) -> Vec<u8> {
    encode_match_file(&MatchFile {
        game_version: "0.2.0".to_string(),
        match_id: id,
        layout: 0,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
        walls_in_use: 0,
        seats: Vec::new(),
        bans: Vec::new(),
        rounds: rounds
            .iter()
            .map(|&round| FileRound {
                round,
                plans: Vec::new(),
                pairs: Vec::new(),
                attempts: vec![FileAttempt {
                    attempt: 0,
                    final_tick: 90,
                    digest: StateDigest([1; 16]),
                    status: AttemptStatus::Verified,
                    out: Vec::new(),
                }],
                out_at_build: Vec::new(),
            })
            .collect(),
        placings: Vec::new(),
        outcome: MatchOutcome::NotFinished,
        winner_team: 255,
        reason: FileEndReason::None,
        out_slot: 255,
        out_reason: OutReason::None,
        out_at_end: Vec::new(),
        started: 0,
        situation: None,
    })
}

fn create(folders: &DataFolders) {
    for folder in [
        &folders.logs,
        &folders.matches,
        &folders.kept,
        &folders.reports,
    ] {
        fs::create_dir_all(folder).unwrap();
    }
}

fn names(offer: &gamelog::feedback::Offer) -> Vec<String> {
    offer.files.iter().map(|file| file.name.clone()).collect()
}

fn log_names(days: &[u64], instance: &str) -> Vec<String> {
    days.iter()
        .flat_map(|&day| {
            [
                format!("events-{}-{instance}.jsonl", compact_date(day)),
                format!("diag-{}-{instance}.log", compact_date(day)),
            ]
        })
        .collect()
}

fn write_logs(folders: &DataFolders, days: &[u64], instance: &str) {
    for name in log_names(days, instance) {
        fs::write(folders.logs.join(name), "{}\n").unwrap();
    }
}

fn request(files: Vec<FeedbackSource>) -> FeedbackRequest {
    FeedbackRequest {
        game_version: "0.2.0".to_string(),
        os: Os::Linux,
        graphics_backend: GraphicsBackend::Vulkan,
        instance: "main".to_string(),
        form: FeedbackForm::Problem,
        kind: FeedbackKind::Bug,
        severity: Some(Severity::Sev2),
        screen: FeedbackScreen::Build,
        repeats: Some(Repeats::Sometimes),
        ratings: Ratings {
            balance: Some(4),
            fun: Some(5),
            ..Ratings::default()
        },
        match_id: Some(match_id()),
        round: Some(3),
        after_crash: false,
        details: "It froze.\nThen it went on.".to_string(),
        wanted: "No freeze".to_string(),
        enjoyed: "The\tbattles".to_string(),
        frustrated: "The shop".to_string(),
        too_strong: vec![UnitKind::Echo, UnitKind::Striker, UnitKind::Echo],
        too_weak: vec![UnitKind::Chaff],
        settings: Some(SettingsTable(vec![(
            "display".to_string(),
            SettingValue::Table(SettingsTable(vec![
                ("mode".to_string(), SettingValue::Text("windowed".into())),
                ("vsync".to_string(), SettingValue::Bool(true)),
            ])),
        )])),
        files,
    }
}

// ---------------------------------------------------------------------------
// Pure pieces.
// ---------------------------------------------------------------------------

/// Section 13.10: a log longer than 4 MiB is cut to its last 4 MiB,
/// starting after the first line break of what is kept.
#[test]
fn section_13_10_a_long_log_keeps_its_last_4_mib_from_a_line_start() {
    assert_eq!(LOG_TAIL_BYTES, 4 * 1024 * 1024);
    let short = b"one\ntwo\n".to_vec();
    assert_eq!(log_tail(&short), (short.as_slice(), false));

    let exactly = vec![b'x'; LOG_TAIL_BYTES];
    assert_eq!(log_tail(&exactly), (exactly.as_slice(), false));

    let mut long = Vec::new();
    let mut number = 0;
    while long.len() <= LOG_TAIL_BYTES + 1000 {
        long.extend_from_slice(format!("line {number}\n").as_bytes());
        number += 1;
    }
    let (kept, truncated) = log_tail(&long);
    assert!(truncated);
    assert!(kept.len() < LOG_TAIL_BYTES);
    assert!(long.ends_with(kept));
    let window_start = long.len() - LOG_TAIL_BYTES;
    let first_break = window_start
        + long[window_start..]
            .iter()
            .position(|&byte| byte == b'\n')
            .unwrap();
    assert_eq!(kept, &long[first_break + 1..]);
    assert!(kept.starts_with(b"line "));
}

/// Section 13.2: a diagnostics file that holds the warn line of the target
/// `gamelog` with the message `network_diagnostics on` holds network
/// addresses.
#[test]
fn section_13_2_the_line_that_marks_network_addresses() {
    let marked = "2026-12-11T10:15:00.000Z  INFO game: started\n\
                  2026-12-11T10:15:00.001Z  WARN gamelog: network_diagnostics on\n";
    assert!(holds_network_addresses(marked.as_bytes()));
    for unmarked in [
        "",
        "2026-12-11T10:15:00.001Z  INFO gamelog: network_diagnostics on\n",
        "2026-12-11T10:15:00.001Z  WARN game: network_diagnostics on\n",
        "2026-12-11T10:15:00.001Z  WARN gamelog: network_diagnostics off\n",
    ] {
        assert!(!holds_network_addresses(unmarked.as_bytes()), "{unmarked}");
    }
}

/// Section 13.10: `feedback-YYYYMMDD-HHMMSS.json` by the UTC time of the
/// save; `-2`, `-3` and so on before `.json` when the name is taken.
#[test]
fn section_13_10_feedback_file_names() {
    let time = at_seconds(seconds_of(2026, 12, 11, 10, 15, 7));
    assert_eq!(feedback_file_name(time, 1), "feedback-20261211-101507.json");
    assert_eq!(
        feedback_file_name(time, 2),
        "feedback-20261211-101507-2.json"
    );
    assert_eq!(
        feedback_file_name(time, 3),
        "feedback-20261211-101507-3.json"
    );
}

/// Section 13.10: the two texts as typed, with control characters other
/// than line breaks removed.
#[test]
fn section_13_10_texts_lose_control_characters_but_not_line_breaks() {
    assert_eq!(
        clean_text("a\tb\u{7}c\r\nd\u{1b}[1me — ü"),
        "abc\nd[1me — ü"
    );
}

/// Section 13.10: only file names of section 13.1 go into a feedback file
/// and come out of one.
#[test]
fn section_13_10_file_names_of_section_13_1() {
    for good in [
        "events-20261211-main.jsonl",
        "diag-20261211-main-2.log",
        "match-20261211-101500-0a1b2c3d.mgm",
        "mismatch-0a1b2c3d-r2-a0.json",
        "mismatch-0a1b2c3d-r12-a1.json",
        // Section 16.9: a board of a round robin.
        "mismatch-0a1b2c3d-r2-a0-b3.json",
    ] {
        assert!(is_attachable_name(good), "{good}");
    }
    for bad in [
        "",
        "settings.toml",
        "../events-20261211-main.jsonl",
        "logs/diag-20261211-main.log",
        "events-20261211-main.jsonl.tmp",
        "events-2026121-main.jsonl",
        "events-20261211-ma_in.jsonl",
        "match-20261211-101500-0a1b2c3.mgm",
        "mismatch-0a1b2c3d-r-a0.json",
        "mismatch-0a1b2c3g-r2-a0.json",
        "mismatch-0a1b2c3d-r2-a0-b.json",
        "mismatch-0a1b2c3d-r2-a0-c3.json",
        "mismatch-0a1b2c3d-r2-a0-b3-b4.json",
        "feedback-20261211-101500.json",
        "details.txt",
    ] {
        assert!(!is_attachable_name(bad), "{bad}");
    }
}

/// Section 13.10: the 20 newest feedback files are kept; newest by the time
/// and number in the name; the file just written stays; other files stay.
#[test]
fn section_13_10_the_20_newest_feedback_files_stay() {
    assert_eq!(FEEDBACK_FILES_KEPT, 20);
    let folders = temp_folders("feedback-keep");
    fs::create_dir_all(&folders.feedback).unwrap();
    let base = seconds_of(2026, 12, 11, 10, 0, 0);
    let mut all = Vec::new();
    for second in 0..21 {
        all.push(feedback_file_name(at_seconds(base + second), 1));
    }
    // Two more in the last second: `-2` and `-3` are newer than the first.
    all.push(feedback_file_name(at_seconds(base + 20), 2));
    all.push(feedback_file_name(at_seconds(base + 20), 3));
    for name in &all {
        fs::write(folders.feedback.join(name), "{}").unwrap();
    }
    fs::write(folders.feedback.join("notes.txt"), "mine").unwrap();
    // The oldest file is the one just written: it stays.
    keep_newest_feedback_files(&folders.feedback, &all[0]);
    let left = file_names(&folders.feedback);
    assert_eq!(left.len(), 21);
    assert!(left.contains(&"notes.txt".to_string()));
    assert!(left.contains(&all[0]));
    // 23 feedback files, 20 kept, the one just written among them: the
    // three oldest after it are gone.
    for gone in &all[1..4] {
        assert!(!left.contains(gone), "{gone}");
    }
    for kept in &all[4..] {
        assert!(left.contains(kept), "{kept}");
    }
    remove_folders(&folders);
}

// ---------------------------------------------------------------------------
// Which files are offered (section 10.14).
// ---------------------------------------------------------------------------

/// Section 10.14: for a match, its file, the reports with its 8 digits, and
/// this instance's logs for each UTC day from the match's start to today,
/// in that order; a diagnostics log with the marking line holds addresses.
#[test]
fn section_10_14_the_files_of_a_match() {
    let folders = temp_folders("offer-match");
    create(&folders);
    let today = today_days();
    let now = SystemTime::now();
    let start_day = today - 2;
    let file_name = format!("match-{}-235900-0a010203.mgm", compact_date(start_day));
    fs::write(
        folders.matches.join(&file_name),
        match_file(match_id(), &[1, 2]),
    )
    .unwrap();
    // Another match's file and report.
    fs::write(
        folders
            .matches
            .join(format!("match-{}-101500-ffff0000.mgm", compact_date(today))),
        match_file(MatchId([0xff; 16]), &[1]),
    )
    .unwrap();
    fs::write(folders.reports.join("mismatch-ffff0000-r1-a0.json"), "{}").unwrap();
    for report in [
        "mismatch-0a010203-r10-a0.json",
        "mismatch-0a010203-r2-a1.json",
        "mismatch-0a010203-r2-a0.json",
    ] {
        fs::write(folders.reports.join(report), "{}").unwrap();
    }
    write_logs(&folders, &[today - 3, today - 2, today - 1, today], "main");
    write_logs(&folders, &[today], "main-2");
    fs::write(
        folders
            .logs
            .join(format!("diag-{}-main.log", compact_date(today - 1))),
        "2026-12-11T10:15:00.001Z  WARN gamelog: network_diagnostics on\n",
    )
    .unwrap();
    // No events file for today: only files that exist are offered.
    fs::remove_file(
        folders
            .logs
            .join(format!("events-{}-main.jsonl", compact_date(today))),
    )
    .unwrap();

    let offered = offer(
        &folders,
        "main",
        &OfferScope::Match {
            match_id: match_id(),
            file: None,
        },
        now,
    );
    let mut expected = vec![
        file_name.clone(),
        "mismatch-0a010203-r2-a0.json".to_string(),
        "mismatch-0a010203-r2-a1.json".to_string(),
        "mismatch-0a010203-r10-a0.json".to_string(),
    ];
    expected.extend(log_names(&[today - 2, today - 1], "main"));
    expected.push(format!("diag-{}-main.log", compact_date(today)));
    assert_eq!(names(&offered), expected);
    assert_eq!(offered.match_id, Some(match_id()));
    assert_eq!(offered.last_round, Some(2));
    let kinds: Vec<AttachmentType> = offered.files.iter().map(|file| file.kind).collect();
    assert_eq!(
        kinds[..6],
        [
            AttachmentType::Match,
            AttachmentType::Report,
            AttachmentType::Report,
            AttachmentType::Report,
            AttachmentType::Events,
            AttachmentType::Diagnostics,
        ]
    );
    let addresses: Vec<bool> = offered
        .files
        .iter()
        .map(|file| file.holds_addresses)
        .collect();
    assert_eq!(addresses.iter().filter(|&&marked| marked).count(), 1);
    let marked = offered
        .files
        .iter()
        .find(|file| file.holds_addresses)
        .unwrap();
    assert_eq!(
        marked.name,
        format!("diag-{}-main.log", compact_date(today - 1))
    );
    let first = &offered.files[0];
    assert_eq!(
        first.bytes,
        fs::metadata(folders.matches.join(&file_name))
            .unwrap()
            .len()
    );
    assert_eq!(first.path, folders.matches.join(&file_name));
    remove_folders(&folders);
}

/// Sections 10.14 and 13.3 (A236): a match's file is found by the match it
/// holds, whatever its name, and the newest one is told by when the match
/// started; of a file that cannot be read, the 8 digits of an older name
/// count, in either letter case.
#[test]
fn section_13_3_the_offer_finds_a_match_file_by_what_it_holds() {
    let folders = temp_folders("offer-by-contents");
    create(&folders);
    let now = SystemTime::now();
    let now_ms = u64::try_from(now.duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let scope = OfferScope::Match {
        match_id: match_id(),
        file: None,
    };
    let write = |name: &str, id: MatchId, started: u64| {
        let mut file = decode_match_file(&match_file(id, &[2])).unwrap();
        file.started = started;
        fs::write(folders.matches.join(name), encode_match_file(&file)).unwrap();
    };
    let capitals = format!("match-{}-000000-0A010203.mgm", compact_date(today_days()));
    fs::write(folders.matches.join(&capitals), "not a match file").unwrap();
    let offered = offer(&folders, "main", &scope, now);
    assert_eq!(names(&offered), [capitals.as_str()]);
    fs::remove_file(folders.matches.join(&capitals)).unwrap();

    let other = MatchId([0xff; 16]);
    write("the lost one.mgm", match_id(), now_ms - 3_600_000);
    write(
        "Kestrel_duel-vs-ai_2026-12-21_v0.7.0.mgm",
        other,
        now_ms - 7_200_000,
    );
    let offered = offer(&folders, "main", &scope, now);
    assert_eq!(names(&offered), ["the lost one.mgm"]);
    assert_eq!(offered.last_round, Some(2));
    let recent = offer(&folders, "main", &OfferScope::Recent, now);
    assert_eq!(names(&recent), ["the lost one.mgm"]);
    assert_eq!(recent.match_id, Some(match_id()));

    // In a folder the player made among the saved ones (section 10.16).
    let own = folders.kept.join("Playtest 3");
    fs::create_dir_all(&own).unwrap();
    let (loose, sorted) = ("the lost one.mgm", "the sorted one.mgm");
    fs::rename(folders.matches.join(loose), own.join(sorted)).unwrap();
    for scope in [&scope, &OfferScope::Recent] {
        assert_eq!(names(&offer(&folders, "main", scope, now)), [sorted]);
    }
    fs::rename(own.join(sorted), folders.matches.join(loose)).unwrap();

    // A match of two days ago is not recent, though its file was changed
    // just now.
    write("the lost one.mgm", match_id(), now_ms - 2 * DAY * 1_000);
    write(
        "Kestrel_duel-vs-ai_2026-12-21_v0.7.0.mgm",
        other,
        now_ms - 2 * DAY * 1_000,
    );
    let recent = offer(&folders, "main", &OfferScope::Recent, now);
    assert_eq!(names(&recent), Vec::<String>::new());
    remove_folders(&folders);
}

/// Section 10.14: a match's file may be in `matches/kept/`; a match with no
/// file yet offers today's logs; a replayed file is offered from where it
/// is.
#[test]
fn section_10_14_a_kept_file_a_match_without_file_and_a_replay() {
    let folders = temp_folders("offer-kept");
    create(&folders);
    let today = today_days();
    write_logs(&folders, &[today - 1, today], "main");
    let scope = OfferScope::Match {
        match_id: match_id(),
        file: None,
    };
    let offered = offer(&folders, "main", &scope, SystemTime::now());
    assert_eq!(names(&offered), log_names(&[today], "main"));
    assert_eq!(offered.match_id, Some(match_id()));

    let kept = format!("match-{}-000000-0a010203.mgm", compact_date(today - 1));
    fs::write(folders.kept.join(&kept), match_file(match_id(), &[4])).unwrap();
    let offered = offer(&folders, "main", &scope, SystemTime::now());
    let mut expected = vec![kept.clone()];
    expected.extend(log_names(&[today - 1, today], "main"));
    assert_eq!(names(&offered), expected);
    assert_eq!(offered.files[0].path, folders.kept.join(&kept));
    assert_eq!(offered.last_round, Some(4));

    let elsewhere = folders.data.join("a-replay.mgm");
    fs::write(&elsewhere, match_file(match_id(), &[1])).unwrap();
    let replay = OfferScope::Match {
        match_id: match_id(),
        file: Some(elsewhere.clone()),
    };
    let offered = offer(&folders, "main", &replay, SystemTime::now());
    assert_eq!(offered.files[0].name, "a-replay.mgm");
    assert_eq!(offered.files[0].path, elsewhere);
    assert_eq!(offered.files[0].kind, AttachmentType::Match);
    remove_folders(&folders);
}

/// Section 10.14: from the main menu, the newest match file in `matches/`
/// and `matches/kept/` whose start time is less than 24 hours old; and
/// otherwise none, with the logs of today and the day before.
#[test]
fn section_10_14_from_the_main_menu_the_newest_match_of_the_last_24_hours() {
    let folders = temp_folders("offer-recent");
    create(&folders);
    let now_seconds = seconds_of(2026, 12, 11, 12, 0, 0);
    let now = at_seconds(now_seconds);
    let today = now_seconds / DAY;
    write_logs(&folders, &[today - 2, today - 1, today], "main");
    // 25 hours old: too old.
    fs::write(
        folders.matches.join("match-20261210-110000-0b0b0b0b.mgm"),
        match_file(MatchId([0x0b; 16]), &[1]),
    )
    .unwrap();
    let offered = offer(&folders, "main", &OfferScope::Recent, now);
    assert_eq!(names(&offered), log_names(&[today - 1, today], "main"));
    assert_eq!(offered.match_id, None);
    assert_eq!(offered.last_round, None);

    // 23 hours old, in `kept/`, and an older one in `matches/`.
    fs::write(
        folders.kept.join("match-20261210-130000-0c0c0c0c.mgm"),
        match_file(MatchId([0x0c; 16]), &[1, 2, 3]),
    )
    .unwrap();
    fs::write(
        folders.matches.join("match-20261210-125959-0d0d0d0d.mgm"),
        match_file(MatchId([0x0d; 16]), &[1]),
    )
    .unwrap();
    fs::write(folders.reports.join("mismatch-0c0c0c0c-r3-a0.json"), "{}").unwrap();
    let offered = offer(&folders, "main", &OfferScope::Recent, now);
    let mut expected = vec![
        "match-20261210-130000-0c0c0c0c.mgm".to_string(),
        "mismatch-0c0c0c0c-r3-a0.json".to_string(),
    ];
    expected.extend(log_names(&[today - 1, today], "main"));
    assert_eq!(names(&offered), expected);
    assert_eq!(offered.match_id, Some(MatchId([0x0c; 16])));
    assert_eq!(offered.last_round, Some(3));
    remove_folders(&folders);
}

/// Section 10.14: from the crash offer, the logs of the run that did not
/// close, from its first day to today, and no match.
#[test]
fn section_10_14_from_the_crash_offer_the_logs_of_the_run_that_did_not_close() {
    let folders = temp_folders("offer-crash");
    create(&folders);
    let today = today_days();
    write_logs(
        &folders,
        &[today - 4, today - 3, today - 2, today - 1, today],
        "main",
    );
    let (year, month, day) = common::civil_date(today - 3);
    let started = format!("{year:04}-{month:02}-{day:02}T23:59:59.000Z");
    let offered = offer(
        &folders,
        "main",
        &OfferScope::AfterCrash {
            started: Some(started),
        },
        SystemTime::now(),
    );
    assert_eq!(
        names(&offered),
        log_names(&[today - 3, today - 2, today - 1, today], "main")
    );
    assert_eq!(offered.match_id, None);
    // A marker that held no time: today only, as the run's first day is not
    // known.
    let offered = offer(
        &folders,
        "main",
        &OfferScope::AfterCrash { started: None },
        SystemTime::now(),
    );
    assert_eq!(names(&offered), log_names(&[today], "main"));
    remove_folders(&folders);
}

// ---------------------------------------------------------------------------
// Building and writing (section 13.10).
// ---------------------------------------------------------------------------

/// Section 13.10: the answers, the chosen files read now, logs cut and
/// match files in hexadecimal; an unreadable file is left out.
#[test]
fn section_13_10_building_a_feedback_file() {
    let folders = temp_folders("build");
    create(&folders);
    let events = folders.logs.join("events-20261211-main.jsonl");
    fs::write(&events, "{\"ev\":\"app_started\"}\n").unwrap();
    let mut long = Vec::new();
    while long.len() <= LOG_TAIL_BYTES {
        long.extend_from_slice(b"2026-12-11T10:15:00.000Z  WARN game: a line\n");
    }
    let diag = folders.logs.join("diag-20261211-main.log");
    fs::write(&diag, &long).unwrap();
    let match_path = folders.matches.join("match-20261211-101500-0a010203.mgm");
    let match_bytes = match_file(match_id(), &[1]);
    fs::write(&match_path, &match_bytes).unwrap();
    let report = folders.reports.join("mismatch-0a010203-r1-a0.json");
    fs::write(&report, "{\"match\":1}").unwrap();
    let missing = folders.reports.join("mismatch-0a010203-r9-a0.json");

    let files = vec![
        FeedbackSource {
            kind: AttachmentType::Match,
            path: match_path,
        },
        FeedbackSource {
            kind: AttachmentType::Report,
            path: missing,
        },
        FeedbackSource {
            kind: AttachmentType::Report,
            path: report,
        },
        FeedbackSource {
            kind: AttachmentType::Events,
            path: events,
        },
        FeedbackSource {
            kind: AttachmentType::Diagnostics,
            path: diag,
        },
    ];
    let mut asked = request(files);
    asked.details = "It froze.\tThen\r\nit went on.".to_string();
    let created = at_seconds(seconds_of(2026, 12, 11, 10, 15, 7));
    let file = build_feedback(&asked, created);
    assert_eq!(file.format, 2);
    assert_eq!(file.form, Some(FeedbackForm::Problem));
    assert_eq!(file.created, "2026-12-11T10:15:07.000Z");
    assert_eq!(file.kind, FeedbackKind::Bug);
    // A problem: no ratings, no experience texts and no kinds.
    assert_eq!(file.ratings, Ratings::default());
    assert_eq!((file.enjoyed.as_str(), file.frustrated.as_str()), ("", ""));
    assert!(file.too_strong.is_empty() && file.too_weak.is_empty());
    assert_eq!(file.severity, Some(Severity::Sev2));
    assert_eq!(file.repeats, Some(Repeats::Sometimes));
    assert_eq!(file.details, "It froze.Then\nit went on.");
    assert_eq!(file.match_id, Some(match_id()));
    assert_eq!(file.round, Some(3));
    assert!(file.settings.is_some());
    let names: Vec<&str> = file.files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "match-20261211-101500-0a010203.mgm",
            "mismatch-0a010203-r1-a0.json",
            "events-20261211-main.jsonl",
            "diag-20261211-main.log",
        ]
    );
    let matched = &file.files[0];
    assert_eq!(matched.encoding, Encoding::Hex);
    assert_eq!(matched.content, protocol::hash::to_hex(&match_bytes));
    assert_eq!(matched.bytes, u64::try_from(match_bytes.len()).unwrap());
    assert!(!matched.truncated);
    assert_eq!(file.files[1].content, "{\"match\":1}");
    assert_eq!(file.files[1].encoding, Encoding::Text);
    let cut = &file.files[3];
    assert!(cut.truncated);
    assert_eq!(cut.bytes, u64::try_from(long.len()).unwrap());
    assert!(cut.content.len() < LOG_TAIL_BYTES);
    assert!(cut.content.starts_with("2026-12-11T10:15:00.000Z"));
    assert!(file.is_sound());

    // The experience form: `EXP`, the ratings and the four texts; severity
    // and repeats are null and no kind is listed.
    let mut experience = request(Vec::new());
    experience.form = FeedbackForm::Experience;
    let file = build_feedback(&experience, created);
    assert_eq!(file.form, Some(FeedbackForm::Experience));
    assert_eq!(file.kind, FeedbackKind::Experience);
    assert_eq!(file.severity, None);
    assert_eq!(file.repeats, None);
    assert_eq!(file.ratings.balance, Some(4));
    assert_eq!(file.ratings.fun, Some(5));
    assert_eq!(file.enjoyed, "Thebattles");
    assert_eq!(file.frustrated, "The shop");
    assert_eq!(file.details, "It froze.\nThen it went on.");
    assert_eq!(file.wanted, "No freeze");
    assert!(file.too_strong.is_empty() && file.too_weak.is_empty());
    assert!(file.is_sound());

    // The balance form: `BAL`, the kinds ticked, each once in the order of
    // section 12.1, and its two texts; no ratings, no experience texts.
    let mut balance = request(Vec::new());
    balance.form = FeedbackForm::Balance;
    let file = build_feedback(&balance, created);
    assert_eq!(file.form, Some(FeedbackForm::Balance));
    assert_eq!(file.kind, FeedbackKind::Balance);
    assert_eq!(file.severity, None);
    assert_eq!(file.repeats, None);
    assert_eq!(file.ratings, Ratings::default());
    assert_eq!(file.too_strong, [UnitKind::Striker, UnitKind::Echo]);
    assert_eq!(file.too_weak, [UnitKind::Chaff]);
    assert_eq!((file.enjoyed.as_str(), file.frustrated.as_str()), ("", ""));
    assert_eq!(file.wanted, "No freeze");
    assert!(file.is_sound());
    remove_folders(&folders);
}

/// Section 13.10 and A133: a match file attached to a feedback file has every
/// seat's name emptied; one that does not decode is left out.
#[test]
fn a133_a_feedback_file_holds_no_display_name() {
    let folders = temp_folders("names");
    create(&folders);
    let mut named = decode_match_file(&match_file(match_id(), &[1])).unwrap();
    named.seats = (0..2)
        .map(|slot| FileSeat {
            slot,
            team: slot,
            kind: SeatKind::Person,
            colour: slot + 1,
            builder: AiLevel::Random,
            name: format!("Kestrel{slot}"),
        })
        .collect();
    named.started = seconds_of(2026, 12, 11, 10, 15, 0) * 1_000;
    let named_bytes = encode_match_file(&named);
    // The file's own name holds the names too (A236).
    let named_path = folders
        .matches
        .join("Kestrel0-Kestrel1_duel_2026-12-11_v0.7.0.mgm");
    fs::write(&named_path, &named_bytes).unwrap();
    let broken_path = folders.matches.join("match-20261211-111500-0b010203.mgm");
    fs::write(&broken_path, &named_bytes[..named_bytes.len() - 3]).unwrap();

    let files = [named_path, broken_path]
        .into_iter()
        .map(|path| FeedbackSource {
            kind: AttachmentType::Match,
            path,
        })
        .collect();
    let file = build_feedback(
        &request(files),
        at_seconds(seconds_of(2026, 12, 11, 12, 0, 0)),
    );
    assert_eq!(
        file.files.len(),
        1,
        "the file that does not decode is left out"
    );
    let attached = &file.files[0];
    assert_eq!(attached.name, "match-20261211-101500-0a010203.mgm");
    assert!(is_attachable_name(&attached.name));
    assert_eq!(attached.bytes, u64::try_from(named_bytes.len()).unwrap());
    assert_eq!(
        attached.content,
        protocol::hash::to_hex(&encode_match_file(&named.clone().without_names()))
    );
    assert!(!feedback_to_json(&file).contains("Kestrel"));
    remove_folders(&folders);
}

/// Section 13.10: one JSON object, its fields in the order of the section;
/// `match` as 32 hexadecimal digits; `null` for what does not apply; the
/// ratings and the settings in their order. Read back, it is the same.
#[test]
fn section_13_10_the_json_form() {
    let mut asked = request(Vec::new());
    asked.form = FeedbackForm::Experience;
    asked.ratings = Ratings {
        balance: Some(2),
        look: Some(5),
        fun: Some(4),
        ..Ratings::default()
    };
    let file = build_feedback(&asked, at_seconds(seconds_of(2026, 12, 11, 10, 15, 7)));
    let text = feedback_to_json(&file);
    let order = [
        "\"format\":",
        "\"game_version\":",
        "\"form\":",
        "\"created\":",
        "\"os\":",
        "\"graphics_backend\":",
        "\"instance\":",
        "\"kind\":",
        "\"severity\":",
        "\"screen\":",
        "\"repeats\":",
        "\"ratings\":",
        "\"match\":",
        "\"round\":",
        "\"after_crash\":",
        "\"details\":",
        "\"wanted\":",
        "\"enjoyed\":",
        "\"frustrated\":",
        "\"too_strong\":",
        "\"too_weak\":",
        "\"settings\":",
        "\"files\":",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|key| text.find(key).unwrap_or_else(|| panic!("{key} in {text}")))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
    assert!(text.starts_with("{\"format\":2,"));
    assert!(text.contains(
        "\"ratings\":{\"balance\":2,\"feel\":null,\"interface\":null,\"look\":5,\"performance\":null,\"fun\":4}"
    ));
    assert!(text.contains("\"settings\":{\"display\":{\"mode\":\"windowed\",\"vsync\":true}}"));

    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["os"], json!("linux"));
    assert_eq!(value["graphics_backend"], json!("vulkan"));
    assert_eq!(value["form"], json!("experience"));
    assert_eq!(value["kind"], json!("EXP"));
    assert_eq!(value["enjoyed"], json!("Thebattles"));
    assert_eq!(value["frustrated"], json!("The shop"));
    assert_eq!(value["too_strong"], json!([]));
    assert_eq!(value["too_weak"], json!([]));
    assert_eq!(value["severity"], Value::Null);
    assert_eq!(value["repeats"], Value::Null);
    assert_eq!(value["screen"], json!("build"));
    assert_eq!(value["match"], json!(protocol::hash::to_hex(&match_id().0)));
    assert_eq!(value["round"], json!(3));
    assert_eq!(value["after_crash"], json!(false));
    assert_eq!(value["files"], json!([]));

    assert_eq!(feedback_from_json(&text), Some(file.clone()));

    let mut no_match = file;
    no_match.match_id = None;
    no_match.round = None;
    no_match.settings = None;
    let text = feedback_to_json(&no_match);
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["match"], Value::Null);
    assert_eq!(value["round"], Value::Null);
    assert_eq!(value["settings"], Value::Null);
    assert_eq!(feedback_from_json(&text), Some(no_match));

    // The balance form: the kinds as their identifiers of section 12.1.
    let mut asked = request(Vec::new());
    asked.form = FeedbackForm::Balance;
    let file = build_feedback(&asked, at_seconds(seconds_of(2026, 12, 11, 10, 15, 7)));
    let text = feedback_to_json(&file);
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["form"], json!("balance"));
    assert_eq!(value["kind"], json!("BAL"));
    assert_eq!(value["too_strong"], json!(["striker", "echo"]));
    assert_eq!(value["too_weak"], json!(["chaff"]));
    assert_eq!(value["enjoyed"], json!(""));
    assert_eq!(feedback_from_json(&text), Some(file));
}

/// Section 13.10: a file of format 1, written by a build before 0.7.0, is
/// still read: it has no `form` and none of the four new fields, and its
/// `kind` may be one of the five feedback kinds, with ratings.
#[test]
fn section_13_10_a_file_of_format_1_is_still_read() {
    let text = r#"{"format":1,"game_version":"0.6.1","created":"2026-12-11T10:15:07.000Z","os":"windows","graphics_backend":"dx12","instance":"main","kind":"FEEL","severity":null,"screen":"battle","repeats":null,"ratings":{"balance":2,"feel":null,"interface":null,"look":5,"performance":null,"fun":4},"match":null,"round":null,"after_crash":false,"details":"Pace","wanted":"Faster","settings":null,"files":[]}"#;
    let file = feedback_from_json(text).expect("a format 1 file is read");
    assert_eq!(file.format, 1);
    assert_eq!(file.form, None);
    assert_eq!(file.kind, FeedbackKind::Feel);
    assert_eq!(file.ratings.look, Some(5));
    assert_eq!(file.details, "Pace");
    assert_eq!((file.enjoyed.as_str(), file.frustrated.as_str()), ("", ""));
    assert!(file.too_strong.is_empty() && file.too_weak.is_empty());
    // A problem of format 1 keeps its severity and repeats.
    let problem = text
        .replace("\"FEEL\"", "\"BUG\"")
        .replace("\"severity\":null", "\"severity\":\"sev2\"");
    assert!(feedback_from_json(&problem).is_some());
    // Neither format's rules hold for the other.
    for bad in [
        text.replace("\"format\":1", "\"format\":2"),
        text.replace("\"FEEL\"", "\"EXP\""),
        text.replace("\"game_version\"", "\"form\":\"problem\",\"game_version\""),
        text.replace("\"severity\":null", "\"severity\":\"sev2\""),
    ] {
        assert_eq!(feedback_from_json(&bad), None, "{bad}");
    }
}

/// Section 13.10: a feedback file that cannot be read is refused.
#[test]
fn section_13_10_reading_refuses_what_is_not_a_feedback_file() {
    let good = feedback_to_json(&build_feedback(&request(Vec::new()), SystemTime::now()));
    assert!(feedback_from_json(&good).is_some());
    let on_form = |form: FeedbackForm| {
        let mut asked = request(Vec::new());
        asked.form = form;
        feedback_to_json(&build_feedback(&asked, SystemTime::now()))
    };
    let experience = on_form(FeedbackForm::Experience);
    let balance = on_form(FeedbackForm::Balance);
    assert!(feedback_from_json(&experience).is_some());
    assert!(feedback_from_json(&balance).is_some());
    for bad in [
        String::new(),
        "{}".to_string(),
        "not json".to_string(),
        good.replace("\"format\":2", "\"format\":1"),
        good.replace("\"format\":2", "\"format\":3"),
        good.replace("\"form\":\"problem\"", "\"form\":\"balance\""),
        good.replace("\"form\":\"problem\",", ""),
        good.replace("\"balance\":null", "\"balance\":4"),
        good.replace("\"too_weak\":[]", "\"too_weak\":[\"chaff\"]"),
        experience.replace("\"balance\":4", "\"balance\":9"),
        experience.replace("\"EXP\"", "\"BUG\""),
        balance.replace("\"striker\",\"echo\"", "\"echo\",\"striker\""),
        balance.replace("\"striker\"", "\"strikers\""),
        good.replace("\"BUG\"", "\"WHAT\""),
        good.replace(&protocol::hash::to_hex(&match_id().0), "0a"),
    ] {
        assert_eq!(feedback_from_json(&bad), None, "{bad}");
    }
}

/// Section 13.10: written as `NAME.tmp` renamed over the name of the save's
/// time, `-2` when the name is taken.
#[test]
fn section_13_10_writing_a_feedback_file() {
    let folders = temp_folders("write");
    let time = at_seconds(seconds_of(2026, 12, 11, 10, 15, 7));
    let file = build_feedback(&request(Vec::new()), time);
    let (name, path, bytes) = write_feedback(&folders.feedback, &file, time).unwrap();
    assert_eq!(name, "feedback-20261211-101507.json");
    assert_eq!(path, folders.feedback.join(&name));
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(bytes, u64::try_from(text.len()).unwrap());
    assert_eq!(feedback_from_json(&text), Some(file.clone()));
    let (second, _, _) = write_feedback(&folders.feedback, &file, time).unwrap();
    assert_eq!(second, "feedback-20261211-101507-2.json");
    assert_eq!(
        file_names(&folders.feedback),
        [
            "feedback-20261211-101507-2.json".to_string(),
            "feedback-20261211-101507.json".to_string()
        ]
    );
    remove_folders(&folders);
}

/// Section 13.2: `feedback_saved` with the file's name only, its codes and
/// how many files it holds; written by the log when it saves one.
#[test]
fn section_13_2_feedback_saved_is_written_with_the_file() {
    let folders = temp_folders("save");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    let events = folders.logs.join("events-20261211-main.jsonl");
    fs::write(&events, "{}\n").unwrap();
    let saved = log
        .save_feedback(&request(vec![
            FeedbackSource {
                kind: AttachmentType::Events,
                path: events,
            },
            FeedbackSource {
                kind: AttachmentType::Report,
                path: PathBuf::from("no-such-report.json"),
            },
            FeedbackSource {
                kind: AttachmentType::Match,
                path: PathBuf::from("Kestrel-Halcyon_duel_2026-12-11_v0.7.0.mgm"),
            },
        ]))
        .unwrap();
    log.flush();
    assert!(saved.name.starts_with("feedback-"));
    assert_eq!(saved.path, folders.feedback.join(&saved.name));
    assert_eq!(saved.bytes, fs::metadata(&saved.path).unwrap().len());
    assert_eq!(saved.file.files.len(), 1);
    let line = read_events(&folders, "main")
        .into_iter()
        .find(|event| event["ev"] == "feedback_saved")
        .expect("feedback_saved");
    assert_eq!(line["file"], json!(saved.name));
    assert_eq!(line["kind"], json!("BUG"));
    assert_eq!(line["severity"], json!("sev2"));
    assert_eq!(line["screen"], json!("build"));
    assert_eq!(line["attachments"], json!(1));
    // The unreadable file is named in a warn line, by its file name only.
    let diag = fs::read_to_string(diag_path(&folders, "main")).unwrap();
    assert!(diag.contains("no-such-report.json"), "{diag}");
    // A match file's name holds display names, so its line has none (A236).
    assert!(diag.contains("could not be read: a match file"), "{diag}");
    assert!(!diag.contains("Kestrel"), "{diag}");
    drop(log);
    remove_folders(&folders);
}

/// Section 13.2: `feedback_sent`, with the file's name only, its size and
/// whether the service took it.
#[test]
fn section_13_2_feedback_sent_as_json() {
    let event = GameEvent {
        context: EventContext::default(),
        kind: EventKind::FeedbackSent {
            file: "feedback-20261211-101507.json".to_string(),
            bytes: 4_096,
            ok: false,
        },
    };
    assert_eq!(event.kind.name(), "feedback_sent");
    assert_eq!(event.kind.level(), EventLevel::Normal);
    assert_eq!(
        Value::Object(event_to_json(&event)),
        json!({"ev": "feedback_sent", "file": "feedback-20261211-101507.json",
               "bytes": 4096, "ok": false})
    );
}

/// Section 13.2 (R22.5): `match_sent`, with the match, the copy's size and
/// whether the service took it.
#[test]
fn section_13_2_match_sent_as_json() {
    let event = GameEvent {
        context: EventContext {
            match_id: Some(MatchId([0xab; 16])),
            ..EventContext::default()
        },
        kind: EventKind::MatchSent {
            bytes: 20_480,
            ok: true,
        },
    };
    assert_eq!(event.kind.name(), "match_sent");
    assert_eq!(event.kind.level(), EventLevel::Normal);
    assert_eq!(
        Value::Object(event_to_json(&event)),
        json!({"ev": "match_sent", "match": "ab".repeat(16), "bytes": 20480, "ok": true})
    );
}

/// Section 13.2: the JSON of the two new events.
#[test]
fn section_13_2_feedback_saved_and_unclean_exit_as_json() {
    let saved = event_to_json(&GameEvent {
        context: EventContext::default(),
        kind: EventKind::FeedbackSaved {
            file: "feedback-20261211-101507.json".to_string(),
            kind: FeedbackKind::Balance,
            severity: None,
            screen: FeedbackScreen::All,
            attachments: 0,
        },
    });
    assert_eq!(
        Value::Object(saved),
        json!({"ev": "feedback_saved", "file": "feedback-20261211-101507.json",
               "kind": "BAL", "severity": null, "screen": "all", "attachments": 0})
    );
    let unclean = event_to_json(&GameEvent {
        context: EventContext::default(),
        kind: EventKind::UncleanExit {
            started: Some("2026-12-11T10:15:07.000Z".to_string()),
        },
    });
    assert_eq!(
        Value::Object(unclean),
        json!({"ev": "unclean_exit", "started": "2026-12-11T10:15:07.000Z"})
    );
}

// ---------------------------------------------------------------------------
// The line `network_diagnostics on` (section 13.2).
// ---------------------------------------------------------------------------

/// Section 13.2: when network diagnostics take effect, at start or when
/// Apply turns them on, the log first writes the warn line of `gamelog`
/// `network_diagnostics on`.
#[test]
fn section_13_2_network_diagnostics_on_is_written_when_they_take_effect() {
    let folders = temp_folders("netdiag-start");
    let mut on = config("main");
    on.levels.network_diagnostics = true;
    let log = GameLog::start_in(folders.clone(), on).unwrap();
    log.flush();
    let text = fs::read(diag_path(&folders, "main")).unwrap();
    assert!(holds_network_addresses(&text));
    drop(log);
    remove_folders(&folders);

    let folders = temp_folders("netdiag-apply");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    log.flush();
    assert!(!holds_network_addresses(
        &fs::read(diag_path(&folders, "main")).unwrap()
    ));
    let off = levels(EventLevel::Normal);
    log.set_levels(off);
    log.set_levels(Levels {
        network_diagnostics: true,
        ..off
    });
    // Applying them again while they are on writes no second line.
    log.set_levels(Levels {
        network_diagnostics: true,
        ..off
    });
    log.flush();
    let text = fs::read_to_string(diag_path(&folders, "main")).unwrap();
    assert!(holds_network_addresses(text.as_bytes()));
    assert_eq!(text.matches("network_diagnostics on").count(), 1, "{text}");
    drop(log);
    remove_folders(&folders);
}

// ---------------------------------------------------------------------------
// The clean-close marker (section 13.1).
// ---------------------------------------------------------------------------

/// Section 13.1: `logs/INSTANCE.running` holds the UTC start time; a clean
/// close deletes it; one left over says the run before did not close
/// cleanly, and is written afresh.
#[test]
fn section_13_1_the_clean_close_marker() {
    let folders = temp_folders("marker");
    let marker = folders.logs.join("main.running");
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    assert_eq!(log.mark_running(), None);
    let first = fs::read_to_string(&marker).unwrap();
    assert!(is_rfc3339_millis_utc(&first), "{first}");
    drop(log);
    // The run ended without a clean close: the marker is still there.
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    assert_eq!(log.mark_running(), Some(Some(first)));
    assert!(is_rfc3339_millis_utc(&fs::read_to_string(&marker).unwrap()));
    log.clear_running();
    assert!(!marker.exists());
    drop(log);
    // A clean close leaves nothing behind.
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    assert_eq!(log.mark_running(), None);
    drop(log);
    // A marker that holds no time.
    fs::write(&marker, "not a time \u{1b}").unwrap();
    let log = GameLog::start_in(folders.clone(), config("main")).unwrap();
    assert_eq!(log.mark_running(), Some(None));
    drop(log);
    // Another instance has a marker of its own.
    let log = GameLog::start_in(folders.clone(), config("other")).unwrap();
    assert_eq!(log.mark_running(), None);
    assert!(folders.logs.join("other.running").exists());
    drop(log);
    remove_folders(&folders);
}
