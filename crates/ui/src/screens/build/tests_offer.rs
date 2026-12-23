//! Package 71's tests of the offer of reinforcement cards on the Build
//! screen (SPECS.md section 20.10, "The offer", with R20.8). The module is
//! a child of `tests.rs` and uses its driver and helpers.

use sim::data::Card;
use sim::{Offer, OfferedCard};

use super::super::offer::Panel;
use super::*;
use crate::base::access::harness::{LargerMatch, arrow_walk_across, click_button, stops};

const SKIP: &str = "Skip · +50";
const FOLDED: &str = "Reinforcements: Choose a card";

fn card(card: Card) -> OfferedCard {
    OfferedCard { card, kind: None }
}

/// Four cards that ask for nothing: a template, a variant, one of 100 and
/// one of 300 gold.
pub(super) fn plain_offer() -> Offer {
    Offer {
        cards: vec![
            OfferedCard {
                card: Card::Improved,
                kind: Some(UnitKind::Ranger),
            },
            card(Card::CorrosiveDarts),
            card(Card::Redeploy),
            card(Card::WarChest),
        ],
        wild_kinds: Vec::new(),
    }
}

/// Four cards that ask: a kind of tier 2, a tier 3 kind and its tech, a
/// pack for a level, a pack for experience.
fn asking_offer() -> Offer {
    Offer {
        cards: vec![
            card(Card::LineDrop),
            card(Card::HeavyDrop),
            card(Card::BattlefieldPromotion),
            card(Card::Drill),
        ],
        wild_kinds: Vec::new(),
    }
}

fn offered(offer: Offer) -> Harness<'static, Driver> {
    offered_with(offer, |_| {})
}

fn offered_with(offer: Offer, setup: impl FnOnce(&mut Driver)) -> Harness<'static, Driver> {
    started(|driver| {
        driver.match_state.offer = Some(offer);
        setup(driver);
    })
}

fn has_button(harness: &Harness<'_, Driver>, name: &str) -> bool {
    harness
        .query_by_role_and_label(egui::accesskit::Role::Button, name)
        .is_some()
}

