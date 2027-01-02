//! Package 61's tests of the tutorial's coach on the Build screen (SPECS.md
//! section 10.17; UI26): the panel, its place in the Tab order, the
//! highlight on what each step names, and how each step of this screen
//! ends. The module is a child of `tests.rs` and uses its driver and
//! helpers; the coach is begun before the screen's frame and finished
//! after it, as the router does.

use super::*;
use crate::base::pieces::coach::{self as the_coach, Coach};
use crate::base::pieces::world_units;
use crate::frame::AppRequest;

/// The screen's driver with a coach around it.
struct Tutored {
    driver: Driver,
    coach: Coach,
    /// What the coach asked of `game`, over every frame.
    requests: Vec<AppRequest>,
}

/// The match ID of `match_view`.
const MATCH: protocol::MatchId = protocol::MatchId([7; 16]);

impl Tutored {
    fn frame(&mut self, ui: &mut egui::Ui) {
        {
            let plan = self.driver.draft.plan().clone();
            let view = match_view(&self.driver.match_state, &plan, self.driver.stage, false);
            let input = UiInput {
                view: &view,
                settings: &self.driver.fixture.settings,
                camera: &self.driver.camera,
                actions: &[],
                events: &[],
                now_ms: self.driver.fixture.now_ms,
                app: &self.driver.fixture.app,
            };
            self.coach.begin(ui.ctx(), &input, Screen::Build, false);
        }
        self.driver.frame(ui);
        let plan = self.driver.draft.plan().clone();
        let view = match_view(&self.driver.match_state, &plan, self.driver.stage, false);
        let input = UiInput {
            view: &view,
            settings: &self.driver.fixture.settings,
            camera: &self.driver.camera,
            actions: &[],
            events: &[],
            now_ms: self.driver.fixture.now_ms,
            app: &self.driver.fixture.app,
        };
        let mut out = std::mem::take(&mut self.driver.out);
        self.coach.finish(ui, &input, &mut out, false);
        self.requests.append(&mut out.requests);
        self.driver.out = out;
    }
}

/// The tutorial's Build screen with the coach at step `step`, from 1,
/// after `setup`. The match is the tests' own at round 3, where every
/// step of this screen shows; Kestrel owns no tech unless `setup` gives
/// one.
fn tutored(step: usize, setup: impl FnOnce(&mut Driver)) -> Harness<'static, Tutored> {
    let mut driver = Driver::new();
    driver.fixture.app.tutorial = true;
    driver.timer_left_ms = None;
    driver.match_state.players[0].techs.clear();
    setup(&mut driver);
    let tutored = Tutored {
        driver,
        coach: Coach::at_step(MATCH, step - 1),
        requests: Vec::new(),
    };
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .with_context_setup(crate::base::theme::apply)
        .build_ui_state(|ui, tutored: &mut Tutored| tutored.frame(ui), tutored);
    harness.run_ok();
    harness
}

/// The number of the step whose panel shows, from 1.
fn step_shown(harness: &Harness<'_, Tutored>) -> Option<usize> {
    (1..=the_coach::STEPS).find(|step| shows(harness, &format!("Tutorial · step {step} of 15")))
}

/// The one rectangle the highlight is on.
fn highlight(harness: &Harness<'_, Tutored>) -> egui::Rect {
    let marks = the_coach::marks(&harness.ctx);
    assert_eq!(marks.len(), 1, "one highlight: {marks:?}");
    marks[0]
}

fn rect_of(harness: &Harness<'_, Tutored>, label: &str) -> egui::Rect {
    harness.get_by_label(label).rect()
}

fn close(a: egui::Rect, b: egui::Rect) -> bool {
    (a.min - b.min).length() < 0.5 && (a.max - b.max).length() < 0.5
}

fn click_label(harness: &mut Harness<'_, Tutored>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_ok();
}

fn pass_ms(harness: &mut Harness<'_, Tutored>, ms: u64) {
    harness.state_mut().driver.fixture.now_ms += ms;
    harness.step();
}

fn selection(harness: &Harness<'_, Tutored>) -> Vec<PackId> {
    harness.state().driver.out.world.selection.clone()
}

/// Where the first pack of this round's plan stands, on the ground.
fn first_pack_at(harness: &Harness<'_, Tutored>) -> (f32, f32) {
    let centre = harness.state().driver.draft.plan().packs[0].centre;
    (world_units(centre.x), world_units(centre.y))
}

/// Where a point of the ground is in the window.
fn on_ground(harness: &Harness<'_, Tutored>, (x, y): (f32, f32)) -> egui::Pos2 {
    let driver = &harness.state().driver;
    let at = camera::world_to_screen(&driver.camera, driver.out.arena_view, WorldPoint { x, y });
    egui::pos2(at.x, at.y)
}

fn click_ground(harness: &mut Harness<'_, Tutored>, x: f32, y: f32) {
    click_ground_with(harness, x, y, PointerButton::Primary);
}

fn click_ground_with(harness: &mut Harness<'_, Tutored>, x: f32, y: f32, button: PointerButton) {
    let at = on_ground(harness, (x, y));
    harness.event(Event::PointerMoved(at));
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run_ok();
}

/// The pointer moves over the ground to (x, y) with no button held.
fn hover_ground(harness: &mut Harness<'_, Tutored>, x: f32, y: f32) {
    let at = on_ground(harness, (x, y));
    harness.event(Event::PointerMoved(at));
    harness.run_ok();
}

/// Presses the left button on the ground at `from` and moves to `to`
/// over several frames, holding it there.
fn hold_drag(harness: &mut Harness<'_, Tutored>, from: (f32, f32), to: (f32, f32)) {
    let (from, to) = (on_ground(harness, from), on_ground(harness, to));
    harness.event(Event::PointerMoved(from));
    harness.event(Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.step();
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        harness.event(Event::PointerMoved(from + (to - from) * t));
        harness.step();
    }
}

/// Lets the left button go over the ground at (x, y).
fn release(harness: &mut Harness<'_, Tutored>, at: (f32, f32)) {
    let at = on_ground(harness, at);
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.run_ok();
}

/// One frame with these actions, then the screen settles.
fn act_on(harness: &mut Harness<'_, Tutored>, actions: &[Action]) {
    harness.state_mut().driver.actions = actions.to_vec();
    harness.step();
    harness.run_ok();
}

fn is_grabbed(harness: &Harness<'_, Tutored>) -> bool {
    harness.state().driver.out.world.drag.is_some()
}

/// Whether the row of a checklist with these words is ticked, by the state
/// a screen reader is told.
fn ticked<S>(harness: &Harness<'_, S>, row: &str) -> bool {
    harness
        .get_by_role_and_label(egui::accesskit::Role::CheckBox, row)
        .accesskit_node()
        .toggled()
        == Some(egui::accesskit::Toggled::True)
}

