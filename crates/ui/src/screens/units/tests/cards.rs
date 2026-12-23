//! Tests of the guide's page Cards against SPECS.md section 20.10 ("Units
//! guide"; P71.17) and the table of section 12.17.

use sim::data::{Card, card_row};

use super::*;
use crate::base::access::harness::painted_texts;
use crate::base::card_texts::{card_name, card_text};

type Guide<'a> = egui_kittest::Harness<
    'a,
    crate::base::access::harness::Shown<crate::base::access::harness::Driven<State>>,
>;

/// The guide with the page Cards chosen by the keys: the buttons are the
/// stop before the list, and Right goes to the second.
fn on_cards<'a>(view: &'a session::view::View<'a>) -> Guide<'a> {
    let mut harness = driven_harness(view, Fixture::default(), show);
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Units"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Cards"));
    harness
}

/// The page's list holds the seven categories with how many cards each has,
/// and the arrow keys choose one; Units stays one press away with its choice
/// kept.
#[test]
fn section_20_10_the_guides_pages() {
    let view = menu_view();
    let mut harness = on_cards(&view);
    assert!(shows(
        &harness,
        "Every reinforcement card; one is offered from its first round on"
    ));
    assert!(!shows(&harness, "Every kind, before techs"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Unit drops"));
    assert!(shows(&harness, "About Unit drops"));
    let mut cards = 0;
    for (index, line) in CATEGORY_LINES.iter().enumerate() {
        let category = super::super::cards::category_at(index);
        let name = category_name(category);
        assert_eq!(focused_label(&harness).as_deref(), Some(name));
        assert!(shows(&harness, text(line)), "{name}");
        for card in Card::ALL {
            let shown = shows(&harness, card_text(card)) && shows(&harness, card_name(card));
            let own = card_row(card).category == category;
            // Two cards of different categories may share a text or a word of
            // their names, never both.
            assert_eq!(shown, own, "{name}: {card:?}");
            cards += usize::from(own);
        }
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(cards, Card::COUNT);

    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert!(shows(&harness, "Every kind, before techs"));
    assert!(shows(&harness, "About Chaff"));
}

/// A row has the cost as section 12.17 writes it, with "Free" for 0, and
/// the first round; a variant names its kind.
#[test]
fn section_20_10_a_cards_row() {
    let view = menu_view();
    let mut harness = on_cards(&view);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    for _ in 0..5 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert!(shows(&harness, "About Variants"));
    let line = |words: &str| -> Vec<String> {
        let texts = painted_texts(&harness);
        let name = texts.iter().find(|text| text.words == words);
        let y = name.expect("the card's name").rect.center().y;
        let mut line: Vec<_> = texts
            .iter()
            .filter(|text| (text.rect.center().y - y).abs() < 5.0 && text.rect.left() > 280.0)
            .map(|text| (text.rect.left(), text.words.clone()))
            .collect();
        line.sort_by(|a, b| a.0.total_cmp(&b.0));
        line.into_iter().map(|(_, words)| words).collect()
    };
    let card = Card::CorrosiveDarts;
    let round = card_row(card).first_round.to_string();
    let cost = crate::base::pieces::cost_of(card);
    let row = line("Corrosive Darts");
    let end = row.len() - 4;
    assert_eq!(
        row[end..],
        ["Corrosive Darts".into(), "Skirmisher".into(), cost, round]
    );
}

/// The lines about the categories are the spec's table, word for word.
#[test]
fn section_20_10_the_category_lines_are_the_specs() {
    let spec = include_str!("../../../../../../SPECS.md");
    let start = spec.find("| Category | Its line in the guide |");
    let table: Vec<&str> = spec[start.expect("the table")..]
        .lines()
        .skip(2)
        .take(7)
        .collect();
    for (index, row) in table.into_iter().enumerate() {
        let category = category_name(super::super::cards::category_at(index));
        let line = text(&CATEGORY_LINES[index]);
        assert_eq!(row, format!("| {category} | {line} |"));
    }
}

/// The page is kept when the guide closes and opens again, and focus then
/// starts on the chosen category.
#[test]
fn section_20_10_the_guide_opens_on_the_page_last_shown() {
    let view = menu_view();
    let kept = || State {
        pages: Group::starting_at(1),
        categories: Group::starting_at(2),
        ..State::default()
    };
    let harness =
        crate::base::access::harness::driven_harness_from(&view, Fixture::default(), kept(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Economy"));
    check_screen(&view, kept, show);
}
