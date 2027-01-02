//! Tests of refunding and selling on the Build screen against SPECS.md
//! section 20.10 ("Refund and Sell", "Drops", "The board as the draft
//! leaves it"; A223, P71.6, P71.11, P71.12), with R20.23 and R20.24. They
//! use the driver of the Build screen's tests, whose draft plan is a real
//! one.

use egui::{Event, Key, Modifiers, PointerButton, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use session::DraftEdit;
use settings::Action;
use sim::data::Card;
use sim::rules::HeldCard;
use sim::{Offer, OfferedCard, PackId, Tech, UnitKind};

use super::{
    Driver, FIRST_NEW, RANGERS, STRIKERS, act, buy, click_at, drag, drop_at, edits, hover, id, key,
    on_screen, point, selection, started, tile,
};
use crate::base::access::harness::{focused_label, painted_shapes, painted_texts, shows};
use crate::screens::build::sell::{Priced, value_place};
use crate::screens::build::texts::tech_name;

/// The Sell button over the field, with a sell left.
const SELL: &str = "Sell 1 / 1";

/// A card of the player's, taken in round 1.
fn held(card: Card) -> HeldCard {
    HeldCard {
        card,
        kind: None,
        tech: None,
        round: 1,
        used: false,
    }
}

/// A plan that takes the card Recon Drop, its pack brought to (x, y).
fn with_a_drop(driver: &mut Driver, x: i32, y: i32) -> PackId {
    let card = |card| OfferedCard { card, kind: None };
    driver.match_state.offer = Some(Offer {
        cards: vec![
            card(Card::ReconDrop),
            card(Card::WarChest),
            card(Card::Redeploy),
            card(Card::Drill),
        ],
        wild_kinds: Vec::new(),
    });
    driver.edit(DraftEdit::TakeCard {
        position: 1,
        kind: None,
        tech: None,
        pack: None,
    });
    let drop = driver.draft.plan().drops[0].pack;
    let id = PackId(drop.first_unit_id.0);
    driver.edit(DraftEdit::Move {
        packs: vec![id],
        delta: point(x, y) - drop.centre,
    });
    id
}

fn press_button(harness: &mut Harness<'_, Driver>, name: &str) {
    let at = tile(harness, name).rect().center();
    click_at(harness, at, PointerButton::Primary, false);
}

fn is_pressed(harness: &Harness<'_, Driver>, name: &str) -> bool {
    let button = tile(harness, name);
    button.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// How many rectangles outlined this thick the last frame painted.
fn outlines(harness: &Harness<'_, Driver>, width: f32) -> usize {
    let shapes = painted_shapes(harness).into_iter();
    let outlined = |shape: &egui::Shape| matches!(shape, egui::Shape::Rect(rect) if rect.stroke.width == width);
    shapes.filter(outlined).count()
}

/// A tech section 12.3 does not list for the Striker, which Cross-Training
/// allows it.
const TRAINED: Tech = Tech::Overdrive;

/// The words painted inside the arena view.
fn on_field(harness: &Harness<'_, Driver>) -> Vec<String> {
    let view = harness.state().out.arena_view;
    let field = Rect::from_min_size(
        egui::pos2(view.x, view.y),
        egui::vec2(view.width, view.height),
    );
    painted_texts(harness)
        .into_iter()
        .filter(|text| field.contains(text.rect.center()))
        .map(|text| text.words)
        .collect()
}

fn click_pack(harness: &mut Harness<'_, Driver>, x: f32, y: f32) {
    let at = on_screen(harness, x, y);
    click_at(harness, at, PointerButton::Primary, false);
}

/// "Pressing it clears the selection, moves the focus to the field and
/// leaves the button pressed: every pack of the player's shows its `paid`
/// [...] and a click on one of them sells it; the button is released by the
/// last sell".
#[test]
fn section_20_10_the_sell_button_sells_the_pack_clicked() {
    let harness = started(|_| {});
    assert!(!on_field(&harness).contains(&"200".to_string()));
    let mut harness = started(|driver| driver.screen.selection = vec![RANGERS]);
    press_button(&mut harness, SELL);
    assert!(is_pressed(&harness, SELL));
    assert!(selection(&harness).is_empty());
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    let values = on_field(&harness);
    let own = harness.state().match_state.players[0].packs.len();
    let shown = values.iter().filter(|words| *words == "200").count();
    assert_eq!(shown, own, "{values:?}");
    assert!(shows(
        &harness,
        "Sell: click a pack to sell it for the gold above it · Esc or X: stop"
    ));
    // Another player's pack, and the ground, sell nothing and select
    // nothing.
    click_pack(&mut harness, 700.0, 500.0);
    click_pack(&mut harness, 100.0, 900.0);
    assert!(edits(&harness).is_empty());
    assert!(selection(&harness).is_empty());
    assert!(is_pressed(&harness, SELL));

    click_pack(&mut harness, 300.0, 600.0);
    assert_eq!(edits(&harness), vec![DraftEdit::Sell { pack: STRIKERS }]);
    harness.run_ok();
    // The one sell is used: the button is released and faded, and says why.
    let used = "Sell 0 / 1";
    assert!(!is_pressed(&harness, used));
    assert!(tile(&harness, used).accesskit_node().is_disabled());
    press_button(&mut harness, used);
    assert!(!is_pressed(&harness, used));
    assert!(shows(&harness, "No sell left this round"));
    // The pack is off the field.
    click_pack(&mut harness, 300.0, 600.0);
    assert!(selection(&harness).is_empty());
}

/// "the button is released [...] by a click on it, by Escape or by Lock in".
#[test]
fn section_20_10_what_releases_the_sell_button() {
    let mut harness = started(|_| {});
    press_button(&mut harness, SELL);
    press_button(&mut harness, SELL);
    assert!(!is_pressed(&harness, SELL));
    press_button(&mut harness, SELL);
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!is_pressed(&harness, SELL));
    assert!(!harness.state().escape_left, "the press is the button's");
    press_button(&mut harness, SELL);
    act(&mut harness, &[Action::BuildLockIn]);
    harness.run_ok();
    assert!(!is_pressed(&harness, SELL));
    press_button(&mut harness, SELL);
    assert!(!is_pressed(&harness, SELL));
    assert!(shows(&harness, "Locked in"));
    assert!(edits(&harness).is_empty());
}

/// "`build.sell_pack` [...] sells the selected pack, and with none selected
/// presses or releases the button; while it is pressed the key only releases
/// it, `build.next_pack` and `build.previous_pack` step through the player's
/// own packs without selecting them, and Enter sells the one stepped to."
#[test]
fn section_20_10_selling_by_the_keyboard() {
    let mut harness = started(|driver| driver.screen.selection = vec![RANGERS]);
    act(&mut harness, &[Action::BuildSellPack]);
    assert_eq!(edits(&harness), vec![DraftEdit::Sell { pack: RANGERS }]);

    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildSellPack]);
    assert!(is_pressed(&harness, SELL));
    act(&mut harness, &[Action::BuildSellPack]);
    assert!(!is_pressed(&harness, SELL));
    act(&mut harness, &[Action::BuildSellPack]);
    // Enter before a step sells nothing.
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(edits(&harness).is_empty());
    act(&mut harness, &[Action::BuildNextPack]);
    act(&mut harness, &[Action::BuildNextPack]);
    // Past the last own pack comes the first, never another player's.
    act(&mut harness, &[Action::BuildNextPack]);
    assert!(selection(&harness).is_empty());
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(edits(&harness), vec![DraftEdit::Sell { pack: STRIKERS }]);
}

