//! Tests of the held cards on the Build screen against SPECS.md section
//! 20.10 ("Held cards"; P71.14): the variant's tile in the info box, and the
//! local player's row with the card taken in the draft.

use egui::{Key, Modifiers};
use session::DraftEdit;
use settings::Action;
use sim::UnitKind;
use sim::data::{Card, CardCategory, card_row};
use sim::rules::HeldCard;

use super::{act, id, key, point, selection, started, tile};
use crate::base::access::harness::{click_button, focused_label, shows};
use crate::base::card_texts::{card_name, variant_kind};
use crate::base::focus::set_keyboard_in_use;

/// The variant of `kind`.
fn variant_of(kind: UnitKind) -> Card {
    Card::ALL
        .into_iter()
        .find(|card| variant_kind(*card) == Some(kind))
        .expect("the kind has a variant")
}

fn held(card: Card) -> HeldCard {
    HeldCard {
        card,
        kind: None,
        tech: None,
        round: 2,
        used: false,
    }
}

/// The tile stands under the techs over the box's full width, is the last
/// item of the box's group and opens its card.
#[test]
fn section_20_10_the_info_box_has_the_kinds_variant() {
    let card = variant_of(UnitKind::Striker);
    assert_eq!(card_row(card).category, CardCategory::Variant);
    let name = card_name(card);
    let mut harness = started(|driver| {
        driver.match_state.players[0].cards = vec![held(card)];
    });
    act(&mut harness, &[Action::BuildNextPack]);
    let techs = tile(&harness, "Range II").rect();
    let at = tile(&harness, name).rect();
    let covers = harness.state().out.arena_covers[0];
    assert!(at.top() > techs.bottom(), "{at:?} {techs:?}");
    assert!(at.width() > 200.0);
    assert!(at.bottom() <= covers.y + covers.height);
    assert!(!shows(&harness, "Taken in round 2"));

    for _ in 0..2 {
        key(&mut harness, Modifiers::NONE, Key::Tab);
    }
    // Every tech's tile and Level up come before it.
    for _ in 0..20 {
        key(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some(name));
    set_keyboard_in_use(&harness.ctx, true);
    harness.run_ok();
    assert!(shows(&harness, "Taken in round 2"));
}

/// Another player's pack shows the variant that player holds, with no tech
/// owned too; a pack of another kind shows none.
#[test]
fn section_20_10_the_info_box_has_its_owners_variant() {
    let card = variant_of(UnitKind::Artillery);
    let name = card_name(card);
    let mut harness = started(|driver| {
        driver.match_state.players[1].cards = vec![held(card)];
        driver.match_state.players[1].techs.clear();
    });
    act(&mut harness, &[Action::BuildNextPack]);
    assert!(!selection(&harness).is_empty());
    assert!(!shows(&harness, "Card"));
    for _ in 0..2 {
        act(&mut harness, &[Action::BuildNextPack]);
    }
    let covers = harness.state().out.arena_covers[0];
    let at = tile(&harness, name).rect();
    assert!(at.bottom() <= covers.y + covers.height);
    assert!(!shows(&harness, "Techs"));
}

/// The local player's row has the card taken in the draft, with the round
/// being planned (P71.11), and loses it when the card is given up.
#[test]
fn section_20_10_the_row_has_the_card_taken_in_the_draft() {
    let offer = super::offer::plain_offer();
    let mut harness = started(|driver| driver.match_state.offer = Some(offer));
    let round = harness.state().match_state.round;
    let tile_name = format!("War Chest, round {round}");
    assert!(!shows(&harness, &tile_name));
    click_button(&mut harness, "War Chest");
    harness.run_ok();
    assert!(shows(&harness, &tile_name));
    click_button(&mut harness, "War Chest");
    harness.run_ok();
    assert!(!shows(&harness, &tile_name));
}

/// A card whose move is used cannot be changed for another: the screen says
/// to undo what it was used for, and the card stays.
#[test]
fn section_20_10_a_card_in_use_cannot_be_changed() {
    let offer = super::offer::plain_offer();
    let position = offer.cards.iter().position(|c| c.card == Card::Redeploy);
    let position = position.expect("the offer has Redeploy") as u8 + 1;
    let mut harness = started(|driver| {
        driver.match_state.offer = Some(offer);
        driver.edit(DraftEdit::TakeCard {
            position,
            kind: None,
            tech: None,
            pack: None,
        });
        driver.edit(DraftEdit::Move {
            packs: vec![id(0, 1)],
            delta: point(0, 40),
        });
    });
    click_button(&mut harness, "War Chest");
    harness.run_ok();
    assert_eq!(harness.state().draft.plan().card, position);
    assert!(shows(
        &harness,
        "Undo what the card you have was used for first"
    ));
}
