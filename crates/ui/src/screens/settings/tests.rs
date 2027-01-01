//! Tests of the Settings screen against SPECS.md sections 10.9, 12.10 and
//! 12.11: the pages, staging and Apply (ST4), the questions, the number
//! sliders (A183), the display modes and rebinding.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use session::view::View;
use settings::{Action, DisplayMode, KeyChord, Settings};

use super::rows::{Page, Row, modes, number_text, video_mode_text};
use super::*;
use crate::base::access::harness::{
    Checks, Driven, Fixture, Shown, arrow_walk_down, check_screen, check_screen_with, chord, click,
    drive, focused_label, has_text, menu_view, press, requests, screen_harness, tab_cycle,
};
use crate::base::access::text_table_problems;
use crate::base::context::ScreenRequest;
use crate::base::controls::{SliderRange, Step, slider_track};
use crate::base::scale::SMALLEST_WINDOW;
use crate::base::text::{TextOwner, TextPart};
use crate::frame::{Monitor, VideoMode};

/// A key `game` captured, for the whole test.
fn captured(text: &str) -> &'static KeyChord {
    Box::leak(Box::new(chord(text)))
}

/// The screen with what each of its frames asked of `game` kept.
type Rec = Driven<State>;

fn recording(context: &mut ScreenContext<'_, '_>, rec: &mut Rec) {
    drive(show)(context, rec);
    // ST5: nothing on the settings screen changes the match.
    assert!(
        context.out.commands.is_empty(),
        "a command: {:?}",
        context.out.commands
    );
}

fn on_page(page: Page) -> State {
    State {
        pages: Group::starting_at(Page::ALL.iter().position(|p| *p == page).unwrap_or(0)),
        ..State::default()
    }
}

fn harness<'a>(view: &'a View<'a>, fixture: Fixture, state: State) -> Harness<'a, Shown<Rec>> {
    let mut harness = screen_harness(
        view,
        fixture,
        100,
        SMALLEST_WINDOW,
        Rec {
            state,
            ..Rec::default()
        },
        recording,
    );
    harness.run_ok();
    harness
}

fn staged<'h>(harness: &'h Harness<'_, Shown<Rec>>) -> &'h Settings {
    &harness.state().state.state.staged
}

fn screen_requests(harness: &Harness<'_, Shown<Rec>>) -> Vec<ScreenRequest> {
    harness.state().requests.clone()
}

/// Gives a value control focus and presses a key on it: a choice's box
/// with two arrows, or a number's slider.
fn press_on(harness: &mut Harness<'_, Shown<Rec>>, label: &str, key: Key) {
    let role = match harness.query_by_role_and_label(Role::Slider, label) {
        Some(_) => Role::Slider,
        None => Role::SpinButton,
    };
    harness.get_by_role_and_label(role, label).focus();
    harness.run_ok();
    press(harness, Modifiers::NONE, key);
}

/// The range of a number row.
fn range_of(row: Row) -> SliderRange {
    match row.kind() {
        Kind::Number(range) => range,
        other => panic!("{row:?} is {other:?}"),
    }
}

/// Where the track of the slider named `label` runs on the screen, and the
/// height of its middle, once focus has brought the slider into view.
fn track_of(harness: &mut Harness<'_, Shown<Rec>>, label: &str) -> (egui::Rangef, f32) {
    harness.get_by_role_and_label(Role::Slider, label).focus();
    harness.run_ok();
    let rect = harness.get_by_role_and_label(Role::Slider, label).rect();
    (slider_track(rect), rect.center().y)
}

/// Presses the primary button at `x` on the slider named `label` and lets
/// go there: real pointer events, as an accessibility click has no place.
fn press_track(harness: &mut Harness<'_, Shown<Rec>>, label: &str, x: f32) {
    let (_, y) = track_of(harness, label);
    let at = egui::pos2(x, y);
    harness.drag_at(at);
    harness.run_ok();
    harness.drop_at(at);
    harness.run_ok();
}

/// Presses and lets go at `x` on the slider named `label` within one frame,
/// as a tap on a touchpad sends them.
fn tap_track(harness: &mut Harness<'_, Shown<Rec>>, label: &str, x: f32) {
    let (_, y) = track_of(harness, label);
    let at = egui::pos2(x, y);
    harness.drag_at(at);
    harness.drop_at(at);
    harness.run_ok();
}

fn applied(harness: &Harness<'_, Shown<Rec>>) -> Vec<Settings> {
    requests(harness)
        .into_iter()
        .filter_map(|request| match request {
            AppRequest::ApplySettings(settings) => Some(*settings),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The text table.
// ---------------------------------------------------------------------------

/// The screen's part of the text table is sound, and every action of
/// section 12.10 has a name.
#[test]
fn the_texts_are_sound() {
    let part = TextPart {
        owner: TextOwner::Screen(crate::Screen::Settings),
        entries: TEXT,
    };
    assert_eq!(text_table_problems(&[part]), Vec::<String>::new());
    for action in Action::ALL {
        assert!(TEXT.contains(action_text(action)), "{action:?} has no name");
    }
    assert_eq!(text(action_text(Action::BuildRotate)), "Rotate pack");
}

// ---------------------------------------------------------------------------
// R11.8: the checks, on every page and every question.
// ---------------------------------------------------------------------------

/// R11.8 and section 10.13: every page passes the checks at every scale.
#[test]
fn r11_8_every_page_passes_the_checks() {
    let view = menu_view();
    for page in Page::ALL {
        check_screen(&view, move || on_page(page), show);
    }
}

/// R11.8: each question is a dialog Tab stays inside.
#[test]
fn r11_8_every_question_passes_the_checks() {
    let view = menu_view();
    for question in [
        Question::Discard,
        Question::ResetPage(Page::Display),
        Question::ResetAll,
    ] {
        check_screen(
            &view,
            move || State {
                question: Some(question),
                ..State::default()
            },
            show,
        );
    }
    check_screen(
        &view,
        || State {
            waiting: Some(Waiting {
                action: Action::BuildRotate,
                slot: 0,
                asked_in: u64::MAX,
                refused_fixed_key: false,
            }),
            ..on_page(Page::Controls)
        },
        show,
    );
    check_screen(
        &view,
        || State {
            conflict: Some(Conflict {
                action: Action::BuildRotate,
                slot: 0,
                chord: chord("KeyW"),
                with: Action::CameraPanUp,
            }),
            ..on_page(Page::Controls)
        },
        show,
    );
    let mut fixture = Fixture::default();
    fixture.app.display_confirmation_s = Some(10);
    check_screen_with(&view, &fixture, Checks::STANDARD, State::default, show);
}

/// Section 10.9: with exclusive mode staged the resolution row is shown,
/// and the page still passes the checks; without exclusive mode on the
/// system, the line that says so is shown.
#[test]
fn r11_8_the_display_page_in_every_mode_passes_the_checks() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.settings.display.mode = DisplayMode::Exclusive;
    fixture.app.monitors = Box::leak(Box::new([Monitor {
        name: "Monitor A".to_string(),
        modes: vec![VideoMode {
            width: 1920,
            height: 1080,
            refresh_mhz: 60_000,
        }],
    }]));
    check_screen_with(&view, &fixture, Checks::STANDARD, State::default, show);
    let mut fixture = Fixture::default();
    fixture.app.exclusive_available = false;
    check_screen_with(&view, &fixture, Checks::STANDARD, State::default, show);
}

// ---------------------------------------------------------------------------
// The page list.
// ---------------------------------------------------------------------------

/// Section 10.1: focus starts on the first control, the page list; Up and
/// Down in it choose the page.
#[test]
fn section_10_9_up_and_down_choose_the_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    assert_eq!(focused_label(&harness).as_deref(), Some("Display"));
    assert!(has_text(&harness, "Vertical sync"));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some("Controls"));
    assert!(has_text(&harness, "Pan speed"));
    assert!(!has_text(&harness, "Vertical sync"));
    for _ in 0..3 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Logging"));
    assert!(has_text(&harness, "Diagnostics level"));
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(focused_label(&harness).as_deref(), Some("Network"));
    assert!(has_text(&harness, "Relay address"));
    assert!(has_text(&harness, "Advanced"));
}

