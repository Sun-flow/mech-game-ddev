//! `mech-harness feedback FILE DIR` (SPECS.md section 13.10, "Reading one
//! back"): "prints one line `NAME VALUE` for each of `game_version`, `os`,
//! `graphics_backend`, `kind`, `severity`, `screen`, `repeats`, `match`,
//! `round` and `after_crash`, in that order (`-` for `null`), then one line
//! `rating NAME VALUE` for each of the six ratings, then one line
//! `file NAME TYPE BYTES TRUNCATED` per file. It writes each file into DIR
//! under its name, decoding a match file from hexadecimal, and writes
//! `details.txt`, `wanted.txt` and, when present, `settings.json` beside
//! them. DIR is created if it does not exist; a name that holds a path
//! separator or is not a file name of section 13.1, or a file that already
//! exists in DIR, stops it with status 1, as does a feedback file that
//! cannot be read."
//!
//! The feedback files are made by hand and written with `gamelog`'s own
//! JSON form.

mod common;

use std::fs;

use common::{harness, stdout_of, temp_path, write_temp};
use gamelog::feedback::feedback_to_json;
use protocol::event::Os;
use protocol::feedback::{
    Attachment, AttachmentType, Encoding, FeedbackKind, FeedbackScreen, GraphicsBackend, Ratings,
    Repeats, SettingValue, SettingsTable, Severity,
};
use protocol::hash::to_hex;
use protocol::{FeedbackFile, MatchId};

const MATCH_NAME: &str = "match-20261211-101500-0a010203.mgm";
const EVENTS_NAME: &str = "events-20261211-main.jsonl";
const DIAG_NAME: &str = "diag-20261211-main.log";
const REPORT_NAME: &str = "mismatch-0a010203-r1-a0.json";

fn match_bytes() -> Vec<u8> {
    // Any bytes: the harness decodes and writes them, never reads them as a
    // match.
    (0..=255).collect()
}

fn text_file(name: &str, kind: AttachmentType, content: &str, truncated: bool) -> Attachment {
    Attachment {
        name: name.to_string(),
        kind,
        bytes: u64::try_from(content.len()).unwrap() + if truncated { 100 } else { 0 },
        truncated,
        encoding: Encoding::Text,
        content: content.to_string(),
    }
}

/// A bug report from a match, with every kind of file and the settings.
fn bug_report() -> FeedbackFile {
    let mut id = [0x77; 16];
    id[..4].copy_from_slice(&[0x0a, 0x01, 0x02, 0x03]);
    let bytes = match_bytes();
    FeedbackFile {
        format: 1,
        game_version: "0.2.0".to_string(),
        created: "2026-12-11T10:15:07.000Z".to_string(),
        os: Os::Windows,
        graphics_backend: GraphicsBackend::Dx12,
        instance: "main".to_string(),
        kind: FeedbackKind::Bug,
        severity: Some(Severity::Sev2),
        screen: FeedbackScreen::Battle,
        repeats: Some(Repeats::Sometimes),
        ratings: Ratings {
            balance: Some(4),
            look: Some(2),
            fun: Some(5),
            ..Ratings::default()
        },
        match_id: Some(MatchId(id)),
        round: Some(3),
        after_crash: false,
        details: "It froze.\nThen it went on.".to_string(),
        wanted: String::new(),
        settings: Some(SettingsTable(vec![
            (
                "display".to_string(),
                SettingValue::Table(SettingsTable(vec![
                    ("mode".to_string(), SettingValue::Text("windowed".into())),
                    ("vsync".to_string(), SettingValue::Bool(true)),
                ])),
            ),
            (
                "controls".to_string(),
                SettingValue::Table(SettingsTable(vec![(
                    "pan_speed".to_string(),
                    SettingValue::Integer(100),
                )])),
            ),
        ])),
        files: vec![
            Attachment {
                name: MATCH_NAME.to_string(),
                kind: AttachmentType::Match,
                bytes: u64::try_from(bytes.len()).unwrap(),
                truncated: false,
                encoding: Encoding::Hex,
                content: to_hex(&bytes),
            },
            text_file(REPORT_NAME, AttachmentType::Report, "{\"match\":1}", false),
            text_file(
                EVENTS_NAME,
                AttachmentType::Events,
                "{\"ev\":\"app_started\"}\n",
                false,
            ),
            text_file(
                DIAG_NAME,
                AttachmentType::Diagnostics,
                "2026-12-11T10:15:00.000Z  WARN game: a line\n",
                true,
            ),
        ],
    }
}