/// Whether the button named `name` says of itself that it is chosen.
fn is_marked(harness: &Harness<'_, Driver>, name: &str) -> bool {
    let button = tile(harness, name);
    button.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// Presses `key` until the stop named `name` has focus.
fn press_until(harness: &mut Harness<'_, Driver>, key: Key, name: &str) {
    for _ in 0..40 {
        if focused_label(harness).as_deref() == Some(name) {
            return;
        }
        press(harness, Modifiers::NONE, key);
    }
    panic!("{name} never has focus: {:?}", focused_label(harness));
}

/// Where the tile named `name` stands that answers a waiting card; the
/// shop's item of the same name is left of the field.
fn choice(harness: &Harness<'_, Driver>, name: &str) -> Option<egui::Rect> {
    let field_left = harness.state().out.arena_view.x;
    harness
        .query_all_by_role_and_label(egui::accesskit::Role::Button, name)
        .map(|node| node.rect())
        .find(|rect| rect.left() > field_left)
}

fn choose_tile(harness: &mut Harness<'_, Driver>, name: &str) {
    let at = choice(harness, name)
        .expect("a tile of the choice")
        .center();
    click_at(harness, at, PointerButton::Primary, false);
}

/// The position of the card the draft plan holds, 0 for none.
fn taken(harness: &Harness<'_, Driver>) -> u8 {
    harness.state().draft.plan().card
}

/// The words painted on the button named `name`.
fn words_in(harness: &Harness<'_, Driver>, name: &str) -> Vec<String> {
    painted_in(harness, tile(harness, name).rect())
}

fn gold(harness: &Harness<'_, Driver>) -> u32 {
    let driver = harness.state();
    session::draft::gold_left(&driver.match_state, Slot(0), driver.draft.shown())
}

/// Section 20.10: the panel opens with the build phase, over the field and
/// without resizing it, with nothing marked; a card shows its name, its
/// category, its cost as a bare number or "Free", and its text; and in a
/// round without an offer there is nothing.
#[test]
fn section_20_10_the_panel_shows_the_offer_and_marks_nothing() {
    let without = started(|_| {});
    assert!(!shows(&without, SKIP));
    assert!(
        !painted_texts(&without)
            .iter()
            .any(|text| text.words == "Reinforcements")
    );
    let view = without.state().out.arena_view;

    let harness = offered(plain_offer());
    assert_eq!(harness.state().out.arena_view, view);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    assert_eq!(
        words_in(&harness, "Improved Rangers"),
        [
            "100",
            "Improved Rangers",
            "Kind upgrades",
            "Maximum HP +20% and damage +10%."
        ]
    );
    let darts = words_in(&harness, "Corrosive Darts");
    assert!(
        darts.contains(&"Variants · Skirmishers".to_string()),
        "{darts:?}"
    );
    assert!(words_in(&harness, "Redeploy").contains(&"Free".to_string()));
    for name in [
        "Improved Rangers",
        "Corrosive Darts",
        "Redeploy",
        "War Chest",
        SKIP,
    ] {
        assert!(!is_marked(&harness, name), "{name}");
    }
    // The panel takes the wheel and the drags over it (section 10.12), as
    // the Sell button does.
    assert_eq!(harness.state().out.arena_covers.len(), 2);
}

/// R20.15: "The offer shows each player their own kind."
#[test]
fn r20_15_wild_drop_shows_the_players_own_kind() {
    let harness = offered(Offer {
        cards: vec![card(Card::WildDrop)],
        wild_kinds: vec![(Slot(0), UnitKind::Dragoon), (Slot(1), UnitKind::Striker)],
    });
    let words = words_in(&harness, "Wild Drop");
    assert!(
        words.contains(&"Unit drops · Dragoons".to_string()),
        "{words:?}"
    );
}

/// "Clicking a card takes it; clicking Skip marks Skip and adds its 50 to
/// the Gold shown; clicking what is marked unmarks it, which leaves nothing
/// chosen."
#[test]
fn section_20_10_a_click_takes_and_a_click_on_the_marked_one_clears() {
    let mut harness = offered(plain_offer());
    assert_eq!(gold(&harness), 600);
    click_button(&mut harness, SKIP);
    assert!(is_marked(&harness, SKIP));
    assert_eq!(gold(&harness), 650);
    assert!(shows(&harness, "650"), "the top bar's Gold");
    click_button(&mut harness, "War Chest");
    assert_eq!(taken(&harness), 4);
    assert!(is_marked(&harness, "War Chest") && !is_marked(&harness, SKIP));
    assert!(words_in(&harness, "War Chest").contains(&"Taken".to_string()));
    assert_eq!(gold(&harness), 300);
    // Another card in its place.
    click_button(&mut harness, "Redeploy");
    assert_eq!(taken(&harness), 3);
    assert_eq!(gold(&harness), 600);
    click_button(&mut harness, "Redeploy");
    assert_eq!(taken(&harness), 0);
    assert!(!is_marked(&harness, SKIP));
    click_button(&mut harness, SKIP);
    click_button(&mut harness, SKIP);
    assert!(!is_marked(&harness, SKIP));
    assert_eq!(gold(&harness), 600);
}

/// "A card the player cannot afford is faded and says why only when tried."
#[test]
fn section_20_10_a_card_too_expensive_is_faded_and_says_why_when_tried() {
    let mut harness = offered_with(plain_offer(), |driver| {
        driver.match_state.players[0].gold = 200;
    });
    let opacity = |harness: &Harness<'_, Driver>, words: &str| {
        let texts = painted_texts(harness).into_iter();
        let found: Vec<f32> = texts
            .filter(|text| text.words == words)
            .map(|text| text.opacity)
            .collect();
        found[0]
    };
    assert_eq!(opacity(&harness, "War Chest"), 0.5);
    assert_eq!(opacity(&harness, "Redeploy"), 1.0);
    assert!(!shows_warning(&harness, "Not enough gold"));
    click_button(&mut harness, "War Chest");
    assert!(shows_warning(&harness, "Not enough gold"));
    assert_eq!(edits(&harness), []);
}