/// R11.8 (b) with section 10.1: inside the page list Up and Down reach all
/// five pages and stop at the first and the last.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    assert_eq!(
        arrow_walk_down(&mut harness).expect("a sound group"),
        ["Display", "Controls", "Interface", "Network", "Logging"]
    );
}

/// Section 10.9: each page holds its settings.
#[test]
fn section_10_9_the_pages_hold_their_settings() {
    let page_of = |row| Row::of_page(Page::ALL[0]).any(|r| r == row);
    assert!(page_of(Row::Mode));
    let names = |page: Page| {
        Row::of_page(page)
            .map(|row| text(row_text(row)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(Page::Display),
        [
            "Mode",
            "Monitor",
            "Resolution and refresh rate",
            "Vertical sync",
            "Frame-rate cap",
            "Interface scale"
        ]
    );
    assert_eq!(
        names(Page::Controls),
        [
            "Controls",
            "Pan speed",
            "Zoom speed",
            "Rotation speed",
            "Edge scrolling",
            "Camera easing",
            "Arrow keys move packs"
        ]
    );
    assert_eq!(
        names(Page::Interface),
        [
            "Reduced motion",
            "Team patterns",
            "Health bars",
            "Damage numbers",
            "Pack names",
            "Timer alert"
        ]
    );
    assert_eq!(
        names(Page::Network),
        ["Display name", "Share matches", "Relay address"]
    );
    assert_eq!(
        names(Page::Logging),
        [
            "Game event level",
            "Diagnostics level",
            "Network diagnostics"
        ]
    );
}

// ---------------------------------------------------------------------------
// Staging and Apply (ST4).
// ---------------------------------------------------------------------------

/// "Unchanged: Apply is disabled."
#[test]
fn st4_unchanged_apply_is_disabled() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    assert!(harness.get_by_label("Apply").accesskit_node().is_disabled());
    assert!(!has_text(&harness, "changed"));
    click(&mut harness, "Apply");
    assert!(applied(&harness).is_empty());
}

/// A change is staged: nothing is asked of `game`, the row is marked
/// "changed", Apply is enabled; Apply hands over the staged settings
/// whole, with only that change.
#[test]
fn st4_a_change_is_staged_until_apply() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    press_on(&mut harness, "Vertical sync", Key::ArrowRight);
    assert!(!staged(&harness).display.vsync);
    assert!(requests(&harness).is_empty(), "{:?}", requests(&harness));
    assert!(has_text(&harness, "changed"));
    assert!(!harness.get_by_label("Apply").accesskit_node().is_disabled());

    click(&mut harness, "Apply");
    let mut expected = Settings::default();
    expected.display.vsync = false;
    assert_eq!(applied(&harness), [expected]);
}

/// Apply carries what the screen does not show (the window's size, the log
/// folder) as it is in effect, not as it was when the screen opened.
#[test]
fn st4_apply_keeps_the_window_size_and_the_log_folder_in_effect() {
    let mut effective = Settings::default();
    effective.display.window_width = 1600;
    effective.display.window_height = 900;
    effective.logging.log_dir = "elsewhere".to_string();
    let mut state = State::default();
    state.start(&Settings::default());
    state.staged.interface.damage_numbers = true;
    let applied = state.to_apply(&effective);
    assert_eq!(applied.display.window_width, 1600);
    assert_eq!(applied.display.window_height, 900);
    assert_eq!(applied.logging.log_dir, "elsewhere");
    assert!(applied.interface.damage_numbers);
}

/// A change made from outside while the screen is open (the fullscreen
/// key, a reverted display change) is followed in every row the player did
/// not change, and does not count as a change.
#[test]
fn st4_a_change_from_outside_is_followed() {
    let mut state = State::default();
    state.start(&Settings::default());
    state.staged.display.vsync = false;
    let mut outside = Settings::default();
    outside.display.mode = DisplayMode::Borderless;
    outside.display.vsync = true;
    outside.display.interface_scale = 150;
    state.follow(&outside);
    assert_eq!(state.staged.display.mode, DisplayMode::Borderless);
    assert_eq!(state.staged.display.interface_scale, 150);
    assert!(!state.staged.display.vsync, "the player's own change stays");
    assert!(!Row::Mode.differs(&state.staged, &outside));
    assert!(Row::Vsync.differs(&state.staged, &outside));
}

/// Back with nothing changed returns to where the screen was opened.
#[test]
fn section_10_9_back_unchanged_closes() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    click(&mut harness, "Back");
    assert_eq!(screen_requests(&harness), [ScreenRequest::Close]);
}

/// Escape is Back.
#[test]
fn section_10_9_escape_is_back() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(screen_requests(&harness), [ScreenRequest::Close]);
}