/// The rows of `rows` that are ticked.
fn ticks<S>(harness: &Harness<'_, S>, rows: &[&'static str]) -> Vec<&'static str> {
    rows.iter()
        .copied()
        .filter(|row| ticked(harness, row))
        .collect()
}

/// Step 4's rows.
const SELECT: &str = "Click a pack: select it";
const DESELECT: &str = "Right click: deselect";
const GRAB: &str = "Click a selected pack: grab it";
const PLACE: &str = "Click again: place it";
const PUT_BACK: &str = "Right click while grabbing: put it back (optional)";
const DRAG_DROP: &str = "Hold and drag a pack: drop it elsewhere (optional)";
const PACK_ROWS: [&str; 6] = [SELECT, DESELECT, GRAB, PLACE, PUT_BACK, DRAG_DROP];

/// Step 5's rows.
const TURN: &str = "While grabbing or dragging a pack, press R or middle click: turn it";
const BOX: &str = "Drag a box around packs: grab them all";

/// The tests' own Chaff pack of this round, where `Driver::place` puts it.
const CHAFF_AT: (f32, f32) = (100.0, 300.0);
/// Free ground of the player's zone.
const FREE_AT: (f32, f32) = (130.0, 1300.0);

fn with_chaff(driver: &mut Driver) {
    driver.place(UnitKind::Chaff, 100, 300, false);
}

fn arena(harness: &Harness<'_, Tutored>) -> egui::Rect {
    let view = harness.state().driver.out.arena_view;
    egui::Rect::from_min_size(
        egui::pos2(view.x, view.y),
        egui::vec2(view.width, view.height),
    )
}

// ---------------------------------------------------------------------------
// The panel.
// ---------------------------------------------------------------------------

/// "A panel 320 points wide in the upper left corner of the arena view, 10
/// points from its edges ... with: "Tutorial · step k of n"; the step's
/// text; "Skip step" and "Leave tutorial"." On step 1 the first button
/// reads "Next". The camera neither zooms nor drags over the panel.
#[test]
fn section_10_17_the_panel_stands_in_the_arena_views_corner() {
    let harness = tutored(1, |_| {});
    assert_eq!(step_shown(&harness), Some(1));
    assert!(shows(
        &harness,
        "Two armies fight on their own. You choose what to field and where it stands. The first to run out of life points loses."
    ));
    assert!(shows(&harness, "Next") && shows(&harness, "Leave tutorial"));
    assert!(!shows(&harness, "Skip step"));

    let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
    let arena = arena(&harness);
    assert_eq!(panel.width(), 320.0);
    assert_eq!(panel.left() - arena.left(), 10.0);
    assert_eq!(panel.top() - arena.top(), 10.0);
    for label in ["Tutorial · step 1 of 15", "Next", "Leave tutorial"] {
        assert!(panel.contains_rect(rect_of(&harness, label)), "{label}");
    }
    let covers = &harness.state().driver.out.arena_covers;
    assert!(
        covers.iter().any(|cover| cover.x == panel.left()
            && cover.y == panel.top()
            && cover.width == panel.width()),
        "{covers:?}"
    );
}

/// Section 20.10 (P71.10): "In the tutorial the coach panel (section 10.17)
/// stands below the panel, and below its tab while it is folded." Every step
/// of a round with an offer is whole in the arena view, and its button works.
#[test]
fn section_20_10_the_coach_stands_below_the_offer() {
    for step in [11, 12, 13, 14, 15] {
        let mut harness = tutored(step, |driver| {
            driver.match_state.offer = Some(super::offer::plain_offer());
        });
        let mut tops = Vec::new();
        for open in [true, false] {
            assert_eq!(shows(&harness, "Skip · +50"), open, "{step}");
            // The offer or its tab is the first thing over the field.
            let cover = harness.state().driver.out.arena_covers[0];
            let offer = egui::Rect::from_min_size(
                egui::pos2(cover.x, cover.y),
                egui::vec2(cover.width, cover.height),
            );
            let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
            assert!(panel.top() >= offer.bottom(), "{step}: {panel:?} {offer:?}");
            assert!(arena(&harness).contains_rect(panel), "{step}: {panel:?}");
            tops.push(panel.top());
            act_on(&mut harness, &[Action::BuildCards]);
        }
        assert!(tops[0] > tops[1], "{step}: {tops:?}");
        // Open again: no card lies over the coach, so its button is pressed.
        let button = if step == 15 { "Next" } else { "Skip step" };
        click_label(&mut harness, button);
        assert_ne!(step_shown(&harness), Some(step));
    }
}

/// Outside the tutorial the screen has no coach and no highlight.
#[test]
fn section_10_17_no_coach_outside_the_tutorial() {
    let harness = tutored(1, |driver| driver.fixture.app.tutorial = false);
    assert_eq!(step_shown(&harness), None);
    assert!(!shows(&harness, "Leave tutorial"));
    assert!(the_coach::marks(&harness.ctx).is_empty());
    assert!(the_coach::panel_rect(&harness.ctx).is_none());
}

/// "The coach panel is one stop in the Tab order, after the field and the
/// info box and before the toolbar": Tab lands on its first button, Right
/// moves to "Leave tutorial", and Tab leaves for the toolbar.
#[test]
fn section_10_17_the_panel_is_one_stop_after_the_field_and_the_info_box() {
    let mut harness = tutored(13, |_| {});
    // Kestrel's Strikers, selected: the info box is a stop too.
    click_ground(&mut harness, 300.0, 600.0);
    let stops: Vec<String> = tab_cycle(&mut harness)
        .expect("a sound Tab cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect();
    let at = |label: &str| {
        stops
            .iter()
            .position(|stop| stop == label)
            .unwrap_or_else(|| panic!("{label} is a stop of {stops:?}"))
    };
    let coach = at("Skip step");
    assert_eq!(stops[coach - 3], "Field", "{stops:?}");
    assert_eq!(stops[coach - 2], "Sell 1 / 1", "{stops:?}");
    assert_eq!(
        stops[coach - 1],
        "Level up · 200",
        "the info box: {stops:?}"
    );
    // Undo and the buttons of a selection have nothing to do: Grid is the
    // toolbar's first stop.
    assert_eq!(stops[coach + 1], "Grid", "the toolbar: {stops:?}");
    assert!(
        !stops.contains(&"Leave tutorial".to_string()),
        "the two buttons are one stop: {stops:?}"
    );

    harness.get_by_label("Skip step").focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Leave tutorial"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused_label(&harness).as_deref(), Some("Skip step"));
    // Enter presses the focused button.
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(step_shown(&harness), Some(14));
}

/// P61.3: the texts stand as the table writes them, at normal size, on as
/// many lines as they need, and the panel is as high as its contents.
#[test]
fn section_10_17_each_text_is_whole_in_the_panel() {
    let mut lines = Vec::new();
    for step in [1, 3, 6, 7, 8, 11, 12, 13, 14, 15] {
        // Nothing is bought, so no step is passed over.
        let harness = tutored(step, |_| {});
        assert_eq!(step_shown(&harness), Some(step));
        let rows = the_coach::text_lines(&harness.ctx).expect("a text");
        lines.push(rows);
        let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
        assert!(arena(&harness).contains_rect(panel), "step {step}");
        assert!(panel.height() > 16.0 * rows as f32, "step {step}");
    }
    assert_eq!(
        lines.iter().max(),
        Some(&4),
        "the longest text's lines at 100%: {lines:?}"
    );
    assert!(
        lines.iter().any(|rows| *rows > 3),
        "three lines do not hold every text: {lines:?}"
    );
}

// ---------------------------------------------------------------------------
// The steps of this screen.
// ---------------------------------------------------------------------------

/// Step 1: the highlight is on the life points in the top bar, and only
/// "Next" ends it.
#[test]
fn section_10_17_step_1_ends_with_next() {
    let mut harness = tutored(1, |_| {});
    let mark = highlight(&harness);
    assert!(
        mark.bottom() <= arena(&harness).top() + 0.5,
        "in the top bar"
    );
    for name in ["Kestrel", "Halcyon"] {
        assert!(mark.intersects(rect_of(&harness, name)), "{name}");
    }
    pass_ms(&mut harness, 60_000);
    assert_eq!(step_shown(&harness), Some(1), "time does not end it");
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(2));
    assert!(shows(&harness, "Skip step"));
}

