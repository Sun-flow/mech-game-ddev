//! `mech-harness balance` (SPECS.md section 13.5): its exit statuses, the
//! bands of a JSON suite, the CSV file, the same output on every run, and
//! the committed counter suite being a valid suite.

use std::path::PathBuf;
use std::process::{Command, Output};

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mech-harness"))
        .args(args)
        .output()
        .expect("mech-harness runs")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mech-balance-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    dir.join(name)
}

/// A suite of one matchup that Strikers win against a single Sniper, with
/// a band that holds and one that cannot.
fn suite_file(name: &str, a_win_max: u32) -> PathBuf {
    let path = scratch(name);
    let text = format!(
        r#"{{"name": "t", "seeds": 1, "walls": [0], "matchups": [
            {{"id": "strikers-v-sniper",
              "a": {{"packs": [["Striker", 2]]}},
              "b": {{"packs": [["Sniper", 1]]}},
              "expect": {{"a_win_min": 0, "a_win_max": {a_win_max}}}}}]}}"#
    );
    std::fs::write(&path, text).expect("the suite is written");
    path
}

#[test]
fn a_met_band_gives_status_0_and_the_same_output_twice() {
    let suite = suite_file("met.json", 100);
    let suite = suite.to_str().expect("a path");
    let first = harness(&["balance", suite]);
    let second = harness(&["balance", suite]);
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(first.stdout, second.stdout);
    let text = String::from_utf8(first.stdout).expect("text");
    assert!(text.contains("| strikers-v-sniper |"), "{text}");
    assert!(text.contains("| true |"), "{text}");
}

#[test]
fn a_missed_band_gives_status_1() {
    let suite = suite_file("missed.json", 0);
    let output = harness(&["balance", suite.to_str().expect("a path")]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).expect("text");
    assert!(text.contains("| false |"), "{text}");
}

#[test]
fn the_csv_file_has_one_line_per_battle() {
    let suite = suite_file("csv.json", 100);
    let csv = scratch("battles.csv");
    let output = harness(&[
        "balance",
        suite.to_str().expect("a path"),
        "--seeds",
        "2",
        "--csv",
        csv.to_str().expect("a path"),
    ]);
    assert_eq!(output.status.code(), Some(0));
    let text = std::fs::read_to_string(&csv).expect("the CSV is written");
    // A header, then 2 seeds x 1 wall layout x 2 slots.
    assert_eq!(text.lines().count(), 1 + 4);
    assert!(text.starts_with("suite,matchup,seed,"));
}

#[test]
fn arguments_not_understood_give_status_2() {
    for args in [
        vec!["balance"],
        vec!["balance", "matrix", "--seeds", "0"],
        vec!["balance", "matrix", "--seeds"],
        vec!["balance", "matrix", "--colour", "red"],
    ] {
        assert_eq!(harness(&args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn a_missing_or_invalid_suite_file_gives_status_1() {
    let missing = scratch("missing.json");
    assert_eq!(
        harness(&["balance", missing.to_str().expect("a path")])
            .status
            .code(),
        Some(1)
    );
    let invalid = scratch("invalid.json");
    std::fs::write(&invalid, "{\"name\": \"t\"}").expect("written");
    assert_eq!(
        harness(&["balance", invalid.to_str().expect("a path")])
            .status
            .code(),
        Some(1)
    );
}

#[test]
fn the_committed_counter_suite_is_valid() {
    let suite = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("suites/counters.json");
    let text = std::fs::read_to_string(suite).expect("the suite is committed");
    let root: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let matchups = root["matchups"].as_array().expect("matchups");
    assert!(matchups.len() >= 10);
    for matchup in matchups {
        assert!(matchup["id"].is_string());
        assert!(matchup["a"]["packs"].is_array());
        assert!(matchup["b"]["packs"].is_array());
    }
}