/// "Back asks "Discard changes?", with the buttons Discard and "Keep
/// editing" and focus on "Keep editing"." Discard drops the staging.
#[test]
fn section_10_9_back_with_changes_asks() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    press_on(&mut harness, "Interface scale", Key::ArrowRight);
    assert_eq!(staged(&harness).display.interface_scale, 101);
    click(&mut harness, "Back");
    assert!(has_text(&harness, "Discard changes?"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Keep editing"));
    assert!(screen_requests(&harness).is_empty());

    click(&mut harness, "Keep editing");
    assert!(!has_text(&harness, "Discard changes?"));
    assert_eq!(staged(&harness).display.interface_scale, 101);

    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(has_text(&harness, "Discard changes?"));
    click(&mut harness, "Discard");
    assert_eq!(screen_requests(&harness), [ScreenRequest::Close]);
    assert!(applied(&harness).is_empty());
    // The test keeps drawing the screen, which opens again: from the
    // settings in effect, the discarded change gone.
    assert_eq!(staged(&harness).display.interface_scale, 100);
}

/// "Reset this page" asks, with focus on Cancel, and stages the page's
/// defaults only; it needs Apply too.
#[test]
fn section_10_9_reset_this_page_stages_its_defaults() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.settings.display.vsync = false;
    fixture.settings.interface.damage_numbers = true;
    let mut harness = harness(&view, fixture, State::default());
    click(&mut harness, "Reset this page");
    assert!(has_text(&harness, "Reset this page to its defaults?"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    click(&mut harness, "Cancel");
    assert!(!staged(&harness).display.vsync);

    click(&mut harness, "Reset this page");
    click(&mut harness, "Reset");
    assert!(staged(&harness).display.vsync, "the Display page is reset");
    assert!(
        staged(&harness).interface.damage_numbers,
        "another page is not"
    );
    assert!(applied(&harness).is_empty(), "a reset needs Apply");
    assert!(!harness.get_by_label("Apply").accesskit_node().is_disabled());
}

/// "Reset everything" asks, and stages every default, key bindings
/// included, the display name not.
#[test]
fn section_10_9_reset_everything_keeps_the_display_name() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.settings.network.display_name = "Kestrel".to_string();
    fixture.settings.network.relay = "https://relay.example".to_string();
    fixture.settings.controls.pan_speed = 200;
    fixture.settings.controls.bindings.slots[Action::BuildRotate as usize][0] = Some(chord("KeyF"));
    let mut harness = harness(&view, fixture, State::default());
    click(&mut harness, "Reset everything");
    assert!(has_text(&harness, "Reset every setting to its defaults?"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    click(&mut harness, "Reset");
    let mut expected = Settings::default();
    expected.network.display_name = "Kestrel".to_string();
    assert_eq!(*staged(&harness), expected);
}

// ---------------------------------------------------------------------------
// Values and their steps.
// ---------------------------------------------------------------------------

/// Sections 10.9 and 12.11 (A183): each number setting offers every whole
/// number of its range and has no step of its own; the frame-rate cap alone
/// has "Off" below its lowest number. Before A183 this test pinned Q119's
/// steps of 10 for the rotation speed, the easing and the cap.
#[test]
fn a183_the_number_rows_offer_every_number_of_their_range() {
    let range = |min, max| SliderRange {
        min,
        max,
        off_below: false,
    };
    assert_eq!(range_of(Row::InterfaceScale), range(75, 150));
    assert_eq!(range_of(Row::PanSpeed), range(25, 300));
    assert_eq!(range_of(Row::ZoomSpeed), range(25, 300));
    assert_eq!(range_of(Row::RotationSpeed), range(30, 180));
    assert_eq!(range_of(Row::CameraEasing), range(0, 300));
    assert_eq!(
        range_of(Row::FrameCap),
        SliderRange {
            min: 30,
            max: 360,
            off_below: true
        }
    );
    let numbers = Row::ALL
        .into_iter()
        .filter(|row| matches!(row.kind(), Kind::Number(_)));
    assert_eq!(numbers.count(), 6);

    // A row takes any number of its range, and one outside it goes to the
    // nearest the slider has a place for.
    let mut settings = Settings::default();
    let mut set = |row: Row, value| {
        row.set_number(&mut settings, value);
        row.number(&settings)
    };
    assert_eq!(set(Row::RotationSpeed, 91), 91);
    assert_eq!(set(Row::CameraEasing, 7), 7);
    assert_eq!(set(Row::FrameCap, 144), 144);
    assert_eq!(set(Row::FrameCap, 0), 0);
    assert_eq!(set(Row::FrameCap, 12), 0);
    assert_eq!(set(Row::FrameCap, 999), 360);
    assert_eq!(set(Row::InterfaceScale, 10), 75);
    assert_eq!(set(Row::InterfaceScale, 151), 150);
    assert_eq!(set(Row::PanSpeed, 301), 300);
}

/// "On a slider ... Left and Right change the number by 1 ... and stop at
/// the ends" (A183): every number row on the screen, from its default, from
/// a number that was between Q119's steps of 10, and at both ends.
#[test]
fn a183_left_and_right_change_a_slider_by_one() {
    let view = menu_view();
    let rows = [
        (Row::InterfaceScale, "Interface scale", Page::Display),
        (Row::PanSpeed, "Pan speed", Page::Controls),
        (Row::ZoomSpeed, "Zoom speed", Page::Controls),
        (Row::RotationSpeed, "Rotation speed", Page::Controls),
        (Row::CameraEasing, "Camera easing", Page::Controls),
    ];
    for (row, label, page) in rows {
        let range = range_of(row);
        let start = Settings::default();
        let default = row.number(&start);
        let mut harness = harness(&view, Fixture::default(), on_page(page));
        press_on(&mut harness, label, Key::ArrowRight);
        assert_eq!(row.number(staged(&harness)), default + 1, "{label}");
        assert!(has_text(&harness, "changed"), "{label}");
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
        assert_eq!(row.number(staged(&harness)), default + 3, "{label}");
        press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
        assert_eq!(row.number(staged(&harness)), default + 2, "{label}");
        assert_eq!(
            focused_label(&harness).as_deref(),
            Some(label),
            "the arrows stay with the slider"
        );
        assert!(requests(&harness).is_empty(), "staged until Apply");

        // At the highest number Right stops, and Left comes back by 1.
        // The pointer takes the slider to its ends: the harness sets the
        // interface scale in effect itself.
        let (track, _) = track_of(&mut harness, label);
        press_track(&mut harness, label, track.max);
        assert_eq!(row.number(staged(&harness)), range.max, "{label}");
        press_on(&mut harness, label, Key::ArrowRight);
        assert_eq!(row.number(staged(&harness)), range.max, "{label}");
        press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
        assert_eq!(row.number(staged(&harness)), range.max - 1, "{label}");

        // At the lowest number Left stops, and Right goes up by 1.
        press_track(&mut harness, label, track.min);
        assert_eq!(row.number(staged(&harness)), range.min, "{label}");
        press_on(&mut harness, label, Key::ArrowLeft);
        assert_eq!(row.number(staged(&harness)), range.min, "{label}");
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
        assert_eq!(row.number(staged(&harness)), range.min + 1, "{label}");
    }
}

/// "The frame-rate cap's slider has "Off" as its left end, one place below
/// 30" (A183): Right from Off gives 30, Left from 30 gives Off, Left stops
/// at Off and Right at 360, and between them a step is 1.
#[test]
fn a183_the_frame_rate_cap_has_off_below_thirty() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Display));
    let cap = |harness: &Harness<'_, Shown<Rec>>| staged(harness).display.frame_cap;
    let shown = |harness: &Harness<'_, Shown<Rec>>| {
        harness
            .get_by_role_and_label(Role::Slider, "Frame-rate cap")
            .value()
    };
    assert_eq!(cap(&harness), 0);
    assert_eq!(shown(&harness).as_deref(), Some("Off"));
    press_on(&mut harness, "Frame-rate cap", Key::ArrowLeft);
    assert_eq!(cap(&harness), 0, "Left stops at Off");
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(cap(&harness), 30);
    assert_eq!(shown(&harness).as_deref(), Some("30 fps"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(cap(&harness), 31);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(cap(&harness), 30);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(cap(&harness), 0);
    assert_eq!(shown(&harness).as_deref(), Some("Off"));

    let mut fixture = Fixture::default();
    fixture.settings.display.frame_cap = 144;
    let mut harness = super::tests::harness(&view, fixture, on_page(Page::Display));
    press_on(&mut harness, "Frame-rate cap", Key::ArrowRight);
    assert_eq!(cap(&harness), 145, "before A183 the step went to 150");
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(cap(&harness), 143);

    let mut fixture = Fixture::default();
    fixture.settings.display.frame_cap = 360;
    let mut harness = super::tests::harness(&view, fixture, on_page(Page::Display));
    press_on(&mut harness, "Frame-rate cap", Key::ArrowRight);
    assert_eq!(cap(&harness), 360, "Right stops at 360");
}

/// "Space and Enter do nothing there" (A183): a slider keeps its number
/// and its focus, and nothing is asked of the game.
#[test]
fn a183_space_and_enter_do_nothing_on_a_slider() {
    let view = menu_view();
    for (page, label, row) in [
        (Page::Display, "Frame-rate cap", Row::FrameCap),
        (Page::Display, "Interface scale", Row::InterfaceScale),
        (Page::Controls, "Rotation speed", Row::RotationSpeed),
    ] {
        let mut harness = harness(&view, Fixture::default(), on_page(page));
        let before = staged(&harness).clone();
        press_on(&mut harness, label, Key::Space);
        assert_eq!(*staged(&harness), before, "{label}, Space");
        press(&mut harness, Modifiers::NONE, Key::Enter);
        assert_eq!(*staged(&harness), before, "{label}, Enter");
        assert_eq!(focused_label(&harness).as_deref(), Some(label));
        assert!(!has_text(&harness, "changed"), "{label}");
        assert!(requests(&harness).is_empty(), "{label}");
        assert!(screen_requests(&harness).is_empty(), "{label}");
        // The slider still answers its own keys afterwards.
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
        assert!(row.differs(staged(&harness), &before), "{label}");
    }
}

/// "A press on the track ... sets the whole number whose place on the track
/// is nearest to the pointer, the lowest number at the left end and the
/// highest at the right" (A183), with real pointer presses; the change is
/// staged, marked "changed", and waits for Apply.
/// A183: a press and its release that reach the screen in one frame set
/// the number as a longer press does.
#[test]
fn a183_a_tap_within_one_frame_sets_the_number_there() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Display));
    let scale = |harness: &Harness<'_, Shown<Rec>>| staged(harness).display.interface_scale;
    let (track, _) = track_of(&mut harness, "Interface scale");
    tap_track(&mut harness, "Interface scale", track.max);
    assert_eq!(scale(&harness), 150);
    tap_track(&mut harness, "Interface scale", track.min);
    assert_eq!(scale(&harness), 75);
}