/// Step 2 on this screen: its five rows with the keys in force, none
/// ticked, and no highlight. What ticks them is tested through the
/// router, which hands on what `game` gave the camera.
#[test]
fn section_10_17_step_2_shows_the_camera_checklist() {
    let harness = tutored(2, |_| {});
    assert_eq!(step_shown(&harness), Some(2));
    assert!(shows(&harness, "Try the camera."));
    let rows = [
        "Move: W A S D",
        "Move: drag with the right button",
        "Zoom: mouse wheel",
        "Turn: Q and E",
        "Whole field: Space",
    ];
    assert!(ticks(&harness, &rows).is_empty());
    assert!(the_coach::marks(&harness.ctx).is_empty());
    // The rows stand under the text and over the buttons, each whole in
    // the panel.
    let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
    let mut last = rect_of(&harness, "Try the camera.").bottom();
    for row in rows {
        let rect = harness
            .get_by_role_and_label(egui::accesskit::Role::CheckBox, row)
            .rect();
        assert!(panel.contains_rect(rect), "{row}");
        assert!(rect.top() >= last, "{row}");
        last = rect.bottom();
    }
    assert!(rect_of(&harness, "Skip step").top() >= last);
}

/// The shop's item of `kind`.
fn buy_in_the_shop(harness: &mut Harness<'_, Tutored>, kind: &str) {
    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, kind)
        .click();
    harness.run_ok();
}

/// Step 3: the text names the packs a round allows; the highlight is on
/// the shop's Chaff and on "Packs k / m"; the step ends when the round's
/// packs are all bought, of whatever kind.
#[test]
fn section_10_17_step_3_ends_when_the_rounds_packs_are_bought() {
    let mut harness = tutored(3, |_| {});
    assert_eq!(step_shown(&harness), Some(3));
    assert!(shows(
        &harness,
        "Buy 3 packs of Chaff. You can deploy 3 packs each round, and a deployment you do not use is lost, so aim to use them all."
    ));
    let marks = the_coach::marks(&harness.ctx);
    assert_eq!(marks.len(), 2, "{marks:?}");
    let chaff = harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Chaff")
        .rect();
    assert!(marks.iter().any(|mark| close(*mark, chaff)), "{marks:?}");
    let count = rect_of(&harness, "0 / 3");
    assert!(
        marks.iter().any(|mark| mark.contains_rect(count)
            && mark.contains_rect(rect_of(&harness, "Packs"))
            && mark.bottom() <= arena(&harness).top() + 0.5),
        "{marks:?}"
    );
    // Chaff, then another kind, then Chaff.
    for (bought, kind) in ["Chaff", "Skirmishers", "Chaff"].into_iter().enumerate() {
        assert_eq!(step_shown(&harness), Some(3), "{bought} bought");
        buy_in_the_shop(&mut harness, kind);
    }
    assert_eq!(harness.state().driver.draft.plan().packs.len(), 3);
    assert_eq!(step_shown(&harness), Some(4), "three packs this round");
}

/// Step 3 also ends when no pack can be bought any more: with 150 gold,
/// one pack of 100 leaves 50, which buys none.
#[test]
fn section_10_17_step_3_ends_when_no_pack_is_affordable() {
    let mut harness = tutored(3, |driver| driver.match_state.players[0].gold = 150);
    assert_eq!(step_shown(&harness), Some(3));
    buy_in_the_shop(&mut harness, "Chaff");
    assert_eq!(harness.state().driver.draft.plan().packs.len(), 1);
    assert_eq!(step_shown(&harness), Some(4));
}

/// Section 10.17, "The selection": the packs a purchase selects are
/// deselected when step 4 first shows, so its rows start from nothing
/// selected; a pack selected after that stays selected.
#[test]
fn section_10_17_the_pack_just_bought_is_deselected() {
    let mut harness = tutored(3, |_| {});
    buy_in_the_shop(&mut harness, "Chaff");
    assert_eq!(selection(&harness).len(), 1, "buying selects");
    buy_in_the_shop(&mut harness, "Chaff");
    buy_in_the_shop(&mut harness, "Chaff");
    assert_eq!(step_shown(&harness), Some(4));
    assert_eq!(harness.state().driver.draft.plan().packs.len(), 3);
    assert!(selection(&harness).is_empty());
    assert!(ticks(&harness, &PACK_ROWS).is_empty());

    let (x, y) = first_pack_at(&harness);
    click_ground(&mut harness, x, y);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    pass_ms(&mut harness, 1_000);
    assert_eq!(selection(&harness), vec![FIRST_NEW], "only as it comes up");
}

/// When step 4 first shows, what is grabbed is put back too.
#[test]
fn section_10_17_a_grab_ends_when_step_4_comes_up() {
    let mut harness = tutored(3, with_chaff);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    assert!(is_grabbed(&harness));
    assert_eq!(step_shown(&harness), Some(3));
    click_label(&mut harness, "Skip step");
    assert_eq!(step_shown(&harness), Some(4));
    assert!(!is_grabbed(&harness));
    assert!(selection(&harness).is_empty());
    assert!(edits_of(&harness).is_empty(), "put back, not placed");
}

/// The draft edits the screen sent.
fn edits_of(harness: &Harness<'_, Tutored>) -> Vec<DraftEdit> {
    harness
        .state()
        .driver
        .commands
        .iter()
        .filter_map(|command| match command {
            Command::Draft(edit) => Some(edit.clone()),
            _ => None,
        })
        .collect()
}