/// "Unmarking Skip, or taking a card after it, when its 50 is already spent
/// and cannot be spared, changes nothing and says 'Not enough gold'."
#[test]
fn section_20_10_skip_cannot_be_unmarked_once_its_gold_is_spent() {
    let mut harness = offered_with(plain_offer(), |driver| {
        driver.match_state.players[0].gold = 150;
    });
    click_button(&mut harness, SKIP);
    to_the_shop_from_a_click(&mut harness, UnitKind::Striker);
    assert_eq!(gold(&harness), 0);
    // The purchase folded the panel.
    click_button(&mut harness, "Reinforcements: Skip · +50");
    for name in [SKIP, "Redeploy"] {
        click_button(&mut harness, name);
        assert!(shows_warning(&harness, "Not enough gold"), "{name}");
        assert!(is_marked(&harness, SKIP), "{name}");
    }
}

/// Clicks the shop's item of `kind`.
fn to_the_shop_from_a_click(harness: &mut Harness<'_, Driver>, kind: UnitKind) {
    click_button(harness, pack_name(kind));
}

/// A card that asks for a kind waits: "Choose a tier 2 kind" with the
/// kinds' tiles, nothing taken until one is clicked, and then the card with
/// its kind. A banned kind is not offered.
#[test]
fn section_20_10_a_card_that_asks_for_a_kind_waits_for_it() {
    let mut harness = offered_with(asking_offer(), |driver| {
        driver.match_state.banned = vec![UnitKind::Echo];
    });
    click_button(&mut harness, SKIP);
    click_button(&mut harness, "Line Drop");
    // "Choosing a card unmarks [Skip] at once, also while the card still
    // waits for its choice" (R20.8).
    assert!(!is_marked(&harness, SKIP) && !is_marked(&harness, "Line Drop"));
    assert_eq!(taken(&harness), 0);
    let words: Vec<String> = painted_texts(&harness)
        .into_iter()
        .map(|text| text.words)
        .collect();
    for said in [
        "Choose a tier 2 kind",
        "Line Drop is taken once you choose a kind.",
        "Choose below",
    ] {
        assert!(words.contains(&said.to_string()), "{said}");
    }
    assert!(choice(&harness, "Striker").is_some() && choice(&harness, "Seeder").is_some());
    for not in ["Chaff", "Artillery", "Echo"] {
        assert!(choice(&harness, not).is_none(), "{not}");
    }
    choose_tile(&mut harness, "Striker");
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::TakeCard {
            position: 1,
            kind: Some(UnitKind::Striker),
            tech: None,
            pack: None
        })
    );
    assert!(is_marked(&harness, "Line Drop: Strikers"));
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Line Drop: Strikers")
    );
    assert!(!has_button(&harness, "Striker"));
}

/// A card that asks for a kind and a tech asks for the tech once the kind
/// is chosen, and names each tech's effect at the pointer.
#[test]
fn section_20_10_a_card_that_asks_for_a_tech_too_asks_in_a_second_line() {
    let mut harness = offered(asking_offer());
    click_button(&mut harness, "Heavy Drop");
    let slow_shells = texts::tech_name(Tech::SlowShells);
    assert!(choice(&harness, slow_shells).is_none());
    assert!(choice(&harness, "Shield").is_some() && choice(&harness, "Striker").is_none());
    choose_tile(&mut harness, "Artillery");
    assert_eq!(taken(&harness), 0);
    let at = choice(&harness, slow_shells).expect("its tech");
    assert!(choice(&harness, "Pierce").is_none(), "not the Artillery's");
    harness.event(Event::PointerMoved(at.center()));
    harness.run_ok();
    for _ in 0..60 {
        harness.step();
    }
    let effect = texts::tech_effect(Tech::SlowShells, UnitKind::Artillery);
    assert!(shows(&harness, effect), "its effect at the pointer");
    choose_tile(&mut harness, slow_shells);
    assert!(is_marked(&harness, "Heavy Drop: Artillery, Slow Shells"));
    let plan = harness.state().draft.plan();
    assert_eq!(plan.card, 2);
    assert_eq!(plan.card_kind, UnitKind::Artillery as u8);
    assert_eq!(plan.card_tech, Tech::SlowShells as u8);
}