#[test]
fn a183_a_press_on_the_track_sets_the_number_there() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Display));
    let scale = |harness: &Harness<'_, Shown<Rec>>| staged(harness).display.interface_scale;
    let (track, _) = track_of(&mut harness, "Interface scale");
    assert!(track.max - track.min >= 48.0, "{track:?}");
    press_track(&mut harness, "Interface scale", track.max);
    assert_eq!(scale(&harness), 150);
    assert!(has_text(&harness, "changed"));
    press_track(&mut harness, "Interface scale", track.min);
    assert_eq!(scale(&harness), 75);
    // The middle of 76 places is between 112 and 113, and goes up.
    press_track(&mut harness, "Interface scale", track.center());
    assert_eq!(scale(&harness), 113);
    // A third of the way along: 75 + 25.
    let third = track.min + (track.max - track.min) / 3.0;
    press_track(&mut harness, "Interface scale", third);
    assert_eq!(scale(&harness), 100);
    assert!(
        !has_text(&harness, "changed"),
        "back at the value in effect"
    );
    assert!(requests(&harness).is_empty(), "staged until Apply");

    // The frame-rate cap: Off at the left end, 360 at the right.
    let cap = |harness: &Harness<'_, Shown<Rec>>| staged(harness).display.frame_cap;
    let (track, _) = track_of(&mut harness, "Frame-rate cap");
    press_track(&mut harness, "Frame-rate cap", track.max);
    assert_eq!(cap(&harness), 360);
    press_track(&mut harness, "Frame-rate cap", track.center());
    assert_eq!(
        cap(&harness),
        range_of(Row::FrameCap).value_near(track.center(), track)
    );
    assert!((194..=196).contains(&cap(&harness)), "{}", cap(&harness));
    press_track(&mut harness, "Frame-rate cap", track.min);
    assert_eq!(cap(&harness), 0);

    click(&mut harness, "Apply");
    let mut expected = Settings::default();
    expected.display.frame_cap = 0;
    assert!(
        applied(&harness).is_empty(),
        "nothing differs: {expected:?}"
    );
}

/// "A drag along it" (A183): while the button is held the number follows
/// the pointer, also past the ends of the track, and stays where the
/// button was let go.
#[test]
fn a183_a_drag_along_the_track_sets_the_number() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Controls));
    let pan = |harness: &Harness<'_, Shown<Rec>>| staged(harness).controls.pan_speed;
    let (track, y) = track_of(&mut harness, "Pan speed");
    let at = |x: f32| egui::pos2(x, y);
    harness.drag_at(at(track.min));
    harness.run_ok();
    assert_eq!(pan(&harness), 25);
    harness.hover_at(at(track.center()));
    harness.run_ok();
    assert_eq!(
        pan(&harness),
        range_of(Row::PanSpeed).value_near(track.center(), track)
    );
    harness.hover_at(at(track.max + 300.0));
    harness.run_ok();
    assert_eq!(pan(&harness), 300, "past the right end");
    harness.hover_at(at(track.min - 300.0));
    harness.run_ok();
    assert_eq!(pan(&harness), 25, "past the left end");
    harness.hover_at(at(track.max));
    harness.run_ok();
    harness.drop_at(at(track.max));
    harness.run_ok();
    assert_eq!(pan(&harness), 300);
    // The other sliders of the page did not move.
    let mut expected = Settings::default();
    expected.controls.pan_speed = 300;
    assert_eq!(*staged(&harness), expected);

    click(&mut harness, "Apply");
    assert_eq!(applied(&harness), [expected]);
}

