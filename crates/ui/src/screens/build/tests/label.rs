//! Tests of the pack's label on the Build field against SPECS.md section
//! 10.5, "The level line", "The tech line" and "Pack names" (A196; UI22,
//! AC110): no round in the label, one tile per tech above the level line
//! with bars for levels 2 and 3, and the setting "Pack names".

use egui::{Event, Modifiers, PointerButton, Rect, Shape};
use session::DraftEdit;
use session::view::{BuildStage, PhaseView, Place};
use sim::{OwnedTech, Tech, UnitKind};

use super::super::field::{
    TechMark, label_size, level_line_width, place_label, tech_line_width, tech_marks,
};
use super::super::{Build, field_label};
use super::{Driver, STRIKERS, click_at, drag, edits, match_view, on_screen, started};
use crate::base::access::harness::{painted_shapes, painted_texts};
use crate::base::theme::{COLOURS, CONTROL_OUTLINE, colour};

/// The four packs of the tests' match, by their names.
const NAMES: [&str; 4] = ["Strikers", "Rangers", "Artillery", "Scouts"];

/// The arena view of the last frame, in points (the tests run at 100%).
fn field(harness: &egui_kittest::Harness<'_, Driver>) -> Rect {
    let view = harness.state().out.arena_view;
    Rect::from_min_size(
        egui::pos2(view.x, view.y),
        egui::vec2(view.width, view.height),
    )
}

/// The words the last frame painted on the field: the labels, and not the
/// shop's items, which carry the same names, nor the Sell button's.
fn words(harness: &egui_kittest::Harness<'_, Driver>) -> Vec<String> {
    let field = field(harness);
    painted_texts(harness)
        .into_iter()
        .filter(|text| field.contains(text.rect.center()))
        .map(|text| text.words)
        .filter(|words| !["Sell", "1 / 1"].contains(&words.as_str()))
        .collect()
}

/// Where the last frame painted `words` on the field.
fn painted_at(harness: &egui_kittest::Harness<'_, Driver>, words: &str) -> Option<Rect> {
    let field = field(harness);
    painted_texts(harness)
        .into_iter()
        .find(|text| text.words == words && field.contains(text.rect.center()))
        .map(|text| text.rect)
}

/// The tiles of the tech lines the last frame painted: the squares of 14
/// points outlined in the control outline colour, from left to right.
fn tech_tiles(harness: &egui_kittest::Harness<'_, Driver>) -> Vec<Rect> {
    let outline = colour(CONTROL_OUTLINE);
    let mut tiles: Vec<Rect> = painted_shapes(harness)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(rect)
                if rect.stroke.color == outline && rect.rect.size() == egui::vec2(14.0, 14.0) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect();
    tiles.sort_by(|a, b| a.left().total_cmp(&b.left()));
    tiles
}

