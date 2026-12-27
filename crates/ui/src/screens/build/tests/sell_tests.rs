//! Tests of selling a tech and taking back a level from the info box,
//! against SPECS.md R8.25 and section 10.5 ("Bought this round", the
//! controls; A195, Q428) and the readings P56.1 to P56.3. They use the
//! driver of the Build screen's tests, whose draft plan is a real one.

use egui::{Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use session::DraftEdit;
use session::view::BuildStage;
use settings::Action;
use sim::data::Card;
use sim::rules::HeldCard;
use sim::{OwnedTech, PackId, Tech, UnitId, UnitKind};

use super::{
    Driver, FIRST_NEW, RANGERS, STRIKERS, act, card_shown, click_at, edits, hover, key, placed,
    point, selection, started, strikers_xp, tile,
};
use crate::base::access::harness::{focused_label, painted_dots, press, shows};
use crate::base::focus;
use crate::base::theme::{COLOURS, colour};

/// Halcyon's Scouts, bought in round 1.
fn scouts() -> PackId {
    PackId(UnitId::from_parts(sim::Slot(1), 3).0)
}

/// The card's line for a sale that gives `gold` back.
fn sell_line(gold: &str) -> String {
    format!("Bought this round. Right click to refund: +{gold} gold")
}

/// Level up's tooltip line for a level that gives `gold` back.
fn take_back_line(gold: &str) -> String {
    format!("Right click to take the level back: +{gold} gold")
}

fn buy_tech(kind: UnitKind, tech: Tech) -> DraftEdit {
    DraftEdit::BuyTech { kind, tech }
}

fn sell_tech(kind: UnitKind, tech: Tech) -> DraftEdit {
    DraftEdit::RefundTech { kind, tech }
}

/// Selects the pack `pack` alone, as a click on it does.
fn select(harness: &mut egui_kittest::Harness<'_, Driver>, pack: PackId) {
    harness.state_mut().screen.selection = vec![pack];
    harness.run_ok();
    assert_eq!(selection(harness), vec![pack]);
}

/// The colour of the dot the tile or Level up named `name` carries, if it
/// carries one: a small filled circle in its upper right corner. A stat's
/// icon may hold a circle of its own, in the tile's middle.
fn dot_of(harness: &egui_kittest::Harness<'_, Driver>, name: &str) -> Option<egui::Color32> {
    let at = tile(harness, name).rect();
    let corner = egui::Rect::from_min_max(
        egui::pos2(at.right() - 10.0, at.top()),
        egui::pos2(at.right(), at.top() + 10.0),
    );
    let dots: Vec<(egui::Rect, egui::Color32)> = painted_dots(harness)
        .into_iter()
        .filter(|(dot, _)| corner.contains_rect(*dot))
        .collect();
    assert!(dots.len() <= 1, "one dot at most: {dots:?}");
    dots.first().map(|&(_, fill)| fill)
}

/// Whether the tile or Level up named `name` carries the dot.
fn has_dot(harness: &egui_kittest::Harness<'_, Driver>, name: &str) -> bool {
    dot_of(harness, name).is_some()
}

/// A right click on the tile or Level up named `name`.
fn right_click(harness: &mut egui_kittest::Harness<'_, Driver>, name: &str) {
    let at = tile(harness, name).rect().center();
    click_at(harness, at, PointerButton::Secondary, false);
}

/// The pointer rests on the tile named `name`, so its card shows.
fn hover_tile(harness: &mut egui_kittest::Harness<'_, Driver>, name: &str) {
    let at = tile(harness, name).rect().center();
    hover(harness, at);
    assert!(card_shown(harness), "the card of {name}");
}

/// Moves the keyboard focus from the field to the info box's control named
/// `name`: Tab to the box, then along it with the arrow keys.
fn focus_in_box(harness: &mut egui_kittest::Harness<'_, Driver>, name: &str) {
    assert_eq!(focused_label(harness).as_deref(), Some("Field"));
    // Past the Sell button over the field.
    key(harness, Modifiers::NONE, Key::Tab);
    key(harness, Modifiers::NONE, Key::Tab);
    for _ in 0..20 {
        if focused_label(harness).as_deref() == Some(name) {
            break;
        }
        press(harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert_eq!(focused_label(harness).as_deref(), Some(name));
    // The router notes that the keyboard is in use (A155); a screen on its
    // own is told.
    focus::set_keyboard_in_use(&harness.ctx, true);
    harness.run_ok();
}

/// The techs of the driver's draft plan.
fn plan_techs(harness: &egui_kittest::Harness<'_, Driver>) -> Vec<(u8, u8)> {
    harness
        .state()
        .draft
        .plan()
        .techs
        .iter()
        .map(|planned| (planned.kind, planned.tech))
        .collect()
}

/// A195: a tile with a level bought this build phase carries the dot and
/// its card ends with what the sale gives back; a right click sells that
/// level, the dot and the line go, and Undo brings the purchase back. A
/// tech owned from an earlier round has neither, and a right click on its
/// tile does nothing.
#[test]
fn a195_a_right_click_on_a_tile_sells_the_level_bought_this_phase() {
    // Kestrel owns Range for Strikers, so High-Caliber is the kind's second
    // purchase: 400 of the 600 gold.
    let mut harness = started(|driver| {
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    select(&mut harness, STRIKERS);
    // The dot is in the success colour.
    assert_eq!(
        dot_of(&harness, "High-Caliber II"),
        Some(colour(COLOURS.success))
    );
    for other in ["Range II", "Armour I", "Level up · 200"] {
        assert!(!has_dot(&harness, other), "{other}");
    }
    hover_tile(&mut harness, "High-Caliber II");
    assert!(shows(&harness, &sell_line("400")));
    // Section 10.12, "Whose the mouse is": the tile is in the part of the
    // arena view the box covers, where no button drags the camera.
    let cover = harness.state().out.arena_covers[0];
    let at = tile(&harness, "High-Caliber II").rect().center();
    assert!(at.x >= cover.x && at.x <= cover.x + cover.width);
    assert!(at.y >= cover.y && at.y <= cover.y + cover.height);

    // Range is owned from round 1: nothing to sell there.
    hover_tile(&mut harness, "Range II");
    assert!(!shows(&harness, &sell_line("400")));
    right_click(&mut harness, "Range II");
    assert!(edits(&harness).is_empty());
    assert_eq!(plan_techs(&harness).len(), 1);

    right_click(&mut harness, "High-Caliber II");
    assert_eq!(
        edits(&harness),
        vec![sell_tech(UnitKind::Striker, Tech::HighCaliber)]
    );
    assert!(plan_techs(&harness).is_empty());
    // The gold is back: 600.
    assert!(shows(&harness, "600"));
    assert!(!has_dot(&harness, "High-Caliber I"));
    hover_tile(&mut harness, "High-Caliber I");
    assert!(!shows(&harness, &sell_line("400")));
    // With nothing left to sell a right click does nothing.
    right_click(&mut harness, "High-Caliber I");
    assert_eq!(edits(&harness).len(), 1);

    // The sale is one step for Undo.
    act(&mut harness, &[Action::BuildUndo]);
    assert_eq!(plan_techs(&harness).len(), 1);
    assert!(has_dot(&harness, "High-Caliber II"));
}

/// AC109 on the screen: with High-Caliber and then Range bought for a kind
/// that had no techs, either card offers 400 gold, and selling High-Caliber
/// leaves Range in the plan.
#[test]
fn ac109_the_card_names_what_the_sale_gives_back() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].techs.clear();
        driver.match_state.players[0].gold = 1_000;
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
        driver.edit(buy_tech(UnitKind::Striker, Tech::RangeBoost));
    });
    select(&mut harness, STRIKERS);
    // 1,000 - 200 - 400.
    assert!(shows(&harness, "400"));
    hover_tile(&mut harness, "Range II");
    assert!(shows(&harness, &sell_line("400")));
    hover_tile(&mut harness, "High-Caliber II");
    assert!(shows(&harness, &sell_line("400")));
    right_click(&mut harness, "High-Caliber II");
    assert_eq!(
        plan_techs(&harness),
        vec![(UnitKind::Striker as u8, Tech::RangeBoost as u8)]
    );
    // Range is the first purchase now, 200: 800 gold are left, and its
    // sale would give 200.
    assert!(shows(&harness, "800"));
    hover_tile(&mut harness, "Range II");
    assert!(shows(&harness, &sell_line("200")));
}

/// R8.25: of a tech with levels the highest level bought this build phase
/// is sold, and a level owned from an earlier round stays.
#[test]
fn a195_a_right_click_sells_the_highest_level_bought_this_phase() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        // Range II at 400 and Range III at 600, over Range I of round 1.
        driver.edit(buy_tech(UnitKind::Striker, Tech::RangeBoost));
        driver.edit(buy_tech(UnitKind::Striker, Tech::RangeBoost));
    });
    select(&mut harness, STRIKERS);
    // Every level is owned: the tile is whole, and still sells.
    assert!(has_dot(&harness, "Range III"));
    hover_tile(&mut harness, "Range III");
    assert!(shows(&harness, "Owned"));
    assert!(shows(&harness, &sell_line("600")));
    right_click(&mut harness, "Range III");
    assert_eq!(plan_techs(&harness).len(), 1);
    assert!(has_dot(&harness, "Range III"));
    hover_tile(&mut harness, "Range III");
    assert!(shows(&harness, &sell_line("400")));
    right_click(&mut harness, "Range III");
    assert!(plan_techs(&harness).is_empty());
    // Range I, of round 1, is never sold.
    assert!(!has_dot(&harness, "Range II"));
    right_click(&mut harness, "Range II");
    assert_eq!(edits(&harness).len(), 2);
    assert_eq!(harness.state().match_state.players[0].techs.len(), 1);
}