/// P71.12: with several packs selected, or another player's, the key
/// presses the button.
#[test]
fn p71_12_the_key_with_no_single_own_pack_selected_presses_the_button() {
    for selected in [vec![STRIKERS, RANGERS], vec![id(1, 1)]] {
        let mut harness = started(|driver| driver.screen.selection = selected);
        act(&mut harness, &[Action::BuildSellPack]);
        assert!(edits(&harness).is_empty());
        assert!(is_pressed(&harness, SELL));
        assert!(selection(&harness).is_empty());
    }
}

/// "The info box of a pack [...] bought this round has "Refund · N" [...]
/// with what was paid", and "any pack of the player's has "Sell · N" with
/// its `paid` while a sell is left".
#[test]
fn section_20_10_the_info_box_refunds_and_sells() {
    let button = |name: &str, harness: &Harness<'_, Driver>| {
        harness
            .query_by_role_and_label(egui::accesskit::Role::Button, name)
            .is_some()
    };
    let bought = |driver: &mut Driver| {
        driver.place(UnitKind::Chaff, 100, 300, false);
        driver.screen.selection = vec![FIRST_NEW];
    };
    let mut harness = started(bought);
    press_button(&mut harness, "Refund · 100");
    // The box goes with its pack, and the focus to the field (P71.12).
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    let packs = vec![FIRST_NEW];
    assert_eq!(edits(&harness), vec![DraftEdit::Refund { packs }]);

    let mut harness = started(bought);
    press_button(&mut harness, "Sell · 100");
    assert_eq!(edits(&harness), vec![DraftEdit::Sell { pack: FIRST_NEW }]);
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));

    // An earlier pack can only be sold, another player's neither.
    let harness = started(|driver| driver.screen.selection = vec![STRIKERS]);
    assert!(!button("Refund · 200", &harness));
    assert!(button("Sell · 200", &harness));
    let harness = started(|driver| driver.screen.selection = vec![id(1, 1)]);
    assert!(harness.query_by_label_contains("Sell ·").is_none());

    // With no sell left the button is faded and says why when tried.
    // A pack bought this round and sold spends a sell as an earlier one does,
    // though the plan does not show it.
    for sold in [RANGERS, FIRST_NEW] {
        let mut harness = started(|driver| {
            driver.place(UnitKind::Chaff, 100, 300, false);
            driver.edit(DraftEdit::Sell { pack: sold });
            driver.screen.selection = vec![STRIKERS];
        });
        let sell = tile(&harness, "Sell · 200");
        assert!(sell.accesskit_node().is_disabled());
        press_button(&mut harness, "Sell · 200");
        assert!(edits(&harness).is_empty());
        assert!(shows(&harness, "No sell left this round"));
    }
}

