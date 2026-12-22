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
    (1..=the_coach::STEPS).find(|step| shows(harness, &format!("Tutorial · step {step} of 12")))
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
    let at = on_ground(harness, (x, y));
    harness.event(Event::PointerMoved(at));
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run_ok();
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
    for label in ["Tutorial · step 1 of 12", "Next", "Leave tutorial"] {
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
    let mut harness = tutored(10, |_| {});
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
    assert_eq!(stops[coach - 2], "Field", "{stops:?}");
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
    assert_eq!(step_shown(&harness), Some(11));
}

/// P61.3: the texts stand as the table writes them, at normal size, on as
/// many lines as they need, and the panel is as high as its contents.
#[test]
fn section_10_17_each_text_is_whole_in_the_panel() {
    let mut lines = Vec::new();
    for step in [1, 2, 3, 4, 5, 6, 9, 10, 11, 12] {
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

/// Step 2: the highlight is on the Strikers item, and the step ends when
/// this round's plan holds a pack.
#[test]
fn section_10_17_step_2_ends_when_a_pack_is_bought() {
    let mut harness = tutored(2, |_| {});
    assert_eq!(step_shown(&harness), Some(2));
    assert!(close(highlight(&harness), rect_of(&harness, "Strikers")));
    click_label(&mut harness, "Strikers");
    assert_eq!(step_shown(&harness), Some(3));
}

/// Step 3: the text names the key of `build.rotate`, the highlight is on
/// the player's deploy zone, and the step ends when a pack of this round
/// stands elsewhere, or is turned.
#[test]
fn section_10_17_step_3_ends_when_a_pack_is_moved_or_turned() {
    for turn in [false, true] {
        let mut harness = tutored(3, |driver| driver.edit(buy(UnitKind::Chaff)));
        assert_eq!(step_shown(&harness), Some(3));
        assert!(shows(
            &harness,
            "Drag the pack to move it inside your zone, or click it and press R to turn it."
        ));
        let zone = highlight(&harness);
        assert!(arena(&harness).contains_rect(zone));
        assert!(zone.width() > 100.0 && zone.height() > 100.0, "{zone:?}");

        let edit = if turn {
            DraftEdit::Rotate {
                packs: vec![FIRST_NEW],
            }
        } else {
            DraftEdit::Move {
                packs: vec![FIRST_NEW],
                delta: point(20, 0),
            }
        };
        harness.state_mut().driver.edit(edit);
        harness.run_ok();
        assert_eq!(step_shown(&harness), Some(4), "turned: {turn}");
    }
}

/// Step 3 with no key on `build.rotate` (P61.7).
#[test]
fn section_10_17_step_3_without_a_key_names_the_toolbar() {
    let harness = tutored(3, |driver| {
        driver.edit(buy(UnitKind::Chaff));
        let bindings = &mut driver.fixture.settings.controls.bindings;
        bindings.slots[Action::BuildRotate as usize] = [None, None];
    });
    assert!(shows(
        &harness,
        "Drag the pack to move it inside your zone, or click it and press Rotate in the toolbar to turn it."
    ));
}

/// Step 4: the highlight is on the info box while it shows, and the step
/// ends once a pack has been selected for 3 seconds.
#[test]
fn section_10_17_step_4_ends_after_three_seconds_of_a_selection() {
    let mut harness = tutored(4, |_| {});
    assert_eq!(step_shown(&harness), Some(4));
    assert!(
        the_coach::marks(&harness.ctx).is_empty(),
        "no pack selected: no info box, no highlight"
    );
    pass_ms(&mut harness, 5_000);
    assert_eq!(step_shown(&harness), Some(4), "nothing is selected");

    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(harness.state().driver.out.world.selection, vec![STRIKERS]);
    let info_box = highlight(&harness);
    assert!(arena(&harness).contains_rect(info_box));
    pass_ms(&mut harness, 1_000);
    pass_ms(&mut harness, 1_900);
    assert_eq!(step_shown(&harness), Some(4), "2.9 seconds");
    pass_ms(&mut harness, 200);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(5));
}

/// Section 10.17, "The selection": the pack a purchase selects is
/// deselected when step 3 comes up, so a step 3 that is skipped leaves
/// step 4 waiting for a click.
#[test]
fn section_10_17_the_pack_just_bought_is_deselected() {
    let mut harness = tutored(2, |_| {});
    click_label(&mut harness, "Strikers");
    assert_eq!(step_shown(&harness), Some(3));
    assert_eq!(harness.state().driver.draft.plan().packs.len(), 1);
    assert!(selection(&harness).is_empty());

    click_label(&mut harness, "Skip step");
    pass_ms(&mut harness, 5_000);
    pass_ms(&mut harness, 5_000);
    assert_eq!(step_shown(&harness), Some(4), "it waits for a click");
    let (x, y) = first_pack_at(&harness);
    click_ground(&mut harness, x, y);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    pass_ms(&mut harness, 3_100);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(5));
}