/// P56.2: a tile faded because the gold does not reach its next level
/// still carries the dot and the line, and still sells.
#[test]
fn p56_2_a_faded_tile_can_be_sold_from() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 400;
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    select(&mut harness, STRIKERS);
    assert!(
        tile(&harness, "High-Caliber II")
            .accesskit_node()
            .is_disabled()
    );
    // The dot is not faded with the tile.
    assert_eq!(
        dot_of(&harness, "High-Caliber II"),
        Some(colour(COLOURS.success))
    );
    hover_tile(&mut harness, "High-Caliber II");
    assert!(shows(&harness, &sell_line("400")));
    right_click(&mut harness, "High-Caliber II");
    assert_eq!(
        edits(&harness),
        vec![sell_tech(UnitKind::Striker, Tech::HighCaliber)]
    );
    assert!(harness.query_by_label_contains("Not enough").is_none());
}

/// P56.3: the dot and the sale show on the tile of every own pack of the
/// kind, of this round or an earlier one, and on no other player's pack.
#[test]
fn p56_3_the_dot_shows_on_every_own_pack_of_the_kind_and_on_no_other_players() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        // Halcyon owns Range for the Scouts; Kestrel buys it this phase,
        // and High-Caliber for the Strikers.
        driver.match_state.players[1].techs.push(OwnedTech {
            kind: UnitKind::Scout,
            tech: Tech::RangeBoost,
        });
        driver.place(UnitKind::Striker, 100, 300, false);
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
        driver.edit(buy_tech(UnitKind::Scout, Tech::RangeBoost));
    });
    for own in [STRIKERS, FIRST_NEW] {
        select(&mut harness, own);
        assert!(has_dot(&harness, "High-Caliber II"), "{own:?}");
        hover_tile(&mut harness, "High-Caliber II");
        assert!(shows(&harness, &sell_line("400")), "{own:?}");
    }
    // Another kind's box shows nothing of it.
    select(&mut harness, RANGERS);
    assert!(!has_dot(&harness, "High-Caliber I"));

    // Halcyon's Scouts show Range as Halcyon owns it: no dot, no line, and
    // neither a right click nor `build.refund` on the tile sells Kestrel's.
    select(&mut harness, scouts());
    assert!(!has_dot(&harness, "Range I"));
    hover_tile(&mut harness, "Range I");
    assert!(!shows(&harness, &sell_line("200")));
    focus_in_box(&mut harness, "Range I");
    act(&mut harness, &[Action::BuildRefund]);
    right_click(&mut harness, "Range I");
    assert!(edits(&harness).is_empty());
    assert_eq!(plan_techs(&harness).len(), 2);
}

