//! The mismatch report as JSON (SPECS.md section 13.4): its shape, the round
//! trip, and reading a damaged report, which returns an error and never
//! panics (R5.5).

use gamelog::{ReportReadError, report_from_json, report_to_json};
use protocol::report::{EntityHash, ReportDigest, ReportTick};
use protocol::{MatchId, MismatchReport, StateDigest};
use serde_json::{Value, json};
use sim::Slot;

const MATCH_HEX: &str = "000102030405060708090a0b0c0d0e0f";

fn report() -> MismatchReport {
    MismatchReport {
        match_id: MatchId([
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ]),
        round: 3,
        attempt: 1,
        board: 0,
        player: Slot(1),
        match_file: vec![0x4d, 0x47, 0x00, 0xff],
        first_bad_tick: 12,
        digests: vec![
            ReportDigest {
                player: Slot(1),
                tick: 0,
                last: false,
                digest: StateDigest([0x11; 16]),
            },
            ReportDigest {
                player: Slot(0),
                tick: 10,
                last: true,
                digest: StateDigest([0xa0; 16]),
            },
        ],
        self_consistent: true,
        window: vec![ReportTick {
            tick: 12,
            digest: StateDigest([0x0c; 16]),
            units: vec![EntityHash {
                id: 0x0100_0001,
                hash: [0, 1, 2, 3, 4, 5, 6, 7],
            }],
            projectiles: vec![EntityHash {
                id: 5,
                hash: [0xff; 8],
            }],
        }],
    }
}

fn expected_json() -> Value {
    json!({
        "match": MATCH_HEX,
        "round": 3,
        "attempt": 1,
        "board": 0,
        "player": 1,
        "match_file": "4d4700ff",
        "first_bad_tick": 12,
        "digests": [
            {"player": 1, "tick": 0, "last": false, "digest": "11".repeat(16)},
            {"player": 0, "tick": 10, "last": true, "digest": "a0".repeat(16)},
        ],
        "self_consistent": true,
        "window": [{
            "tick": 12,
            "digest": "0c".repeat(16),
            "units": [{"id": 16777217, "hash": "0001020304050607"}],
            "projectiles": [{"id": 5, "hash": "ffffffffffffffff"}],
        }],
    })
}

fn field_error(field: &'static str) -> Result<MismatchReport, ReportReadError> {
    Err(ReportReadError::Field { field })
}

#[test]
fn a_report_is_one_object_with_the_fields_of_section_13_4() {
    assert_eq!(report_to_json(&report()), expected_json());
}

#[test]
fn a_report_reads_back_as_itself() {
    let original = report();
    let text = report_to_json(&original).to_string();
    assert_eq!(report_from_json(&text), Ok(original));
}

#[test]
fn an_empty_report_reads_back_as_itself() {
    let original = MismatchReport {
        match_id: MatchId([0xfe; 16]),
        round: u32::MAX,
        attempt: 255,
        board: 0,
        player: Slot(7),
        match_file: vec![],
        first_bad_tick: 0,
        digests: vec![],
        self_consistent: false,
        window: vec![],
    };
    let text = report_to_json(&original).to_string();
    assert_eq!(report_from_json(&text), Ok(original));
}

#[test]
fn upper_case_hexadecimal_digits_are_read() {
    let mut json = expected_json();
    json["match_file"] = json!("4D4700FF");
    assert_eq!(report_from_json(&json.to_string()), Ok(report()));
}

#[test]
fn text_that_is_not_json_is_not_json() {
    for text in ["", "{", "not json", "\u{0}", "{\"match\": }", "]["] {
        assert_eq!(
            report_from_json(text),
            Err(ReportReadError::NotJson),
            "{text:?}"
        );
    }
}

#[test]
fn every_cut_report_is_not_json() {
    let text = report_to_json(&report()).to_string();
    for length in 0..text.len() {
        assert_eq!(
            report_from_json(&text[..length]),
            Err(ReportReadError::NotJson),
            "cut at {length}"
        );
    }
}

#[test]
fn json_that_is_not_an_object_lacks_the_first_field() {
    for text in ["[]", "42", "null", "\"report\"", "true"] {
        assert_eq!(report_from_json(text), field_error("match"), "{text}");
    }
}

#[test]
fn each_missing_top_level_field_is_named() {
    let fields = [
        "match",
        "round",
        "attempt",
        "board",
        "player",
        "match_file",
        "first_bad_tick",
        "digests",
        "self_consistent",
        "window",
    ];
    for field in fields {
        let mut json = expected_json();
        json.as_object_mut().unwrap().remove(field);
        assert_eq!(report_from_json(&json.to_string()), field_error(field));
    }
}

#[test]
fn each_missing_nested_field_is_named() {
    let cases = [
        ("/digests/0", "player"),
        ("/digests/0", "tick"),
        ("/digests/1", "last"),
        ("/digests/1", "digest"),
        ("/window/0", "tick"),
        ("/window/0", "digest"),
        ("/window/0", "units"),
        ("/window/0", "projectiles"),
        ("/window/0/units/0", "id"),
        ("/window/0/projectiles/0", "hash"),
    ];
    for (pointer, field) in cases {
        let mut json = expected_json();
        json.pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert_eq!(
            report_from_json(&json.to_string()),
            field_error(field),
            "{pointer}/{field}"
        );
    }
}

