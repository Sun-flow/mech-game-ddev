//! The card table against `SPECS.md` (section 12.17, AC124): the test reads
//! the spec's seven tables and compares every row with `sim`'s data: "its
//! number, its identifier, its category, its cost, its first round, whether
//! it is repeatable, what it asks, and for a template the kinds it is open
//! to; for a card that names one kind, that kind".
//!
//! A drop that brings one fixed kind names it in its text, not in a column,
//! and the tier a card needs is R20.3's: the unit tests of the data check
//! those.

use std::fs;
use std::path::PathBuf;

use sim::UnitKind;
use sim::data::{Asks, CardCategory, CardCost, OpenTo, cards};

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

/// The cells of a table line.
fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// One row of a table of section 12.17 as the spec gives it: the category
/// of the table it stands in, and each cell under its column's name.
struct SpecRow {
    category: CardCategory,
    cells: Vec<(String, String)>,
}

impl SpecRow {
    /// The cell under `column`, when the row's table has that column.
    fn get(&self, column: &str) -> Option<&str> {
        self.cells
            .iter()
            .find(|(name, _)| name == column)
            .map(|(_, cell)| cell.as_str())
    }

    /// The cell under `column`, which the row's table must have.
    fn cell(&self, column: &str) -> &str {
        self.get(column)
            .unwrap_or_else(|| panic!("no column {column:?} in {:?}", self.cells))
    }
}

/// The category a table of section 12.17 stands under: the bold line
/// before it.
fn category_titled(line: &str) -> Option<CardCategory> {
    let title = line.strip_prefix("**")?.split("**").next()?;
    Some(match title {
        "Unit drops" => CardCategory::UnitDrop,
        "Kind upgrades" => CardCategory::KindUpgrade,
        "Economy" => CardCategory::Economy,
        "Deployment" => CardCategory::Deployment,
        "Army-wide" => CardCategory::ArmyWide,
        "Variants" => CardCategory::Variant,
        "Tech and veterancy" => CardCategory::TechAndVeterancy,
        _ => return None,
    })
}

/// Every row of the seven tables of `text`, in the spec's order.
fn spec_rows(text: &str) -> Vec<SpecRow> {
    let mut rows = Vec::new();
    let mut category = None;
    let mut columns: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(titled) = category_titled(line) {
            category = Some(titled);
            columns.clear();
        } else if line.starts_with("| # |") {
            columns = cells(line);
        } else if line.starts_with("| ---") {
            // The rule under a header.
        } else if line.starts_with('|') {
            let category = category.unwrap_or_else(|| panic!("a row under no category: {line}"));
            let cells = cells(line);
            assert_eq!(cells.len(), columns.len(), "{line}");
            rows.push(SpecRow {
                category,
                cells: columns.iter().cloned().zip(cells).collect(),
            });
        }
    }
    rows
}

fn cost(text: &str) -> CardCost {
    match text {
        "free" => CardCost::Gold(0),
        "three quarters of the pack's cost for each pack of the kind you own" => {
            CardCost::PerPackOfKind { n: 3, d: 4 }
        }
        gold => CardCost::Gold(
            gold.parse()
                .unwrap_or_else(|_| panic!("no cost in gold: {gold:?}")),
        ),
    }
}

fn asks(text: &str) -> Asks {
    match text {
        "none" => Asks::NONE,
        "kind" => Asks::KIND,
        "kind, tech" => Asks::KIND_AND_TECH,
        "pack" => Asks::PACK,
        other => panic!("no such choice: {other:?}"),
    }
}

fn open_to(text: &str) -> OpenTo {
    match text {
        "every kind" => OpenTo::EveryKind,
        "every kind but the Seeder" => OpenTo::EveryKindButSeeder,
        "ranged kinds" => OpenTo::RangedKinds,
        "melee kinds" => OpenTo::MeleeKinds,
        "ranged kinds but the Sniper, the Seeder, the Dragoon and the Artillery" => {
            OpenTo::ExtendedKinds
        }
        "kinds whose row of section 12.1 has armour" => OpenTo::ArmouredKinds,
        "tier 2 and tier 3 kinds" => OpenTo::TierTwoAndThree,
        other => panic!("no such kinds: {other:?}"),
    }
}