/// Section 10.5, "Controls" (A195): while a tile has the keyboard focus,
/// `build.refund` sells its last level bought this build phase and not the
/// selected packs; with nothing there to sell it does nothing; with the
/// focus back on the field it sells the selected packs again.
#[test]
fn a195_build_sell_on_a_focused_tile_sells_the_tech_and_not_the_selected_packs() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        driver.place(UnitKind::Striker, 100, 300, false);
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    // A pack of this round, which `build.refund` would sell.
    select(&mut harness, FIRST_NEW);
    focus_in_box(&mut harness, "High-Caliber II");
    // The focused tile shows its card, with the line.
    assert!(card_shown(&harness));
    assert!(shows(&harness, &sell_line("400")));
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(
        edits(&harness),
        vec![sell_tech(UnitKind::Striker, Tech::HighCaliber)]
    );
    assert!(plan_techs(&harness).is_empty());
    assert_eq!(harness.state().draft.plan().packs.len(), 1);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);

    // Nothing is left to sell on the tile: the key does nothing, and the
    // selected pack stays.
    assert_eq!(focused_label(&harness).as_deref(), Some("High-Caliber I"));
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(edits(&harness).len(), 1);
    assert_eq!(harness.state().draft.plan().packs.len(), 1);

    // Back on the field, the key is the selected packs' again.
    key(&mut harness, Modifiers::SHIFT, Key::Tab);
    key(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::Refund {
            packs: vec![FIRST_NEW]
        })
    );
    assert!(harness.state().draft.plan().packs.is_empty());
}

