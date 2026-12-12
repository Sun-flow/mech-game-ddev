//! `mech-harness compare REPORT_A REPORT_B` (SPECS.md section 13.4): "prints
//! two lines: `tick T`, the first tick both windows hold at which their
//! digests differ, and `unit ID` or `projectile ID`, the first entity at that
//! tick (units by ID, then projectiles by ID) whose hash differs or that only
//! one side has (LG3); IDs are printed as decimal numbers, and when no entity
//! differs at that tick ... the second line is `state`. If the two windows
//! share no tick or do not differ, it prints `no difference` and exits with
//! status 1."
//!
//! The reports are made by hand and written with `gamelog`'s own JSON form.

mod common;

use common::{harness, write_temp};
use gamelog::report_to_json;
use protocol::hash::to_hex;
use protocol::report::{EntityHash, ReportTick};
use protocol::{MatchId, MismatchReport, StateDigest};
use sim::{Slot, UnitId};

/// An entity with a hash made from `seed`.
fn entity(id: u32, seed: u8) -> EntityHash {
    EntityHash {
        id,
        hash: [seed; 8],
    }
}

/// One tick of a window, its digest made from `digest`.
fn tick(tick: u32, digest: u8, units: Vec<EntityHash>, projectiles: Vec<EntityHash>) -> ReportTick {
    ReportTick {
        tick,
        digest: StateDigest([digest; 16]),
        units,
        projectiles,
    }
}

/// The ticks `from..=to`, all with the same digest and entities.
fn plain_ticks(from: u32, to: u32) -> Vec<ReportTick> {
    (from..=to)
        .map(|n| tick(n, 1, vec![entity(1, 1)], Vec::new()))
        .collect()
}

/// A report of `player` with `window`.
fn report(player: u8, window: Vec<ReportTick>) -> MismatchReport {
    MismatchReport {
        match_id: MatchId([0x4D; 16]),
        round: 1,
        attempt: 0,
        board: 0,
        player: Slot(player),
        match_file: Vec::new(),
        first_bad_tick: window.last().map_or(0, |last| last.tick),
        digests: Vec::new(),
        self_consistent: true,
        window,
    }
}

/// Writes `report` as its JSON file and returns the path.
fn write_report(name: &str, report: &MismatchReport) -> String {
    write_temp(name, report_to_json(report).to_string().as_bytes())
}

/// Runs `compare` on the two windows.
fn compare(name: &str, a: Vec<ReportTick>, b: Vec<ReportTick>) -> std::process::Output {
    let a = write_report(&format!("{name}-a.json"), &report(0, a));
    let b = write_report(&format!("{name}-b.json"), &report(1, b));
    harness(&["compare", &a, &b])
}

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The first shared tick whose digests differ, and at it the first unit,
/// by ID, whose hash differs. A unit ID with a slot in its top bits is
/// printed in decimal.
#[test]
fn section_13_4_compare_names_the_first_differing_tick_and_unit() {
    let high = UnitId::from_parts(Slot(1), 3).0;
    assert_eq!(high, 16_777_219);
    let mut a = plain_ticks(10, 20);
    let mut b = plain_ticks(5, 15);
    // Tick 12 differs: unit 1 is the same, unit `high` differs, unit 5 is
    // the same; a projectile differs as well but units come first.
    for window in [&mut a, &mut b] {
        for t in window.iter_mut().filter(|t| t.tick >= 12) {
            t.digest = StateDigest([2; 16]);
        }
    }
    let at_12 = |window: &mut Vec<ReportTick>, unit_seed: u8, projectile_seed: u8| {
        if let Some(t) = window.iter_mut().find(|t| t.tick == 12) {
            t.digest = StateDigest([unit_seed; 16]);
            t.units = vec![entity(1, 1), entity(5, 5), entity(high, unit_seed)];
            t.projectiles = vec![entity(2, projectile_seed)];
        }
    };
    at_12(&mut a, 7, 7);
    at_12(&mut b, 8, 8);
    let output = compare("compare-unit", a, b);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), format!("tick 12\nunit {high}\n"));
}

/// Ticks that only one window holds are not compared: window A holds a
/// tick 3 unlike anything, and B starts at 5.
#[test]
fn section_13_4_only_ticks_both_windows_hold_are_compared() {
    let mut a = plain_ticks(0, 10);
    a[3].digest = StateDigest([9; 16]);
    let mut b = plain_ticks(5, 10);
    b[4] = tick(9, 3, vec![entity(1, 1)], vec![entity(4, 4)]);
    let output = compare("compare-shared", a, b);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "tick 9\nprojectile 4\n");
}

