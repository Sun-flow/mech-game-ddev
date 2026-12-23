//! Tests of the held cards against SPECS.md section 20.10 ("Held cards";
//! P71.4, P71.5, P71.14): the rows of a duel's top bar, the Reinforcements
//! icon and its list, and the column of the standings list.

use egui_kittest::Harness;
use sim::data::Card;
use sim::{HeldCard, UnitKind};

use super::*;
use crate::base::access::harness::{Shown, shows, shows_part};

type Bar<'a> = Harness<'a, Shown<()>>;

fn card(card: Card, kind: Option<UnitKind>, round: u32) -> HeldCard {
    HeldCard {
        card,
        kind,
        tech: None,
        round,
        used: false,
    }
}

/// `count` repeatable cards, one a round from round 2.
fn many(count: u8) -> Vec<HeldCard> {
    (0..count)
        .map(|index| card(Card::RapidDeployment, None, u32::from(index) + 2))
        .collect()
}

fn at<'a>(view: &'a View<'a>, size: egui::Vec2) -> Bar<'a> {
    let fixture = Fixture::default();
    let mut harness = screen_harness(view, fixture, 100, size, (), bar_and_standings);
    harness.run_ok();
    harness
}

fn count(harness: &Bar<'_>, label: &str) -> usize {
    harness.query_all_by_label(label).count()
}

/// How many tiles of Rapid Deployment show.
fn tiles(harness: &Bar<'_>) -> usize {
    harness
        .query_all_by_label_contains("Rapid Deployment, round")
        .count()
}

const ROOMY: egui::Vec2 = egui::vec2(1920.0, 1080.0);

/// Each player's cards stand beside their name in the order taken, and a
/// player without a card has nothing.
#[test]
fn section_20_10_a_duels_rows_stand_beside_the_names() {
    let mut sample = SampleMatch::new();
    sample.state.players[0].cards = vec![
        card(Card::Improved, Some(UnitKind::Ranger), 2),
        card(Card::Recycler, None, 5),
    ];
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = at(&view, ROOMY);
    let first = harness.get_by_label("Improved Rangers, round 2").rect();
    let second = harness.get_by_label("Recycler, round 5").rect();
    let points = harness.get_by_label("2,602 LP").rect();
    assert!(points.right() <= first.left() && first.right() <= second.left());
    // The kind's shape stands before the category of a card about a kind.
    assert!(first.width() > second.width());
    assert!(!shows_part(&harness, "Reinforcements"));
}

/// A tile opens its card, with the round it was taken in.
#[test]
fn section_20_10_a_tile_opens_its_card() {
    let mut sample = SampleMatch::new();
    sample.state.players[1].cards = vec![card(Card::Improved, Some(UnitKind::Ranger), 4)];
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = at(&view, ROOMY);
    assert!(!shows(&harness, "Taken in round 4"));
    harness.get_by_label("Improved Rangers, round 4").hover();
    harness.run_ok();
    assert!(shows(&harness, "Taken in round 4"));
}

/// P71.4: a row holds the newest eight, and a tile before them counts the
/// rest and opens the list of them all.
#[test]
fn section_20_10_a_row_holds_the_newest_eight() {
    let mut sample = SampleMatch::new();
    sample.state.players[0].cards = many(12);
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = at(&view, ROOMY);
    assert_eq!(tiles(&harness), 8);
    let rest = harness.get_by_label("Reinforcements of Kestrel: 12");
    let left = rest.rect().right();
    rest.hover();
    harness.run_ok();
    assert!(
        harness
            .query_all_by_label_contains("Rapid Deployment, round")
            .all(|tile| tile.rect().left() >= left)
    );
    for round in 2..=13 {
        assert!(shows(&harness, &format!("round {round}")), "round {round}");
    }
}

/// Where the bar has no room a duel's rows give way to the icon.
#[test]
fn section_20_10_a_narrow_bar_shows_the_icons() {
    let mut sample = SampleMatch::new();
    for player in &mut sample.state.players {
        player.cards = vec![card(Card::Improved, Some(UnitKind::Ranger), 2); 12];
    }
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = at(&view, SMALLEST_WINDOW);
    assert!(!shows_part(&harness, "Improved Rangers"));
    for name in ["Kestrel", "Halcyon"] {
        let label = format!("Reinforcements of {name}: 12");
        assert!(harness.get_by_label(&label).rect().right() <= SMALLEST_WINDOW.x);
    }
}

/// P71.5: in a free-for-all the icons stand in the top bar, and the open
/// standings have a row of tiles, or the icon where the tiles would take
/// more than a third of the width.
#[test]
fn section_20_10_the_free_for_alls_cards() {
    let mut sample = LargerMatch::free_for_all();
    sample.state.players[1].cards = many(6);
    let view = sample.view(ban_phase(), OnlineView::default());
    let label = "Reinforcements of Halcyon: 6";

    let harness = at(&view, ROOMY);
    assert_eq!(tiles(&harness), 6);
    assert_eq!(count(&harness, label), 1);

    let harness = at(&view, SMALLEST_WINDOW);
    assert_eq!(tiles(&harness), 0);
    assert!(
        harness
            .query_all_by_label(label)
            .any(|icon| icon.rect().top() > MATCH_BAR_HEIGHT_POINTS)
    );
}

/// In a round robin the standings always have the icon, and the top bar
/// that of the local player alone.
#[test]
fn section_20_10_the_round_robins_cards() {
    let mut sample = LargerMatch::round_robin();
    sample.state.players[0].cards = many(2);
    sample.state.players[4].cards = many(1);
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = at(&view, ROOMY);
    assert_eq!(tiles(&harness), 0);
    assert_eq!(count(&harness, "Reinforcements of Kestrel: 2"), 2);
    assert_eq!(count(&harness, "Reinforcements of Osprey: 1"), 1);
}

/// The list is as wide as before where nobody holds a card, and while it
/// is folded.
#[test]
fn section_20_10_the_folded_standings_have_no_cards() {
    let mut sample = LargerMatch::free_for_all();
    sample.state.players[1].cards = many(3);
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = at(&view, ROOMY);
    click(&mut harness, "Standings");
    harness.run_ok();
    assert_eq!(tiles(&harness), 0);
}

/// R11.8: the bar and the standings pass the checks with cards.
#[test]
fn r11_8_the_held_cards_pass_the_checks() {
    let mut duel = SampleMatch::new();
    duel.state.players[0].cards = many(12);
    duel.state.players[1].cards = vec![card(Card::Improved, Some(UnitKind::Ranger), 2)];
    let view = duel.view(ban_phase(), OnlineView::default());
    check_screen(&view, || (), bar_and_standings);
    for mut sample in [LargerMatch::free_for_all(), LargerMatch::round_robin()] {
        for player in &mut sample.state.players {
            player.cards = many(player.slot.0 * 2);
        }
        let view = sample.view(ban_phase(), OnlineView::default());
        check_screen(&view, || (), bar_and_standings);
    }
}