/// "Every other setting keeps its box with the value between two arrows"
/// (A183): the six numbers are sliders with their value in words, and the
/// choices of the same pages are not.
#[test]
fn a183_numbers_are_sliders_and_choices_keep_their_box() {
    let view = menu_view();
    let display = harness(&view, Fixture::default(), on_page(Page::Display));
    let controls = harness(&view, Fixture::default(), on_page(Page::Controls));
    let value = |harness: &Harness<'_, Shown<Rec>>, role, label: &str| {
        harness.get_by_role_and_label(role, label).value()
    };
    for (label, words) in [("Frame-rate cap", "Off"), ("Interface scale", "100%")] {
        assert_eq!(value(&display, Role::Slider, label).as_deref(), Some(words));
        assert!(
            display
                .query_by_role_and_label(Role::SpinButton, label)
                .is_none()
        );
    }
    for (label, words) in [
        ("Pan speed", "100%"),
        ("Zoom speed", "100%"),
        ("Rotation speed", "90° per second"),
        ("Camera easing", "100 ms"),
    ] {
        assert_eq!(
            value(&controls, Role::Slider, label).as_deref(),
            Some(words)
        );
    }
    for label in ["Mode", "Monitor", "Vertical sync"] {
        assert!(value(&display, Role::SpinButton, label).is_some());
        assert!(
            display
                .query_by_role_and_label(Role::Slider, label)
                .is_none()
        );
    }
    for label in ["Edge scrolling", "Arrow keys move packs"] {
        assert!(value(&controls, Role::SpinButton, label).is_some());
    }
    assert_eq!(display.query_all_by_role(Role::Slider).count(), 2);
    assert_eq!(controls.query_all_by_role(Role::Slider).count(), 4);
}

/// How numbers are shown.
#[test]
fn section_10_9_numbers_are_shown_with_their_units() {
    assert_eq!(number_text(Row::InterfaceScale, 100), "100%");
    assert_eq!(number_text(Row::PanSpeed, 25), "25%");
    assert_eq!(number_text(Row::RotationSpeed, 90), "90° per second");
    assert_eq!(number_text(Row::CameraEasing, 100), "100 ms");
    assert_eq!(number_text(Row::FrameCap, 0), "Off");
    assert_eq!(number_text(Row::FrameCap, 60), "60 fps");
}

/// Left, Right and Space change a choice on the screen, in its box with
/// two arrows; a choice goes round at either end.
#[test]
fn section_10_9_left_right_and_space_change_a_value() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Interface));
    // Never, Impaired, Always (A169), starting at Impaired.
    press_on(&mut harness, "Health bars", Key::ArrowRight);
    assert_eq!(
        staged(&harness).interface.health_bars,
        settings::HealthBars::Always
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(
        staged(&harness).interface.health_bars,
        settings::HealthBars::Never
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(
        staged(&harness).interface.health_bars,
        settings::HealthBars::Always
    );
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert_eq!(
        staged(&harness).interface.health_bars,
        settings::HealthBars::Never
    );
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Health bars"),
        "the arrows stay with the value"
    );
}

/// Sections 10.9 and 12.11 (Q148): the Controls page has the accessibility
/// setting "Arrow keys move packs", off by default, with its line under the
/// name. It is a switch like the others: reached and changed by keyboard
/// (R11.1), staged until Apply (ST4), and put back by "Reset this page".
#[test]
fn q148_arrow_keys_move_packs_is_a_switch_on_the_controls_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Controls));
    assert!(has_text(&harness, "Arrow keys move packs"));
    assert!(has_text(
        &harness,
        "Accessibility: on the Build screen the arrow keys move the selected packs, not the camera"
    ));
    assert!(!Settings::default().controls.arrows_move_packs);
    assert!(!staged(&harness).controls.arrows_move_packs);
    assert!(!has_text(&harness, "changed"));

    press_on(&mut harness, "Arrow keys move packs", Key::ArrowRight);
    assert!(staged(&harness).controls.arrows_move_packs);
    assert!(has_text(&harness, "changed"));
    assert!(requests(&harness).is_empty(), "{:?}", requests(&harness));
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert!(!staged(&harness).controls.arrows_move_packs);
    assert!(!has_text(&harness, "changed"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert!(staged(&harness).controls.arrows_move_packs);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Arrow keys move packs")
    );

    click(&mut harness, "Apply");
    let mut expected = Settings::default();
    expected.controls.arrows_move_packs = true;
    assert_eq!(applied(&harness), [expected]);

    // It is the last setting of the page, after the camera's, and a stop of
    // the Tab order.
    let stops = tab_cycle(&mut harness).expect("a full cycle");
    let labels: Vec<_> = stops.iter().map(|stop| stop.label.as_str()).collect();
    let place = |label| labels.iter().position(|&stop| stop == label);
    let (easing, arrows) = (place("Camera easing"), place("Arrow keys move packs"));
    assert!(easing.is_some() && easing < arrows, "{labels:?}");

    // In effect and on: "Reset this page" stages it off again.
    let mut fixture = Fixture::default();
    fixture.settings.controls.arrows_move_packs = true;
    let mut harness = super::tests::harness(&view, fixture, on_page(Page::Controls));
    assert!(staged(&harness).controls.arrows_move_packs);
    click(&mut harness, "Reset this page");
    click(&mut harness, "Reset");
    assert!(!staged(&harness).controls.arrows_move_packs);
    assert!(has_text(&harness, "changed"));
}

/// Sections 10.9 and 12.11 (A198): "Timer alert" is a switch on the
/// Interface page, on by default, after Damage numbers, with the line "A
/// large countdown for the last 15 seconds of a timer" under its name. It
/// is staged until Apply (ST4).
#[test]
fn a198_timer_alert_is_a_switch_on_the_interface_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Interface));
    assert!(has_text(&harness, "Timer alert"));
    assert!(has_text(
        &harness,
        "A large countdown for the last 15 seconds of a timer"
    ));
    assert!(Settings::default().interface.timer_alert);
    assert!(staged(&harness).interface.timer_alert);
    let app = crate::base::access::harness::app_status();
    assert_eq!(Row::TimerAlert.value_text(&Settings::default(), &app), "On");
    assert_eq!(Row::TimerAlert.page(), Page::Interface);

    press_on(&mut harness, "Timer alert", Key::ArrowRight);
    assert!(!staged(&harness).interface.timer_alert);
    assert!(has_text(&harness, "changed"));
    click(&mut harness, "Apply");
    let mut expected = Settings::default();
    expected.interface.timer_alert = false;
    assert_eq!(applied(&harness), [expected]);
}

