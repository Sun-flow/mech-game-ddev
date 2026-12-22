//! The AI's roles and counter table against `SPECS.md` (sections 12.15 and
//! 12.16, rules R19.10 and R19.16): the test reads the spec's two tables and
//! compares every row with `sim`'s data.

use std::fs;
use std::path::PathBuf;

use sim::data::{
    ProjectileKind, Role, Tech, counter, is_fast, is_long_range, role, row_depth, techs_for,
    unit_stats,
};
use sim::{Fx, UnitKind};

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
        // A role's cell is a depth, which its melee kinds have, or "by
        // range" for a role of ranged kinds alone (R19.10, A215, A226).
        let depth: Option<i32> = match row[2].as_str() {
            "by range" => None,
            cell => Some(cell.parse().expect("a row depth")),
        };
        assert_eq!(wanted.row_depth(), depth, "{wanted:?}");
        for name in row[1].split(", ") {
            let kind = kind_named(name);
            assert_eq!(role(kind), wanted, "{kind:?}");
            let stats = unit_stats(kind);
            // R19.10: "110 + (r - 100) x 5/4, rounded down", here with r
            // the range of section 12.1.
            let expected = match (stats.projectile, depth) {
                (None, Some(depth)) => depth,
                _ => 110 + (stats.range.floor() - 100) * 5 / 4,
            };
            assert_eq!(row_depth(kind, stats.range), expected, "{kind:?}");
            seen.push(kind);
        }
    }
    // Section 21.12 gives the Summoner the role Support; package 79 writes
    // it into the table of section 12.15, and until then it stands in that
    // role's row, having no range to stand by (P76.3).
    assert!(!seen.contains(&UnitKind::Summoner), "package 79's row");
    assert_eq!(role(UnitKind::Summoner), Role::Support);
    for range in [0, 100, 500] {
        assert_eq!(row_depth(UnitKind::Summoner, Fx::from_int(range)), 180);
    }
    seen.push(UnitKind::Summoner);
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

/// Section 12.15 writes out the row depth of every kind that is not melee,
/// for an AI that owns no level of Range: the first level's 40 is counted
/// for the kinds that can buy it (R19.10, A226).
#[test]
fn the_ranged_kinds_have_the_row_depths_section_12_15_names() {
    use UnitKind::*;
    let text = section("### 12.15 The AI's roles");
    let named = [
        (Scout, "the Scout 160"),
        (Dragoon, "the Dragoon 185"),
        (Striker, "the Striker and the Skirmisher 235"),
        (Skirmisher, "the Striker and the Skirmisher 235"),
        (Echo, "the Echo 285"),
        (Seeder, "the Seeder 310"),
        (Interceptor, "the Interceptor 347"),
        (Ranger, "the Ranger 410"),
        (Artillery, "the Artillery 485"),
        (Sniper, "the Sniper 610"),
    ];
    for (kind, words) in named {
        assert!(text.contains(words), "{words}");
        let depth: i32 = words.rsplit(' ').next().unwrap().parse().unwrap();
        let can_buy_range = techs_for(kind).contains(&Tech::RangeBoost);
        let read = unit_stats(kind).range + Fx::from_int(if can_buy_range { 40 } else { 0 });
        assert_eq!(row_depth(kind, read), depth, "{kind:?}");
    }
    // The eight kinds of the Range tech's row in section 12.3.
    let with_range = named
        .iter()
        .filter(|(kind, _)| techs_for(*kind).contains(&Tech::RangeBoost))
        .count();
    assert_eq!(with_range, 8);
    // Every other kind is melee and stands in its role's row, whatever
    // range is read.
    for kind in UnitKind::ALL {
        if !named.iter().any(|(ranged, _)| *ranged == kind) {
            // The Summoner's "projectile" is its summoning: it attacks
            // nothing (R21.12).
            let attack = unit_stats(kind).projectile;
            let summons = attack == Some(ProjectileKind::Summon);
            assert!(attack.is_none() || summons, "{kind:?}");
            assert_eq!(summons, kind == UnitKind::Summoner);
            for range in [0, 100, 500] {
                assert_eq!(
                    Some(row_depth(kind, Fx::from_int(range))),
                    role(kind).row_depth(),
                    "{kind:?}"
                );
            }
        }
    }
}

#[test]
fn every_number_of_the_counter_table_is_that_of_section_12_16() {
    let rows = table_rows(&section("### 12.16 The AI's counter table"));
    // The fifteen kinds the table was run with: package 79 runs it again
    // with the Summoner (section 21.12), whose row and column are 0 until
    // then, as the Thrall's, which has none, always are (R21.13).
    const RUN: usize = 15;
    assert_eq!(rows.len(), RUN, "{rows:?}");
    for kind in UnitKind::EVERY {
        for other in [UnitKind::Summoner, UnitKind::Thrall] {
            assert_eq!(counter(kind, other), 0, "{kind:?} against {other:?}");
            assert_eq!(counter(other, kind), 0, "{other:?} against {kind:?}");
        }
    }
    for (row, kind) in rows.iter().zip(UnitKind::ALL) {
        assert_eq!(
            kind_named(&row[0]),
            kind,
            "the rows are in the order of 12.1"
        );
        assert_eq!(row.len(), RUN + 1, "{row:?}");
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