/// "'Choose a pack' with a click on the field ... the choice names its
/// effect at the pointer": the click chooses and selects nothing, and one
/// that hits no pack that can be chosen changes nothing.
#[test]
fn section_20_10_a_click_on_the_field_chooses_the_pack() {
    let mut harness = offered(asking_offer());
    click_button(&mut harness, "Battlefield Promotion");
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    assert!(
        painted_texts(&harness)
            .iter()
            .any(|text| text.words == "Choose a pack: click one of yours on the field.")
    );
    // Halcyon's Scouts and open ground.
    for (x, y) in [(700.0, 900.0), (500.0, 700.0)] {
        let at = on_screen(&harness, x, y);
        click_at(&mut harness, at, PointerButton::Primary, false);
        assert_eq!(taken(&harness), 0);
        assert_eq!(selection(&harness), []);
    }
    let at = on_screen(&harness, 300.0, 600.0);
    harness.event(Event::PointerMoved(at));
    harness.run_ok();
    assert!(
        painted_texts(&harness)
            .iter()
            .any(|text| text.words == "Strikers: level 1 to 2")
    );
    click_at(&mut harness, at, PointerButton::Primary, false);
    assert_eq!(taken(&harness), 3);
    assert_eq!(harness.state().draft.plan().card_pack.0, STRIKERS.0);
    assert_eq!(selection(&harness), []);
    // From then on the field selects again.
    click_at(&mut harness, at, PointerButton::Primary, false);
    assert_eq!(selection(&harness), [STRIKERS]);
}