/// The level bars the last frame painted: the filled rectangles 3 points
/// wide and 1 high, in the text colour.
fn level_bars(harness: &egui_kittest::Harness<'_, Driver>) -> Vec<Rect> {
    let ink = colour(COLOURS.text);
    painted_shapes(harness)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(rect) if rect.fill == ink && rect.rect.size() == egui::vec2(3.0, 1.0) => {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

/// The tech line of the pack of `kind` in the driver's match and draft.
fn marks_of(driver: &Driver, kind: UnitKind) -> Vec<TechMark> {
    let plan = driver.draft.plan().clone();
    let view = match_view(&driver.match_state, &plan, driver.stage, false);
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    let PhaseView::Build(phase) = &in_match.phase else {
        panic!("the build phase");
    };
    let build = Build::new(in_match, phase);
    let pack = build
        .planning
        .packs
        .iter()
        .find(|pack| pack.kind == kind)
        .expect("a pack of the kind");
    tech_marks(&build, pack)
}

fn owned(kind: UnitKind, tech: Tech) -> OwnedTech {
    OwnedTech { kind, tech }
}

fn mark(tech: Tech, level: u8) -> TechMark {
    TechMark { tech, level }
}

/// Section 10.5, "The level line" (A196): "The round a pack was bought is
/// not written in the label." With nothing selected, every pack's label
/// is its name alone at level 1, and the field holds no other text.
#[test]
fn a196_no_label_shows_the_round_a_pack_was_bought() {
    let harness = started(|_| {});
    let painted = words(&harness);
    for name in NAMES {
        assert!(painted.iter().any(|text| text == name), "{name}");
    }
    assert_eq!(painted.len(), NAMES.len(), "{painted:?}");
}

/// Section 10.5, "The level line": from level 6 the line reads "Chaff · Lv
/// 6", or "Lv 6" where the name does not show; below that it has the name
/// or no words at all.
#[test]
fn a196_the_words_of_the_level_line() {
    assert_eq!(field_label(UnitKind::Chaff, 1, true), "Chaff");
    assert_eq!(field_label(UnitKind::Chaff, 6, true), "Chaff · Lv 6");
    assert_eq!(field_label(UnitKind::Chaff, 6, false), "Lv 6");
    assert_eq!(field_label(UnitKind::Chaff, 5, false), "");
    assert_eq!(field_label(UnitKind::Chaff, 1, false), "");
}

/// Section 10.5, "The tech line": "one tile for each tech the pack's owner
/// has for the pack's kind, in the order of section 12.3", for every
/// player's packs; "A kind with no tech owned shows no tech line."
#[test]
fn a196_a_tech_line_has_one_tile_for_each_tech_owned_for_the_kind() {
    let mut driver = Driver::new();
    assert_eq!(
        marks_of(&driver, UnitKind::Striker),
        [mark(Tech::RangeBoost, 1)]
    );
    assert_eq!(
        marks_of(&driver, UnitKind::Artillery),
        [mark(Tech::ArmourBoost, 1)]
    );
    assert_eq!(marks_of(&driver, UnitKind::Ranger), []);
    assert_eq!(marks_of(&driver, UnitKind::Scout), []);
    // Bought in another order than section 12.3's, and for another kind.
    let all = sim::data::techs_for(UnitKind::Striker);
    let (first, last) = (all[0], all[all.len() - 1]);
    assert_ne!(first, last);
    driver.match_state.players[0].techs = vec![
        owned(UnitKind::Striker, last),
        owned(UnitKind::Ranger, sim::data::techs_for(UnitKind::Ranger)[0]),
        owned(UnitKind::Striker, first),
    ];
    assert_eq!(
        marks_of(&driver, UnitKind::Striker),
        [mark(first, 1), mark(last, 1)]
    );
    assert_eq!(marks_of(&driver, UnitKind::Ranger).len(), 1);
    // Another player's tech at level 2, as the match state holds it.
    driver.match_state.players[1].techs = vec![owned(UnitKind::Artillery, Tech::ArmourBoost); 2];
    assert_eq!(
        marks_of(&driver, UnitKind::Artillery),
        [mark(Tech::ArmourBoost, 2)]
    );
}

/// Section 10.5, "The tech line": "For the local player's packs the line
/// counts the techs and levels bought this build phase, as the info box
/// does (Q139); for another player's packs, those they had in the last
/// battle", which the match state holds.
#[test]
fn a196_an_own_tech_line_counts_this_phases_purchases() {
    let mut driver = Driver::new();
    driver.edit(DraftEdit::BuyTech {
        kind: UnitKind::Striker,
        tech: Tech::RangeBoost,
    });
    assert_eq!(
        marks_of(&driver, UnitKind::Striker),
        [mark(Tech::RangeBoost, 2)]
    );
    let other = sim::data::techs_for(UnitKind::Ranger)[0];
    driver.edit(DraftEdit::BuyTech {
        kind: UnitKind::Ranger,
        tech: other,
    });
    assert_eq!(marks_of(&driver, UnitKind::Ranger), [mark(other, 1)]);
    // Nothing of the local player's plan reaches another player's line.
    assert_eq!(
        marks_of(&driver, UnitKind::Artillery),
        [mark(Tech::ArmourBoost, 1)]
    );
}

/// Section 10.5, "The tech line": "A tech owned at level 2 or 3 shows two
/// or three short bars under its tile, each 3 points wide and 1 high, 1
/// point apart ... centred under the tile and 1 point below it; a tech at
/// level 1 ... shows none."
#[test]
fn a196_a_tile_carries_bars_for_levels_2_and_3() {
    assert_eq!(mark(Tech::RangeBoost, 1).bars(), 0);
    assert_eq!(mark(Tech::RangeBoost, 2).bars(), 2);
    assert_eq!(mark(Tech::RangeBoost, 3).bars(), 3);
    let harness = started(|_| {});
    assert!(level_bars(&harness).is_empty());
    for levels in [2, 3] {
        let harness = started(|driver| super::range_levels(driver, levels));
        let tiles = tech_tiles(&harness);
        // The Strikers' Range and the Artillery's Armour.
        assert_eq!(tiles.len(), 2);
        let strikers = on_screen(&harness, 300.0, 600.0);
        let tile = *tiles
            .iter()
            .min_by(|a, b| {
                let distance = |tile: &Rect| tile.center().distance(strikers);
                distance(a).total_cmp(&distance(b))
            })
            .expect("a tile");
        let mut bars = level_bars(&harness);
        bars.sort_by(|a, b| a.left().total_cmp(&b.left()));
        assert_eq!(bars.len(), levels, "level {levels}");
        for pair in bars.windows(2) {
            assert_eq!(pair[1].left() - pair[0].right(), 1.0);
        }
        let (left, right) = (bars[0].left(), bars[levels - 1].right());
        assert!(((left + right) / 2.0 - tile.center().x).abs() < 0.01);
        assert!(bars.iter().all(|bar| bar.top() == tile.bottom() + 1.0));
    }
}

/// Section 10.5, "The tech line": the tiles are 14 points square, 2 points
/// apart, centred over the box, above the level line.
#[test]
fn a196_the_tiles_stand_over_the_level_line() {
    let all = sim::data::techs_for(UnitKind::Striker);
    let harness = started(|driver| {
        driver.match_state.players[0].techs = all
            .iter()
            .take(3)
            .map(|&tech| owned(UnitKind::Striker, tech))
            .collect();
        driver.match_state.players[1].techs.clear();
    });
    let tiles = tech_tiles(&harness);
    assert_eq!(tiles.len(), 3);
    for pair in tiles.windows(2) {
        assert_eq!(pair[1].left() - pair[0].right(), 2.0);
        assert_eq!(pair[1].top(), pair[0].top());
    }
    let name = painted_at(&harness, "Strikers").expect("the Strikers' name");
    let middle = (tiles[0].left() + tiles[2].right()) / 2.0;
    assert!((middle - name.center().x).abs() < 1.5, "{middle} {name:?}");
    assert!(tiles[0].bottom() <= name.top());
    assert!(name.top() - tiles[0].bottom() < 8.0);
    // The box is under both lines.
    let pack = on_screen(&harness, 300.0, 600.0);
    assert!((middle - pack.x).abs() < 0.01);
    assert!(name.bottom() < pack.y);
}

/// Section 10.5: "The two lines are one label ...: its width is that of
/// its wider line, its height both lines' with the 3 points between
/// them", "A pack with neither line has no label", and on the level line
/// "the diamonds and the arrow each stand 4 points after what is before
/// them on the line, and the first thing on a line stands at its start".
#[test]
fn a196_the_size_of_a_label() {
    assert_eq!(level_line_width(false, 0.0, 0, false), 0.0);
    assert_eq!(level_line_width(false, 40.0, 0, false), 40.0);
    // Three diamonds of 6 points, a quarter of one apart: 21 points.
    assert_eq!(level_line_width(false, 0.0, 3, false), 21.0);
    assert_eq!(level_line_width(false, 40.0, 3, false), 40.0 + 4.0 + 21.0);
    assert_eq!(level_line_width(false, 0.0, 0, true), 9.0);
    assert_eq!(level_line_width(false, 0.0, 3, true), 21.0 + 4.0 + 9.0);
    assert_eq!(
        level_line_width(false, 40.0, 3, true),
        40.0 + 4.0 + 21.0 + 4.0 + 9.0
    );
    assert_eq!(tech_line_width(0), 0.0);
    assert_eq!(tech_line_width(1), 14.0);
    assert_eq!(tech_line_width(3), 14.0 * 3.0 + 2.0 * 2.0);
    assert_eq!(label_size(0.0, 12.0, 0), egui::Vec2::ZERO);
    assert_eq!(label_size(40.0, 12.0, 0), egui::vec2(40.0, 12.0));
    assert_eq!(label_size(0.0, 12.0, 2), egui::vec2(30.0, 17.0));
    assert_eq!(label_size(40.0, 12.0, 2), egui::vec2(40.0, 29.0));
    assert_eq!(label_size(20.0, 12.0, 2), egui::vec2(30.0, 29.0));
}

/// Section 10.5 (A157; P57.1): a label goes just above its box "or, where
/// that would cover a label already placed, raised to stand 1 point above
/// the label it covers, at most twice, and a label that still covers one
/// is not drawn". A one-line label beside a two-line one clears it.
#[test]
fn a157_a_label_is_raised_over_the_label_it_covers() {
    let one_line = egui::vec2(60.0, 15.0);
    let two_lines = egui::vec2(60.0, 32.0);
    let anchor = egui::pos2(100.0, 200.0);
    let first = place_label(&[], anchor, two_lines).expect("nothing in its way");
    assert_eq!(first.center_bottom(), anchor);
    assert_eq!(first.size(), two_lines);
    // Beside it, where the two would overlap: raised over it, 1 point clear.
    let beside = egui::pos2(130.0, 200.0);
    let second = place_label(&[first], beside, one_line).expect("raised once");
    assert_eq!(second.center_bottom(), egui::pos2(130.0, first.top() - 1.0));
    // A third is raised over the first and then over the second.
    let third = place_label(&[first, second], beside, one_line).expect("raised twice");
    assert_eq!(third.bottom(), second.top() - 1.0);
    // A fourth would need a third raise, and is not drawn.
    assert_eq!(place_label(&[first, second, third], beside, one_line), None);
    // A label clear of the others stays just above its box.
    let apart = egui::pos2(300.0, 200.0);
    let fifth = place_label(&[first, second, third], apart, one_line).expect("clear");
    assert_eq!(fifth.center_bottom(), apart);
}

/// Section 10.5, "Pack names" (Q430): with the setting off, "the name
/// still shows for a pack while the pointer is on it, while it is
/// selected and while it is dragged or grabbed"; the tech line stays.
#[test]
fn a196_with_pack_names_off_a_name_shows_for_the_hovered_and_the_selected_pack() {
    let mut harness = started(|driver| driver.fixture.settings.interface.pack_names = false);
    // No pack is of level 6, so no level line has words: the packs with
    // no tech have no label at all, the others their tiles alone.
    assert_eq!(words(&harness), [""; 0]);
    assert_eq!(tech_tiles(&harness).len(), 2);

    // The pointer on the Strikers.
    let strikers = on_screen(&harness, 300.0, 600.0);
    harness.event(Event::PointerMoved(strikers));
    harness.run_ok();
    let painted = words(&harness);
    assert!(painted.iter().any(|text| text == "Strikers"));
    assert!(!painted.iter().any(|text| text == "Rangers"));

    // The Rangers selected, the pointer taken off the field's packs.
    let rangers = on_screen(&harness, 300.0, 1000.0);
    click_at(&mut harness, rangers, PointerButton::Primary, false);
    harness.event(Event::PointerMoved(on_screen(&harness, 500.0, 800.0)));
    harness.run_ok();
    assert_eq!(super::selection(&harness), [super::RANGERS]);
    let painted = words(&harness);
    assert!(painted.iter().any(|text| text == "Rangers"));
    assert!(!painted.iter().any(|text| text == "Strikers"));
    assert!(!painted.iter().any(|text| text == "Artillery"));
}

/// Section 10.5, "Pack names" and Q135: with the setting off a pack bought
/// this round shows its name while it is dragged (a dragged pack is also
/// selected), and the label follows the pack.
#[test]
fn a196_with_pack_names_off_a_name_shows_for_the_dragged_pack() {
    let mut harness = started(|driver| {
        driver.fixture.settings.interface.pack_names = false;
        driver.place(UnitKind::Chaff, 300, 300, false);
    });
    assert!(!words(&harness).iter().any(|text| text == "Chaff"));
    let from = on_screen(&harness, 300.0, 300.0);
    let to = on_screen(&harness, 330.0, 300.0);
    harness.event(Event::PointerMoved(from));
    harness.event(Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_ok();
    harness.event(Event::PointerMoved(to));
    harness.run_ok();
    assert!(harness.state().out.world.drag.is_some());
    let dragged = painted_at(&harness, "Chaff").expect("the dragged pack's name");
    assert!(
        (dragged.center().x - to.x).abs() < 1.5,
        "{dragged:?} {to:?}"
    );
}

/// Section 10.5, "The level line" and "Pack names": with the names off, a
/// pack of level 6 still says "Lv 6" and nothing else.
#[test]
fn a196_with_pack_names_off_the_level_still_shows() {
    let harness = started(|driver| {
        driver.fixture.settings.interface.pack_names = false;
        driver.match_state.players[0].packs[0].level = 6;
        assert_eq!(
            driver.match_state.players[0].packs[0].first_unit_id.0,
            STRIKERS.0
        );
    });
    let painted = words(&harness);
    assert_eq!(painted, ["Lv 6"]);
}

/// Section 10.5: "The label shows while planning and after Lock in, for
/// every player's packs".
#[test]
fn a196_the_label_shows_after_lock_in() {
    let harness = started(|driver| driver.stage = BuildStage::LockedIn);
    let painted = words(&harness);
    for name in NAMES {
        assert!(painted.iter().any(|text| text == name), "{name}");
    }
    assert_eq!(tech_tiles(&harness).len(), 2);
}

/// "Packs let go or placed are drawn where they were let go from that very
/// frame on [...] and their labels": in the frame that sends the move, and
/// in the next, which has it in the plan.
#[test]
fn section_10_5_the_label_of_a_pack_let_go_stays_with_it() {
    let mut harness = started(|driver| {
        driver.fixture.settings.interface.pack_names = true;
        driver.place(UnitKind::Chaff, 100, 300, false);
    });
    let from = on_screen(&harness, 100.0, 300.0);
    let to = on_screen(&harness, 130.0, 1300.0);
    let before = painted_at(&harness, "Chaff").expect("the label");
    drag(&mut harness, from, to, Modifiers::NONE);
    harness.run_ok();
    let dragged = painted_at(&harness, "Chaff").expect("the label");
    assert!(before.center().distance(dragged.center()) > 100.0);
    let sent = edits(&harness).len();
    harness.event(Event::PointerButton {
        pos: to,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.step();
    assert_eq!(edits(&harness).len(), sent + 1, "the frame that sends it");
    assert_eq!(painted_at(&harness, "Chaff"), Some(dragged));
    harness.step();
    assert!(harness.state().out.world.drag.is_none());
    assert_eq!(painted_at(&harness, "Chaff"), Some(dragged));
}