/// Section 12.10, "Fixed keys and buttons", after Q136 and Q148: there is
/// no placement ghost, so the list names none, nor a button that cancels a
/// placement (A123: the right button drags the camera); the arrow keys pan the camera on the field unless the
/// setting gives them to the selected packs.
#[test]
fn section_12_10_the_fixed_keys_name_no_ghost() {
    let meaning = |keys: &str| {
        FIXED
            .iter()
            .find(|(name, _)| text(name) == keys)
            .map(|(_, meaning)| text(meaning))
    };
    assert_eq!(
        meaning("Arrow keys"),
        Some(
            "Move inside a menu or a group, or change a value; on the field, pan the camera, or with \"Arrow keys move packs\" on, move the selected packs by 10, and pan the camera while none can be moved"
        )
    );
    assert_eq!(
        meaning("Shift"),
        Some(
            "With the arrow keys moving packs, a step of 1; with Next pack, Previous pack, a click or a drag box, add to the selection"
        )
    );
    assert_eq!(
        meaning("Left button"),
        Some(
            "Buy from the shop, select, drag and grab; a drag that starts on empty ground draws the selection box; a click on a selected pack grabs it, and the next click puts it down"
        )
    );
    // A123: the right button drags the camera as the middle button does,
    // in place of Q172's "the right button has no use"; the wheel belongs
    // to what is under the cursor.
    // Package 61: a click of either, which is no drag, acts on the packs.
    assert_eq!(
        meaning("Middle button"),
        Some("Drag the camera; a click turns the packs you are grabbing or dragging")
    );
    assert_eq!(
        meaning("Right button"),
        Some(
            "Drag the camera; on the Build screen a click clears the selection, or sets grabbed packs back where they were"
        )
    );
    assert_eq!(
        meaning("Wheel"),
        Some("Scroll the panel or list under the cursor; zoom over the arena")
    );
    let names: Vec<_> = FIXED.iter().map(|(name, _)| text(name)).collect();
    assert_eq!(
        names,
        [
            "Tab and Shift+Tab",
            "Enter",
            "Space",
            "Escape",
            "Arrow keys",
            "Shift",
            "Left button",
            "Middle button",
            "Right button",
            "Wheel"
        ]
    );
    for (_, meaning) in &FIXED {
        let words = text(meaning).to_lowercase();
        assert!(
            !words.contains("ghost") && !words.contains("plac"),
            "{words}"
        );
    }
}

/// The choices of each choice row, in the words of the screen.
#[test]
fn section_12_11_the_choices() {
    let app = crate::base::access::harness::app_status();
    let settings = Settings::default();
    let choices = |row: Row| row.choices(&settings, &app);
    assert_eq!(choices(Row::Mode), ["Windowed", "Borderless", "Exclusive"]);
    assert_eq!(choices(Row::Vsync), ["Off", "On"]);
    assert_eq!(choices(Row::ArrowsMovePacks), ["Off", "On"]);
    assert_eq!(choices(Row::TeamPatterns), ["Normal", "Bold"]);
    assert_eq!(choices(Row::HealthBars), ["Never", "Impaired", "Always"]);
    assert_eq!(choices(Row::EventLevel), ["Normal", "Detail"]);
    assert_eq!(choices(Row::DiagLevel), ["Error", "Warn", "Info", "Debug"]);
    assert_eq!(choices(Row::Monitor), ["Primary monitor"]);
    assert_eq!(choices(Row::Resolution), ["Current mode"]);
    let shown = |row: Row| row.value_text(&settings, &app);
    assert_eq!(shown(Row::Mode), "Windowed");
    assert_eq!(shown(Row::Vsync), "On");
    assert_eq!(shown(Row::ArrowsMovePacks), "Off");
    assert_eq!(shown(Row::HealthBars), "Impaired");
    assert_eq!(shown(Row::DiagLevel), "Warn");
    assert_eq!(shown(Row::FrameCap), "Off");
    assert_eq!(shown(Row::InterfaceScale), "100%");
}

/// Every row with a stepped or slid value: a step, or a number one place
/// along, changes that row's value and no other row's, copying the row back
/// undoes it, and a choice row walks its choices in order and comes round
/// to where it began. A step does nothing to a number row (A183).
#[test]
fn section_10_9_a_step_changes_its_own_row_alone() {
    let app = crate::base::access::harness::app_status();
    let start = Settings::default();
    let mut stepped_rows = 0;
    for row in Row::ALL {
        let count = match row.kind() {
            Kind::Choice => row.choices(&start, &app).len(),
            Kind::Number(_) => 2,
            Kind::Text(_) | Kind::Bindings => continue,
        };
        // A row with one choice (no monitor is listed here) has no step.
        if count < 2 {
            continue;
        }
        stepped_rows += 1;
        let mut stepped = start.clone();
        row.step(&mut stepped, &app, Step::Forward);
        if let Kind::Number(range) = row.kind() {
            assert_eq!(stepped, start, "{row:?}: a number has no step");
            row.set_number(&mut stepped, range.nudged(row.number(&start), 1));
        }
        for other in Row::ALL {
            assert_eq!(
                other.differs(&stepped, &start),
                other == row,
                "{row:?} stepped, {other:?} asked"
            );
        }
        row.copy(&start, &mut stepped);
        assert_eq!(stepped, start, "{row:?}");
        if row.kind() == Kind::Choice {
            let first = row.choice_index(&start, &app);
            let mut round = start.clone();
            for steps in 0..count {
                assert_eq!(
                    row.choice_index(&round, &app),
                    (first + steps) % count,
                    "{row:?}"
                );
                row.step(&mut round, &app, Step::Forward);
            }
            assert_eq!(round, start, "{row:?}");
        }
    }
    assert_eq!(stepped_rows, 20);
}

/// "Exclusive mode unavailable (Wayland): the option is not offered, and a
/// line says so."
#[test]
fn section_10_9_exclusive_mode_unavailable() {
    let mut app = crate::base::access::harness::app_status();
    app.exclusive_available = false;
    assert_eq!(
        modes(&app),
        [DisplayMode::Windowed, DisplayMode::Borderless]
    );
    let mut settings = Settings::default();
    settings.display.mode = DisplayMode::Borderless;
    Row::Mode.step(&mut settings, &app, Step::Forward);
    assert_eq!(settings.display.mode, DisplayMode::Windowed);

    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.exclusive_available = false;
    let harness = harness(&view, fixture, State::default());
    assert!(has_text(
        &harness,
        "Exclusive fullscreen is not available on this display system."
    ));
}

/// The resolution row is shown for exclusive mode only, with the modes of
/// the chosen monitor; the monitor row offers the primary one and every
/// monitor by name.
#[test]
fn section_10_9_monitors_and_modes() {
    let monitors = [
        Monitor {
            name: "Monitor A".to_string(),
            modes: vec![VideoMode {
                width: 1920,
                height: 1080,
                refresh_mhz: 59_940,
            }],
        },
        Monitor {
            name: "Monitor B".to_string(),
            modes: vec![
                VideoMode {
                    width: 2560,
                    height: 1440,
                    refresh_mhz: 144_000,
                },
                VideoMode {
                    width: 1280,
                    height: 720,
                    refresh_mhz: 60_000,
                },
            ],
        },
    ];
    let mut app = crate::base::access::harness::app_status();
    app.monitors = &monitors;
    let mut settings = Settings::default();
    assert!(!Row::Resolution.shown(&settings));
    settings.display.mode = DisplayMode::Exclusive;
    assert!(Row::Resolution.shown(&settings));
    assert_eq!(
        Row::Monitor.choices(&settings, &app),
        ["Primary monitor", "Monitor A", "Monitor B"]
    );
    Row::Monitor.step(&mut settings, &app, Step::Back);
    assert_eq!(settings.display.monitor, "Monitor B");
    assert_eq!(
        Row::Resolution.choices(&settings, &app),
        ["Current mode", "2560 x 1440, 144 Hz", "1280 x 720, 60 Hz"]
    );
    Row::Resolution.step(&mut settings, &app, Step::Forward);
    assert_eq!(
        (
            settings.display.exclusive_width,
            settings.display.exclusive_height,
            settings.display.exclusive_refresh_mhz
        ),
        (2560, 1440, 144_000)
    );
    Row::Monitor.step(&mut settings, &app, Step::Forward);
    assert_eq!(settings.display.monitor, "", "round to the primary monitor");
    assert_eq!(
        Row::Resolution.choices(&settings, &app)[1],
        "1920 x 1080, 59.94 Hz"
    );
    assert_eq!(
        video_mode_text(&VideoMode {
            width: 1920,
            height: 1080,
            refresh_mhz: 60_004
        }),
        "1920 x 1080, 60 Hz"
    );
    // A monitor that reports no rate (vs-5).
    assert_eq!(
        video_mode_text(&VideoMode {
            width: 1920,
            height: 1080,
            refresh_mhz: 0
        }),
        "1920 x 1080"
    );
}