/// Section 10.17, "The selection": a pack selected during step 3, as a
/// click or a drag does, stays selected and counts for step 4.
#[test]
fn section_10_17_a_pack_selected_in_step_3_counts_for_step_4() {
    let mut harness = tutored(2, |_| {});
    click_label(&mut harness, "Strikers");
    let from = on_ground(&harness, first_pack_at(&harness));
    let button = |at, pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    harness.event(Event::PointerMoved(from));
    harness.event(button(from, true));
    harness.step();
    let to = from + egui::vec2(60.0, -20.0);
    for at in [from + egui::vec2(30.0, -10.0), to] {
        harness.event(Event::PointerMoved(at));
        harness.step();
    }
    harness.event(button(to, false));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(4), "the drag ended step 3");
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    pass_ms(&mut harness, 3_100);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(5));
}

/// Step 4's second ending: the step ends as soon as a stat's card was
/// shown, before the 3 seconds are over.
#[test]
fn section_10_17_step_4_ends_when_a_stat_card_was_shown() {
    let mut harness = tutored(4, |_| {});
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(harness.state().driver.out.world.selection, vec![STRIKERS]);
    pass_ms(&mut harness, 500);
    assert_eq!(step_shown(&harness), Some(4));
    let lines = super::super::info_box::box_stats(UnitKind::Striker, &[], 1);
    let at = harness
        .get_by_role_and_label(egui::accesskit::Role::Image, lines[0].name)
        .rect()
        .center();
    harness.event(egui::Event::PointerMoved(at));
    harness.run_ok();
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(5));
}

/// Step 5: the highlight is on the gold in the top bar; the step ends
/// when less than 100 gold is left, or when the round's packs are bought.
#[test]
fn section_10_17_step_5_ends_when_the_gold_is_spent() {
    // 600 gold: two Chaff packs leave 400, the third is the round's last.
    let mut harness = tutored(5, |_| {});
    assert_eq!(step_shown(&harness), Some(5));
    let gold = highlight(&harness);
    assert!(
        gold.bottom() <= arena(&harness).top() + 0.5,
        "in the top bar"
    );
    assert!(gold.contains_rect(rect_of(&harness, "Gold")));
    for bought in 1..=3 {
        assert_eq!(step_shown(&harness), Some(5), "{bought} bought");
        harness.state_mut().driver.edit(buy(UnitKind::Chaff));
        harness.run_ok();
    }
    assert_eq!(step_shown(&harness), Some(6), "three packs this round");

    // 150 gold: one pack of 100 leaves 50.
    let mut harness = tutored(5, |driver| driver.match_state.players[0].gold = 150);
    assert_eq!(step_shown(&harness), Some(5));
    harness.state_mut().driver.edit(buy(UnitKind::Chaff));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(6), "less than 100 gold");
}

/// Step 6: the highlight is on Lock in, and the step ends when the plan
/// is locked in; the next step is the battle's, so no panel shows here.
#[test]
fn section_10_17_step_6_ends_at_lock_in() {
    let mut harness = tutored(6, |_| {});
    assert_eq!(step_shown(&harness), Some(6));
    assert!(close(highlight(&harness), rect_of(&harness, "Lock in")));
    click_label(&mut harness, "Lock in");
    assert_eq!(harness.state().driver.stage, BuildStage::LockedIn);
    assert_eq!(step_shown(&harness), None, "step 7 waits for the battle");
    assert_eq!(harness.state().coach.step(), 6);
    assert!(the_coach::marks(&harness.ctx).is_empty());
}

