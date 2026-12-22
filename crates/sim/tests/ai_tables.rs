//! The AI's roles and counter table against `SPECS.md` (sections 12.15 and
//! 12.16, rules R19.10 and R19.16): the test reads the spec's two tables and
//! compares every row with `sim`'s data.

use std::fs;
use std::path::PathBuf;

use sim::UnitKind;
use sim::data::{Role, counter, is_fast, is_long_range, role, row_depth, unit_stats};

/// The text of the section of `SPECS.md` whose heading line is `heading`, up
/// to the next heading.
fn section(heading: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../SPECS.md");
    // A Windows checkout may end its lines with a carriage return and a line
    // feed; the headings and rows are looked for with line feeds alone.
    let spec = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"))
        .replace("\r\n", "\n");
    let start = spec
        .find(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("no heading {heading:?}"));
    let body = &spec[start + heading.len() + 2..];
    let end = body.find("\n#").unwrap_or(body.len());
    body[..end].to_string()
}

/// The cells of every table row of `text`, the header and the rule under it
/// left out.
fn table_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            line.trim()
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_string())
                .collect::<Vec<String>>()
        })
        .skip(2)
        .collect()
}

/// The kind the spec writes as `name`, as "Striker" or "Chaff".
fn kind_named(name: &str) -> UnitKind {
    UnitKind::ALL
        .into_iter()
        .find(|kind| kind.name() == name.to_lowercase())
        .unwrap_or_else(|| panic!("no kind named {name:?}"))
}

/// The kinds of a sentence of the form "... kinds are A, B and C.".
fn kinds_of_sentence(text: &str, start: &str) -> Vec<UnitKind> {
    let line = text
        .lines()
        .find(|line| line.starts_with(start))
        .unwrap_or_else(|| panic!("no line starting {start:?}"));
    line[start.len()..]
        .trim_end_matches('.')
        .replace(" and ", ", ")
        .split(", ")
        .map(kind_named)
        .collect()
}

fn role_named(name: &str) -> Role {
    match name {
        "Screen" => Role::Screen,
        "Front" => Role::Front,
        "Support" => Role::Support,
        "Line" => Role::Line,
        "Back" => Role::Back,
        other => panic!("no role named {other:?}"),
    }
}

#[test]
fn every_kind_has_the_role_and_row_depth_of_section_12_15() {
    let rows = table_rows(&section("### 12.15 The AI's roles"));
    assert_eq!(rows.len(), 5, "{rows:?}");
    let mut seen = Vec::new();
    for row in &rows {
        let wanted = role_named(&row[0]);
        // A role's cell is a depth, which its melee kinds have, or "range +
        // 10" for a role of ranged kinds alone (R19.10, A215).
        let depth: Option<i32> = match row[2].as_str() {
            "range + 10" => None,
            cell => Some(cell.parse().expect("a row depth")),
        };
        assert_eq!(wanted.row_depth(), depth, "{wanted:?}");
        for name in row[1].split(", ") {
            let kind = kind_named(name);
            assert_eq!(role(kind), wanted, "{kind:?}");
            let stats = unit_stats(kind);
            let expected = match (stats.projectile, depth) {
                (None, Some(depth)) => depth,
                _ => stats.range.floor() + 10,
            };
            assert_eq!(row_depth(kind), expected, "{kind:?}");
            seen.push(kind);
        }
    }
    seen.sort();
    assert_eq!(seen, UnitKind::ALL, "every kind has one role");
}

#[test]
fn the_fast_and_the_long_range_kinds_are_those_of_section_12_15() {
    let text = section("### 12.15 The AI's roles");
    let fast = kinds_of_sentence(&text, "The **fast** kinds are ");
    let long_range = kinds_of_sentence(&text, "The **long-range** kinds are ");
    assert_eq!(fast.len(), 3);
    assert_eq!(long_range.len(), 4);
    for kind in UnitKind::ALL {
        assert_eq!(is_fast(kind), fast.contains(&kind), "{kind:?}");
        assert_eq!(is_long_range(kind), long_range.contains(&kind), "{kind:?}");
        // R19.10: long-range is a range of 250 or more.
        assert_eq!(
            is_long_range(kind),
            unit_stats(kind).range.floor() >= 250,
            "{kind:?}"
        );
    }
}

/// Section 12.15 writes out the row depth of every kind that is not melee.
#[test]
fn the_ranged_kinds_have_the_row_depths_section_12_15_names() {
    use UnitKind::*;
    let text = section("### 12.15 The AI's roles");
    let named = [
        (Scout, "the Scout 110"),
        (Dragoon, "the Dragoon 130"),
        (Striker, "the Striker and the Skirmisher 170"),
        (Skirmisher, "the Striker and the Skirmisher 170"),
        (Echo, "the Echo 210"),
        (Seeder, "the Seeder 230"),
        (Interceptor, "the Interceptor 260"),
        (Ranger, "the Ranger 310"),
        (Artillery, "the Artillery 410"),
        (Sniper, "the Sniper 510"),
    ];
    for (kind, words) in named {
        assert!(text.contains(words), "{words}");
        let depth: i32 = words.rsplit(' ').next().unwrap().parse().unwrap();
        assert_eq!(row_depth(kind), depth, "{kind:?}");
    }
    // Every other kind is melee and stands in its role's row.
    for kind in UnitKind::ALL {
        if !named.iter().any(|(ranged, _)| *ranged == kind) {
            assert_eq!(unit_stats(kind).projectile, None, "{kind:?}");
            assert_eq!(Some(row_depth(kind)), role(kind).row_depth(), "{kind:?}");
        }
    }
}

#[test]
fn every_number_of_the_counter_table_is_that_of_section_12_16() {
    let rows = table_rows(&section("### 12.16 The AI's counter table"));
    assert_eq!(rows.len(), UnitKind::COUNT, "{rows:?}");
    for (row, kind) in rows.iter().zip(UnitKind::ALL) {
        assert_eq!(
            kind_named(&row[0]),
            kind,
            "the rows are in the order of 12.1"
        );
        assert_eq!(row.len(), UnitKind::COUNT + 1, "{row:?}");
        for (cell, against) in row[1..].iter().zip(UnitKind::ALL) {
            let wanted: i8 = cell.trim_start_matches('+').parse().expect("a number");
            assert_eq!(
                counter(kind, against),
                wanted,
                "{kind:?} against {against:?}"
            );
        }
    }
}

#[test]
fn r19_16_every_number_is_from_minus_2_to_2_and_0_against_itself() {
    for kind in UnitKind::ALL {
        assert_eq!(counter(kind, kind), 0, "{kind:?}");
        for against in UnitKind::ALL {
            assert!((-2..=2).contains(&counter(kind, against)));
        }
    }
}