/// An entity only one side has differs; units are taken by ID whatever the
/// order the window lists them in.
#[test]
fn section_13_4_an_entity_only_one_side_has_differs() {
    let a = vec![tick(30, 1, vec![entity(9, 9), entity(4, 4)], Vec::new())];
    let b = vec![tick(
        30,
        2,
        vec![entity(9, 8), entity(4, 4), entity(6, 6)],
        Vec::new(),
    )];
    let output = compare("compare-one-side", a, b);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "tick 30\nunit 6\n");

    // A projectile only one side has, after units that agree.
    let a = vec![tick(0, 1, vec![entity(1, 1)], vec![entity(3, 3)])];
    let b = vec![tick(
        0,
        2,
        vec![entity(1, 1)],
        vec![entity(3, 3), entity(8, 8)],
    )];
    let output = compare("compare-one-side-projectile", a, b);
    assert_eq!(stdout(&output), "tick 0\nprojectile 8\n");
}

/// "When no entity differs at that tick (the difference is in the tick
/// count, the generator or a distance field) the second line is `state`."
#[test]
fn section_13_4_a_difference_in_no_entity_is_state() {
    let a = vec![tick(40, 1, vec![entity(1, 1)], vec![entity(2, 2)])];
    let b = vec![tick(40, 2, vec![entity(1, 1)], vec![entity(2, 2)])];
    let output = compare("compare-state", a, b);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "tick 40\nstate\n");
}

/// "If the two windows share no tick or do not differ, it prints `no
/// difference` and exits with status 1."
#[test]
fn section_13_4_no_shared_tick_or_no_difference_is_status_1() {
    let output = compare("compare-apart", plain_ticks(0, 10), plain_ticks(11, 20));
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "no difference\n");

    let output = compare("compare-same", plain_ticks(0, 10), plain_ticks(5, 15));
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "no difference\n");

    let output = compare("compare-empty", Vec::new(), Vec::new());
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "no difference\n");
}

/// Section 13.4: "Reading a report back ... accepts upper-case hexadecimal
/// and ignores unknown fields."
#[test]
fn section_13_4_compare_reads_upper_case_hex_and_unknown_fields() {
    let a = report(0, vec![tick(30, 0xAB, vec![entity(1, 0xCD)], Vec::new())]);
    let b = report(1, vec![tick(30, 0xAB, vec![entity(1, 0xCE)], Vec::new())]);
    let mut json = report_to_json(&b);
    json["extra"] = serde_json::json!("ignored");
    let text = json
        .to_string()
        .replace(&to_hex(&[0xAB; 16]), &to_hex(&[0xAB; 16]).to_uppercase());
    assert!(text.contains("ABABABAB"));
    let a = write_report("compare-upper-a.json", &a);
    let b = write_temp("compare-upper-b.json", text.as_bytes());
    // The digests are equal, read either way: no difference.
    let output = harness(&["compare", &a, &b]);
    assert_eq!(stdout(&output), "no difference\n");
    assert_eq!(output.status.code(), Some(1));
}

/// Section 13.1: status 1 "when ... a file cannot be read", with nothing on
/// standard output.
#[test]
fn section_13_1_a_report_that_cannot_be_read_gives_status_1() {
    let good = write_report("compare-good.json", &report(0, plain_ticks(0, 3)));
    let not_json = write_temp("compare-not-json.json", b"{ not json");
    let not_a_report = write_temp("compare-not-a-report.json", b"{\"round\": 1}");
    let bad_player = {
        let mut json = report_to_json(&report(0, plain_ticks(0, 3)));
        json["player"] = serde_json::json!(8);
        write_temp("compare-bad-player.json", json.to_string().as_bytes())
    };
    let not_text = write_temp("compare-not-text.json", &[0xFF, 0xFE, 0x00, 0x7B]);
    let missing = common::temp_path("compare-no-such-file")
        .to_string_lossy()
        .into_owned();
    for bad in [&not_json, &not_a_report, &bad_player, &not_text, &missing] {
        for args in [["compare", &good, bad], ["compare", bad, &good]] {
            let output = harness(&args);
            assert_eq!(output.status.code(), Some(1), "{args:?}");
            assert!(output.stdout.is_empty(), "{args:?}");
            assert!(!output.stderr.is_empty(), "{args:?}");
        }
    }
}

/// Section 13.1: "2, after a usage text, for arguments they do not
/// understand".
#[test]
fn section_13_1_compare_with_other_arguments_gives_the_usage_and_status_2() {
    let cases: [&[&str]; 3] = [&["compare"], &["compare", "a"], &["compare", "a", "b", "c"]];
    for args in cases {
        let output = harness(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        let usage = String::from_utf8_lossy(&output.stderr);
        assert!(
            usage.contains("mech-harness compare REPORT_A REPORT_B"),
            "{usage}"
        );
    }
}

/// Comparing a report with itself: "no difference".
#[test]
fn section_13_4_a_report_compared_with_itself_has_no_difference() {
    let path = write_report("compare-itself.json", &report(0, plain_ticks(0, 30)));
    let output = harness(&["compare", &path, &path]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "no difference\n");
}