/// Section 10.5, "Controls": the toolbar's Sell button always sells the
/// selected packs, whatever was bought for them this build phase.
#[test]
fn a195_the_toolbars_sell_button_sells_the_selected_packs() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        driver.place(UnitKind::Striker, 100, 300, false);
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    select(&mut harness, FIRST_NEW);
    focus_in_box(&mut harness, "High-Caliber II");
    harness.get_by_label("Refund").click();
    harness.run_ok();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Refund {
            packs: vec![FIRST_NEW]
        }]
    );
    // The tech stays (Q151).
    assert_eq!(plan_techs(&harness).len(), 1);
}

/// R20.17 with section 10.5: a refund that would bring a copy there is no
/// room for changes nothing, and the button and the key both say why. The
/// zone is full of Strikers but for one place for a Chaff pack; the Sniper
/// is Bulk Order's third, and without it the Chaff is.
#[test]
fn r20_17_a_refund_with_no_room_for_a_copy_says_so() {
    let mut harness = started(|driver| {
        let player = &mut driver.match_state.players[0];
        // Strikers (70 by 20), ten across with gaps of 30 and 65 down with
        // gaps of 34, which leaves 30 at the zone's right and 24 at its
        // bottom: a Sniper (20 by 20) fits in a gap and a Chaff pack (35 by
        // 72.5) does not, but for the 60 beside the one moved aside.
        let grid = (0..65).flat_map(|row| (0..10).map(move |column| (row, column)));
        player.packs = (0u32..)
            .zip(grid)
            .map(|(n, (row, column))| {
                let aside = if (row, column) == (23, 3) { 30 } else { 0 };
                let centre = point(35 + 100 * column + aside, 10 + 54 * row);
                placed(UnitKind::Striker, 0, 1 + 3 * n, centre, 1)
            })
            .collect();
        player.next_unit_counter = 2_000;
        player.cards = vec![HeldCard {
            card: Card::BulkOrder,
            kind: None,
            tech: None,
            round: 1,
            used: false,
        }];
        player.bulk_count = 2;
        driver.place(UnitKind::Sniper, 85, 10, false);
        let copy = driver.draft.plan().drops[0].pack;
        driver.edit(DraftEdit::Move {
            packs: vec![PackId(copy.first_unit_id.0)],
            delta: point(185, 10) - copy.centre,
        });
        driver.edit(DraftEdit::Buy {
            kind: UnitKind::Chaff,
        });
    });
    let sniper = PackId(harness.state().draft.plan().packs[0].first_unit_id.0);
    select(&mut harness, sniper);
    let words = "No room in the deploy zone";
    assert!(!shows(&harness, words));
    harness.get_by_label("Refund").click();
    harness.run_ok();
    assert!(shows(&harness, words));
    act(&mut harness, &[Action::BuildRefund]);
    assert!(shows(&harness, words));
    assert!(edits(&harness).is_empty());
    assert_eq!(harness.state().draft.plan().packs.len(), 2);
}