/// Section 10.9 (A155): Apply pressed from the keyboard hands focus to
/// Back, so the next Tab does not start again at the first control.
#[test]
fn a155_apply_hands_focus_to_back() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    press_on(&mut harness, "Vertical sync", Key::ArrowRight);
    harness.get_by_label("Apply").focus();
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Apply"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    harness.run_ok();
    assert_eq!(applied(&harness).len(), 1);
    assert_eq!(focused_label(&harness).as_deref(), Some("Back"));
}

/// "Display change applied": the dialog with the seconds left, Keep and
/// Revert, focus on Revert; Escape reverts too.
#[test]
fn section_10_9_keep_or_revert_a_display_change() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.display_confirmation_s = Some(7);
    let mut harness = harness(&view, fixture.clone(), State::default());
    assert!(has_text(
        &harness,
        "Keep these settings? The display changed. Reverting in 7 seconds."
    ));
    assert_eq!(focused_label(&harness).as_deref(), Some("Revert"));
    click(&mut harness, "Keep");
    assert!(requests(&harness).contains(&AppRequest::KeepDisplay));

    let mut harness = super::tests::harness(&view, fixture.clone(), State::default());
    click(&mut harness, "Revert");
    assert!(requests(&harness).contains(&AppRequest::RevertDisplay));

    let mut harness = super::tests::harness(&view, fixture, State::default());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(requests(&harness).contains(&AppRequest::RevertDisplay));
    assert!(
        screen_requests(&harness).is_empty(),
        "Escape did not go back"
    );
}

/// The Network page: the display name and, under "Advanced", the relay,
/// typed into the staging only; the name takes at most 24 characters.
#[test]
fn section_10_9_the_network_page_stages_its_text() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Network));
    let field = harness.get_by_role_and_label(Role::TextInput, "Display name");
    field.focus();
    field.type_text("Kestrel with a very long name indeed");
    harness.run_ok();
    assert_eq!(
        staged(&harness).network.display_name,
        "Kestrel with a very long"
    );
    assert!(requests(&harness).is_empty());
    let relay = harness.get_by_role_and_label(Role::TextInput, "Relay address");
    relay.focus();
    relay.type_text("https://relay.example");
    harness.run_ok();
    assert_eq!(staged(&harness).network.relay, "https://relay.example");
}

/// Sections 10.9 and 22.1 (R22.1, UI31): the Network page has the setting
/// "Share matches", off by default, under the display name and above
/// "Advanced", with its line under the name; a switch like the others,
/// staged until Apply, which carries it to `game`. `share_asked` is not on
/// the screen: nothing here changes it.
#[test]
fn r22_1_share_matches_is_a_switch_on_the_network_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Network));
    assert!(has_text(&harness, "Share matches"));
    assert!(has_text(
        &harness,
        "Send each finished match to the game's developers, without names, so the AI can learn from real armies"
    ));
    assert!(!Settings::default().network.share_matches);
    assert!(!Settings::default().network.share_asked);
    assert!(!staged(&harness).network.share_matches);
    let top = |role, label: &str| harness.get_by_role_and_label(role, label).rect().top();
    let switch = top(Role::SpinButton, "Share matches");
    assert!(top(Role::TextInput, "Display name") < switch);
    assert!(switch < top(Role::TextInput, "Relay address"));

    press_on(&mut harness, "Share matches", Key::ArrowRight);
    assert!(staged(&harness).network.share_matches);
    assert!(!staged(&harness).network.share_asked);
    assert!(has_text(&harness, "changed"));
    assert!(applied(&harness).is_empty(), "staged until Apply");
    click(&mut harness, "Apply");
    let applied = applied(&harness);
    assert_eq!(applied.len(), 1);
    assert!(applied[0].network.share_matches);
}

/// R22.1: "Reset everything" stages "Share matches" off, as every default;
/// `share_asked` is no row, and stays as it is.
#[test]
fn r22_1_reset_everything_turns_share_matches_off_and_keeps_share_asked() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.settings.network.share_matches = true;
    fixture.settings.network.share_asked = true;
    let mut harness = harness(&view, fixture, State::default());
    click(&mut harness, "Reset everything");
    click(&mut harness, "Reset");
    assert!(!staged(&harness).network.share_matches);
    assert!(staged(&harness).network.share_asked, "not a row: kept");
}

/// Sections 10.9 and 12.11 (A196; Q430): the Interface page has the setting
/// "Pack names", on by default, with its line under the name; a switch
/// like the others, changed by keyboard and staged until Apply.
#[test]
fn a196_pack_names_is_a_switch_on_the_interface_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Interface));
    assert!(has_text(&harness, "Pack names"));
    assert!(has_text(
        &harness,
        "On the Build screen, write each pack's name above it"
    ));
    assert!(Settings::default().interface.pack_names);
    assert!(staged(&harness).interface.pack_names);

    press_on(&mut harness, "Pack names", Key::ArrowRight);
    assert!(!staged(&harness).interface.pack_names);
    assert!(has_text(&harness, "changed"));
}

/// The Logging page: "Open data folder", and the log folder as "default" or
/// "custom", never its path.
#[test]
fn section_10_9_the_logging_page() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Logging));
    assert!(has_text(&harness, "Log folder: default"));
    assert!(has_text(
        &harness,
        "Records network addresses in the diagnostics log"
    ));
    click(&mut harness, "Open data folder");
    assert_eq!(requests(&harness), [AppRequest::OpenDataFolder]);

    let mut fixture = Fixture::default();
    fixture.app.log_dir_custom = true;
    fixture.settings.logging.log_dir = "a folder of its own".to_string();
    let harness = super::tests::harness(&view, fixture, on_page(Page::Logging));
    assert!(has_text(&harness, "Log folder: custom"));
    assert!(!has_text(&harness, "a folder of its own"));
}

// ---------------------------------------------------------------------------
// Rebinding (section 12.10).
// ---------------------------------------------------------------------------

