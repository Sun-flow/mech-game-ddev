//! `mech-harness balance` (SPECS.md section 13.5): its exit statuses, the
//! bands of a JSON suite, the CSV file, the same output on every run, and
//! the committed counter suite being a valid suite.

mod common;

use std::path::PathBuf;

use common::{harness, usage_of};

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
        let usage = usage_of(&args);
        assert!(usage.contains("mech-harness balance SUITE"), "{usage}");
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

/// The matchup `id` of the committed counter suite.
fn counter(id: &str) -> serde_json::Value {
    let suite = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("suites/counters.json");
    let text = std::fs::read_to_string(suite).expect("the suite is committed");
    let root: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    root["matchups"]
        .as_array()
        .expect("matchups")
        .iter()
        .find(|matchup| matchup["id"] == id)
        .unwrap_or_else(|| panic!("no counter {id}"))
        .clone()
}

/// Section 13.5: "The counter suite gains: `echo-v-chaff` (2 Sentinel packs
/// and 3 Echo packs against 2 Sentinel packs and 6 Chaff packs) and
/// `echo-v-skirmisher` (the same with Skirmishers), each needing the Echo
/// side to win at least 65%; `striker-v-echo`, `dragoon-v-echo` and
/// `berserker-v-echo` (3 packs against 3 Echo packs), each needing the
/// first side to win at least 65% while losing at least 15% of its value."
#[test]
fn section_13_5_the_counter_suite_holds_the_echo_checks() {
    use serde_json::json;
    for (id, swarm) in [
        ("echo-v-chaff", "Chaff"),
        ("echo-v-skirmisher", "Skirmisher"),
    ] {
        let matchup = counter(id);
        assert_eq!(
            matchup["a"],
            json!({"packs": [["Sentinel", 2], ["Echo", 3]]})
        );
        assert_eq!(
            matchup["b"],
            json!({"packs": [["Sentinel", 2], [swarm, 6]]})
        );
        assert_eq!(matchup["expect"], json!({"a_win_min": 65}), "{id}");
    }
    for (id, kind) in [
        ("striker-v-echo", "Striker"),
        ("dragoon-v-echo", "Dragoon"),
        ("berserker-v-echo", "Berserker"),
    ] {
        let matchup = counter(id);
        assert_eq!(matchup["a"], json!({"packs": [[kind, 3]]}));
        assert_eq!(matchup["b"], json!({"packs": [["Echo", 3]]}));
        assert_eq!(
            matchup["expect"],
            json!({"a_win_min": 65, "a_lost_min": 15}),
            "{id}"
        );
    }
}

/// Section 13.5 (Q407, A187): "Its `interceptor-v-artillery` (2 packs of
/// Sentinels and 3 of Interceptors against 2 of Sentinels and 2 of
/// Artillery) needs the Interceptor side to win at least 65% while losing
/// at least 20% of its value"; its win has no upper end.
#[test]
fn section_13_5_interceptor_v_artillery_must_win_and_pay_for_it() {
    use serde_json::json;
    let matchup = counter("interceptor-v-artillery");
    assert_eq!(
        matchup["a"],
        json!({"packs": [["Sentinel", 2], ["Interceptor", 3]]})
    );
    assert_eq!(
        matchup["b"],
        json!({"packs": [["Sentinel", 2], ["Artillery", 2]]})
    );
    assert_eq!(
        matchup["expect"],
        json!({"a_win_min": 65, "a_lost_min": 20})
    );
}

/// Section 13.5 (Q405, A185): "Its `berserker-v-artillery` (2 packs of
/// Sentinels and 3 of Berserkers against 2 of Sentinels and 2 of Artillery)
/// places the Berserkers in the middle line, behind their Sentinels", and
/// "the Berserker side must win at least 65% while losing at least 15% of
/// its value".
#[test]
fn section_13_5_berserker_v_artillery_places_its_berserkers_in_the_middle_line() {
    use serde_json::json;
    let matchup = counter("berserker-v-artillery");
    assert_eq!(
        matchup["a"],
        json!({"packs": [["Sentinel", 2], ["Berserker", 3]], "lines": [["Berserker", 1]]})
    );
    assert_eq!(
        matchup["b"],
        json!({"packs": [["Sentinel", 2], ["Artillery", 2]]})
    );
    assert_eq!(
        matchup["expect"],
        json!({"a_win_min": 65, "a_lost_min": 15})
    );
}