/// Step 4, "Handle your packs.": the highlight is on the player's zone;
/// each of the four rows that hold it is ticked by its own deed, a tick
/// stays, and "Next" is offered with the fourth, the optional rows unticked.
#[test]
fn section_10_17_step_4_ends_when_a_pack_was_handled() {
    let mut harness = tutored(4, with_chaff);
    assert_eq!(step_shown(&harness), Some(4));
    assert!(shows(&harness, "Handle your packs."));
    let zone = highlight(&harness);
    assert!(arena(&harness).contains_rect(zone));
    assert!(zone.width() > 100.0 && zone.height() > 100.0, "{zone:?}");
    assert!(ticks(&harness, &PACK_ROWS).is_empty());

    // A click on a pack selects it.
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT]);
    // A right click deselects.
    click_ground_with(&mut harness, 200.0, 1200.0, PointerButton::Secondary);
    assert!(selection(&harness).is_empty());
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, DESELECT]);
    // A click on a selected pack grabs it.
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, DESELECT]);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    assert!(is_grabbed(&harness));
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, DESELECT, GRAB]);
    pass_ms(&mut harness, 60_000);
    assert_eq!(step_shown(&harness), Some(4), "time does not end it");
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, DESELECT, GRAB]);
    assert!(!shows(&harness, "Next"));
    // The next click places it: the fourth row. The step offers "Next"
    // and stays, so an optional row can still be done.
    hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    click_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    assert!(!is_grabbed(&harness));
    assert_eq!(edits_of(&harness).len(), 1, "one move");
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, DESELECT, GRAB, PLACE]);
    pass_ms(&mut harness, 60_000);
    assert_eq!(step_shown(&harness), Some(4), "it waits for Next");
    assert!(!shows(&harness, "Skip step"));
    click_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    assert!(is_grabbed(&harness));
    click_ground_with(&mut harness, FREE_AT.0, FREE_AT.1, PointerButton::Secondary);
    assert_eq!(
        ticks(&harness, &PACK_ROWS),
        [SELECT, DESELECT, GRAB, PLACE, PUT_BACK]
    );
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(5));
}

/// Step 4's rows are earned in any order: a drag first, which selects the
/// pack without a click, then grab and place, the right click, and the
/// click that selects last.
#[test]
fn section_10_17_step_4_in_another_order() {
    let mut harness = tutored(4, with_chaff);
    hold_drag(
        &mut harness,
        CHAFF_AT,
        (CHAFF_AT.0 + 40.0, CHAFF_AT.1 + 200.0),
    );
    release(&mut harness, (CHAFF_AT.0 + 40.0, CHAFF_AT.1 + 200.0));
    assert_eq!(selection(&harness), vec![FIRST_NEW], "a drag selects");
    assert_eq!(ticks(&harness, &PACK_ROWS), [DRAG_DROP]);
    let (x, y) = first_pack_at(&harness);
    click_ground(&mut harness, x, y);
    assert!(is_grabbed(&harness));
    hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    click_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    assert_eq!(ticks(&harness, &PACK_ROWS), [GRAB, PLACE, DRAG_DROP]);
    click_ground_with(&mut harness, 200.0, 1200.0, PointerButton::Secondary);
    assert_eq!(
        ticks(&harness, &PACK_ROWS),
        [DESELECT, GRAB, PLACE, DRAG_DROP]
    );
    assert_eq!(step_shown(&harness), Some(4));
    let (x, y) = first_pack_at(&harness);
    click_ground(&mut harness, x, y);
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(5));
}

/// A double click on a pack that is not selected selects it and grabs it,
/// and ticks both rows.
#[test]
fn section_10_17_a_double_click_ticks_select_and_grab() {
    let mut harness = tutored(4, with_chaff);
    let at = on_ground(&harness, CHAFF_AT);
    harness.event(Event::PointerMoved(at));
    for _ in 0..2 {
        for pressed in [true, false] {
            harness.event(Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        harness.step();
    }
    harness.run_ok();
    assert!(is_grabbed(&harness));
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, GRAB]);
}

/// Step 4's optional rows: a right click while grabbing puts the pack
/// back, and so does Escape; a drag that is dropped where the move is
/// refused is no drop. They are ticked, and do not hold the step: the
/// other test ends it without them.
#[test]
fn section_10_17_step_4_optional_rows() {
    for by_escape in [false, true] {
        let mut harness = tutored(4, with_chaff);
        click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
        click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
        hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
        assert!(is_grabbed(&harness));
        if by_escape {
            harness.key_press(Key::Escape);
            harness.run_ok();
        } else {
            click_ground_with(&mut harness, FREE_AT.0, FREE_AT.1, PointerButton::Secondary);
        }
        assert!(!is_grabbed(&harness), "escape: {by_escape}");
        assert!(edits_of(&harness).is_empty());
        assert_eq!(selection(&harness), vec![FIRST_NEW]);
        assert_eq!(
            ticks(&harness, &PACK_ROWS),
            [SELECT, GRAB, PUT_BACK],
            "escape: {by_escape}"
        );
        assert_eq!(step_shown(&harness), Some(4));
    }

    // Dropped on Kestrel's Strikers: refused, so nothing was dropped.
    let mut harness = tutored(4, with_chaff);
    hold_drag(&mut harness, CHAFF_AT, (300.0, 600.0));
    release(&mut harness, (300.0, 600.0));
    assert!(edits_of(&harness).is_empty());
    assert!(ticks(&harness, &PACK_ROWS).is_empty());
}

/// Step 4 reached with no pack of this round: it shows and waits. A pack
/// of an earlier round can be selected and deselected but not grabbed;
/// the player can still buy, and then finish the step.
#[test]
fn section_10_17_step_4_without_a_pack_of_this_round_waits() {
    let mut harness = tutored(4, |_| {});
    assert_eq!(step_shown(&harness), Some(4));
    click_ground(&mut harness, 300.0, 600.0);
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert!(!is_grabbed(&harness), "an earlier round's pack");
    click_ground_with(&mut harness, 300.0, 600.0, PointerButton::Secondary);
    assert_eq!(ticks(&harness, &PACK_ROWS), [SELECT, DESELECT]);
    pass_ms(&mut harness, 60_000);
    assert_eq!(step_shown(&harness), Some(4));

    buy_in_the_shop(&mut harness, "Chaff");
    assert_eq!(step_shown(&harness), Some(4));
    // The pack bought is selected: a click grabs it, the next places it.
    let (x, y) = first_pack_at(&harness);
    click_ground(&mut harness, x, y);
    assert!(is_grabbed(&harness));
    hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    click_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(5));
}