/// P71.9: `build.next_pack` and `build.previous_pack` step through the
/// packs that can be chosen, and Enter on the field chooses; Drill's effect
/// is half of the pack's next threshold (R20.18: 1,440 / 2).
#[test]
fn p71_9_the_keys_step_through_the_packs_and_enter_chooses() {
    let mut harness = offered(asking_offer());
    click_button(&mut harness, "Drill");
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(taken(&harness), 0, "nothing is stepped to yet");
    act(&mut harness, &[Action::BuildNextPack]);
    act(&mut harness, &[Action::BuildNextPack]);
    assert!(
        painted_texts(&harness)
            .iter()
            .any(|text| text.words == "Rangers: +720 XP")
    );
    act(&mut harness, &[Action::BuildNextPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(taken(&harness), 4);
    assert_eq!(harness.state().draft.plan().card_pack.0, RANGERS.0);
    assert_eq!(selection(&harness), []);
}

/// "The panel folds to a tab that names the card taken, or 'Skip · +50', or
/// 'Choose a card' while nothing is chosen, and opens again with a click or
/// `build.cards`."
#[test]
fn section_20_10_the_panel_folds_to_a_tab_that_names_the_choice() {
    let mut harness = offered(plain_offer());
    act(&mut harness, &[Action::BuildCards]);
    assert!(has_button(&harness, FOLDED) && !has_button(&harness, SKIP));
    click_button(&mut harness, FOLDED);
    click_button(&mut harness, SKIP);
    act(&mut harness, &[Action::BuildCards]);
    assert!(has_button(&harness, "Reinforcements: Skip · +50"));
    act(&mut harness, &[Action::BuildCards]);
    click_button(&mut harness, "War Chest");
    // The fold button, with the keyboard.
    press_until(&mut harness, Key::Tab, "Reinforcements");
    key(&mut harness, Modifiers::NONE, Key::Enter);
    let tab = words_in(&harness, "Reinforcements: War Chest");
    assert_eq!(tab, ["Reinforcements", "War Chest", "300"]);
    // The same place holds the focus, open or folded.
    let folded = "Reinforcements: War Chest";
    assert_eq!(focused_label(&harness).as_deref(), Some(folded));
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(focused_label(&harness).as_deref(), Some("Reinforcements"));
}

/// "It folds by itself at the first purchase after a choice", once a round
/// (P71.9): not at a purchase before one, and not again once opened.
#[test]
fn section_20_10_the_panel_folds_itself_at_the_first_purchase_after_a_choice() {
    let mut harness = offered(plain_offer());
    to_the_shop_from_a_click(&mut harness, UnitKind::Chaff);
    assert!(has_button(&harness, SKIP));
    click_button(&mut harness, "Redeploy");
    assert!(has_button(&harness, SKIP));
    to_the_shop_from_a_click(&mut harness, UnitKind::Chaff);
    assert!(has_button(&harness, "Reinforcements: Redeploy"));
    act(&mut harness, &[Action::BuildCards]);
    to_the_shop_from_a_click(&mut harness, UnitKind::Chaff);
    assert!(has_button(&harness, SKIP));
}

/// P71.9: Escape drops the waiting choice, then folds the panel, then
/// clears the selection, and only then is the escape menu's.
#[test]
fn p71_9_escape_drops_the_wait_then_folds_then_clears() {
    let mut harness = offered(asking_offer());
    let at = on_screen(&harness, 300.0, 600.0);
    click_at(&mut harness, at, PointerButton::Primary, false);
    press_until(&mut harness, Key::Tab, "Line Drop");
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(choice(&harness, "Striker").is_some());
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(choice(&harness, "Striker").is_none());
    assert_eq!(focused_label(&harness).as_deref(), Some("Line Drop"));
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(focused_label(&harness).as_deref(), Some(FOLDED));
    assert_eq!(selection(&harness), [STRIKERS]);
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(selection(&harness), []);
    assert!(!harness.state().escape_left);
}

/// "Arrow keys move between the cards and Skip; Space or Enter takes"
/// (Space through the router, where section 10.1 lets it: P71.9), and
/// the panel comes after the Units guide's icon and before the shop, its
/// fold button first (P71.9).
#[test]
fn section_20_10_the_keyboard_reaches_and_takes_the_cards() {
    let mut harness = offered(plain_offer());
    let order = stops(&mut harness);
    let at = |name: &str| {
        order
            .iter()
            .position(|stop| stop == name)
            .unwrap_or_else(|| panic!("{name} in {order:?}"))
    };
    assert_eq!(at("Reinforcements") + 1, at("Improved Rangers"));
    assert_eq!(at("Improved Rangers") + 1, at("Chaff"));
    assert!(!order.contains(&SKIP.to_string()), "one group: {order:?}");
    press_until(&mut harness, Key::Tab, "Improved Rangers");
    assert_eq!(
        arrow_walk_across(&mut harness).expect("a sound walk"),
        [
            "Improved Rangers",
            "Corrosive Darts",
            "Redeploy",
            "War Chest",
            SKIP
        ]
    );
    press_until(&mut harness, Key::ArrowRight, "Redeploy");
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(taken(&harness), 3);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(taken(&harness), 0);
}

/// "After Lock in the panel shows the choice and nothing in it can be
/// changed": what is tried says "Locked in" (P71.9). With nothing chosen
/// the plan is a skip (R20.8), which the panel marks and the Gold counts.
#[test]
fn section_20_10_after_lock_in_the_choice_stays_and_cannot_be_changed() {
    let mut harness = offered_with(plain_offer(), |driver| {
        driver.edit(DraftEdit::TakeCard {
            position: 4,
            kind: None,
            tech: None,
            pack: None,
        });
        driver.stage = BuildStage::LockedIn;
    });
    for name in ["War Chest", "Redeploy", SKIP] {
        click_button(&mut harness, name);
        assert!(shows_warning(&harness, "Locked in") || shows(&harness, "Locked in"));
    }
    assert_eq!(edits(&harness), []);
    assert!(is_marked(&harness, "War Chest"));
    act(&mut harness, &[Action::BuildCards]);
    assert!(has_button(&harness, "Reinforcements: War Chest"));

    let skipped = offered_with(plain_offer(), |driver| driver.stage = BuildStage::LockedIn);
    assert!(is_marked(&skipped, SKIP));
    assert!(shows(&skipped, "650"));
}

/// Undo takes the last step back, and a waiting card stops waiting.
#[test]
fn r20_8_undo_reverts_a_card_and_drops_a_wait() {
    let mut harness = offered(asking_offer());
    click_button(&mut harness, SKIP);
    click_button(&mut harness, "Line Drop");
    act(&mut harness, &[Action::BuildUndo]);
    assert!(!has_button(&harness, "Striker"));
    assert!(is_marked(&harness, SKIP));
}

/// P71.9: Undo while a card waits only drops the wait where choosing the
/// card unmarked nothing.
#[test]
fn p71_9_undo_of_a_wait_leaves_an_earlier_edit() {
    let mut harness = offered_with(asking_offer(), |driver| driver.edit(buy(UnitKind::Chaff)));
    press_until(&mut harness, Key::Tab, "Line Drop");
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(choice(&harness, "Striker").is_some());
    press_until(&mut harness, Key::Tab, "Striker");
    act(&mut harness, &[Action::BuildUndo]);
    assert!(choice(&harness, "Striker").is_none());
    assert_eq!(harness.state().draft.plan().packs.len(), 1);
    assert_eq!(focused_label(&harness).as_deref(), Some("Line Drop"));
    act(&mut harness, &[Action::BuildUndo]);
    assert_eq!(harness.state().draft.plan().packs.len(), 0);
}

/// P71.9: "A card stops waiting, and the screen says why, once it could no
/// longer be taken, as when its gold was spent on a pack."
#[test]
fn p71_9_a_card_whose_gold_is_spent_stops_waiting_and_says_why() {
    let mut harness = offered_with(asking_offer(), |driver| {
        driver.match_state.players[0].gold = 150;
    });
    click_button(&mut harness, "Battlefield Promotion");
    to_the_shop_from_a_click(&mut harness, UnitKind::Chaff);
    assert!(shows_warning(&harness, "Not enough gold"));
    // The field is the player's again.
    let at = on_screen(&harness, 300.0, 600.0);
    click_at(&mut harness, at, PointerButton::Primary, false);
    assert_eq!(selection(&harness), [STRIKERS]);
}

/// `build.cards` gives the tab the focus a card had.
#[test]
fn section_20_10_the_key_folds_the_panel_and_keeps_the_focus() {
    let mut harness = offered(plain_offer());
    press_until(&mut harness, Key::Tab, "Improved Rangers");
    act(&mut harness, &[Action::BuildCards]);
    assert_eq!(focused_label(&harness).as_deref(), Some(FOLDED));
}

/// The effect counts the levels bought this round, as the pack's label
/// does (Q139).
#[test]
fn section_20_10_the_effect_counts_a_level_bought_this_round() {
    let mut harness = offered_with(asking_offer(), |driver| {
        // Enough for the level bought and, promoted, for the next one:
        // the card acts before the levels of the plan (R20.18).
        driver.match_state.players[0].packs[0].xp = 4 * 1_440;
        driver.edit(DraftEdit::BuyLevel { pack: STRIKERS });
    });
    click_button(&mut harness, "Battlefield Promotion");
    act(&mut harness, &[Action::BuildNextPack]);
    assert!(
        painted_texts(&harness)
            .iter()
            .any(|text| text.words == "Strikers: level 2 to 3")
    );
}

/// R20.2: the offer is made "to each player who is not out".
#[test]
fn r20_2_a_player_who_is_out_sees_no_offer() {
    let harness = offered_with(plain_offer(), |driver| {
        driver.match_state.players[0].out = true;
    });
    assert!(!has_button(&harness, SKIP) && !has_button(&harness, "Reinforcements"));
}

/// The rectangle of the panel or its tab, in points.
fn panel_rect(harness: &Harness<'_, Driver>) -> egui::Rect {
    let id = egui::Id::unique("build_offer");
    let rect = harness.ctx.memory(|memory| memory.area_rect(id));
    rect.expect("the panel")
}

/// Section 10.13 with P71.9, at 1,280 x 720 with the scales 100%, 125% and
/// 150%: the panel never meets the info box, which shows where there is
/// room for both; it leaves part of the field free; and the question of a
/// card that waits is in view.
#[test]
fn section_10_13_the_panel_leaves_room_in_a_small_window() {
    for (scale, both) in [(1.0, true), (1.25, false), (1.5, false)] {
        for wait in [None, Some("Line Drop"), Some("Drill")] {
            let mut harness = offered_with(asking_offer(), |driver| {
                driver.screen.selection = vec![STRIKERS];
            });
            harness.set_size(egui::vec2(1280.0, 720.0) / scale);
            harness.run_ok();
            if let Some(name) = wait {
                // By the keyboard, which scrolls to the card.
                press_until(&mut harness, Key::Tab, "Line Drop");
                press_until(&mut harness, Key::ArrowRight, name);
                key(&mut harness, Modifiers::NONE, Key::Enter);
            }
            let panel = panel_rect(&harness);
            let field = harness.state().out.arena_view;
            assert!(
                field.y + field.height - panel.bottom() >= 90.0,
                "{scale} {wait:?}"
            );
            let info = harness.query_by_label("Attacks/s").map(|node| node.rect());
            if both {
                let info = info.expect("the info box");
                assert!(info.top() > panel.bottom(), "{scale} {wait:?}");
            }
            let asked = match wait {
                None => continue,
                Some("Drill") => "Choose a pack: click one of yours on the field.",
                Some(_) => "Choose a tier 2 kind",
            };
            let texts = painted_texts(&harness);
            let question = texts.iter().find(|text| text.words == asked);
            let question = question.unwrap_or_else(|| panic!("{scale}: {asked}")).rect;
            assert!(
                panel.contains_rect(question),
                "{scale}: {asked} {question:?} {panel:?}"
            );
        }
    }
}

/// "While the panel is open the timer alert shows below it."
#[test]
fn section_20_10_the_timer_alert_stands_below_the_open_panel() {
    let harness = offered_with(plain_offer(), |driver| driver.timer_left_ms = Some(9_000));
    let words = text(&crate::base::pieces::TIMER_ALERT_WORDS);
    let alert = painted_texts(&harness)
        .into_iter()
        .find(|text| text.words == words)
        .expect("the alert");
    assert!(alert.rect.top() > tile(&harness, SKIP).rect().bottom());
}

/// "In a match of more than two players it covers the folded standings, and
/// its tab stands to the right of the standings list."
#[test]
fn section_20_10_in_a_larger_match_the_tab_stands_right_of_the_standings() {
    let mut sample = LargerMatch::free_for_all();
    sample.state.offer = Some(plain_offer());
    let view = sample.view(larger_build(empty_plan()), OnlineView::default());
    let mut harness = crate::base::access::harness::driven_harness(&view, Fixture::default(), show);
    assert!(harness.query_by_label("Standings").is_none());
    click_button(&mut harness, "Reinforcements");
    let list = harness.get_by_label("Standings").rect();
    let tab = harness.get_by_label(FOLDED).rect();
    assert!(tab.left() > list.right(), "{tab:?} {list:?}");
}

/// R11.8: the panel with `offer`, and with `wait` waiting for its choice,
/// passes the checks at every scale.
fn passes_the_checks(offer: Offer, panel: Panel) {
    let plan = sim::RoundPlan::default();
    let mut state = match_state();
    state.offer = Some(offer);
    let view = match_view(&state, &plan, BuildStage::Planning, false);
    let screen = || State {
        offer: panel.clone(),
        round: Some(3),
        ..State::default()
    };
    check_screen(&view, screen, show);
}

#[test]
fn r11_8_the_offer_passes_the_checks() {
    passes_the_checks(plain_offer(), Panel::default());
}

#[test]
fn r11_8_the_folded_offer_passes_the_checks() {
    let mut panel = Panel::default();
    panel.toggle();
    passes_the_checks(plain_offer(), panel);
}

#[test]
fn r11_8_a_card_that_asks_for_a_kind_and_a_tech_passes_the_checks() {
    let panel = Panel::waiting(2, Some(UnitKind::Artillery));
    passes_the_checks(asking_offer(), panel);
}

#[test]
fn r11_8_a_card_that_asks_for_a_kind_passes_the_checks() {
    passes_the_checks(asking_offer(), Panel::waiting(1, None));
}