/// Section 13.5 (Q408, A185): "`shield-v-ranged` is two matchups against one
/// ranged army, 2 packs of Sentinels and 5 of Rangers": 2 packs of Shields
/// in the front line with 2 of Strikers and 2 of Rangers "must win at least
/// 65% while losing at least 15% of their value", and "the same army with
/// the Shields' 600 gold spent on 3 packs of Sentinels must win at most
/// 50%".
#[test]
fn section_13_5_shield_v_ranged_is_the_same_army_with_and_without_shields() {
    use serde_json::json;
    let ranged = json!({"packs": [["Sentinel", 2], ["Ranger", 5]]});
    let with = counter("shield-v-ranged");
    assert_eq!(
        with["a"],
        json!({"packs": [["Shield", 2], ["Striker", 2], ["Ranger", 2]], "lines": [["Shield", 0]]})
    );
    assert_eq!(with["b"], ranged);
    assert_eq!(with["expect"], json!({"a_win_min": 65, "a_lost_min": 15}));
    let without = counter("shield-v-ranged-without");
    assert_eq!(
        without["a"],
        json!({"packs": [["Sentinel", 3], ["Striker", 2], ["Ranger", 2]]})
    );
    assert_eq!(without["b"], ranged);
    assert_eq!(without["expect"], json!({"a_win_max": 50}));
}

/// Section 13.5 (Q409, A185): "`mixed-even` sets 2 packs of Sentinels, 2 of
/// Strikers and 1 of Artillery against 2 packs of Dragoons, 1 of Strikers,
/// 1 of Rangers and 1 of Artillery"; "the first side must win between 35%
/// and 65%".
#[test]
fn section_13_5_mixed_even_sets_two_armies_the_fit_rates_even() {
    use serde_json::json;
    let matchup = counter("mixed-even");
    assert_eq!(
        matchup["a"],
        json!({"packs": [["Sentinel", 2], ["Striker", 2], ["Artillery", 1]]})
    );
    assert_eq!(
        matchup["b"],
        json!({"packs": [["Dragoon", 2], ["Striker", 1], ["Ranger", 1], ["Artillery", 1]]})
    );
    assert_eq!(matchup["expect"], json!({"a_win_min": 35, "a_win_max": 65}));
}

/// Section 13.5: a suite file with a levelled pack and a pack on the flank
/// runs, and names both in the side's label.
#[test]
fn section_13_5_a_suite_with_a_level_and_a_flank_runs() {
    let path = scratch("level-flank.json");
    std::fs::write(
        &path,
        r#"{"name": "t", "seeds": 1, "walls": [0], "matchups": [
            {"id": "levelled",
             "a": {"packs": [{"kind": "Striker", "count": 1, "level": 2},
                             {"kind": "Scout", "flank": true}]},
             "b": {"packs": [["Chaff", 1]]}}]}"#,
    )
    .expect("the suite is written");
    let output = harness(&["balance", path.to_str().expect("a path")]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).expect("text");
    // 400 gold of Strikers at level 2 and 100 of Scouts.
    assert!(
        text.contains("| levelled | 1xstriker.L2+1xscout.flank | 1xchaff | 500 | 100 |"),
        "{text}"
    );
}

/// Section 13.5: "a pack on the flank that has no valid place there is an
/// error: the command prints nothing but a line on the error stream that
/// names the matchup, and exits with status 1". A line of the longest
/// length leaves no room beside it for six packs of Berserkers.
#[test]
fn section_13_5_a_flank_pack_with_no_place_gives_status_1_and_names_the_matchup() {
    let path = scratch("flank-no-place.json");
    let text = r#"{"name": "t", "seeds": 1, "walls": [0], "matchups": [
        {"id": "fits",
         "a": {"packs": [["Sentinel", 12], {"kind": "Berserker", "flank": true}]},
         "b": {"packs": [["Chaff", 1]]}},
        {"id": "no-room",
         "a": {"packs": [["Sentinel", 12], {"kind": "Berserker", "count": 6, "flank": true}]},
         "b": {"packs": [["Chaff", 1]]}}]}"#;
    std::fs::write(&path, text).expect("the suite is written");
    let output = harness(&["balance", path.to_str().expect("a path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        output.stdout.is_empty(),
        "no table of an army that is not whole"
    );
    let error = String::from_utf8(output.stderr).expect("text");
    assert_eq!(
        error,
        "The suite cannot be run: in matchup no-room, a pack of berserker on the flank has no \
         place in the arena (wall layout 0, seed 1).\n"
    );
}
