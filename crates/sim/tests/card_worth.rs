//! What a card is worth to the AI against `SPECS.md` (section 12.18, A247):
//! the test reads the spec's table and compares every card's worth with
//! `sim`'s data, the cards found by their names in the tables of section
//! 12.17.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use sim::Card;
use sim::data::{
    CardWorth, WORTH_ARMY_GOLD_PER_ROUND, WORTH_KIND_GOLD_PER_ROUND, WORTH_LAST_ROUND,
    WORTH_MOST_KINDS, WORTH_OF_PRICE, card_worth, cards,
};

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

/// The cells of each row of the tables of `text` whose first cell is not
/// that of a header (`header`) or of the rule under it.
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

/// Each card under the name section 12.17 gives it, without what a name
/// says in brackets, as "Mass-Produced (template: ...)".
fn cards_by_name() -> BTreeMap<String, Card> {
    let rows = table_rows(&section("### 12.17 Reinforcement cards"), "#");
    assert_eq!(rows.len(), cards().len());
    let named: BTreeMap<String, Card> = rows
        .iter()
        .zip(cards())
        .map(|(cells, row)| {
            assert_eq!(cells[1].trim_matches('`'), row.identifier);
            let name = cells[2].split(" (").next().expect("a name");
            (name.to_string(), row.card)
        })
        .collect();
    assert_eq!(named.len(), cards().len(), "two cards share a name");
    named
}

/// The worth the spec writes as `text`, as "Gold 600" or "Army by kinds 2".
fn worth(text: &str) -> CardWorth {
    if text == "Price" {
        return CardWorth::Price;
    }
    let (form, number) = text.rsplit_once(' ').expect("a form and a number");
    let number: u32 = number
        .parse()
        .unwrap_or_else(|_| panic!("no number in {text:?}"));
    match form {
        "Gold" => CardWorth::Gold(number),
        "Rounds" => CardWorth::Rounds(number),
        "Army" => CardWorth::Army(number),
        "Army by kinds" => CardWorth::ArmyByKinds(number),
        "Kind" => CardWorth::Kind(number),
        other => panic!("no such form of worth: {other:?}"),
    }
}

#[test]
fn every_card_has_the_worth_section_12_18_gives_it() {
    let by_name = cards_by_name();
    let card_named = |name: &str| {
        *by_name
            .get(name.trim())
            .unwrap_or_else(|| panic!("no card named {name:?}"))
    };
    let rows = table_rows(
        &section("### 12.18 What a card is worth to the AI"),
        "Worth",
    );
    let mut seen: Vec<Card> = Vec::new();
    let (others, named) = rows.split_last().expect("a table");
    for cells in named {
        let expected = worth(&cells[0]);
        assert_ne!(expected, CardWorth::Gold(0), "the last row's alone");
        for name in cells[1].split(", ") {
            let card = card_named(name);
            assert_eq!(card_worth(card), expected, "{name}");
            assert!(!seen.contains(&card), "{name} stands in two rows");
            seen.push(card);
        }
    }
    // The last row: "every other card", some of them named.
    assert_eq!(worth(&others[0]), CardWorth::Gold(0));
    let list = others[1]
        .strip_prefix("every other card: ")
        .and_then(|list| list.strip_suffix(", and the five the AI never takes (R20.31)"))
        .unwrap_or_else(|| panic!("the last row reads otherwise: {:?}", others[1]));
    for name in list.split(", ") {
        assert!(!seen.contains(&card_named(name)), "{name}");
        assert_eq!(card_worth(card_named(name)), CardWorth::Gold(0), "{name}");
    }
    for card in Card::ALL {
        if !seen.contains(&card) {
            assert_eq!(card_worth(card), CardWorth::Gold(0), "{card:?}");
        }
    }
    // 61 cards have a row of their own; 11 are the others.
    assert_eq!(seen.len(), 61);
}

#[test]
fn the_numbers_of_the_forms_are_those_of_section_12_18() {
    let text = section("### 12.18 What a card is worth to the AI");
    let line = |start: &str| {
        text.lines()
            .find(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("no line {start:?}"))
            .to_string()
    };
    assert!(text.contains("\nEvery worth is a whole number, a division rounded down.\n"));
    assert_eq!(WORTH_LAST_ROUND, 7);
    assert!(
        line("- **Rounds N:**").contains("so N x (7 - the round's number), and 0 from round 7 on")
    );
    assert_eq!(WORTH_ARMY_GOLD_PER_ROUND, 100);
    assert!(line("- **Army P:**").contains("plus 100 x the round's number"));
    assert_eq!(WORTH_MOST_KINDS, 6);
    assert!(line("- **Army by kinds P:**").ends_with("packs of, 6 at most."));
    assert_eq!(WORTH_KIND_GOLD_PER_ROUND, 50);
    assert!(line("- **Kind P:**").ends_with("plus 50 x the round's number."));
    assert_eq!((WORTH_OF_PRICE.n, WORTH_OF_PRICE.d), (4, 3));
    assert!(line("- **Price:**").ends_with("four thirds of the card's cost."));
}