/// Step 5, "Handle several, and turn them.": the row of turning is ticked
/// by `build.rotate` while a pack is grabbed, and not while it is only
/// selected; the box that grabs ticks the other, and "Next" ends the step.
#[test]
fn section_10_17_step_5_ends_after_a_turn_and_a_box() {
    let mut harness = tutored(5, |driver| {
        driver.place(UnitKind::Chaff, 100, 300, false);
        driver.place(UnitKind::Chaff, 100, 700, false);
    });
    assert_eq!(step_shown(&harness), Some(5));
    assert!(shows(&harness, "Handle several, and turn them."));
    assert!(arena(&harness).contains_rect(highlight(&harness)));
    assert!(ticks(&harness, &[TURN, BOX]).is_empty());

    // Turned while selected: no tick.
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    act_on(&mut harness, &[Action::BuildRotate]);
    assert_eq!(edits_of(&harness).len(), 1, "it was turned");
    assert!(ticks(&harness, &[TURN, BOX]).is_empty());
    // Turned while grabbed.
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    assert!(is_grabbed(&harness));
    act_on(&mut harness, &[Action::BuildRotate]);
    assert_eq!(ticks(&harness, &[TURN, BOX]), [TURN]);
    click_ground_with(&mut harness, FREE_AT.0, FREE_AT.1, PointerButton::Secondary);
    assert!(!is_grabbed(&harness));

    // A box over empty ground grabs nothing: no tick.
    hold_drag(&mut harness, (30.0, 1150.0), (200.0, 1250.0));
    release(&mut harness, (200.0, 1250.0));
    assert!(!is_grabbed(&harness));
    assert_eq!(ticks(&harness, &[TURN, BOX]), [TURN]);
    assert_eq!(step_shown(&harness), Some(5));
    // A box around both packs grabs them.
    hold_drag(&mut harness, (30.0, 250.0), (250.0, 800.0));
    release(&mut harness, (250.0, 800.0));
    assert!(is_grabbed(&harness));
    assert_eq!(selection(&harness).len(), 2);
    assert_eq!(step_shown(&harness), Some(5));
    // "Next" while the packs are still grabbed: step 6 comes up with them
    // put back and nothing selected (section 10.17, "The selection"), and
    // does not end by itself.
    let edits = edits_of(&harness).len();
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(6));
    assert!(!is_grabbed(&harness));
    assert!(selection(&harness).is_empty());
    assert_eq!(edits_of(&harness).len(), edits, "put back, not placed");
    pass_ms(&mut harness, 10_000);
    assert_eq!(step_shown(&harness), Some(6));
}

/// Step 5's row of turning is ticked by a middle click while a pack is
/// grabbed, by a middle click while it is dragged, and by the key while
/// it is dragged; a box around one pack is enough for the other row.
#[test]
fn section_10_17_step_5_rows_by_each_way() {
    let middle_click = |harness: &mut Harness<'_, Tutored>, at: (f32, f32)| {
        let at = on_ground(harness, at);
        for pressed in [true, false] {
            harness.event(Event::PointerButton {
                pos: at,
                button: PointerButton::Middle,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        harness.step();
        harness.step();
    };
    // Grabbed, a middle click.
    let mut harness = tutored(5, with_chaff);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    middle_click(&mut harness, FREE_AT);
    assert_eq!(ticks(&harness, &[TURN, BOX]), [TURN]);

    // Dragged with the button held, a middle click.
    let mut harness = tutored(5, with_chaff);
    hold_drag(&mut harness, CHAFF_AT, FREE_AT);
    middle_click(&mut harness, FREE_AT);
    assert_eq!(ticks(&harness, &[TURN, BOX]), [TURN]);

    // Dragged with the button held, the key.
    let mut harness = tutored(5, with_chaff);
    hold_drag(&mut harness, CHAFF_AT, FREE_AT);
    harness.state_mut().driver.actions = vec![Action::BuildRotate];
    harness.step();
    harness.step();
    assert_eq!(ticks(&harness, &[TURN, BOX]), [TURN]);
    release(&mut harness, FREE_AT);

    // A box around the one pack.
    hold_drag(&mut harness, (30.0, 1200.0), (250.0, 1400.0));
    release(&mut harness, (250.0, 1400.0));
    assert!(is_grabbed(&harness));
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(6));
}

/// Step 5 with the three packs of Chaff as the shop drops them, side by
/// side: boxed, they turn together as one block (R8.25, A230), which ticks
/// both rows.
#[test]
fn section_10_17_step_5_turns_three_chaff_as_bought() {
    let mut harness = tutored(5, |_| {});
    for _ in 0..3 {
        buy_in_the_shop(&mut harness, "Chaff");
    }
    click_ground_with(&mut harness, 200.0, 1200.0, PointerButton::Secondary);
    hold_drag(&mut harness, (5.0, 100.0), (820.0, 2070.0));
    release(&mut harness, (820.0, 2070.0));
    assert!(is_grabbed(&harness));
    let before: Vec<bool> = turned(&harness);
    act_on(&mut harness, &[Action::BuildRotate]);
    let after: Vec<bool> = turned(&harness);
    assert_eq!(after.len(), 3);
    assert!(before.iter().zip(&after).all(|(a, b)| a != b));
    assert!(is_grabbed(&harness), "they stay grabbed");
    assert_eq!(ticks(&harness, &[TURN, BOX]), [TURN, BOX]);
}

/// Whether each pack of the plan is rotated.
fn turned(harness: &Harness<'_, Tutored>) -> Vec<bool> {
    let plan = harness.state().driver.draft.plan();
    plan.packs.iter().map(|pack| pack.rotated).collect()
}

/// Section 10.5, "Grabbing": a pack turned while it is grabbed stays
/// centred on the cursor, also when the zone's edge moves it in the plan.
#[test]
fn section_10_5_a_turn_at_the_zones_edge_keeps_the_pack_on_the_cursor() {
    let mut harness = tutored(5, |driver| driver.place(UnitKind::Chaff, 100, 18, false));
    let centre = |harness: &Harness<'_, Tutored>| {
        let driver = &harness.state().driver;
        let delta = driver.out.world.drag.as_ref().expect("grabbed").delta;
        driver.draft.plan().packs[0].centre + delta
    };
    click_ground(&mut harness, 100.0, 18.0);
    click_ground(&mut harness, 100.0, 18.0);
    hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    let before = centre(&harness);
    act_on(&mut harness, &[Action::BuildRotate]);
    assert_ne!(
        harness.state().driver.draft.plan().packs[0].centre.y,
        sim::Fx::from_int(18),
        "moved into the zone"
    );
    let apart = centre(&harness) - before;
    let one = sim::Fx::from_int(1);
    assert!(apart.x <= one && -apart.x <= one, "{apart:?}");
    assert!(apart.y <= one && -apart.y <= one, "{apart:?}");
}

/// Two packs that stand too far apart for the depth of the zone do not
/// turn together: the screen says why, and nothing is ticked.
#[test]
fn section_10_5_a_refused_turn_says_why() {
    let mut harness = tutored(5, |driver| {
        driver.place(UnitKind::Chaff, 100, 100, false);
        driver.place(UnitKind::Chaff, 100, 1400, false);
    });
    hold_drag(&mut harness, (5.0, 20.0), (200.0, 1490.0));
    release(&mut harness, (200.0, 1490.0));
    assert_eq!(selection(&harness).len(), 2);
    let refusal = "No room to turn where they stand: try open ground, or fewer packs";
    assert!(!shows(&harness, refusal));
    act_on(&mut harness, &[Action::BuildRotate]);
    assert_eq!(turned(&harness), [false, false]);
    assert!(shows(&harness, refusal));
    assert_eq!(ticks(&harness, &[TURN, BOX]), [BOX]);
}

