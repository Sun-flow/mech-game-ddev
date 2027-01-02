//! Tests of drawing a beacon on the Build screen against SPECS.md section
//! 20.10 ("Moves and beacons"; P71.13), with R20.25. They use the driver of
//! the Build screen's tests, whose draft plan is a real one.

use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use session::DraftEdit;
use settings::Action;
use sim::data::Card;
use sim::rules::HeldCard;
use sim::{PlannedBeacon, UnitKind, Vec2, WallLayoutId};

use super::{
    Driver, act, buy, click_at, edits, hover, key, on_screen, point, selection, started, tile,
};
use crate::base::access::harness::{focused_label, shows};
use crate::frame::BeaconDrawing;

const BEACON: &str = "Beacon";

/// Hints of the three points.
const CIRCLE: &str = "Beacon: click a pack or the ground to set the circle · Esc: stop";
const BEND: &str =
    "Beacon: click to set the bend · Esc: drop the last point · a leg cannot cross a wall";
const END: &str =
    "Beacon: click to set the end · Esc: drop the last point · a leg cannot cross a wall";

/// The local player holds Command Beacon, and has a pack of Strikers bought
/// this round at (400, 2000).
fn with_a_beacon(driver: &mut Driver) {
    driver.match_state.players[0].cards.push(HeldCard {
        card: Card::CommandBeacon,
        kind: None,
        tech: None,
        round: 1,
        used: false,
    });
    driver.place(UnitKind::Striker, 400, 2000, true);
}

fn press(harness: &mut Harness<'_, Driver>, name: &str) {
    let at = tile(harness, name).rect().center();
    click_at(harness, at, PointerButton::Primary, false);
}