/// "Dragging a pack bought this round back onto the shop refunds it too."
#[test]
fn section_20_10_a_drag_onto_the_shop_refunds() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 600, false));
    let from = on_screen(&harness, 100.0, 600.0);
    let shop = harness.get_by_label("Strikers").rect().center();
    drag(&mut harness, from, shop, Modifiers::NONE);
    harness.run_ok();
    assert!(
        shows(&harness, "Refund · 100") || {
            let words = painted_texts(&harness);
            words.iter().any(|text| text.words == "Refund · 100")
        }
    );
    // The frame that refunds it does not show it back at its old place.
    let held = harness.state().out.world.drag.clone();
    assert!(held.is_some());
    harness.event(Event::PointerButton {
        pos: shop,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.step();
    assert_eq!(edits(&harness).len(), 1);
    assert_eq!(harness.state().out.world.drag, held);
    harness.run_ok();
    assert!(harness.state().out.world.drag.is_none());
    let packs = vec![FIRST_NEW];
    assert_eq!(edits(&harness), vec![DraftEdit::Refund { packs }]);
    assert!(harness.state().draft.plan().packs.is_empty());

    // A drop has nothing to refund: it stays where it was.
    let mut harness = started(|driver| {
        with_a_drop(driver, 100, 600);
    });
    let from = on_screen(&harness, 100.0, 600.0);
    drag(&mut harness, from, shop, Modifiers::NONE);
    drop_at(&mut harness, shop, Modifiers::NONE);
    assert!(edits(&harness).is_empty());
}

/// "Drops land in the deploy zone when their card is taken, marked as drops,
/// and are moved and sold like a pack of this round."
#[test]
fn section_20_10_a_drop_is_on_the_field_and_can_be_moved_and_sold() {
    let mut drop = None;
    let mut harness = started(|driver| drop = Some(with_a_drop(driver, 100, 600)));
    let drop = drop.expect("the drop");
    // Out of the offer's way.
    act(&mut harness, &[Action::BuildCards]);
    click_pack(&mut harness, 100.0, 600.0);
    assert_eq!(selection(&harness), vec![drop]);
    assert!(harness.query_by_label_contains("Refund ·").is_none());
    act(&mut harness, &[Action::BuildRotate]);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Rotate { packs: vec![drop] }]
    );
    // "a sold drop returns its kind's cost of section 12.2 times its level":
    // Recon Drop brings level 2.
    let cost = 2 * sim::data::pack(UnitKind::Scout).cost;
    press_button(&mut harness, &format!("Sell · {cost}"));
    assert_eq!(edits(&harness)[1], DraftEdit::Sell { pack: drop });
    harness.run_ok();
    assert!(harness.state().draft.plan().drops.is_empty());
    assert!(selection(&harness).is_empty());
}