/// Step 5 with no key on `build.rotate`: the row names the middle click
/// alone, which still turns, so it holds the step.
#[test]
fn section_10_17_step_5_without_a_key_names_the_middle_click() {
    let mut harness = tutored(5, |driver| {
        with_chaff(driver);
        let bindings = &mut driver.fixture.settings.controls.bindings;
        bindings.slots[Action::BuildRotate as usize] = [None, None];
    });
    let row = "While grabbing or dragging a pack, middle click: turn it";
    assert!(!ticked(&harness, row));
    hold_drag(&mut harness, (30.0, 250.0), (250.0, 400.0));
    release(&mut harness, (250.0, 400.0));
    assert!(is_grabbed(&harness));
    assert_eq!(step_shown(&harness), Some(5));
    assert!(!shows(&harness, "Next"), "the row holds the step");
    assert!(ticked(&harness, BOX));
}

/// Section 10.17, "The selection": a pack selected during step 5 is
/// deselected when step 6 first shows, so that step waits for the player
/// to select one (P61.15).
#[test]
fn section_10_17_a_pack_selected_in_step_5_is_deselected_for_step_6() {
    let mut harness = tutored(5, with_chaff);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    click_ground(&mut harness, CHAFF_AT.0, CHAFF_AT.1);
    act_on(&mut harness, &[Action::BuildRotate]);
    hover_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    click_ground(&mut harness, FREE_AT.0, FREE_AT.1);
    hold_drag(&mut harness, (30.0, 1200.0), (250.0, 1400.0));
    release(&mut harness, (250.0, 1400.0));
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(6));
    assert!(selection(&harness).is_empty());
    pass_ms(&mut harness, 10_000);
    assert_eq!(step_shown(&harness), Some(6), "nothing is selected");
    let (x, y) = first_pack_at(&harness);
    click_ground(&mut harness, x, y);
    pass_ms(&mut harness, 3_100);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(7));
}

/// Step 6: the highlight is on the info box while it shows, and the step
/// ends once a pack has been selected for 3 seconds.
#[test]
fn section_10_17_step_6_ends_after_three_seconds_of_a_selection() {
    let mut harness = tutored(6, |_| {});
    assert_eq!(step_shown(&harness), Some(6));
    assert!(shows(
        &harness,
        "Select a pack. The box shows its stats; point at one to see what it means."
    ));
    assert!(
        the_coach::marks(&harness.ctx).is_empty(),
        "no pack selected: no info box, no highlight"
    );
    pass_ms(&mut harness, 5_000);
    assert_eq!(step_shown(&harness), Some(6), "nothing is selected");

    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(harness.state().driver.out.world.selection, vec![STRIKERS]);
    let info_box = highlight(&harness);
    assert!(arena(&harness).contains_rect(info_box));
    pass_ms(&mut harness, 1_000);
    pass_ms(&mut harness, 1_900);
    assert_eq!(step_shown(&harness), Some(6), "2.9 seconds");
    pass_ms(&mut harness, 200);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(7));
}

/// Step 6's second ending: the step ends as soon as a stat's card was
/// shown, before the 3 seconds are over.
#[test]
fn section_10_17_step_6_ends_when_a_stat_card_was_shown() {
    let mut harness = tutored(6, |_| {});
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(harness.state().driver.out.world.selection, vec![STRIKERS]);
    pass_ms(&mut harness, 500);
    assert_eq!(step_shown(&harness), Some(6));
    let lines = super::super::info_box::box_stats(UnitKind::Striker, &[], 1);
    let at = harness
        .get_by_role_and_label(egui::accesskit::Role::Image, lines[0].name)
        .rect()
        .center();
    harness.event(egui::Event::PointerMoved(at));
    harness.run_ok();
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(7));
}

/// Step 7, "The range key": the pack selected in step 6 stays selected, so
/// its range circle shows beside the two rows; they are labels, not check
/// boxes, and no stop; only "Next" ends the step.
#[test]
fn section_10_17_step_7_explains_the_range_circles() {
    let mut harness = tutored(6, |_| {});
    click_ground(&mut harness, 300.0, 600.0);
    pass_ms(&mut harness, 3_100);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(7));
    assert_eq!(selection(&harness), vec![STRIKERS]);
    let circles = &harness.state().driver.out.world.ranges;
    assert_eq!(circles.len(), 1);
    assert_eq!(circles[0].0, STRIKERS);
    assert_eq!(circles[0].2, sim::Fx::ZERO, "only white");
    assert!(the_coach::marks(&harness.ctx).is_empty(), "no highlight");
    for words in [
        "A pack you select or point at shows how far its units can hit.",
        "White dashes: maximum range. Units can target anything within their range circle.",
        "Red aura: minimum range. Units must flee from or ignore any enemy within it. Only Sniper and Artillery packs have one.",
    ] {
        assert!(shows(&harness, words), "{words}");
    }
    let boxes = harness.query_all_by_role(egui::accesskit::Role::CheckBox);
    assert_eq!(boxes.count(), 0, "nothing to tick");
    pass_ms(&mut harness, 60_000);
    assert_eq!(step_shown(&harness), Some(7), "only Next ends it");
    assert!(!shows(&harness, "Skip step"));
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(8));
}

/// A player who locks in without pressing "Next" has not passed step 7: it
/// waits for the next build phase.
#[test]
fn section_10_17_step_7_waits_for_next_through_a_lock_in() {
    let mut harness = tutored(7, |_| {});
    click_label(&mut harness, "Lock in");
    assert_eq!(harness.state().driver.stage, BuildStage::LockedIn);
    assert_eq!(harness.state().coach.step(), 6);
}

/// Step 8: the highlight is on Lock in, and the step ends when the plan
/// is locked in; the next step is the battle's, so no panel shows here.
#[test]
fn section_10_17_step_7_ends_at_lock_in() {
    let mut harness = tutored(8, |_| {});
    assert_eq!(step_shown(&harness), Some(8));
    assert!(close(highlight(&harness), rect_of(&harness, "Lock in")));
    click_label(&mut harness, "Lock in");
    assert_eq!(harness.state().driver.stage, BuildStage::LockedIn);
    assert_eq!(step_shown(&harness), None, "step 9 waits for the battle");
    assert_eq!(harness.state().coach.step(), 8);
    assert!(the_coach::marks(&harness.ctx).is_empty());
}

