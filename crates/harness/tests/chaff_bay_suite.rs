//! The Chaff Bay suite (SPECS.md section 13.5, A194): the committed suite
//! file `suites/chaff-bay.json`, and `mech-harness balance` running it.

mod common;

use std::path::PathBuf;

use common::harness;
use serde_json::{Value, json};

fn suite_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("suites/chaff-bay.json")
}

fn suite() -> Value {
    let text = std::fs::read_to_string(suite_path()).expect("the suite is committed");
    serde_json::from_str(&text).expect("JSON")
}

/// The three armies of Sentinels alone, 1,000 gold each as a suite file
/// counts a level: a Sentinel pack costs 200, once per level.
fn armies() -> [(&'static str, Value, u64); 3] {
    [
        ("l1", json!([["Sentinel", 5]]), 5 * 200),
        (
            "l2",
            json!([{"kind": "Sentinel", "count": 2, "level": 2}, ["Sentinel", 1]]),
            2 * 2 * 200 + 200,
        ),
        (
            "l3",
            json!([{"kind": "Sentinel", "count": 1, "level": 3}, ["Sentinel", 2]]),
            3 * 200 + 2 * 200,
        ),
    ]
}

/// The four reference armies of `techs` (section 13.5).
fn references() -> [(&'static str, Value); 4] {
    [
        (
            "line",
            json!([["Sentinel", 2], ["Striker", 2], ["Ranger", 1]]),
        ),
        ("swarm", json!([["Chaff", 4], ["Scout", 2], ["Bruiser", 2]])),
        ("siege", json!([["Dragoon", 2], ["Artillery", 2]])),
        ("melee", json!([["Sentinel", 2], ["Bruiser", 3]])),
    ]
}

/// Section 13.5: three armies of Sentinels at levels 1, 2 and 3, each
/// against each reference army, once as it is and once with Chaff Bay: 24
/// matchups in that order, none with a band.
#[test]
fn section_13_5_the_chaff_bay_suite_holds_each_army_with_and_without_the_tech() {
    let root = suite();
    assert_eq!(root["name"], "chaff-bay");
    let matchups = root["matchups"].as_array().expect("matchups");
    let mut expected = Vec::new();
    for (army, packs, gold) in armies() {
        assert_eq!(gold, 1_000, "{army}");
        for (label, techs) in [
            ("base", None),
            ("chaff_bay", Some(json!([["Sentinel", "chaff_bay"]]))),
        ] {
            for (reference, theirs) in references() {
                let mut a = json!({"packs": packs});
                if let Some(techs) = &techs {
                    a["techs"] = techs.clone();
                }
                expected.push(json!({
                    "id": format!("{army}:{label}-v-{reference}"),
                    "a": a,
                    "b": {"packs": theirs},
                }));
            }
        }
    }
    assert_eq!(expected.len(), 24);
    assert_eq!(matchups, &expected);
    for matchup in matchups {
        assert!(matchup.get("expect").is_none(), "{}", matchup["id"]);
    }
}

/// `mech-harness balance` runs the file: every matchup has its row, the
/// command judges nothing and exits with status 0, and a second run prints
/// the same bytes.
#[test]
fn section_13_5_balance_runs_the_chaff_bay_suite() {
    let path = suite_path();
    let args = ["balance", path.to_str().expect("a path"), "--seeds", "1"];
    let first = harness(&args);
    assert_eq!(first.status.code(), Some(0));
    let text = String::from_utf8(first.stdout.clone()).expect("text");
    for (army, _, _) in armies() {
        for label in ["base", "chaff_bay"] {
            for (reference, _) in references() {
                let id = format!("{army}:{label}-v-{reference}");
                assert!(text.contains(&id), "{id} in:\n{text}");
            }
        }
    }
    assert_eq!(harness(&args).stdout, first.stdout);
}