/// The kinds a row's template is open to: its "Open to" cell, or what its
/// name says in brackets, as "Mass-Produced (template: tier 2 and tier 3
/// kinds)"; none for a card that is no template.
fn open_to_of(row: &SpecRow) -> Option<OpenTo> {
    if let Some(cell) = row.get("Open to") {
        return Some(open_to(cell));
    }
    let name = row.cell("Name");
    let (_, bracket) = name.split_once(" (template: ")?;
    Some(open_to(bracket.trim_end_matches(')')))
}

/// The kind the spec writes as `name`, as "Striker" or "Chaff".
fn kind_named(name: &str) -> UnitKind {
    UnitKind::ALL
        .into_iter()
        .find(|kind| kind.name() == name.to_lowercase())
        .unwrap_or_else(|| panic!("no kind named {name:?}"))
}

#[test]
fn ac124_every_row_holds_what_section_12_17_gives_it() {
    let text = section("### 12.17 Reinforcement cards");
    let rows = spec_rows(&text);
    assert_eq!(rows.len(), 72, "72 cards in seven categories");
    assert!(text.contains("\n72 cards in seven categories.\n"));
    // The variants' table has no "Again" and no "Asks" column, and the kind
    // upgrades' has no "Asks": the section says what holds for them.
    let no_variant_again_or_asks = "\nNo variant is repeatable and none asks for a choice.\n";
    assert!(text.contains(no_variant_again_or_asks));
    assert!(text.contains("\nA template's kind is drawn with it (R20.5).\n"));

    assert_eq!(cards().len(), rows.len());
    for (row, spec) in cards().iter().zip(&rows) {
        let identifier = spec.cell("Identifier").trim_matches('`');
        let number: u8 = spec.cell("#").parse().expect("a number");
        assert_eq!(row.card.number(), number, "{identifier}");
        assert_eq!(row.identifier, identifier);
        assert_eq!(row.card.identifier(), identifier);
        assert_eq!(row.category, spec.category, "{identifier}");
        assert_eq!(row.cost, cost(spec.cell("Cost")), "{identifier}");
        let first_round: u32 = spec.cell("First round").parse().expect("a round");
        assert_eq!(row.first_round, first_round, "{identifier}");

        let variant = spec.category == CardCategory::Variant;
        let again = match spec.get("Again") {
            Some(cell) => {
                assert!(["yes", "no"].contains(&cell), "{identifier}: {cell:?}");
                cell == "yes"
            }
            None => {
                assert!(variant, "{identifier}: only a variant has no Again cell");
                false
            }
        };
        assert_eq!(row.repeatable, again, "{identifier}");

        let asked = match spec.get("Asks") {
            Some(cell) => asks(cell),
            None => {
                // A template's kind is drawn, not asked for, and no
                // variant asks for a choice.
                assert!(
                    variant || spec.category == CardCategory::KindUpgrade,
                    "{identifier}: only a variant or a kind upgrade has no Asks cell"
                );
                Asks::NONE
            }
        };
        assert_eq!(row.asks, asked, "{identifier}");

        assert_eq!(row.open_to, open_to_of(spec), "{identifier}");
        assert_eq!(row.is_template(), open_to_of(spec).is_some());

        // "for a card that names one kind, that kind": a variant's column.
        match spec.get("Kind") {
            Some(cell) => assert_eq!(row.names, Some(kind_named(cell)), "{identifier}"),
            None => assert!(!variant, "{identifier}: a variant names its kind"),
        }
    }
}

#[test]
fn ac124_the_tables_of_section_12_17_number_their_rows_1_to_72_in_seven_categories() {
    let rows = spec_rows(&section("### 12.17 Reinforcement cards"));
    let numbers: Vec<u8> = rows
        .iter()
        .map(|row| row.cell("#").parse().expect("a number"))
        .collect();
    assert_eq!(numbers, (1..=72).collect::<Vec<u8>>());
    let mut categories: Vec<CardCategory> = rows.iter().map(|row| row.category).collect();
    categories.dedup();
    assert_eq!(
        categories,
        [
            CardCategory::UnitDrop,
            CardCategory::KindUpgrade,
            CardCategory::Economy,
            CardCategory::Deployment,
            CardCategory::ArmyWide,
            CardCategory::Variant,
            CardCategory::TechAndVeterancy,
        ]
    );
    // Every identifier is written as code, and no two rows share one.
    let mut identifiers: Vec<&str> = rows.iter().map(|row| row.cell("Identifier")).collect();
    assert!(identifiers.iter().all(|cell| cell.starts_with('`')));
    identifiers.sort_unstable();
    identifiers.dedup();
    assert_eq!(identifiers.len(), 72);
}