/// Step 11: the highlight is on the opponent's deploy zone, and the step
/// ends when an enemy pack is selected while it shows.
#[test]
fn section_10_17_step_10_ends_when_an_enemy_pack_is_selected() {
    let mut harness = tutored(11, |_| {});
    assert_eq!(step_shown(&harness), Some(11));
    let zone = highlight(&harness);
    assert!(arena(&harness).contains_rect(zone));
    // An own pack does not end it.
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(step_shown(&harness), Some(11));
    // Halcyon's Artillery.
    click_ground(&mut harness, 700.0, 500.0);
    assert_eq!(step_shown(&harness), Some(12));
}

/// An enemy pack still selected when step 11 first shows, as one selected
/// in an earlier round, is deselected and does not end the step.
#[test]
fn section_10_17_step_10_does_not_count_an_earlier_selection() {
    let mut harness = tutored(10, |_| {});
    assert_eq!(step_shown(&harness), None, "step 10 is the Round result's");
    click_ground(&mut harness, 700.0, 500.0);
    assert_eq!(selection(&harness).len(), 1);
    harness.state_mut().coach = Coach::at_step(MATCH, 10);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(11));
    assert!(selection(&harness).is_empty());
}

/// Step 12: the highlight is on the player's own zone; the step ends once
/// one of the player's packs has been selected, its focus line drawn, for
/// 2 seconds. An enemy pack does not count.
#[test]
fn section_10_17_step_11_ends_after_two_seconds_of_an_own_pack() {
    let mut harness = tutored(12, |_| {});
    assert_eq!(step_shown(&harness), Some(12));
    assert!(shows(
        &harness,
        "Select one of your packs. The arrow points at the enemy it will head for when the battle starts."
    ));
    let zone = highlight(&harness);
    assert!(arena(&harness).contains_rect(zone));
    assert!(
        zone.contains(on_ground(&harness, (300.0, 600.0))),
        "{zone:?}"
    );
    // Halcyon's Artillery, for long.
    click_ground(&mut harness, 700.0, 500.0);
    pass_ms(&mut harness, 2_000);
    pass_ms(&mut harness, 2_000);
    assert_eq!(step_shown(&harness), Some(12), "an enemy pack");
    // Kestrel's Strikers.
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    pass_ms(&mut harness, 1_000);
    pass_ms(&mut harness, 900);
    assert_eq!(step_shown(&harness), Some(12), "1.9 seconds");
    pass_ms(&mut harness, 200);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(13));
}

/// Step 12 counts an own pack only while its focus line is drawn: with no
/// enemy pack on the field there is none, and the step waits.
#[test]
fn section_10_17_step_11_needs_a_line() {
    let mut harness = tutored(12, |driver| driver.match_state.players[1].packs.clear());
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    pass_ms(&mut harness, 3_000);
    pass_ms(&mut harness, 3_000);
    assert_eq!(step_shown(&harness), Some(12));
}

/// Step 13: the highlight is on the info box's tiles, and the step ends
/// when the player owns a tech, this phase's included.
#[test]
fn section_10_17_step_12_ends_when_a_tech_is_bought() {
    let mut harness = tutored(13, |_| {});
    assert_eq!(step_shown(&harness), Some(13));
    assert!(
        the_coach::marks(&harness.ctx).is_empty(),
        "no pack selected: no tiles"
    );
    click_ground(&mut harness, 300.0, 600.0);
    let tiles = highlight(&harness);
    let info_box = arena(&harness);
    assert!(info_box.contains_rect(tiles), "{tiles:?}");
    assert!(
        tiles.center().x > info_box.center().x && tiles.center().y > info_box.center().y,
        "in the info box, at the lower right: {tiles:?}"
    );
    assert!(tiles.width() > 30.0 && tiles.height() > 30.0, "{tiles:?}");
    harness.state_mut().driver.edit(DraftEdit::BuyTech {
        kind: UnitKind::Striker,
        tech: Tech::RangeBoost,
    });
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(14));
}

/// Step 14: the highlight is on the first own pack that can level, or on
/// nothing; the step ends when a level is bought, or at Lock in.
#[test]
fn section_10_17_step_13_ends_when_a_level_is_bought_or_at_lock_in() {
    let harness = tutored(14, |_| {});
    assert_eq!(step_shown(&harness), Some(14));
    assert!(
        the_coach::marks(&harness.ctx).is_empty(),
        "no pack can level: no highlight"
    );

    let mut harness = tutored(14, |driver| strikers_xp(driver, 1_560));
    let pack = highlight(&harness);
    let driver = &harness.state().driver;
    let centre = camera::world_to_screen(
        &driver.camera,
        driver.out.arena_view,
        WorldPoint { x: 300.0, y: 600.0 },
    );
    assert!(pack.contains(egui::pos2(centre.x, centre.y)), "{pack:?}");
    harness
        .state_mut()
        .driver
        .edit(DraftEdit::BuyLevel { pack: STRIKERS });
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(15));

    let mut harness = tutored(14, |_| {});
    click_label(&mut harness, "Lock in");
    assert_eq!(step_shown(&harness), Some(15));
}

/// Step 15: no highlight; "Next" ends it, the panel is gone, and `game`
/// was told the tutorial is finished when the step was reached.
#[test]
fn section_10_17_step_14_ends_the_tutorial() {
    let mut harness = tutored(15, |_| {});
    assert_eq!(step_shown(&harness), Some(15));
    assert!(shows(&harness, "Next") && !shows(&harness, "Skip step"));
    assert!(the_coach::marks(&harness.ctx).is_empty());
    assert_eq!(harness.state().requests, [AppRequest::TutorialSeen]);
    assert!(the_coach::complete(&harness.ctx));

    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), None);
    assert!(!shows(&harness, "Leave tutorial"));
    assert!(the_coach::panel_rect(&harness.ctx).is_none());
    assert!(the_coach::complete(&harness.ctx));
    assert_eq!(
        harness.state().requests,
        [AppRequest::TutorialSeen],
        "told once"
    );
}

// ---------------------------------------------------------------------------
// Skipping and passing over.
// ---------------------------------------------------------------------------

/// "A step ends ... by "Skip step"": each press moves one step on,
/// whatever the step waits for, a checklist with no row ticked included.
#[test]
fn section_10_17_skip_step_ends_any_step() {
    let mut harness = tutored(2, |_| {});
    for step in 2..=6 {
        assert_eq!(step_shown(&harness), Some(step));
        assert!(!the_coach::complete(&harness.ctx));
        click_label(&mut harness, "Skip step");
    }
    assert_eq!(step_shown(&harness), Some(7));
    assert_eq!(harness.state().requests, []);
}

