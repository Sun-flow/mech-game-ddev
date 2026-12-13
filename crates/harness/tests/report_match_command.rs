//! `mech-harness report-match REPORT --out FILE` (SPECS.md section 13.5,
//! Q303): "writes the match file that a mismatch report holds in its
//! `match_file` field (section 13.4) to FILE, as match files are written
//! ..., so that `run` and `verify` replay it. REPORT and `--out FILE` come
//! in either order. It prints nothing when it works. A report that cannot
//! be read, or whose `match_file` is empty, prints "That mismatch report
//! could not be read." to the error stream and exits with status 1; a FILE
//! that cannot be written prints "The match file could not be written."
//! and exits with status 1."
//!
//! The reports are made by hand and written with `gamelog`'s own JSON form.

mod common;

use common::{
    battle_of, duel_file, fight, file_plan, harness, round_1_plan, state_after_round_1_plans,
    stdout_of, temp_path, write_temp,
};
use gamelog::report_to_json;
use protocol::MismatchReport;
use protocol::match_file::{AttemptStatus, FileRound, encode_match_file};
use sim::Slot;

const CANNOT_READ: &str = "That mismatch report could not be read.";
const CANNOT_WRITE: &str = "The match file could not be written.";

/// A match file of round 1, its attempt 0 not verified, as a report holds
/// it (section 13.4).
fn match_file_bytes() -> Vec<u8> {
    let state = state_after_round_1_plans();
    let fought = fight(battle_of(&state, 1, 0));
    let file = duel_file(vec![FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &round_1_plan(1)),
        ],
        pairs: Vec::new(),
        attempts: vec![fought.attempt(0, AttemptStatus::NotVerified)],
    }]);
    encode_match_file(&file)
}

/// A report that holds `match_file`.
fn report(match_file: Vec<u8>) -> MismatchReport {
    MismatchReport {
        match_id: common::MATCH,
        round: 1,
        attempt: 0,
        board: 0,
        player: Slot(0),
        match_file,
        first_bad_tick: 30,
        digests: Vec::new(),
        self_consistent: true,
        window: Vec::new(),
    }
}

/// Writes `report` as its JSON file and returns the path.
fn write_report(name: &str, report: &MismatchReport) -> String {
    write_temp(name, report_to_json(report).to_string().as_bytes())
}

fn out_path(name: &str) -> String {
    let path = temp_path(name);
    let _ = std::fs::remove_file(&path);
    path.to_string_lossy().into_owned()
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .trim_end()
        .to_string()
}

/// The file written is the report's match file, byte for byte, and `run`
/// and `verify` replay it as they replay the match file itself.
#[test]
fn section_13_5_report_match_writes_the_match_file_that_run_replays() {
    let bytes = match_file_bytes();
    let report_path = write_report("report-match-report.json", &report(bytes.clone()));
    let out = out_path("report-match-out.mgm");
    let output = harness(&["report-match", &report_path, "--out", &out]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    assert_eq!(std::fs::read(&out).expect("the file is written"), bytes);
    assert!(!temp_path("report-match-out.mgm.tmp").exists());

    let original = write_temp("report-match-original.mgm", &bytes);
    assert_eq!(stdout_of(&["run", &out]), stdout_of(&["run", &original]));
    assert_eq!(
        stdout_of(&["verify", &out]),
        stdout_of(&["verify", &original])
    );
}

/// "REPORT and `--out FILE` come in either order", and FILE is replaced.
#[test]
fn section_13_5_report_match_takes_its_arguments_in_either_order() {
    let bytes = match_file_bytes();
    let report_path = write_report("report-match-order.json", &report(bytes.clone()));
    let out = out_path("report-match-order.mgm");
    std::fs::write(&out, b"an older file").expect("the test folder is writable");
    let output = harness(&["report-match", "--out", &out, &report_path]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(std::fs::read(&out).expect("the file is written"), bytes);
}

/// "A report that cannot be read, or whose `match_file` is empty, prints
/// ... and exits with status 1"; nothing is written.
#[test]
fn section_13_5_a_report_that_cannot_be_used_gives_its_line_and_status_1() {
    let garbage = write_temp("report-match-garbage.json", b"{ not json");
    let not_a_report = write_temp("report-match-not-a-report.json", b"{\"round\": 1}");
    let empty = write_report("report-match-empty.json", &report(Vec::new()));
    let missing = temp_path("report-match-no-such-report.json")
        .to_string_lossy()
        .into_owned();
    for path in [&garbage, &not_a_report, &empty, &missing] {
        let out = out_path("report-match-refused.mgm");
        let output = harness(&["report-match", path, "--out", &out]);
        assert_eq!(output.status.code(), Some(1), "{path}");
        assert!(output.stdout.is_empty(), "{path}");
        assert_eq!(stderr(&output), CANNOT_READ, "{path}");
        assert!(!temp_path("report-match-refused.mgm").exists(), "{path}");
    }
}

/// "a FILE that cannot be written prints "The match file could not be
/// written." and exits with status 1".
#[test]
fn section_13_5_a_file_that_cannot_be_written_gives_its_line_and_status_1() {
    let report_path = write_report("report-match-unwritable.json", &report(match_file_bytes()));
    let out = temp_path("report-match-no-such-folder")
        .join("out.mgm")
        .to_string_lossy()
        .into_owned();
    let output = harness(&["report-match", &report_path, "--out", &out]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(stderr(&output), CANNOT_WRITE);
}

/// Section 13.1: "2, after a usage text, for arguments they do not
/// understand".
#[test]
fn section_13_1_report_match_with_other_arguments_gives_the_usage_and_status_2() {
    let cases: [&[&str]; 7] = [
        &["report-match"],
        &["report-match", "a.json"],
        &["report-match", "a.json", "b.mgm"],
        &["report-match", "a.json", "--out"],
        &["report-match", "--out", "b.mgm"],
        &["report-match", "a.json", "--in", "b.mgm"],
        &["report-match", "a.json", "--out", "b.mgm", "c"],
    ];
    for args in cases {
        let output = harness(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let usage = String::from_utf8_lossy(&output.stderr);
        assert!(usage.starts_with("usage:"), "{args:?}: {usage}");
        assert!(usage.contains("report-match REPORT --out FILE"), "{usage}");
    }
}