/// "With a move left, a pack of an earlier round can be grabbed and turned
/// as one of this round", the top bar counts the moves left, and one more
/// move says why not (P71.11).
#[test]
fn section_20_10_an_earlier_pack_moves_with_a_move_left() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].cards = vec![held(Card::MobileCommand)];
    });
    assert!(shows(&harness, "Move"));
    let from = on_screen(&harness, 300.0, 600.0);
    let to = on_screen(&harness, 300.0, 650.0);
    drag(&mut harness, from, to, Modifiers::NONE);
    drop_at(&mut harness, to, Modifiers::NONE);
    assert_eq!(edits(&harness).len(), 1);
    assert_eq!(harness.state().draft.plan().moves.len(), 1);
    harness.run_ok();
    // The pack moved can be moved on; another earlier one cannot.
    act(&mut harness, &[Action::BuildRotate]);
    let sent = edits(&harness).len();
    harness.state_mut().screen.selection = vec![RANGERS];
    harness.run_ok();
    act(&mut harness, &[Action::BuildRotate]);
    assert_eq!(edits(&harness).len(), sent);
    // With none left at all nothing is said (P69.2).
    let words = "Not enough moves left this round";
    assert!(!shows(&harness, words));
    // Without a card there is no count of moves.
    let without = started(|_| {});
    assert!(!shows(&without, "Move"));
}

/// A turn or a step of "more earlier packs than there are moves left is
/// refused with "Not enough moves left this round"" (P71.11), by the key, by
/// the toolbar's Rotate and by the arrow keys that move packs.
#[test]
fn p71_11_too_few_moves_left_says_so() {
    let two_packs = || {
        started(|driver| {
            driver.match_state.players[0].cards = vec![held(Card::MobileCommand)];
            driver.fixture.settings.controls.arrows_move_packs = true;
            driver.screen.selection = vec![STRIKERS, RANGERS];
        })
    };
    let refused = |harness: &Harness<'_, Driver>| {
        assert!(edits(harness).is_empty());
        assert!(shows(harness, "Not enough moves left this round"));
    };
    let mut harness = two_packs();
    act(&mut harness, &[Action::BuildRotate]);
    refused(&harness);
    let mut harness = two_packs();
    press_button(&mut harness, "Rotate");
    refused(&harness);
    let mut harness = two_packs();
    key(&mut harness, Modifiers::NONE, Key::ArrowUp);
    refused(&harness);
}