fn is_pressed(harness: &Harness<'_, Driver>, name: &str) -> bool {
    let button = tile(harness, name);
    button.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

fn click(harness: &mut Harness<'_, Driver>, x: f32, y: f32) {
    let at = on_screen(harness, x, y);
    click_at(harness, at, PointerButton::Primary, false);
}

/// The beacon being drawn, as the world's drawing gets it.
fn drawing(harness: &Harness<'_, Driver>) -> Option<BeaconDrawing> {
    harness.state().out.world.beacon
}

fn drawn(harness: &Harness<'_, Driver>) -> Option<PlannedBeacon> {
    harness.state().draft.plan().beacon.first().copied()
}

/// Whether two points are within 6 units: a pixel of the test's camera is
/// several units.
fn near(a: Vec2, b: Vec2) -> bool {
    let d = a - b;
    d.x.floor().abs() <= 6 && d.y.floor().abs() <= 6
}

/// "with a beacon, the button "Beacon" in the top bar": only for a player
/// with one to draw.
#[test]
fn section_20_10_the_beacon_button_shows_with_a_beacon_to_draw() {
    let harness = started(|_| {});
    assert!(harness.query_by_label(BEACON).is_none());
    let harness = started(with_a_beacon);
    assert!(!is_pressed(&harness, BEACON));
    assert!(drawing(&harness).is_none());
}

/// "a click sets the circle, a second the bend, a third the end"; the
/// circle "snaps to the centre of a pack of the player's clicked"; with the
/// mouse alone (AC126).
#[test]
fn section_20_10_three_clicks_draw_a_beacon() {
    let mut harness = started(|driver| {
        with_a_beacon(driver);
        driver.screen.selection = vec![super::STRIKERS];
    });
    press(&mut harness, BEACON);
    assert!(is_pressed(&harness, BEACON));
    assert!(selection(&harness).is_empty());
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    assert!(shows(&harness, CIRCLE));

    click(&mut harness, 408.0, 2010.0);
    assert!(shows(&harness, BEND));
    let shown = drawing(&harness).expect("a beacon is drawn");
    assert_eq!(shown.centre, point(400, 2000));
    assert!(shown.bend.is_some() && shown.end.is_none() && shown.valid);

    click(&mut harness, 300.0, 1500.0);
    assert!(shows(&harness, END));
    // The end follows the pointer.
    let at = on_screen(&harness, 700.0, 700.0);
    hover(&mut harness, at);
    let shown = drawing(&harness).expect("a beacon is drawn");
    assert!(shown.end.is_some_and(|end| near(end, point(700, 700))));
    assert!(edits(&harness).is_empty());

    // The frame of the click that sets the end still shows the beacon: the
    // draft shows it from the next frame on.
    let at = on_screen(&harness, 700.0, 700.0);
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.step();
    assert_eq!(edits(&harness).len(), 1);
    assert_eq!(drawing(&harness), Some(shown));
    harness.run_ok();
    assert!(!is_pressed(&harness, BEACON));
    assert!(drawing(&harness).is_none());
    let beacon = drawn(&harness).expect("the draft holds it");
    assert_eq!(beacon.centre, point(400, 2000));
    assert!(near(beacon.bend, point(300, 1500)) && near(beacon.end, point(700, 700)));
    assert_eq!(edits(&harness), vec![DraftEdit::DrawBeacon { beacon }]);
    // Undo takes it back.
    act(&mut harness, &[Action::BuildUndo]);
    harness.run_ok();
    assert!(drawn(&harness).is_none());
}

/// P71.13: "`build.next_pack` and `build.previous_pack` bring it to the
/// centres of the player's own packs, and Enter sets it": with the keyboard
/// alone (AC126).
#[test]
fn section_20_10_a_beacon_is_drawn_with_the_keyboard() {
    let mut harness = started(with_a_beacon);
    tile(&harness, BEACON).focus();
    harness.run_ok();
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(is_pressed(&harness, BEACON));
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    // The press that began it set no point.
    assert!(drawing(&harness).is_some_and(|shown| shown.bend.is_none()));

    act(&mut harness, &[Action::BuildPreviousPack]);
    let shown = drawing(&harness).expect("a beacon is drawn");
    assert_eq!(shown.centre, point(400, 2000));
    assert!(selection(&harness).is_empty());
    key(&mut harness, Modifiers::NONE, Key::Enter);
    for _ in 0..3 {
        key(&mut harness, Modifiers::NONE, Key::ArrowUp);
    }
    key(&mut harness, Modifiers::SHIFT, Key::ArrowRight);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    key(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    let beacon = drawn(&harness).expect("the draft holds it");
    assert_eq!(beacon.centre, point(400, 2000));
    assert_eq!(beacon.bend, point(430, 2001));
    assert_eq!(beacon.end, point(430, 1991));
}

/// P71.13: "Escape and a right click drop the last point, and with none set
/// they stop the drawing".
#[test]
fn section_20_10_escape_and_a_right_click_drop_the_last_point() {
    let mut harness = started(with_a_beacon);
    press(&mut harness, BEACON);
    click(&mut harness, 400.0, 2000.0);
    click(&mut harness, 300.0, 1500.0);
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(shows(&harness, BEND));
    let at = on_screen(&harness, 300.0, 1500.0);
    click_at(&mut harness, at, PointerButton::Secondary, false);
    assert!(shows(&harness, CIRCLE));
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(drawing(&harness).is_none());
    assert!(!harness.state().escape_left, "the press is the drawing's");
}

/// P71.13: "where it cannot be, it is in the warning colour, and a click
/// there sets nothing and says why".
#[test]
fn section_20_10_a_point_that_cannot_be_set_says_why() {
    let mut harness = started(|driver| {
        with_a_beacon(driver);
        driver.match_state.wall_layout = WallLayoutId(1);
    });
    press(&mut harness, BEACON);
    click(&mut harness, 1100.0, 600.0);
    assert!(shows(&harness, "A beacon starts in your deploy zone"));
    assert!(drawing(&harness).is_some_and(|shown| !shown.valid && shown.bend.is_none()));
    click(&mut harness, 400.0, 2000.0);
    let bounds = sim::data::layout(sim::LayoutId::Duel);
    click(
        &mut harness,
        bounds.arena_width.floor() as f32 + 60.0,
        1400.0,
    );
    assert!(shows(&harness, "The path stays inside the arena"));
    // Over the first wall that lies straight on.
    let walls = sim::data::wall_layout(WallLayoutId(1)).expect("it has walls");
    let wall = walls.walls[0].centre;
    click(&mut harness, wall.x.floor() as f32, wall.y.floor() as f32);
    assert!(shows(&harness, "The path cannot cross a wall"));
    assert!(drawing(&harness).is_some_and(|shown| !shown.valid && shown.end.is_none()));
    assert!(edits(&harness).is_empty());
}

/// P71.13: "Only one of the three takes the next click on the field".
#[test]
fn section_20_10_the_beacon_and_the_sell_button_release_each_other() {
    let sell = "Sell 1 / 1";
    let mut harness = started(with_a_beacon);
    press(&mut harness, sell);
    press(&mut harness, BEACON);
    assert!(is_pressed(&harness, BEACON) && !is_pressed(&harness, sell));
    press(&mut harness, sell);
    assert!(!is_pressed(&harness, BEACON) && is_pressed(&harness, sell));
    press(&mut harness, BEACON);
    press(&mut harness, BEACON);
    assert!(!is_pressed(&harness, BEACON));
}

/// "a label at the circle counts the units that follow", with "a button
/// "Remove" beside it while the plan can still be changed".
#[test]
fn section_20_10_the_label_counts_the_units_and_removes_the_beacon() {
    let beacon = PlannedBeacon {
        centre: point(400, 2000),
        bend: point(300, 1500),
        end: point(700, 1400),
    };
    let setup = |driver: &mut Driver| {
        with_a_beacon(driver);
        driver.edit(DraftEdit::DrawBeacon { beacon });
    };
    let mut harness = started(setup);
    // The three units of the Strikers at its centre.
    assert!(shows(&harness, "3 units follow"));
    press(&mut harness, "Remove");
    assert_eq!(edits(&harness), vec![DraftEdit::RemoveBeacon]);
    harness.run_ok();
    assert!(harness.query_by_label("Remove").is_none());
    assert!(!shows(&harness, "3 units follow"));

    let mut harness = started(setup);
    act(&mut harness, &[Action::BuildLockIn]);
    harness.run_ok();
    assert!(shows(&harness, "3 units follow"));
    assert!(harness.query_by_label("Remove").is_none());
    press(&mut harness, BEACON);
    assert!(shows(&harness, "Locked in"));
    assert!(drawing(&harness).is_none());
}

/// A purchase ends the drawing: the new pack becomes the selection.
#[test]
fn section_20_10_a_purchase_ends_the_drawing() {
    let mut harness = started(with_a_beacon);
    press(&mut harness, BEACON);
    super::to_the_shop(&mut harness);
    super::choose(&mut harness, UnitKind::Ranger);
    assert!(edits(&harness).contains(&buy(UnitKind::Ranger)));
    assert!(!is_pressed(&harness, BEACON));
}