/// Q428: for a pack levelled this build phase Level up has the tooltip
/// line that offers the level back for the pack's cost, and a right click
/// takes the last such level back, though Level up is faded (P56.2); Undo
/// restores it. With no level bought this phase there is no line, and a
/// right click does nothing.
#[test]
fn q428_a_right_click_on_level_up_takes_the_level_back() {
    let mut harness = started(|driver| strikers_xp(driver, 1_560));
    select(&mut harness, STRIKERS);
    let level_up = tile(&harness, "Level up · 200").rect().center();
    hover(&mut harness, level_up);
    assert!(!shows(&harness, &take_back_line("200")));
    right_click(&mut harness, "Level up · 200");
    assert!(edits(&harness).is_empty());

    tile(&harness, "Level up · 200").click();
    harness.run_ok();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::BuyLevel { pack: STRIKERS }]
    );
    assert!(shows(&harness, "Lv 2"));
    // It cannot level again, so Level up is faded; the line shows.
    assert!(
        tile(&harness, "Level up · 200")
            .accesskit_node()
            .is_disabled()
    );
    hover(&mut harness, level_up);
    assert!(shows(&harness, &take_back_line("200")));
    // The line stands above the button, clear of the stats under it.
    let line = harness.get_by_label(&take_back_line("200")).rect();
    let button = tile(&harness, "Level up · 200").rect();
    assert!(line.bottom() <= button.top(), "{line:?} above {button:?}");
    right_click(&mut harness, "Level up · 200");
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::TakeBackLevel { pack: STRIKERS })
    );
    assert!(harness.state().draft.plan().levels.is_empty());
    assert!(shows(&harness, "Lv 1"));
    assert!(shows(&harness, "600"));
    assert!(harness.query_by_label_contains("Not enough").is_none());

    act(&mut harness, &[Action::BuildUndo]);
    assert_eq!(harness.state().draft.plan().levels.len(), 1);
    assert!(shows(&harness, "Lv 2"));
}