/// A tech Cross-Training allows "for the pack's kind, after the kind's own
/// techs" has a tile that buys it, and the label shows it once owned
/// (P71.11; R20.18).
#[test]
fn p71_11_a_tech_of_cross_training_has_a_tile() {
    let trained = |driver: &mut Driver| {
        driver.match_state.players[0].cards = vec![HeldCard {
            kind: Some(UnitKind::Striker),
            tech: Some(TRAINED),
            ..held(Card::CrossTraining)
        }];
        driver.screen.selection = vec![STRIKERS];
    };
    let name = &format!("{} I", tech_name(TRAINED));
    let has_tile = |harness: &Harness<'_, Driver>| {
        let role = egui::accesskit::Role::Button;
        harness.query_all_by_role_and_label(role, name).count() > 0
    };
    let mut harness = started(trained);
    press_button(&mut harness, name);
    let bought = DraftEdit::BuyTech {
        kind: UnitKind::Striker,
        tech: TRAINED,
    };
    assert_eq!(edits(&harness), vec![bought]);
    // Another kind has no such tile, nor has this one without the card.
    harness.state_mut().screen.selection = vec![RANGERS];
    harness.run_ok();
    assert!(!has_tile(&harness));
    let harness = started(|driver| driver.screen.selection = vec![STRIKERS]);
    assert!(!has_tile(&harness));
}

/// Buying a pack selects it, so it releases the Sell button.
#[test]
fn p71_12_a_purchase_releases_the_sell_button() {
    let mut harness = started(|_| {});
    press_button(&mut harness, SELL);
    press_button(&mut harness, "Chaff");
    harness.run_ok();
    assert_eq!(edits(&harness), vec![buy(UnitKind::Chaff)]);
    assert!(!is_pressed(&harness, SELL));
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
}

/// A value stands above the pack's label, "or beside it where a neighbouring
/// pack is in the way".
#[test]
fn section_20_10_where_a_value_stands() {
    let rect = |x: f32, y: f32, width: f32, height: f32| {
        Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, height))
    };
    let view = rect(0.0, 0.0, 500.0, 500.0);
    let size = egui::vec2(40.0, 20.0);
    let area = rect(200.0, 200.0, 60.0, 40.0);
    let mut pack = Priced {
        paid: 200,
        area,
        label: Some(rect(210.0, 180.0, 40.0, 15.0)),
        pointed: false,
    };
    assert_eq!(
        value_place(&pack, size, &[area], view),
        rect(210.0, 157.0, 40.0, 20.0)
    );
    let over = rect(180.0, 130.0, 60.0, 40.0);
    assert_eq!(
        value_place(&pack, size, &[area, over], view),
        rect(263.0, 210.0, 40.0, 20.0)
    );
    let right = rect(270.0, 200.0, 60.0, 40.0);
    assert_eq!(
        value_place(&pack, size, &[area, over, right], view),
        rect(157.0, 210.0, 40.0, 20.0)
    );
    let left = rect(130.0, 200.0, 60.0, 40.0);
    assert_eq!(
        value_place(&pack, size, &[area, over, right, left], view),
        rect(210.0, 243.0, 40.0, 20.0)
    );
    // Where all four are taken, a little further out rather than over a
    // neighbour.
    let under = rect(180.0, 241.0, 100.0, 40.0);
    let label = rect(255.0, 205.0, 20.0, 15.0);
    assert_eq!(
        value_place(&pack, size, &[area, over, label, left, under], view),
        rect(278.0, 210.0, 40.0, 20.0)
    );
    pack.label = None;
    assert_eq!(
        value_place(&pack, size, &[area], view),
        rect(210.0, 177.0, 40.0, 20.0)
    );
}

/// The pointer on a pack while the button is pressed: that pack is the one
/// its outline names, and hovering selects nothing.
#[test]
fn section_20_10_hovering_a_pack_while_selling_selects_nothing() {
    let mut harness = started(|_| {});
    press_button(&mut harness, SELL);
    let outlined = |harness: &Harness<'_, Driver>| outlines(harness, 3.0);
    assert_eq!(outlined(&harness), 0);
    let at = on_screen(&harness, 300.0, 600.0);
    hover(&mut harness, at);
    assert_eq!(outlined(&harness), 1);
    assert!(selection(&harness).is_empty());
    assert!(edits(&harness).is_empty());
}