/// "A step whose condition is already met when it is reached is passed
/// over": with the round's packs bought, step 3 is; with a tech owned and
/// a level bought, step 12's Skip leads to step 15. The steps with a
/// checklist count only what is done while they show, and are never
/// passed over.
#[test]
fn section_10_17_a_step_already_met_is_passed_over() {
    let three = |driver: &mut Driver| {
        for _ in 0..3 {
            driver.edit(buy(UnitKind::Chaff));
        }
    };
    let mut harness = tutored(2, three);
    assert_eq!(step_shown(&harness), Some(2), "a checklist is not passed");
    click_label(&mut harness, "Skip step");
    assert_eq!(step_shown(&harness), Some(4), "step 3 is passed over");
    click_label(&mut harness, "Skip step");
    assert_eq!(step_shown(&harness), Some(5), "nor is step 4");

    let mut harness = tutored(12, |driver| {
        driver.match_state.players[0].techs.push(OwnedTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        });
        driver.match_state.players[0].packs[0].level = 2;
    });
    click_label(&mut harness, "Skip step");
    assert_eq!(step_shown(&harness), Some(15), "steps 13 and 14 are passed");
}

/// "Nothing else is blocked": a pack can be bought, selected and sold at
/// step 1, whose own ending is only "Next".
#[test]
fn section_10_17_the_coach_blocks_nothing() {
    let mut harness = tutored(1, |_| {});
    click_label(&mut harness, "Strikers");
    assert_eq!(harness.state().driver.draft.plan().packs.len(), 1);
    click_label(&mut harness, "Lock in");
    assert_eq!(harness.state().driver.stage, BuildStage::LockedIn);
    assert_eq!(step_shown(&harness), Some(1));
}

/// The highlight fades between full and half opacity once a second, and
/// stays at full opacity with reduced motion.
#[test]
fn section_10_17_the_highlight_fades_unless_motion_is_reduced() {
    use the_coach::highlight_opacity;
    assert_eq!(highlight_opacity(0, false), 1.0);
    assert!((highlight_opacity(500, false) - 0.5).abs() < 1e-3);
    assert!((highlight_opacity(250, false) - 0.75).abs() < 1e-3);
    assert_eq!(highlight_opacity(1_000, false), 1.0, "once a second");
    for ms in [0, 250, 500, 999] {
        assert_eq!(highlight_opacity(ms, true), 1.0);
    }
}

// ---------------------------------------------------------------------------
// R11.8: the accessibility checks.
// ---------------------------------------------------------------------------

/// The screen's state with the coach's, for the checks' harness.
type Checked = (State, Coach);

/// The screen with the coach around it, as the router draws it.
fn checked_show(context: &mut ScreenContext<'_, '_>, (state, coach): &mut Checked) {
    the_coach::around(context, coach, Screen::Build, |context| {
        show(context, state);
    });
}

/// R11.8: the Build screen with the coach panel passes the checks at every
/// scale: with "Next" and with "Skip step", with the longest text, with
/// each checklist, with the range key, with a pack selected, whose info box
/// lies over the panel where a small window makes them meet, and with "Leave the tutorial?" asked.
#[test]
fn r11_8_the_build_screen_with_the_coach_passes_the_checks() {
    let state = match_state();
    let mut draft = DraftPlan::new(Slot(0));
    draft.apply(&state, &buy(UnitKind::Chaff)).expect("valid");
    let plan = draft.plan().clone();
    let mut view = match_view(&state, &plan, BuildStage::Planning, true);
    set_timer(&mut view, None);
    if let Place::Match(in_match) = &mut view.place {
        in_match.mode = PlayMode::AgainstAi;
    }
    let mut fixture = Fixture::default();
    fixture.app.tutorial = true;
    let checks = crate::base::access::harness::Checks::STANDARD;
    let check = |step: usize, selection: Vec<PackId>, asking: bool| {
        let make = || {
            // A step that has shown before: step 4 deselects as it
            // first shows, and the checks are of the box over the panel.
            let coach = if asking {
                Coach::asking_at(MATCH, step - 1)
            } else {
                Coach::shown_at(MATCH, step - 1)
            };
            let state = State {
                selection: selection.clone(),
                ..State::default()
            };
            (state, coach)
        };
        crate::base::access::harness::check_screen_with(
            &view,
            &fixture,
            checks,
            make,
            checked_show,
        );
    };
    check(1, Vec::new(), false);
    check(2, Vec::new(), false);
    check(3, Vec::new(), false);
    check(4, Vec::new(), false);
    check(4, vec![FIRST_NEW], false);
    check(5, vec![STRIKERS], false);
    check(6, vec![STRIKERS], false);
    check(7, vec![STRIKERS], false);
    check(12, vec![STRIKERS], false);
    check(13, vec![STRIKERS], false);
    check(14, Vec::new(), false);
    check(15, vec![FIRST_NEW], false);
    check(4, vec![STRIKERS], true);
}

/// "The info box is drawn over the coach where a small window makes them
/// meet": in the smallest window at 150% the box of a selected pack lies
/// over the panel's right part, and both of the panel's buttons stay
/// whole beside it, so the panel keeps its stop and its buttons their
/// size (R11.8). The panel is step 4's, with its six rows, the highest.
#[test]
fn section_10_17_the_info_box_leaves_the_panels_buttons_whole() {
    use crate::base::access::harness::{screen_harness, tab_cycle};
    let state = match_state();
    let plan = sim::RoundPlan::default();
    let mut view = match_view(&state, &plan, BuildStage::Planning, false);
    set_timer(&mut view, None);
    let mut fixture = Fixture::default();
    fixture.app.tutorial = true;
    // Another player's pack has the highest box.
    for selected in [STRIKERS, id(1, 1)] {
        let shown = State {
            selection: vec![selected],
            ..State::default()
        };
        let mut harness = screen_harness(
            &view,
            fixture.clone(),
            150,
            scale::SMALLEST_WINDOW,
            // Step 4, the highest panel, shown before, so that the pack
            // stays selected.
            (shown, Coach::shown_at(MATCH, 3)),
            checked_show,
        );
        harness.run_ok();
        let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
        // The whole panel is inside the arena view, its six rows too.
        let arena_view = harness.state().out.arena_view;
        assert!(
            panel.bottom() * scale::zoom(150) <= arena_view.y + arena_view.height,
            "{panel:?} in {arena_view:?}"
        );
        for row in PACK_ROWS {
            let row = harness
                .get_by_role_and_label(egui::accesskit::Role::CheckBox, row)
                .rect();
            assert!(panel.contains_rect(row), "{row:?}");
        }
        let cover = harness.state().out.arena_covers[0];
        let zoom = scale::zoom(150);
        let info_box = egui::Rect::from_min_size(
            egui::pos2(cover.x / zoom, cover.y / zoom),
            egui::vec2(cover.width / zoom, cover.height / zoom),
        );
        assert!(info_box.intersects(panel), "{info_box:?} {panel:?}");
        for label in ["Skip step", "Leave tutorial"] {
            let button = harness.get_by_label(label).rect();
            assert!(!button.intersects(info_box), "{label}: {button:?}");
            assert!(panel.contains_rect(button), "{label}: {button:?}");
            assert!(button.height() >= 31.9, "{label}: {button:?}");
        }
        let stops = tab_cycle(&mut harness).expect("a sound Tab cycle");
        assert!(
            stops.iter().any(|stop| stop.label == "Skip step"),
            "{stops:?}"
        );
    }
}