/// The n-th Change button of the key list: the actions in table order, two
/// slots each.
fn change_button(harness: &mut Harness<'_, Shown<Rec>>, action: Action, slot: usize) {
    let index = action as usize * 2 + slot;
    let button = harness
        .get_all_by_label("Change")
        .nth(index)
        .expect("a Change button");
    button.focus();
    harness.run_ok();
    press(harness, Modifiers::NONE, Key::Enter);
}

/// The Controls page lists every action with its two slots, then the fixed
/// keys.
#[test]
fn section_10_9_the_key_list() {
    let view = menu_view();
    let harness = harness(&view, Fixture::default(), on_page(Page::Controls));
    for action in Action::ALL {
        assert!(has_text(&harness, text(action_text(action))), "{action:?}");
    }
    assert_eq!(
        harness.get_all_by_label("Change").count(),
        Action::COUNT * 2
    );
    assert!(has_text(&harness, "Ctrl+Z"));
    assert!(has_text(&harness, "Fixed keys and buttons"));
    assert!(has_text(&harness, "Tab and Shift+Tab"));
    // A Clear is enabled where a slot holds a key: every first slot, and the
    // pan actions' second slots, which hold the arrow keys (Q153).
    let enabled_clears = harness
        .get_all_by_label("Clear")
        .filter(|node| !node.accesskit_node().is_disabled())
        .count();
    assert_eq!(enabled_clears, Action::COUNT + 4);
}

/// Change waits for a key, saying so, and the key `game` captures is
/// staged.
#[test]
fn section_12_10_change_stages_the_captured_key() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.captured_key = Some(captured("KeyF"));
    let mut harness = harness(&view, fixture, on_page(Page::Controls));
    change_button(&mut harness, Action::BuildRotate, 0);
    assert_eq!(requests(&harness), [AppRequest::CaptureKey]);
    assert_eq!(
        staged(&harness).controls.bindings.of(Action::BuildRotate)[0],
        Some(chord("KeyF"))
    );
    assert!(harness.state().state.state.waiting.is_none());
    assert!(has_text(&harness, "changed"));
}

/// While waiting: "Press a key for ACTION. Escape cancels."; Escape
/// cancels the capture.
#[test]
fn section_12_10_escape_cancels_the_wait() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Controls));
    change_button(&mut harness, Action::BuildRefund, 1);
    assert!(has_text(
        &harness,
        "Press a key for Refund pack. Escape cancels."
    ));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(
        requests(&harness),
        [AppRequest::CaptureKey, AppRequest::CancelKeyCapture]
    );
    assert!(harness.state().state.state.waiting.is_none());
    assert!(
        screen_requests(&harness).is_empty(),
        "Escape did not go back"
    );
    assert_eq!(
        staged(&harness).controls.bindings,
        settings::Bindings::defaults()
    );
}

/// A captured Escape ends the wait too; a fixed key alone is refused and
/// the wait goes on.
#[test]
fn section_12_10_fixed_keys_alone_are_refused() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.captured_key = Some(captured("Enter"));
    let mut harness = harness(&view, fixture, on_page(Page::Controls));
    change_button(&mut harness, Action::BuildRotate, 1);
    assert!(harness.state().state.state.waiting.is_some());
    assert!(has_text(
        &harness,
        "Press a key for Rotate pack. Escape cancels.\nTab, Enter, Space, Escape and the arrow keys need Ctrl or Alt."
    ));
    assert_eq!(
        staged(&harness).controls.bindings.of(Action::BuildRotate)[1],
        None
    );

    let mut fixture = Fixture::default();
    fixture.app.captured_key = Some(captured("Alt+Enter"));
    let mut harness = super::tests::harness(&view, fixture, on_page(Page::Controls));
    change_button(&mut harness, Action::CameraRecentre, 1);
    assert_eq!(
        staged(&harness)
            .controls
            .bindings
            .of(Action::CameraRecentre)[1],
        Some(chord("Alt+Enter")),
        "with Alt it is accepted"
    );

    let mut fixture = Fixture::default();
    fixture.app.captured_key = Some(captured("Escape"));
    let mut harness = super::tests::harness(&view, fixture, on_page(Page::Controls));
    change_button(&mut harness, Action::BuildRotate, 1);
    assert!(harness.state().state.state.waiting.is_none());
    assert_eq!(
        staged(&harness).controls.bindings.of(Action::BuildRotate)[1],
        None
    );
}

/// "On a conflict the page names the other action and offers Swap ... or
/// Cancel."
#[test]
fn section_12_10_a_conflict_offers_swap_or_cancel() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.captured_key = Some(captured("KeyW"));
    let mut harness = harness(&view, fixture.clone(), on_page(Page::Controls));
    change_button(&mut harness, Action::BuildRotate, 0);
    assert!(has_text(&harness, "W is already used by Pan camera up."));
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    click(&mut harness, "Swap");
    let bindings = &staged(&harness).controls.bindings;
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyW")));
    assert_eq!(bindings.of(Action::CameraPanUp)[0], Some(chord("KeyR")));

    let mut harness = super::tests::harness(&view, fixture, on_page(Page::Controls));
    change_button(&mut harness, Action::BuildRotate, 0);
    click(&mut harness, "Cancel");
    assert_eq!(
        staged(&harness).controls.bindings,
        settings::Bindings::defaults()
    );
}

/// The keys of a debug action are free while the debug tools are off
/// (section 12.10, Q75).
#[test]
fn section_12_10_debug_keys_are_free_without_the_debug_tools() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.captured_key = Some(captured("F3"));
    let mut harness = harness(&view, fixture, on_page(Page::Controls));
    change_button(&mut harness, Action::CameraRecentre, 1);
    assert_eq!(
        staged(&harness)
            .controls
            .bindings
            .of(Action::CameraRecentre)[1],
        Some(chord("F3"))
    );
}

/// Clear empties a slot, staged.
#[test]
fn section_12_10_clear_empties_a_slot() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), on_page(Page::Controls));
    let clear = harness
        .get_all_by_label("Clear")
        .find(|node| !node.accesskit_node().is_disabled())
        .expect("an enabled Clear");
    clear.click();
    harness.run_ok();
    assert_eq!(
        staged(&harness).controls.bindings.of(Action::CameraPanUp)[0],
        None
    );
    assert!(requests(&harness).is_empty());
    assert!(has_text(&harness, "changed"));
}

/// "Reset this page" on the Controls page restores the default keys.
#[test]
fn section_12_10_reset_this_page_restores_the_keys() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.settings.controls.bindings.slots[Action::BuildRotate as usize][0] = Some(chord("KeyF"));
    fixture.settings.controls.edge_scrolling = true;
    let mut harness = harness(&view, fixture, on_page(Page::Controls));
    click(&mut harness, "Reset this page");
    click(&mut harness, "Reset");
    assert_eq!(
        staged(&harness).controls.bindings,
        settings::Bindings::defaults()
    );
    assert!(!staged(&harness).controls.edge_scrolling);
}