/// Balance feedback from the main menu: no match, no files, no settings.
fn balance_feedback() -> FeedbackFile {
    FeedbackFile {
        format: 1,
        game_version: "0.2.0".to_string(),
        created: "2026-12-11T10:15:07.000Z".to_string(),
        os: Os::Linux,
        graphics_backend: GraphicsBackend::None,
        instance: "second".to_string(),
        kind: FeedbackKind::Balance,
        severity: None,
        screen: FeedbackScreen::All,
        repeats: None,
        ratings: Ratings {
            balance: Some(2),
            feel: Some(3),
            performance: Some(5),
            ..Ratings::default()
        },
        match_id: None,
        round: None,
        after_crash: true,
        details: "Snipers win too often.".to_string(),
        wanted: "Cheaper Chaff".to_string(),
        settings: None,
        files: Vec::new(),
    }
}

/// A fresh, missing output folder for `name`.
fn out_dir(name: &str) -> String {
    let dir = temp_path(&format!("feedback-out-{name}"));
    let _ = fs::remove_dir_all(&dir);
    dir.to_string_lossy().into_owned()
}

fn write_feedback(name: &str, file: &FeedbackFile) -> String {
    write_temp(
        &format!("feedback-{name}.json"),
        feedback_to_json(file).as_bytes(),
    )
}

fn status(args: &[&str]) -> Option<i32> {
    harness(args).status.code()
}

/// The codes, the ratings and the files, in the order of the section.
#[test]
fn section_13_10_feedback_prints_the_codes_ratings_and_files() {
    let path = write_feedback("printed", &bug_report());
    let dir = out_dir("printed");
    let out = stdout_of(&["feedback", &path, &dir]);
    let expected = format!(
        "game_version 0.2.0\n\
         os windows\n\
         graphics_backend dx12\n\
         kind BUG\n\
         severity sev2\n\
         screen battle\n\
         repeats sometimes\n\
         match 0a010203777777777777777777777777\n\
         round 3\n\
         after_crash false\n\
         rating balance 4\n\
         rating feel -\n\
         rating interface -\n\
         rating look 2\n\
         rating performance -\n\
         rating fun 5\n\
         file {MATCH_NAME} match 256 false\n\
         file {REPORT_NAME} report 11 false\n\
         file {EVENTS_NAME} events 21 false\n\
         file {DIAG_NAME} diagnostics 144 true\n"
    );
    assert_eq!(out, expected);
}

/// `-` for every `null`; feedback rather than a problem.
#[test]
fn section_13_10_feedback_prints_a_dash_for_null() {
    let path = write_feedback("nulls", &balance_feedback());
    let dir = out_dir("nulls");
    let out = stdout_of(&["feedback", &path, &dir]);
    assert_eq!(
        out,
        "game_version 0.2.0\n\
         os linux\n\
         graphics_backend none\n\
         kind BAL\n\
         severity -\n\
         screen all\n\
         repeats -\n\
         match -\n\
         round -\n\
         after_crash true\n\
         rating balance 2\n\
         rating feel 3\n\
         rating interface -\n\
         rating look -\n\
         rating performance 5\n\
         rating fun -\n"
    );
    // No settings: no settings.json; the two texts as typed.
    let mut written: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    written.sort();
    assert_eq!(written, ["details.txt", "wanted.txt"]);
    let dir = std::path::Path::new(&dir);
    assert_eq!(
        fs::read_to_string(dir.join("details.txt")).unwrap(),
        "Snipers win too often."
    );
    assert_eq!(
        fs::read_to_string(dir.join("wanted.txt")).unwrap(),
        "Cheaper Chaff"
    );
}