#[test]
fn wrong_types_and_out_of_range_values_are_named() {
    let cases: Vec<(&str, Value, &'static str)> = vec![
        ("/match", json!(7), "match"),
        ("/match", json!("0001"), "match"),
        ("/match", json!("zz".repeat(16)), "match"),
        ("/match", json!(format!("{MATCH_HEX}00")), "match"),
        ("/round", json!("3"), "round"),
        ("/round", json!(-1), "round"),
        ("/round", json!(4_294_967_296_u64), "round"),
        ("/round", json!(1.5), "round"),
        ("/attempt", json!(256), "attempt"),
        ("/attempt", json!(null), "attempt"),
        ("/board", json!(5), "board"),
        ("/board", json!(-1), "board"),
        ("/board", json!("1"), "board"),
        ("/board", json!(null), "board"),
        ("/player", json!(8), "player"),
        ("/player", json!(-1), "player"),
        ("/player", json!("1"), "player"),
        ("/match_file", json!("abc"), "match_file"),
        ("/match_file", json!("xy"), "match_file"),
        ("/match_file", json!([0x4d]), "match_file"),
        ("/first_bad_tick", json!(1.5), "first_bad_tick"),
        (
            "/first_bad_tick",
            json!(4_294_967_296_u64),
            "first_bad_tick",
        ),
        ("/digests", json!({}), "digests"),
        ("/digests", json!("none"), "digests"),
        ("/digests/0", json!(7), "digests"),
        ("/digests/0/player", json!(9), "player"),
        ("/digests/0/tick", json!(-3), "tick"),
        ("/digests/1/last", json!("yes"), "last"),
        ("/digests/1/digest", json!("ab".repeat(15)), "digest"),
        ("/digests/1/digest", json!("ab".repeat(32)), "digest"),
        ("/self_consistent", json!(null), "self_consistent"),
        ("/self_consistent", json!(1), "self_consistent"),
        ("/window", json!(null), "window"),
        ("/window/0", json!([]), "window"),
        ("/window/0/tick", json!(true), "tick"),
        ("/window/0/digest", json!(""), "digest"),
        ("/window/0/units", json!({"id": 1}), "units"),
        ("/window/0/units/0", json!("unit"), "units"),
        ("/window/0/units/0/id", json!(-5), "id"),
        ("/window/0/units/0/id", json!(4_294_967_296_u64), "id"),
        ("/window/0/units/0/hash", json!("ab".repeat(7)), "hash"),
        ("/window/0/projectiles", json!(3), "projectiles"),
        ("/window/0/projectiles/0", json!(null), "projectiles"),
        (
            "/window/0/projectiles/0/hash",
            json!("gg".repeat(8)),
            "hash",
        ),
    ];
    for (pointer, value, field) in cases {
        let mut json = expected_json();
        *json.pointer_mut(pointer).unwrap() = value.clone();
        assert_eq!(
            report_from_json(&json.to_string()),
            field_error(field),
            "{pointer} = {value}"
        );
    }
}

/// Section 16.9: the report names its board, 0 outside a round robin and 1
/// to 4 in one, and reads back with it.
#[test]
fn section_16_9_a_report_names_its_board() {
    for board in 0..=4 {
        let mut original = report();
        original.board = board;
        let json = report_to_json(&original);
        assert_eq!(json["board"], json!(board));
        assert_eq!(report_from_json(&json.to_string()), Ok(original));
    }
}

#[test]
fn unknown_fields_are_ignored() {
    let mut json = expected_json();
    json.as_object_mut()
        .unwrap()
        .insert("note".into(), json!("extra"));
    assert_eq!(report_from_json(&json.to_string()), Ok(report()));
}

/// Deterministic noise built from the characters JSON is made of: reading it
/// must return, never panic.
#[test]
fn noise_never_panics() {
    let alphabet: Vec<char> = "{}[]\":,0123456789abcdef-.eE truefalsnul\\\u{e9}"
        .chars()
        .collect();
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..2_000 {
        let mut text = String::new();
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let length = state % 64;
        for _ in 0..length {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let index = usize::try_from(state % alphabet.len() as u64).unwrap();
            text.push(alphabet[index]);
        }
        let _ = report_from_json(&text);
    }
    // Reports with one value replaced by a value of every JSON type.
    let replacements = [
        json!(null),
        json!(true),
        json!(-7),
        json!(2.5),
        json!("x"),
        json!([]),
        json!({}),
    ];
    let pointers = [
        "/match",
        "/round",
        "/attempt",
        "/player",
        "/match_file",
        "/first_bad_tick",
        "/digests",
        "/digests/0",
        "/digests/0/digest",
        "/self_consistent",
        "/window",
        "/window/0",
        "/window/0/units",
        "/window/0/units/0",
        "/window/0/units/0/hash",
        "/window/0/projectiles/0/id",
    ];
    for pointer in pointers {
        for replacement in &replacements {
            let mut json = expected_json();
            *json.pointer_mut(pointer).unwrap() = replacement.clone();
            let _ = report_from_json(&json.to_string());
        }
    }
}
