//! What a tech is worth to the AI against `SPECS.md` (section 12.19, A252):
//! the test reads the spec's table and compares every number with `sim`'s
//! data, the techs found by their names in the table of section 12.3.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use sim::data::{TECH_WORTH_DIVISOR, tech_worth, techs_for};
use sim::{Tech, UnitKind};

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

/// The cells of each table row of `text` that is not a header or its rule.
fn table_rows(text: &str, header: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            let cells = line.trim().trim_matches('|').split('|');
            cells.map(|cell| cell.trim().to_string()).collect()
        })
        .filter(|cells: &Vec<String>| cells[0] != header && !cells[0].starts_with("---"))
        .collect()
}

/// Each tech under the name the first table of section 12.3 gives it.
fn techs_by_name() -> BTreeMap<String, Tech> {
    let text = section("### 12.3 Techs");
    let named: BTreeMap<String, Tech> = table_rows(&text, "#")
        .iter()
        .filter(|cells| cells.len() == 6)
        .map(|cells| {
            let number: u8 = cells[0].parse().expect("a tech number");
            let tech = Tech::from_number(number).expect("a tech");
            assert_eq!(cells[1].trim_matches('`'), tech.identifier());
            (cells[2].clone(), tech)
        })
        .collect();
    assert_eq!(named.len(), Tech::COUNT);
    named
}

#[test]
fn every_tech_of_every_kind_has_the_worth_section_12_19_gives_it() {
    let by_name = techs_by_name();
    let rows = table_rows(&section("### 12.19 What a tech is worth to the AI"), "Kind");
    let kinds: Vec<UnitKind> = UnitKind::ALL.into_iter().collect();
    assert_eq!(rows.len(), kinds.len(), "a row for each kind in order");
    for (cells, kind) in rows.iter().zip(kinds) {
        assert_eq!(cells[0], format!("{kind:?}"));
        let written: Vec<(Tech, u32)> = cells[1]
            .split(", ")
            .map(|item| {
                let (name, worth) = item.rsplit_once(' ').expect("a name and a number");
                let tech = *by_name
                    .get(name)
                    .unwrap_or_else(|| panic!("no tech named {name:?}"));
                (tech, worth.parse().expect("a whole number"))
            })
            .collect();
        // The kind's techs, each once, in the order of section 12.3.
        let techs: Vec<Tech> = written.iter().map(|&(tech, _)| tech).collect();
        assert_eq!(techs, techs_for(kind), "{kind:?}");
        for (tech, worth) in written {
            assert_eq!(tech_worth(kind, tech), worth, "{kind:?} {tech:?}");
        }
    }
}

#[test]
fn a_tech_the_kind_has_no_number_for_is_worth_nothing() {
    assert_eq!(tech_worth(UnitKind::Sniper, Tech::RapidFire), 0);
    assert_eq!(tech_worth(UnitKind::Thrall, Tech::ArmourBoost), 0);
}

#[test]
fn the_divisor_is_that_of_section_12_19() {
    let text = section("### 12.19 What a tech is worth to the AI");
    assert!(text.contains("where the 75 of R19.21 comes from (600 / 8)"));
    assert_eq!(TECH_WORTH_DIVISOR, 75);
}