/// Each file is written under its name, the match file decoded from
/// hexadecimal; the texts and the settings beside them; DIR is created.
#[test]
fn section_13_10_feedback_writes_the_files_back() {
    let report = bug_report();
    let path = write_feedback("written", &report);
    let dir = out_dir("written");
    stdout_of(&["feedback", &path, &dir]);
    let dir = std::path::Path::new(&dir);
    assert_eq!(fs::read(dir.join(MATCH_NAME)).unwrap(), match_bytes());
    for file in &report.files[1..] {
        assert_eq!(
            fs::read_to_string(dir.join(&file.name)).unwrap(),
            file.content,
            "{}",
            file.name
        );
    }
    assert_eq!(
        fs::read_to_string(dir.join("details.txt")).unwrap(),
        "It froze.\nThen it went on."
    );
    assert_eq!(fs::read_to_string(dir.join("wanted.txt")).unwrap(), "");
    let settings: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("settings.json")).unwrap()).unwrap();
    assert_eq!(
        settings,
        serde_json::json!({
            "display": {"mode": "windowed", "vsync": true},
            "controls": {"pan_speed": 100},
        })
    );
    // The settings keep the order of the file: display before controls.
    let text = fs::read_to_string(dir.join("settings.json")).unwrap();
    assert!(text.find("display").unwrap() < text.find("controls").unwrap());
}

/// A file that already exists in DIR stops it with status 1.
#[test]
fn section_13_10_feedback_stops_on_a_file_that_exists() {
    let path = write_feedback("exists", &bug_report());
    let dir = out_dir("exists");
    fs::create_dir_all(&dir).unwrap();
    let held = std::path::Path::new(&dir).join(EVENTS_NAME);
    fs::write(&held, "mine").unwrap();
    assert_eq!(status(&["feedback", &path, &dir]), Some(1));
    // Nothing of it was overwritten.
    assert_eq!(fs::read_to_string(&held).unwrap(), "mine");

    let dir = out_dir("exists-text");
    fs::create_dir_all(&dir).unwrap();
    fs::write(std::path::Path::new(&dir).join("details.txt"), "mine").unwrap();
    assert_eq!(status(&["feedback", &path, &dir]), Some(1));

    // A second run into the same folder finds its own files there.
    let dir = out_dir("twice");
    stdout_of(&["feedback", &path, &dir]);
    assert_eq!(status(&["feedback", &path, &dir]), Some(1));
}

/// A name with a path separator, or one that is not a file name of section
/// 13.1, stops it with status 1 and writes nothing.
#[test]
fn section_13_10_feedback_stops_on_a_name_that_is_not_a_file_name() {
    for (case, name) in [
        ("up", "../events-20261211-main.jsonl"),
        ("slash", "logs/events-20261211-main.jsonl"),
        ("backslash", "logs\\events-20261211-main.jsonl"),
        ("settings", "settings.toml"),
        ("details", "details.txt"),
        ("empty", ""),
    ] {
        let mut report = bug_report();
        report.files[2].name = name.to_string();
        let path = write_feedback(&format!("name-{case}"), &report);
        let dir = out_dir(&format!("name-{case}"));
        assert_eq!(status(&["feedback", &path, &dir]), Some(1), "{name:?}");
        let written = fs::read_dir(&dir).map_or(0, |entries| entries.count());
        assert_eq!(written, 0, "{name:?}");
    }
}

/// A feedback file that cannot be read stops it with status 1.
#[test]
fn section_13_10_feedback_stops_on_a_file_that_cannot_be_read() {
    let dir = out_dir("unreadable");
    let missing = temp_path("feedback-missing.json");
    let _ = fs::remove_file(&missing);
    assert_eq!(
        status(&["feedback", &missing.to_string_lossy(), &dir]),
        Some(1)
    );
    let junk = write_temp("feedback-junk.json", b"not json");
    assert_eq!(status(&["feedback", &junk, &dir]), Some(1));
    let mut wrong = bug_report();
    wrong.format = 2;
    let path = write_feedback("format-2", &wrong);
    assert_eq!(status(&["feedback", &path, &dir]), Some(1));
    let mut odd = bug_report();
    odd.files[0].content = "zz".to_string();
    let path = write_feedback("bad-hex", &odd);
    assert_eq!(status(&["feedback", &path, &dir]), Some(1));
}

/// Other arguments: the usage text and status 2 (section 13.5).
#[test]
fn section_13_10_feedback_needs_a_file_and_a_folder() {
    let path = write_feedback("usage", &balance_feedback());
    for args in [
        vec!["feedback"],
        vec!["feedback", path.as_str()],
        vec!["feedback", path.as_str(), "a", "b"],
    ] {
        let output = harness(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let usage = String::from_utf8(output.stderr).unwrap();
        assert!(usage.contains("mech-harness feedback FILE DIR"), "{usage}");
    }
}