/// Section 10.5, "Controls" (A195): with Level up focused, `build.refund`
/// takes back the pack's last level bought this build phase, and does
/// nothing once there is none; the line shows to the keyboard focus too.
#[test]
fn q428_build_sell_on_a_focused_level_up_takes_the_level_back() {
    let mut harness = started(|driver| {
        strikers_xp(driver, 1_560);
        driver.edit(DraftEdit::BuyLevel { pack: STRIKERS });
    });
    select(&mut harness, STRIKERS);
    focus_in_box(&mut harness, "Level up · 200");
    assert!(shows(&harness, &take_back_line("200")));
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::TakeBackLevel { pack: STRIKERS }]
    );
    assert!(harness.state().draft.plan().levels.is_empty());
    assert!(!shows(&harness, &take_back_line("200")));
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(edits(&harness).len(), 1);
}

/// P56.1: after Lock in the dot stays, the two lines that offer a sale are
/// not shown, and neither a right click nor `build.refund` changes anything.
#[test]
fn p56_1_locked_in_the_dot_stays_and_nothing_is_sold() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        strikers_xp(driver, 1_560);
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
        driver.edit(DraftEdit::BuyLevel { pack: STRIKERS });
        driver.stage = BuildStage::LockedIn;
        driver.screen.selection = vec![STRIKERS];
    });
    assert!(has_dot(&harness, "High-Caliber II"));
    hover_tile(&mut harness, "High-Caliber II");
    assert!(!shows(&harness, &sell_line("400")));
    right_click(&mut harness, "High-Caliber II");
    let level_up = tile(&harness, "Level up · 200").rect().center();
    hover(&mut harness, level_up);
    assert!(!shows(&harness, &take_back_line("200")));
    right_click(&mut harness, "Level up · 200");
    act(&mut harness, &[Action::BuildRefund]);
    assert!(edits(&harness).is_empty());
    assert_eq!(plan_techs(&harness).len(), 1);
    assert_eq!(harness.state().draft.plan().levels.len(), 1);
}

/// Locked in with the focus on a tile that has a level bought this build
/// phase: `build.refund` changes nothing (P56.1).
#[test]
fn p56_1_build_sell_on_a_tile_changes_nothing_once_locked_in() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    select(&mut harness, STRIKERS);
    focus_in_box(&mut harness, "High-Caliber II");
    harness.state_mut().stage = BuildStage::LockedIn;
    harness.run_ok();
    act(&mut harness, &[Action::BuildRefund]);
    assert!(edits(&harness).is_empty());
    assert_eq!(plan_techs(&harness).len(), 1);
}

/// P56.4: a click on a tile buys and leaves the focus there without its
/// ring, so `build.refund` right after is still the selected packs'.
#[test]
fn p56_4_build_sell_after_a_click_on_a_tile_sells_the_selected_packs() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        driver.place(UnitKind::Striker, 100, 300, false);
    });
    select(&mut harness, FIRST_NEW);
    harness.get_by_label("High-Caliber I").click();
    harness.run_ok();
    assert_eq!(plan_techs(&harness).len(), 1);
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::Refund {
            packs: vec![FIRST_NEW]
        })
    );
    assert_eq!(plan_techs(&harness).len(), 1);
}

/// `build.next_pack` and `build.refund` in one frame, with a tile focused:
/// the sale is not the old box's tile's.
#[test]
fn a195_build_sell_after_a_step_to_another_pack_in_one_frame_sells_no_tech() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 2_000;
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    select(&mut harness, STRIKERS);
    focus_in_box(&mut harness, "High-Caliber II");
    act(&mut harness, &[Action::BuildNextPack, Action::BuildRefund]);
    assert_eq!(plan_techs(&harness).len(), 1);
}

/// P56.2: `build.refund` with the focus on a faded tile sells from it.
#[test]
fn p56_2_build_sell_on_a_focused_faded_tile_sells_from_it() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 400;
        driver.edit(buy_tech(UnitKind::Striker, Tech::HighCaliber));
    });
    select(&mut harness, STRIKERS);
    focus_in_box(&mut harness, "High-Caliber II");
    act(&mut harness, &[Action::BuildRefund]);
    assert!(plan_techs(&harness).is_empty());
}