/// Step 9: the highlight is on the opponent's deploy zone, and the step
/// ends when an enemy pack is selected while it shows.
#[test]
fn section_10_17_step_9_ends_when_an_enemy_pack_is_selected() {
    let mut harness = tutored(9, |_| {});
    assert_eq!(step_shown(&harness), Some(9));
    let zone = highlight(&harness);
    assert!(arena(&harness).contains_rect(zone));
    // An own pack does not end it.
    click_ground(&mut harness, 300.0, 600.0);
    assert_eq!(step_shown(&harness), Some(9));
    // Halcyon's Artillery.
    click_ground(&mut harness, 700.0, 500.0);
    assert_eq!(step_shown(&harness), Some(10));
}

/// Step 10: the highlight is on the info box's tiles, and the step ends
/// when the player owns a tech, this phase's included.
#[test]
fn section_10_17_step_10_ends_when_a_tech_is_bought() {
    let mut harness = tutored(10, |_| {});
    assert_eq!(step_shown(&harness), Some(10));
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
    assert_eq!(step_shown(&harness), Some(11));
}

/// Step 11: the highlight is on the first own pack that can level, or on
/// nothing; the step ends when a level is bought, or at Lock in.
#[test]
fn section_10_17_step_11_ends_when_a_level_is_bought_or_at_lock_in() {
    let harness = tutored(11, |_| {});
    assert_eq!(step_shown(&harness), Some(11));
    assert!(
        the_coach::marks(&harness.ctx).is_empty(),
        "no pack can level: no highlight"
    );

    let mut harness = tutored(11, |driver| strikers_xp(driver, 1_560));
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
    assert_eq!(step_shown(&harness), Some(12));

    let mut harness = tutored(11, |_| {});
    click_label(&mut harness, "Lock in");
    assert_eq!(step_shown(&harness), Some(12));
}

/// Step 12: no highlight; "Next" ends it, the panel is gone, and `game`
/// was told the tutorial is finished when the step was reached.
#[test]
fn section_10_17_step_12_ends_the_tutorial() {
    let mut harness = tutored(12, |_| {});
    assert_eq!(step_shown(&harness), Some(12));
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
/// whatever the step waits for.
#[test]
fn section_10_17_skip_step_ends_any_step() {
    let mut harness = tutored(2, |_| {});
    for step in 2..=5 {
        assert_eq!(step_shown(&harness), Some(step));
        assert!(!the_coach::complete(&harness.ctx));
        click_label(&mut harness, "Skip step");
    }
    assert_eq!(step_shown(&harness), Some(6));
    assert_eq!(harness.state().requests, []);
}

/// "A step whose condition is already met when it is reached is passed
/// over": with a pack already in the plan, "Next" on step 1 leads to step
/// 3; with a tech owned and a level bought, step 9's Skip leads to step
/// 12.
#[test]
fn section_10_17_a_step_already_met_is_passed_over() {
    let mut harness = tutored(1, |driver| driver.edit(buy(UnitKind::Chaff)));
    click_label(&mut harness, "Next");
    assert_eq!(step_shown(&harness), Some(3), "step 2 is passed over");

    let mut harness = tutored(9, |driver| {
        driver.match_state.players[0].techs.push(OwnedTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        });
        driver.match_state.players[0].packs[0].level = 2;
    });
    click_label(&mut harness, "Skip step");
    assert_eq!(step_shown(&harness), Some(12), "steps 10 and 11 are passed");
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
/// scale: with "Next" and with "Skip step", with the longest text, with a
/// pack selected, whose info box lies over the panel where a small window
/// makes them meet, and with "Leave the tutorial?" asked.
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
            let coach = if asking {
                Coach::asking_at(MATCH, step - 1)
            } else {
                Coach::at_step(MATCH, step - 1)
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
    check(4, Vec::new(), false);
    check(4, vec![STRIKERS], false);
    check(10, vec![STRIKERS], false);
    check(11, Vec::new(), false);
    check(12, vec![FIRST_NEW], false);
    check(4, vec![STRIKERS], true);
}

/// "The info box is drawn over the coach where a small window makes them
/// meet": in the smallest window at 150% the box of a selected pack lies
/// over the panel's right part, and both of the panel's buttons stay
/// whole beside it, so the panel keeps its stop and its buttons their
/// size (R11.8).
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
            (shown, Coach::at_step(MATCH, 3)),
            checked_show,
        );
        harness.run_ok();
        let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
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
