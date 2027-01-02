//! Tests of the router against SPECS.md sections 5.4, 10.1, 10.10, 10.11 and
//! 13.7: what is on top, what opens over what, what closes it, and what
//! reaches the session. The screens are still empty here, so a screen's
//! request is made by the test, as a screen would make it.

use egui::{Event, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::match_file::{FileEndReason, MatchOutcome, OutReason};
use session::view::{
    ChatLine, ChatView, GameOverView, MatchEnd, OnlineView, PhaseView, Place, View,
};
use sim::{Slot, TeamId};

use super::*;
use crate::base::access::harness::{
    Fixture, SampleMatch, ban_phase, check_screen, chord, click, focused_label, menu_view, press,
    shows, test_looks,
};
use crate::base::scale::{self, SMALLEST_WINDOW};

// Package 61's tests, of the tutorial's coach through the router (section
// 10.17), are in a file of their own beside this one: a child of this
// module, so it uses the driver and the helpers below as they are.
#[path = "tests_coach.rs"]
mod coach;

/// What drives the router in a test: the interface, the view and the rest of
/// the input, what a screen asks this frame, and what each frame returned.
struct Driver<'a> {
    ui: Ui,
    view: View<'a>,
    fixture: Fixture,
    asks: Vec<ScreenRequest>,
    outputs: Vec<UiOutput>,
    /// Whether the harness draws widgets of its own before the frame: two
    /// stacked buttons and a field (the tests of W, A, S and D).
    extra: bool,
    /// What was typed into that field.
    typed: String,
    /// A group of three items under them, also drawn by the harness.
    group: focus::Group,
}

impl<'a> Driver<'a> {
    fn new(view: View<'a>) -> Driver<'a> {
        Driver {
            ui: Ui {
                looks: test_looks(),
                ..Ui::default()
            },
            view,
            fixture: Fixture::default(),
            asks: Vec::new(),
            outputs: Vec::new(),
            extra: false,
            typed: String::new(),
            group: focus::Group::default(),
        }
    }
}

/// A harness that calls [`Ui::frame_in`] each frame, then carries out what
/// the test asked as if the screen on top had asked it.
fn harness(driver: Driver<'_>) -> Harness<'_, Driver<'_>> {
    Harness::builder()
        .with_size(scale::window_in_points(SMALLEST_WINDOW, 100))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, driver: &mut Driver<'_>| {
                if driver.extra {
                    egui::Area::new(egui::Id::unique("wasd_test"))
                        .order(egui::Order::Foreground)
                        .fixed_pos(egui::pos2(4.0, 4.0))
                        .show(ui.ctx(), |ui| {
                            let _ = ui.button("Upper");
                            let _ = ui.button("Lower");
                            let _ = egui::TextEdit::singleline(&mut driver.typed)
                                .id(egui::Id::unique("wasd_field"))
                                .show(ui);
                            for (index, name) in ["One", "Two", "Three"].into_iter().enumerate() {
                                driver.group.item(
                                    ui,
                                    index,
                                    3,
                                    focus::GroupAxis::Vertical,
                                    |ui, sense| ui.add(egui::Button::new(name).sense(sense)),
                                );
                            }
                        });
                }
                let input = UiInput {
                    view: &driver.view,
                    settings: &driver.fixture.settings,
                    camera: &driver.fixture.camera,
                    actions: &driver.fixture.actions,
                    events: &[],
                    now_ms: driver.fixture.now_ms,
                    app: &driver.fixture.app,
                };
                let mut out = driver.ui.frame_in(ui, &input);
                let base = Screen::for_place(&driver.view.place);
                let top = driver.ui.top.expect("a frame was drawn");
                let pauses = escape_menu_pauses(&input);
                for ask in std::mem::take(&mut driver.asks) {
                    driver
                        .ui
                        .carry_out(ui.ctx(), ask, base, top, &input, pauses, &mut out);
                }
                driver.outputs.push(out);
            },
            driver,
        )
}

/// The screen on top in the last frame.
fn top(harness: &Harness<'_, Driver<'_>>) -> Option<Screen> {
    harness.state().ui.top
}

/// Every command the router gave over every frame so far.
fn commands(harness: &Harness<'_, Driver<'_>>) -> Vec<Command> {
    harness
        .state()
        .outputs
        .iter()
        .flat_map(|out| out.commands.iter().cloned())
        .collect()
}

fn last(harness: &Harness<'_, Driver<'_>>) -> UiOutput {
    harness
        .state()
        .outputs
        .last()
        .cloned()
        .expect("a frame was drawn")
}

/// Asks for a screen change as a screen would, and lets it take effect.
fn ask(harness: &mut Harness<'_, Driver<'_>>, request: ScreenRequest) {
    harness.state_mut().asks.push(request);
    harness.step();
    harness.run_ok();
}

fn set_mode(view: &mut View<'_>, mode: PlayMode) {
    if let Place::Match(in_match) = &mut view.place {
        in_match.mode = mode;
    }
}

fn game_over_phase() -> PhaseView<'static> {
    PhaseView::GameOver(GameOverView {
        end: MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(1)),
            reason: FileEndReason::LifePoints,
            out_slot: None,
            out_reason: OutReason::None,
            round: 3,
        },
        rounds: &[],
        statistics: &[],
        rematch_available: true,
        placings: &[],
    })
}

// ---------------------------------------------------------------------------
// Start and dispatch.
// ---------------------------------------------------------------------------

/// Section 5.4: at start the interface is the main menu with nothing open.
#[test]
fn section_5_4_new_is_the_main_menu_with_nothing_open() {
    let ui = Ui::new();
    assert_eq!(ui.top, None);
    assert!(ui.settings.is_none() && ui.escape_menu.is_none() && ui.sandbox.is_none());
    assert!(!ui.chat.is_open() && !ui.debug_overlay && !ui.debug_panel);
    assert_eq!(format!("{ui:?}"), format!("{:?}", Ui::default()));

    let harness = harness(Driver::new(menu_view()));
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    let out = last(&harness);
    assert!(!out.menu_open && !out.text_field_focused);
    assert!(commands(&harness).is_empty());
    assert!(theme::is_applied(&harness.ctx));
}

/// Every text of a pass's picture with the size of its font.
fn text_sizes(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, f32)> {
    fn collect(shape: &egui::Shape, into: &mut Vec<(String, f32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            egui::Shape::Text(text) => {
                if let Some(section) = text.galley.job.sections.first() {
                    into.push((text.galley.text().to_string(), section.format.font_id.size));
                }
            }
            _ => {}
        }
    }
    let mut sizes = Vec::new();
    for clipped in shapes {
        collect(&clipped.shape, &mut sizes);
    }
    sizes
}

/// Section 10.1, "The first frame" (A180): the very first pass is drawn
/// with the theme, whether the caller prepared the context or not, and a
/// prepared context is at the player's interface scale from that pass on.
#[test]
fn section_10_1_the_first_pass_is_drawn_with_the_theme() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.settings.display.interface_scale = 150;
    for prepared in [false, true] {
        let ctx = egui::Context::default();
        if prepared {
            Ui::prepare(&ctx, &fixture.settings);
        }
        let mut ui = Ui {
            looks: test_looks(),
            ..Ui::default()
        };
        let input = UiInput {
            view: &view,
            settings: &fixture.settings,
            camera: &fixture.camera,
            actions: &fixture.actions,
            events: &[],
            now_ms: fixture.now_ms,
            app: &fixture.app,
        };
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SMALLEST_WINDOW)),
            ..egui::RawInput::default()
        };
        let mut zoom_in_pass = 0.0;
        let mut picture = ctx.run_pass(raw, |ctx| {
            zoom_in_pass = ctx.zoom_factor();
            let _ = ui.frame(ctx, &input);
        });
        // No renderer takes this pass's textures.
        picture.textures_delta.clear();
        assert!(theme::is_applied(&ctx), "prepared: {prepared}");
        let sizes = text_sizes(&picture.shapes);
        let host = sizes
            .iter()
            .find(|(words, _)| words == "Host match")
            .expect("the main menu's first button");
        assert_eq!(host.1, theme::BODY_POINTS, "prepared: {prepared}");
        // The library's own sizes: small, body and button, heading.
        for (words, size) in &sizes {
            assert!(
                ![9.0, 12.5, 18.0].contains(size),
                "{words:?} is drawn at {size} points in the first pass (prepared: {prepared})"
            );
        }
        if prepared {
            assert_eq!(zoom_in_pass, 1.5);
        }
    }
}

/// Section 5.4: the screen on top is the screen of the session's place.
#[test]
fn section_5_4_each_place_shows_its_screen() {
    let sample = SampleMatch::new();
    let cases = [
        (menu_view(), Screen::MainMenu),
        (
            sample.view(ban_phase(), OnlineView::default()),
            Screen::DraftBan,
        ),
        (
            sample.view(game_over_phase(), OnlineView::default()),
            Screen::GameOver,
        ),
    ];
    for (view, screen) in cases {
        let harness = harness(Driver::new(view));
        assert_eq!(top(&harness), Some(screen));
    }
}

/// Every screen module is registered: each can be shown through the router.
#[test]
fn every_screen_is_registered() {
    let view = menu_view();
    let mut shown = Vec::new();
    let mut harness = Harness::builder()
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, shown: &mut Vec<Screen>| {
                let fixture = Fixture::default();
                let input = UiInput {
                    view: &view,
                    settings: &fixture.settings,
                    camera: &fixture.camera,
                    actions: &[],
                    events: &[],
                    now_ms: 0,
                    app: &fixture.app,
                };
                let ctx = ui.ctx().clone();
                let mut out = UiOutput::default();
                let mut requests = Vec::new();
                let mut states = States::default();
                let mut frame = Frame {
                    ctx: &ctx,
                    ui,
                    out: &mut out,
                    requests: &mut requests,
                    looks: test_looks(),
                };
                shown.clear();
                for screen in Screen::ALL {
                    frame.show(&mut states, screen, &input, true);
                    shown.push(screen);
                }
                assert!(requests.is_empty());
            },
            std::mem::take(&mut shown),
        );
    harness.run_ok();
    assert_eq!(harness.state().as_slice(), Screen::ALL.as_slice());
}

// ---------------------------------------------------------------------------
// Settings, the Escape menu and the Sandbox.
// ---------------------------------------------------------------------------

/// Section 10.1: Settings opens from the main menu over it, and Escape that
/// it does not take closes it; while it is open, a menu is open.
#[test]
fn section_10_1_settings_open_from_the_main_menu_and_escape_closes_them() {
    let mut harness = harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::Settings));
    assert_eq!(top(&harness), Some(Screen::Settings));
    assert!(last(&harness).menu_open);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    assert!(!last(&harness).menu_open);
    assert!(commands(&harness).is_empty());
}

/// Section 10.1: a request the flow does not allow is ignored: Settings
/// from a match screen, the Escape menu from the main menu, a match screen
/// at all, and Close with nothing open.
#[test]
fn section_10_1_requests_outside_the_flow_are_ignored() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    for request in [
        ScreenRequest::Open(Screen::Settings),
        ScreenRequest::Open(Screen::Sandbox),
        ScreenRequest::Open(Screen::Build),
        ScreenRequest::Close,
    ] {
        ask(&mut harness, request);
        assert_eq!(top(&harness), Some(Screen::DraftBan), "{request:?}");
    }
    let mut harness = self::harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    assert!(commands(&harness).is_empty());
}

/// Section 10.10: Escape that no match screen took opens the Escape menu
/// over it; in an online match time keeps running, so nothing is paused;
/// Escape again (Resume) closes it.
#[test]
fn section_10_10_escape_opens_and_closes_the_menu_online() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert!(last(&harness).menu_open);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::DraftBan));
    assert!(!last(&harness).menu_open);
    assert!(commands(&harness).is_empty());
}

/// Section 4.1 and 13.3: against the AI, and in a replay, the Escape menu
/// pauses while it is open.
#[test]
fn section_10_10_the_menu_pauses_against_the_ai_and_in_a_replay() {
    let sample = SampleMatch::new();
    for mode in [PlayMode::AgainstAi, PlayMode::Replay] {
        let mut view = sample.view(ban_phase(), OnlineView::default());
        set_mode(&mut view, mode);
        let mut harness = harness(Driver::new(view));
        press(&mut harness, Modifiers::NONE, Key::Escape);
        assert_eq!(commands(&harness), [Command::SetPaused(true)], "{mode:?}");
        ask(&mut harness, ScreenRequest::Close);
        assert_eq!(top(&harness), Some(Screen::DraftBan));
        assert_eq!(
            commands(&harness),
            [Command::SetPaused(true), Command::SetPaused(false)],
            "{mode:?}"
        );
    }
}

/// Section 10.10: Settings opens from the Escape menu, and Back returns to
/// the menu, then Resume to the match.
#[test]
fn section_10_10_settings_from_the_escape_menu_return_to_it() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    ask(&mut harness, ScreenRequest::Open(Screen::Settings));
    assert_eq!(top(&harness), Some(Screen::Settings));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::DraftBan));
}

/// Section 10.10: when the match reaches Game over the Escape menu closes
/// (resuming against the AI); an open Settings stays, and its Back leads to
/// Game over.
#[test]
fn section_10_10_game_over_closes_the_menu_but_not_settings() {
    let sample = SampleMatch::new();
    let mut view = sample.view(ban_phase(), OnlineView::default());
    set_mode(&mut view, PlayMode::AgainstAi);
    let mut harness = harness(Driver::new(view));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    let mut over = sample.view(game_over_phase(), OnlineView::default());
    set_mode(&mut over, PlayMode::AgainstAi);
    harness.state_mut().view = over.clone();
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::GameOver));
    assert_eq!(
        commands(&harness),
        [Command::SetPaused(true), Command::SetPaused(false)]
    );

    let mut view = sample.view(ban_phase(), OnlineView::default());
    set_mode(&mut view, PlayMode::AgainstAi);
    harness.state_mut().view = view;
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Escape);
    ask(&mut harness, ScreenRequest::Open(Screen::Settings));
    assert_eq!(top(&harness), Some(Screen::Settings));
    harness.state_mut().view = over;
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Settings));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::GameOver));
}

/// Section 13.7: the Sandbox opens from the main menu only with the debug
/// tools on, and Escape closes it.
#[test]
fn section_13_7_the_sandbox_needs_the_debug_tools() {
    let mut harness = harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::Sandbox));
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    harness.state_mut().fixture.app.debug_tools = true;
    ask(&mut harness, ScreenRequest::Open(Screen::Sandbox));
    assert_eq!(top(&harness), Some(Screen::Sandbox));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::MainMenu));
}

/// Section 13.7: `debug.overlay` and `debug.panel` show and hide the debug
/// tools.
#[test]
fn section_13_7_the_debug_actions_toggle_the_tools() {
    let mut harness = harness(Driver::new(menu_view()));
    harness.state_mut().fixture.app.debug_tools = true;
    harness.state_mut().fixture.actions = vec![Action::DebugOverlay, Action::DebugPanel];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
    assert!(harness.state().ui.debug_overlay && harness.state().ui.debug_panel);
    harness.state_mut().fixture.actions = vec![Action::DebugPanel];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    assert!(harness.state().ui.debug_overlay && !harness.state().ui.debug_panel);
}

// ---------------------------------------------------------------------------
// The Replays screen (section 10.16).
// ---------------------------------------------------------------------------

/// Section 10.16: Replays opens from the main menu only; Escape that it did
/// not take is Back, to the main menu; opened again it asks `game` for the
/// list again.
#[test]
fn section_10_16_replays_open_from_the_main_menu_and_escape_is_back() {
    let mut harness = harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::Replays));
    assert_eq!(top(&harness), Some(Screen::Replays));
    assert_eq!(app_requests(&harness), [AppRequest::ListReplays]);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    ask(&mut harness, ScreenRequest::Open(Screen::Replays));
    assert_eq!(top(&harness), Some(Screen::Replays));
    assert_eq!(
        app_requests(&harness),
        [AppRequest::ListReplays, AppRequest::ListReplays]
    );

    let sample = SampleMatch::new();
    let mut harness = self::harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    ask(&mut harness, ScreenRequest::Open(Screen::Replays));
    assert_eq!(top(&harness), Some(Screen::DraftBan));
}

/// Section 13.3: a replay started from the Replays screen shows its own
/// screens, and when it ends (the view is back at the menu) the Replays
/// screen is on top again, as it was: the list is not asked for again.
#[test]
fn section_13_3_a_replay_started_from_the_list_returns_to_it() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::Replays));
    let mut replay = sample.view(ban_phase(), OnlineView::default());
    set_mode(&mut replay, PlayMode::Replay);
    harness.state_mut().view = replay;
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::DraftBan));
    harness.state_mut().view = menu_view();
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Replays));
    assert_eq!(app_requests(&harness), [AppRequest::ListReplays]);
}

/// Section 10.14: the Feedback screen opened over the Replays screen starts
/// with Where on "Replay", and Cancel returns to the Replays screen.
#[test]
fn section_10_16_feedback_over_the_replays_screen() {
    let mut harness = harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::Replays));
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert_eq!(about_and_where(&harness).1, Some(FeedbackScreen::Replay));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::Replays));
}

// ---------------------------------------------------------------------------
// The Feedback screen (section 10.14).
// ---------------------------------------------------------------------------

/// Presses `feedback.open` for one frame.
fn press_feedback_open(harness: &mut Harness<'_, Driver<'_>>) {
    harness.state_mut().fixture.actions = vec![Action::FeedbackOpen];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
}

/// Every request the router gave `game` over every frame so far.
fn app_requests(harness: &Harness<'_, Driver<'_>>) -> Vec<AppRequest> {
    harness
        .state()
        .outputs
        .iter()
        .flat_map(|out| out.requests.iter().cloned())
        .collect()
}

/// About and Where of the open form.
fn about_and_where(
    harness: &Harness<'_, Driver<'_>>,
) -> (
    Option<protocol::feedback::FeedbackKind>,
    Option<FeedbackScreen>,
) {
    harness.state().ui.states.feedback.about_and_where()
}

/// Section 10.14 (Q229): `feedback.open` opens the Feedback screen over the
/// main menu, which asks `game` for the files it offers; it is a menu, and
/// Escape with nothing given returns to where it was opened.
#[test]
fn section_10_14_feedback_open_from_the_main_menu() {
    let mut harness = harness(Driver::new(menu_view()));
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert!(last(&harness).menu_open);
    assert_eq!(
        app_requests(&harness),
        [AppRequest::OpenFeedback { after_crash: false }]
    );
    assert_eq!(
        about_and_where(&harness),
        (None, Some(FeedbackScreen::MainMenu))
    );
    // Pressed again while open, nothing more opens.
    press_feedback_open(&mut harness);
    assert_eq!(app_requests(&harness).len(), 1);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    assert!(!last(&harness).menu_open);
}

/// Section 10.2 (Q230): the crash offer opens the form with About "Crash or
/// freeze", Where "Somewhere else", and the files of that run.
#[test]
fn section_10_2_the_crash_offer_opens_the_form() {
    let mut harness = harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::OpenFeedbackAfterCrash);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert_eq!(
        app_requests(&harness),
        [AppRequest::OpenFeedback { after_crash: true }]
    );
    assert_eq!(
        about_and_where(&harness),
        (
            Some(protocol::feedback::FeedbackKind::Crash),
            Some(FeedbackScreen::Other)
        )
    );
    // Only from the main menu.
    let sample = SampleMatch::new();
    let mut harness = self::harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    ask(&mut harness, ScreenRequest::OpenFeedbackAfterCrash);
    assert_eq!(top(&harness), Some(Screen::DraftBan));
    assert!(app_requests(&harness).is_empty());
}

/// Section 10.14: Where starts on the screen the form was opened over;
/// under the escape menu, the screen beneath it; in a replay, "Replay".
#[test]
fn section_10_14_where_starts_on_the_screen_it_was_opened_over() {
    let sample = SampleMatch::new();
    let cases = [
        (
            sample.view(ban_phase(), OnlineView::default()),
            FeedbackScreen::DraftBan,
        ),
        (
            sample.view(game_over_phase(), OnlineView::default()),
            FeedbackScreen::GameOver,
        ),
    ];
    for (view, screen) in cases {
        let mut harness = harness(Driver::new(view));
        press_feedback_open(&mut harness);
        assert_eq!(about_and_where(&harness).1, Some(screen));
    }
    // Under the escape menu, the screen beneath it.
    let mut harness = harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    ask(&mut harness, ScreenRequest::Open(Screen::Feedback));
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert_eq!(about_and_where(&harness).1, Some(FeedbackScreen::DraftBan));
    // In a replay.
    let mut view = sample.view(ban_phase(), OnlineView::default());
    set_mode(&mut view, PlayMode::Replay);
    let mut harness = self::harness(Driver::new(view));
    press_feedback_open(&mut harness);
    assert_eq!(about_and_where(&harness).1, Some(FeedbackScreen::Replay));
    // Over Settings.
    let mut harness = self::harness(Driver::new(menu_view()));
    ask(&mut harness, ScreenRequest::Open(Screen::Settings));
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert_eq!(about_and_where(&harness).1, Some(FeedbackScreen::Settings));
    // Cancel returns to Settings, as Back from Settings returns (10.10).
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::Settings));
}

/// Section 10.14: from the escape menu, Cancel or Done returns to it; the
/// match keeps running (nothing is paused or resumed by the form), and an
/// open question of the menu, a dialog, keeps `feedback.open` from opening
/// the form.
#[test]
fn section_10_14_from_the_escape_menu_and_back() {
    let sample = SampleMatch::new();
    let mut view = sample.view(ban_phase(), OnlineView::default());
    set_mode(&mut view, PlayMode::AgainstAi);
    let mut harness = harness(Driver::new(view));
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert!(commands(&harness).is_empty(), "the match keeps running");
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::DraftBan));

    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert_eq!(commands(&harness), [Command::SetPaused(true)]);

    // A question of the escape menu is a dialog.
    click(&mut harness, "Leave match");
    harness.run_ok();
    assert!(
        harness
            .query_by_label("Leave? You will lose this match.")
            .is_some()
    );
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
}

/// Section 10.14: chat is hidden while the form is open.
#[test]
fn section_10_14_chat_is_hidden_while_the_form_is_open() {
    let sample = SampleMatch::new();
    let lines = [ChatLine {
        from: Slot(1),
        text: "glhf".to_string(),
        at_ms: 0,
    }];
    let mut harness = harness(Driver::new(sample.view(ban_phase(), with_chat(&lines))));
    assert!(harness.query_by_label_contains("glhf").is_some());
    press_feedback_open(&mut harness);
    assert_eq!(top(&harness), Some(Screen::Feedback));
    assert!(harness.query_by_label_contains("glhf").is_none());
    harness.state_mut().fixture.actions = vec![Action::ChatOpen];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
    assert!(!harness.state().ui.chat.is_open());
}

// ---------------------------------------------------------------------------
// Chat.
// ---------------------------------------------------------------------------

fn with_chat(lines: &[ChatLine]) -> OnlineView<'_> {
    OnlineView {
        chat: Some(ChatView {
            lines,
            muted: [false; Slot::COUNT],
        }),
        ..OnlineView::default()
    }
}

/// Section 10.11: `chat.open` opens the panel with focus in the field; a
/// menu and a text field have the input; Escape closes the chat and does
/// not open the Escape menu.
#[test]
fn section_10_11_chat_open_and_escape() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(sample.view(ban_phase(), with_chat(&[]))));
    harness.state_mut().fixture.actions = vec![Action::ChatOpen];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
    assert!(harness.state().ui.chat.is_open());
    let out = last(&harness);
    assert!(out.menu_open && out.text_field_focused);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!harness.state().ui.chat.is_open());
    assert_eq!(top(&harness), Some(Screen::DraftBan));
    assert!(!last(&harness).menu_open);
}

/// Section 10.11: Enter while no control has focus opens chat, and the
/// Enter is not typed into the field.
#[test]
fn section_10_11_enter_with_nothing_focused_opens_chat() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(sample.view(ban_phase(), with_chat(&[]))));
    focus::clear(&harness.ctx);
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(harness.state().ui.chat.is_open());
    assert_eq!(harness.state().ui.chat.draft(), "");
    harness.event(Event::Text("gg".to_string()));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(commands(&harness), [Command::SendChat("gg".to_string())]);
    assert!(!harness.state().ui.chat.is_open());
}

/// Section 10.11: chat is not shown where the view has none, and is closed
/// while the Escape menu is open.
#[test]
fn section_10_11_chat_only_where_the_view_has_it() {
    let mut harness = harness(Driver::new(menu_view()));
    harness.state_mut().fixture.actions = vec![Action::ChatOpen];
    harness.step();
    assert!(!harness.state().ui.chat.is_open());

    let sample = SampleMatch::new();
    let mut harness = self::harness(Driver::new(sample.view(ban_phase(), with_chat(&[]))));
    harness.state_mut().fixture.actions = vec![Action::ChatOpen];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    assert!(harness.state().ui.chat.is_open());
    harness
        .state_mut()
        .asks
        .push(ScreenRequest::Open(Screen::EscapeMenu));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert!(!harness.state().ui.chat.is_open());
}

// ---------------------------------------------------------------------------
// Input under what is open.
// ---------------------------------------------------------------------------

/// W6: a screen under an open menu, dialog or panel gets no keys, text or
/// wheel; they are back for what is drawn after it.
#[test]
fn w6_the_screen_underneath_gets_no_input() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        events: vec![
            Event::Text("t".to_string()),
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
        ..egui::RawInput::default()
    };
    ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        without_keys(&ctx, || {
            assert!(ctx.input(|input| input.events.is_empty() && input.keys_down.is_empty()));
        });
        assert_eq!(ctx.input(|input| input.events.len()), 2);
    })
    .drop_without_applying_deltas();
}

// ---------------------------------------------------------------------------
// The accessibility checks over what exists now.
// ---------------------------------------------------------------------------

/// R11.8: every screen as it stands passes the checks with a view of its
/// place. The screens are empty until their packages fill them; each
/// screen package adds its own run of the checks with its real states.
#[test]
fn r11_8_every_screen_as_it_stands_passes_the_checks() {
    let sample = SampleMatch::new();
    let lines = [ChatLine {
        from: Slot(1),
        text: "glhf".to_string(),
        at_ms: 0,
    }];
    let menu = menu_view();
    let in_match = sample.view(ban_phase(), with_chat(&lines));
    for screen in Screen::ALL {
        let view = match screen {
            Screen::MainMenu
            | Screen::Lobby
            | Screen::Settings
            | Screen::Replays
            | Screen::Sandbox => &menu,
            _ => &in_match,
        };
        check_screen(view, States::default, move |context, states| {
            let mut frame = Frame {
                ctx: &context.egui.clone(),
                ui: context.ui,
                out: context.out,
                requests: context.screen_requests,
                looks: context.looks,
            };
            frame.show(states, screen, context.input, context.opened);
        });
    }
}

/// With `render`'s real tables (package 11), the interface as `game` makes
/// it draws a match screen with its swatches and icons without failing.
#[test]
fn section_5_4_a_frame_with_renders_tables() {
    let sample = SampleMatch::new();
    let mut driver = Driver::new(sample.view(ban_phase(), OnlineView::default()));
    driver.ui = Ui::new();
    let mut harness = harness(driver);
    harness.run();
    assert_eq!(top(&harness), Some(Screen::DraftBan));
}

/// Section 10.11: Enter while a control has keyboard focus belongs to that
/// control and does not open chat. The match screens are empty until their
/// packages, so the test draws one button of its own before the frame.
#[test]
fn section_10_11_enter_on_a_focused_control_does_not_open_chat() {
    let sample = SampleMatch::new();
    let driver = Driver::new(sample.view(ban_phase(), with_chat(&[])));
    let mut harness = Harness::builder()
        .with_size(scale::window_in_points(SMALLEST_WINDOW, 100))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, driver: &mut Driver<'_>| {
                let button = ui.button("Ban");
                if !button.has_focus() {
                    button.request_focus();
                }
                let input = UiInput {
                    view: &driver.view,
                    settings: &driver.fixture.settings,
                    camera: &driver.fixture.camera,
                    actions: &driver.fixture.actions,
                    events: &[],
                    now_ms: driver.fixture.now_ms,
                    app: &driver.fixture.app,
                };
                let out = driver.ui.frame_in(ui, &input);
                driver.outputs.push(out);
            },
            driver,
        );
    harness.run_ok();
    assert!(focus::focused(&harness.ctx).is_some());
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(!harness.state().ui.chat.is_open());
}

// ---------------------------------------------------------------------------
// Chat docked in the lobby.
// ---------------------------------------------------------------------------

/// A lobby of two people, as the view lends it, kept for the whole test.
fn lobby(mode: PlayMode, online: OnlineView<'static>) -> View<'static> {
    use protocol::message::{AiLevel, LobbyState, MatchSettings, Seat, SeatKind};
    let seat = |slot: u8, name: &str| Seat {
        slot,
        kind: SeatKind::Person,
        level: AiLevel::Random,
        name: name.to_string(),
        colour: slot + 1,
        ready: false,
        shares: false,
    };
    let state: &'static LobbyState = Box::leak(Box::new(LobbyState {
        layout: 1,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ..MatchSettings::online_start()
        },
        seats: vec![seat(0, "Kestrel"), seat(1, "Halcyon")],
    }));
    View {
        place: Place::Lobby(session::view::LobbyView {
            mode,
            local_slot: Slot(0),
            lobby: state,
            start: Ok(()),
        }),
        online,
    }
}

fn lobby_chat() -> OnlineView<'static> {
    with_chat(&[])
}

/// Section 10.11, "In the lobby" (A105): in the lobby chat is a panel docked
/// on the right and always open, with the players and the field; it is
/// not a menu, so the lobby keeps its input.
#[test]
fn section_10_11_lobby_chat_is_docked_on_the_right_and_open() {
    let mut harness = harness(Driver::new(lobby(PlayMode::Online, lobby_chat())));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Lobby));
    let field = harness.get_by_label("Message").rect();
    let window = harness.ctx.content_rect();
    assert!(
        window.right() - field.right() < 40.0,
        "{field:?} in {window:?}"
    );
    assert!(field.left() > window.center().x, "{field:?} in {window:?}");
    assert!(harness.query_all_by_label("Mute Halcyon").next().is_some());
    assert!(!harness.state().ui.chat.is_open());
    let out = last(&harness);
    assert!(!out.menu_open && !out.text_field_focused);
}

/// `chat.open` or Enter with nothing focused puts focus in the field; Enter
/// sends and keeps it there; Escape leaves the field and nothing else.
#[test]
fn section_10_11_lobby_chat_keys() {
    let mut harness = harness(Driver::new(lobby(PlayMode::Online, lobby_chat())));
    harness.run_ok();
    focus::clear(&harness.ctx);
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(focused_label(&harness).as_deref(), Some("Message"));
    assert!(last(&harness).text_field_focused);
    harness.event(Event::Text("gg".to_string()));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(commands(&harness), [Command::SendChat("gg".to_string())]);
    assert_eq!(focused_label(&harness).as_deref(), Some("Message"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(focused_label(&harness), None);
    assert_eq!(top(&harness), Some(Screen::Lobby));
    assert!(harness.query_by_label("Message").is_some());

    harness.state_mut().fixture.actions = vec![Action::ChatOpen];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Message"));
}

/// Chat is hidden while Settings is open over the lobby (Q110), and there
/// is none in a lobby against the AI.
#[test]
fn section_10_11_lobby_chat_hidden_under_settings_and_against_the_ai() {
    let mut harness = harness(Driver::new(lobby(PlayMode::Online, lobby_chat())));
    harness.run_ok();
    ask(&mut harness, ScreenRequest::Open(Screen::Settings));
    assert_eq!(top(&harness), Some(Screen::Settings));
    assert!(harness.query_by_label("Message").is_none());

    let mut harness = self::harness(Driver::new(lobby(
        PlayMode::AgainstAi,
        OnlineView::default(),
    )));
    harness.run_ok();
    assert!(harness.query_by_label("Message").is_none());
}

/// The docked panel passes the accessibility checks at every scale.
#[test]
fn r11_8_the_lobby_with_docked_chat_passes_the_checks() {
    let view = lobby(PlayMode::Online, lobby_chat());
    check_screen(
        &view,
        || (),
        |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
            let mut chat = ChatState::default();
            crate::base::pieces::show_docked_chat(context, &mut chat);
        },
    );
}

/// R11.8 and section 10.13: the online lobby as the router draws it, the
/// docked chat panel first and the lobby beside it, passes the checks at
/// every scale: the panel narrows the lobby but never covers it, and Tab
/// goes through the lobby's controls and the panel's list, Mute button and
/// field as one order (section 10.3).
#[test]
fn r11_8_the_online_lobby_beside_its_chat_passes_the_checks() {
    let view = lobby(PlayMode::Online, lobby_chat());
    check_screen(
        &view,
        <(States, ChatState)>::default,
        |context: &mut ScreenContext<'_, '_>, (states, chat): &mut (States, ChatState)| {
            let mut frame = Frame {
                ctx: &context.egui.clone(),
                ui: context.ui,
                out: context.out,
                requests: context.screen_requests,
                looks: context.looks,
            };
            frame.docked_chat(chat, context.input);
            frame.show(states, Screen::Lobby, context.input, context.opened);
        },
    );
}

/// Escape in the docked field gives focus back to the control that had it
/// before `chat.open` moved it, and the panel stays. The test draws one
/// button of its own, so it does not depend on the lobby's layout.
#[test]
fn section_10_11_lobby_escape_gives_focus_back() {
    let driver = Driver::new(lobby(PlayMode::Online, lobby_chat()));
    let mut harness = Harness::builder()
        .with_size(scale::window_in_points(SMALLEST_WINDOW, 100))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, driver: &mut Driver<'_>| {
                let _ = ui.button("Stand-in");
                let input = UiInput {
                    view: &driver.view,
                    settings: &driver.fixture.settings,
                    camera: &driver.fixture.camera,
                    actions: &driver.fixture.actions,
                    events: &[],
                    now_ms: driver.fixture.now_ms,
                    app: &driver.fixture.app,
                };
                let out = driver.ui.frame_in(ui, &input);
                driver.outputs.push(out);
            },
            driver,
        );
    harness.run_ok();
    harness.get_by_label("Stand-in").focus();
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Stand-in"));
    harness.state_mut().fixture.actions = vec![Action::ChatOpen];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Message"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(focused_label(&harness).as_deref(), Some("Stand-in"));
    assert!(harness.query_by_label("Message").is_some());
}

// ---------------------------------------------------------------------------
// W, A, S and D in menus (section 12.10, Q171).
// ---------------------------------------------------------------------------

/// A harness over `view` that draws a field and two stacked buttons of its
/// own before the frame, so the test does not depend on a screen's layout.
fn wasd_harness(view: View<'_>) -> Harness<'_, Driver<'_>> {
    let mut driver = Driver::new(view);
    driver.extra = true;
    harness(driver)
}

fn key(harness: &mut Harness<'_, Driver<'_>>, key: Key) {
    press(harness, Modifiers::NONE, key);
}

/// Outside Build, Battle and Result, S and W move focus as Down and Up do.
#[test]
fn section_12_10_wasd_move_through_menus() {
    let mut harness = wasd_harness(menu_view());
    harness.run_ok();
    harness.get_by_label("Upper").focus();
    harness.run_ok();
    key(&mut harness, Key::S);
    assert_eq!(focused_label(&harness).as_deref(), Some("Lower"));
    key(&mut harness, Key::W);
    assert_eq!(focused_label(&harness).as_deref(), Some("Upper"));
}

/// In a text field W is a letter, not a move.
#[test]
fn section_12_10_wasd_type_in_a_text_field() {
    let mut harness = wasd_harness(menu_view());
    harness.run_ok();
    harness
        .ctx
        .memory_mut(|memory| memory.request_focus(egui::Id::unique("wasd_field")));
    harness.run_ok();
    key(&mut harness, Key::W);
    harness.event(Event::Text("w".to_string()));
    harness.run_ok();
    assert_eq!(harness.state().typed, "w");
    assert!(
        harness
            .ctx
            .memory(|memory| memory.has_focus(egui::Id::unique("wasd_field")))
    );
}

/// On the Build screen W, A, S and D are the pan keys: they move nothing
/// in the interface, until a menu opens over it.
#[test]
fn section_12_10_wasd_pan_on_build_but_move_in_its_menus() {
    static NO_PLAN: sim::RoundPlan = sim::RoundPlan::EMPTY;
    let sample = SampleMatch::new();
    let build = PhaseView::Build(session::view::BuildView {
        round: 3,
        timer_left_ms: Some(30_000),
        stage: session::view::BuildStage::Planning,
        plan: &NO_PLAN,
        skip_clicked: false,
        own_sold: 0,
        can_undo: false,
        sells_left: 1,
        moves_left: 0,
        planning: None,
    });
    let mut harness = wasd_harness(sample.view(build, OnlineView::default()));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Build));
    harness.get_by_label("Upper").focus();
    harness.run_ok();
    key(&mut harness, Key::S);
    assert_eq!(focused_label(&harness).as_deref(), Some("Upper"));

    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    let first = focused_label(&harness);
    key(&mut harness, Key::S);
    assert_ne!(focused_label(&harness), first, "S moves in the escape menu");
}

// ---------------------------------------------------------------------------
// The keys a focused control takes (section 12.10, Q153 and Q156).
// ---------------------------------------------------------------------------

/// A Build screen with nothing on the plan, for the tests of the keys.
fn build_harness(sample: &SampleMatch) -> Harness<'_, Driver<'_>> {
    static NO_PLAN: sim::RoundPlan = sim::RoundPlan::EMPTY;
    let build = PhaseView::Build(session::view::BuildView {
        round: 3,
        timer_left_ms: Some(30_000),
        stage: session::view::BuildStage::Planning,
        plan: &NO_PLAN,
        skip_clicked: false,
        own_sold: 0,
        can_undo: false,
        sells_left: 1,
        moves_left: 0,
        planning: None,
    });
    let mut harness = wasd_harness(sample.view(build, OnlineView::default()));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Build));
    harness
}

/// Every key taken over every frame since the last call.
fn taken(harness: &mut Harness<'_, Driver<'_>>) -> Vec<settings::KeyChord> {
    std::mem::take(&mut harness.state_mut().outputs)
        .into_iter()
        .flat_map(|out| out.keys_taken)
        .collect()
}

/// Section 12.10 (Q156): where Space activates, it presses a focused
/// button, so `game` is told it was taken and its binding does not fire;
/// with nothing focused it is left to its binding. The main menu is such a
/// place.
#[test]
fn q156_space_on_a_focused_button_is_taken() {
    let mut harness = wasd_harness(menu_view());
    harness.run_ok();
    harness.get_by_label("Upper").focus();
    harness.run_ok();
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(taken(&mut harness), vec![chord("Space")]);

    focus::clear(&harness.ctx);
    harness.run_ok();
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(taken(&mut harness), Vec::new());
}

/// The first item of the Build screen's shop.
const SHOP_ITEM: &str = "Chaff";

/// The draft edits among the commands of every frame so far.
fn draft_edits(harness: &Harness<'_, Driver<'_>>) -> Vec<Command> {
    commands(harness)
        .into_iter()
        .filter(|command| matches!(command, Command::Draft(_)))
        .collect()
}

/// Section 10.1 (W2) and section 10.5 (Q216): "the Build screen opens with
/// focus on the field".
#[test]
fn q216_the_build_screen_opens_with_focus_on_the_field() {
    let sample = SampleMatch::new();
    let harness = build_harness(&sample);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
}

/// Section 12.10 (Q216): "On the Build, Battle and Result screens Space
/// activates nothing: it never presses, toggles or steps the focused
/// control there, and its binding fires whatever has focus ... Enter still
/// activates." Space on a focused shop item buys nothing and is not listed
/// as taken, so `game` fires what Space is bound to; Enter buys.
#[test]
fn q216_space_on_build_buys_nothing_and_is_left_to_its_binding() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    harness.get_by_label(SHOP_ITEM).focus();
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some(SHOP_ITEM));
    taken(&mut harness);

    key(&mut harness, Key::Space);
    assert_eq!(draft_edits(&harness), Vec::new(), "Space buys nothing");
    assert_eq!(
        taken(&mut harness),
        Vec::new(),
        "and is left to its binding"
    );
    assert_eq!(focused_label(&harness).as_deref(), Some(SHOP_ITEM));

    key(&mut harness, Key::Enter);
    assert_eq!(draft_edits(&harness).len(), 1, "Enter still activates");
}

/// Section 12.10 (Q216): "With the setting "Arrow keys move packs" on
/// (section 12.11), Space activates on those three screens too, as
/// everywhere else", and then "its binding fires only while no such
/// control has focus (Q156)".
#[test]
fn q156_space_on_build_presses_with_arrow_keys_move_packs_on() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    harness
        .state_mut()
        .fixture
        .settings
        .controls
        .arrows_move_packs = true;
    harness.get_by_label(SHOP_ITEM).focus();
    harness.run_ok();
    taken(&mut harness);

    key(&mut harness, Key::Space);
    assert_eq!(draft_edits(&harness).len(), 1, "Space bought the pack");
    assert_eq!(taken(&mut harness), vec![chord("Space")]);

    // The field does not use Space, also with the setting on.
    harness.get_by_label("Field").focus();
    harness.run_ok();
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(draft_edits(&harness), Vec::new());
    assert_eq!(taken(&mut harness), Vec::new());
}

/// Section 12.10 (Q216): "a dialog or the escape menu open over one of
/// those three screens counts as a menu", so Space activates there: on
/// Resume, the escape menu's first control, it closes the menu.
#[test]
fn q216_space_activates_in_the_escape_menu_over_build() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert_eq!(focused_label(&harness).as_deref(), Some("Resume"));

    key(&mut harness, Key::Space);
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Build), "Space pressed Resume");
}

/// Section 10.5 (Q216) opens the Build screen on the field, but closing a
/// menu over it gives focus back to the control that had it (W6): the
/// screen coming back on top is not the screen opening.
#[test]
fn q216_resume_over_build_gives_focus_back_to_the_shop_item() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    harness.get_by_label(SHOP_ITEM).focus();
    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    assert_eq!(focused_label(&harness).as_deref(), Some("Resume"));

    key(&mut harness, Key::Enter);
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Build));
    assert_eq!(focused_label(&harness).as_deref(), Some(SHOP_ITEM));
}

/// Section 10.6, "Controls" (Q216): "the speed buttons ..., a focused
/// button pressed with Enter; Space recentres the camera also while a
/// button has focus, unless the setting "Arrow keys move packs" is on".
#[test]
fn q216_space_on_battle_does_not_press_a_focused_speed_button() {
    use protocol::message::BattleSpeed;
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let phase = || {
        PhaseView::Battle(session::view::BattleView {
            round: 3,
            attempt: 0,
            battle: &battle,
            previous_positions: &[],
            tick_fraction: session::view::TickFraction {
                numerator: 0,
                denominator: 1,
            },
            speed_in_use: BattleSpeed::X1,
        })
    };
    let speed_commands = |harness: &Harness<'_, Driver<'_>>| -> Vec<Command> {
        commands(harness)
            .into_iter()
            .filter(|command| matches!(command, Command::SetSpeed(_)))
            .collect()
    };

    let mut harness = harness(Driver::new(sample.view(phase(), OnlineView::default())));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Battle));
    // The speed buttons are one stop: Right steps from 1x, the player's
    // choice, to 2x.
    harness.get_by_label("1x").focus();
    harness.run_ok();
    key(&mut harness, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("2x"));
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(speed_commands(&harness), Vec::new());
    assert_eq!(taken(&mut harness), Vec::new());
    key(&mut harness, Key::Enter);
    assert_eq!(
        speed_commands(&harness),
        vec![Command::SetSpeed(BattleSpeed::X2)]
    );

    // With the setting on, Space presses the button as it did (Q156).
    let mut driver = Driver::new(sample.view(phase(), OnlineView::default()));
    driver.fixture.settings.controls.arrows_move_packs = true;
    let mut harness = self::harness(driver);
    harness.run_ok();
    harness.get_by_label("1x").focus();
    harness.run_ok();
    key(&mut harness, Key::ArrowRight);
    key(&mut harness, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("4x"));
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(
        speed_commands(&harness),
        vec![Command::SetSpeed(BattleSpeed::X4)]
    );
    assert_eq!(taken(&mut harness), vec![chord("Space")]);
}

/// Section 10.7, "Controls" (Q216): Continue is pressed with Enter; "Space
/// recentres the camera also while Continue has focus", unless the setting
/// "Arrow keys move packs" is on.
#[test]
fn q216_space_on_result_does_not_continue_and_enter_does() {
    use protocol::event::LpChange;
    use session::view::{Confirmation, ResultClock, ResultView};
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let result = sim::RoundResult {
        outcome: sim::RoundOutcome::Draw,
        winner_team: None,
        lp_losses: Vec::new(),
    };
    let lp = [
        LpChange {
            player: Slot(0),
            before: 2602,
            after: 2602,
        },
        LpChange {
            player: Slot(1),
            before: 2868,
            after: 2868,
        },
    ];
    let phase = || {
        PhaseView::Result(ResultView {
            round: 3,
            attempt: 0,
            battle: &battle,
            result: &result,
            lp: &lp,
            points: None,
            confirmation: Confirmation::Verified,
            damage: None,
            spent: &[],
            clock: ResultClock::Running { left_ms: 2_100 },
        })
    };
    let continues = |harness: &Harness<'_, Driver<'_>>| -> usize {
        commands(harness)
            .iter()
            .filter(|command| **command == Command::Continue)
            .count()
    };

    let mut harness = harness(Driver::new(sample.view(phase(), OnlineView::default())));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::RoundResult));
    assert_eq!(focused_label(&harness).as_deref(), Some("Continue"));
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(continues(&harness), 0, "Space does not continue");
    assert_eq!(taken(&mut harness), Vec::new());
    key(&mut harness, Key::Enter);
    assert_eq!(continues(&harness), 1, "Enter continues");

    // With the setting on, Space presses Continue as it did (Q156).
    let mut driver = Driver::new(sample.view(phase(), OnlineView::default()));
    driver.fixture.settings.controls.arrows_move_packs = true;
    let mut harness = self::harness(driver);
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Continue"));
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(continues(&harness), 1);
    assert_eq!(taken(&mut harness), vec![chord("Space")]);
}

/// Section 12.10 (Q153): the arrow keys belong to a focused group that uses
/// them, pressed or held, and only those of its axis; a button does not
/// use them. A frame in which no such key is pressed or held takes none.
#[test]
fn q153_a_focused_group_takes_its_arrow_keys() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    harness.get_by_label("One").focus();
    harness.run_ok();
    assert_eq!(taken(&mut harness), Vec::new(), "nothing pressed");
    key(&mut harness, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some("Two"));
    assert!(taken(&mut harness).contains(&chord("ArrowDown")));

    harness.key_down(Key::ArrowUp);
    harness.step();
    harness.step();
    let held = std::mem::take(&mut harness.state_mut().outputs);
    assert!(
        held.iter()
            .all(|out| out.keys_taken == vec![chord("ArrowUp")]),
        "held, every frame: {held:?}"
    );
    harness.key_up(Key::ArrowUp);
    harness.run_ok();
    taken(&mut harness);

    harness.get_by_label("Two").focus();
    harness.run_ok();
    taken(&mut harness);
    key(&mut harness, Key::ArrowLeft);
    assert!(
        !taken(&mut harness).contains(&chord("ArrowLeft")),
        "not its axis"
    );

    harness.get_by_label("Upper").focus();
    harness.run_ok();
    taken(&mut harness);
    key(&mut harness, Key::ArrowDown);
    assert!(
        !taken(&mut harness).contains(&chord("ArrowDown")),
        "a button"
    );
}

/// Section 5.4, step 1: while a text field has focus or a menu is open,
/// `game` produces no action from these keys anyway, so none is listed.
#[test]
fn section_5_4_no_keys_taken_in_a_text_field_or_a_menu() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    harness
        .ctx
        .memory_mut(|memory| memory.request_focus(egui::Id::unique("wasd_field")));
    harness.run_ok();
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(taken(&mut harness), Vec::new());

    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    taken(&mut harness);
    key(&mut harness, Key::Space);
    key(&mut harness, Key::ArrowDown);
    assert_eq!(taken(&mut harness), Vec::new());
}

/// Section 10.5, "Focus and the field": the field of the Build screen does
/// not use Space, which recentres the camera while it has focus.
#[test]
fn q156_space_in_the_field_is_left_to_the_camera() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    taken(&mut harness);
    key(&mut harness, Key::Space);
    assert_eq!(taken(&mut harness), Vec::new());
}

// ---------------------------------------------------------------------------
// The Units guide (section 10.15).
// ---------------------------------------------------------------------------

/// The Units icon that is drawn pressed in: the guide's own.
fn pressed_units_icon<'t>(harness: &'t Harness<'_, Driver<'_>>) -> egui_kittest::Node<'t> {
    harness
        .get_all_by_label("Units")
        .find(|node| node.accesskit_node().data().toggled() == Some(egui::accesskit::Toggled::True))
        .expect("the guide's pressed icon")
}

/// Section 10.15 and R11.6: the main menu's Units icon opens the guide over
/// the menu; Escape closes it and gives focus back to the icon; opened
/// again, its pressed icon closes it.
#[test]
fn section_10_15_the_main_menu_icon_opens_and_closes_the_guide() {
    let mut harness = harness(Driver::new(menu_view()));
    harness.run_ok();
    harness.get_by_label("Units").focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(top(&harness), Some(Screen::Units));
    assert!(last(&harness).menu_open, "W6: the guide is a menu");
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    assert_eq!(focused_label(&harness).as_deref(), Some("Units"));

    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(top(&harness), Some(Screen::Units));
    pressed_units_icon(&harness).click();
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::MainMenu));
}

/// Section 10.15 (Q232): the guide opens again on the kind last chosen.
#[test]
fn section_10_15_the_guide_keeps_the_chosen_kind() {
    let mut harness = harness(Driver::new(menu_view()));
    harness.run_ok();
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some("Scout"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(focused_label(&harness).as_deref(), Some("Scout"));
}

/// Section 10.15 (Q233): from the Build screen the guide opens over it and
/// closes when the session leaves Build; Escape over it closes the guide,
/// not opens the Escape menu.
#[test]
fn section_10_15_the_guide_over_build_closes_with_it() {
    let sample = SampleMatch::new();
    let mut harness = build_harness(&sample);
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(top(&harness), Some(Screen::Units));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(top(&harness), Some(Screen::Build));

    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(top(&harness), Some(Screen::Units));
    harness.state_mut().view = sample.view(game_over_phase(), OnlineView::default());
    harness.step();
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::GameOver));
    harness.step();
    assert_eq!(top(&harness), Some(Screen::GameOver));
}

/// Section 10.15: from the Escape menu the guide opens over the menu, its
/// closing returns to the menu, and it closes with the menu at Game over.
/// It does not pause or resume anything itself.
#[test]
fn section_10_15_the_guide_over_the_escape_menu() {
    let sample = SampleMatch::new();
    let mut view = sample.view(ban_phase(), OnlineView::default());
    set_mode(&mut view, PlayMode::AgainstAi);
    let mut harness = harness(Driver::new(view));
    harness.run_ok();
    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(top(&harness), Some(Screen::Units));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert_eq!(commands(&harness), [Command::SetPaused(true)]);

    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    let mut over = sample.view(game_over_phase(), OnlineView::default());
    set_mode(&mut over, PlayMode::AgainstAi);
    harness.state_mut().view = over;
    harness.step();
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::GameOver));
}

/// Section 10.15: the guide opens only from the main menu, the Escape menu
/// and the Build screen.
#[test]
fn section_10_15_the_guide_opens_only_where_its_icon_is() {
    let sample = SampleMatch::new();
    let mut harness = harness(Driver::new(sample.view(ban_phase(), OnlineView::default())));
    harness.run_ok();
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(top(&harness), Some(Screen::DraftBan));
}

// ---------------------------------------------------------------------------
// The measure switch of Round result and Game over (R18.14).
// ---------------------------------------------------------------------------

/// Presses Tab until the stop named `label` has focus.
fn tab_to(harness: &mut Harness<'_, Driver<'_>>, label: &str) {
    for _ in 0..40 {
        if focused_label(harness).as_deref() == Some(label) {
            return;
        }
        press(harness, Modifiers::NONE, Key::Tab);
    }
    panic!("Tab does not reach `{label}`");
}

/// Puts the measure switch on "Kills" with the keys, so focus is on it.
fn choose_kills(harness: &mut Harness<'_, Driver<'_>>) {
    tab_to(harness, "Dealt");
    press(harness, Modifiers::NONE, Key::ArrowRight);
    press(harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(harness).as_deref(), Some("Kills"));
}

/// One row of one pack: 1,200 dealt, 300 soaked, 4 kills.
fn striker_row() -> session::view::DamageRow {
    session::view::DamageRow {
        owner: Slot(0),
        kind: sim::UnitKind::Striker,
        packs: vec![session::view::PackDamage {
            pack: sim::PackId(1),
            damage_dealt: 1_200 << 16,
            damage_soaked: 300 << 16,
            kills: 4,
        }],
    }
}

/// Section 10.7 (R18.14): the switch "starts on "Dealt" each time the
/// screen opens", and the choice lasts for the screen: the Escape menu
/// closing over the Result screen is not an opening, so the choice stays
/// and focus goes back to the switch (R11.6). The next round's result, a
/// replayed attempt's, and the same round's of another match start on
/// "Dealt".
#[test]
fn r18_14_the_result_screens_measure_outlasts_a_menu_and_not_the_round() {
    use protocol::event::LpChange;
    use session::view::{Confirmation, ResultClock, ResultView};
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let result = sim::RoundResult {
        outcome: sim::RoundOutcome::Draw,
        winner_team: None,
        lp_losses: Vec::new(),
    };
    let lp = [0, 1].map(|slot| LpChange {
        player: Slot(slot),
        before: 2602,
        after: 2602,
    });
    let rows = [striker_row()];
    let phase = |round, attempt| {
        PhaseView::Result(ResultView {
            round,
            attempt,
            battle: &battle,
            result: &result,
            lp: &lp,
            points: None,
            confirmation: Confirmation::Verified,
            damage: Some(&rows),
            spent: &[],
            clock: ResultClock::Running { left_ms: 2_100 },
        })
    };
    let view = |round, attempt| sample.view(phase(round, attempt), OnlineView::default());

    let mut harness = harness(Driver::new(view(3, 0)));
    harness.run_ok();
    assert!(shows(&harness, "Damage dealt this round"));
    choose_kills(&mut harness);
    assert!(shows(&harness, "Kills this round"));

    // The Escape menu opens over the screen and closes again. Asked for as
    // a screen asks, since the Escape key itself takes focus from a
    // control before the router can remember it.
    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert_eq!(focused_label(&harness).as_deref(), Some("Resume"));
    key(&mut harness, Key::Enter);
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::RoundResult));
    assert!(shows(&harness, "Kills this round"), "the choice is kept");
    assert!(!shows(&harness, "Damage dealt this round"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Kills"));

    // The next round's result starts on "Dealt"; so does a replayed
    // attempt's.
    harness.state_mut().view = view(4, 0);
    harness.run_ok();
    assert!(shows(&harness, "Damage dealt this round"));
    choose_kills(&mut harness);
    harness.state_mut().view = view(4, 1);
    harness.run_ok();
    assert!(shows(&harness, "Damage dealt this round"));

    // Another match's result of the same round and attempt (or the same
    // replay watched again) is a new opening too: the session's place was
    // elsewhere in between.
    choose_kills(&mut harness);
    harness.state_mut().view = sample.view(ban_phase(), OnlineView::default());
    harness.run_ok();
    harness.state_mut().view = view(4, 1);
    harness.run_ok();
    assert!(shows(&harness, "Damage dealt this round"));
    assert!(!shows(&harness, "Kills this round"));
}

/// Section 10.8 (R18.14): Game over's switch follows section 10.7's:
/// Settings or the Feedback screen closing over Game over is not an
/// opening, so the choice stays and focus goes back to the switch; the
/// next match's Game over starts on "Dealt".
#[test]
fn r18_14_game_overs_measure_outlasts_settings_and_feedback_and_not_the_match() {
    use session::view::{PlayerRoundStatistics, RoundStatistics};
    let sample = SampleMatch::new();
    let statistics = [RoundStatistics {
        round: 1,
        players: [0, 1]
            .map(|slot| PlayerRoundStatistics {
                slot: Slot(slot),
                army_value: 200,
                unit_gold: 200,
                tech_gold: 0,
                level_gold: 0,
                card_gold: 0,
                gold_from_cards: 0,
            })
            .to_vec(),
        damage: Some(vec![striker_row()]),
    }];
    let over = || {
        let PhaseView::GameOver(over) = game_over_phase() else {
            unreachable!("a Game over phase");
        };
        sample.view(
            PhaseView::GameOver(GameOverView {
                statistics: &statistics,
                ..over
            }),
            OnlineView::default(),
        )
    };

    let mut harness = harness(Driver::new(over()));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::GameOver));
    assert!(shows(&harness, "Damage dealt by unit kind"));
    choose_kills(&mut harness);
    assert!(shows(&harness, "Kills by unit kind"));

    for screen in [Screen::Settings, Screen::Feedback] {
        ask(&mut harness, ScreenRequest::Open(screen));
        assert_eq!(top(&harness), Some(screen));
        ask(&mut harness, ScreenRequest::Close);
        assert_eq!(top(&harness), Some(Screen::GameOver));
        assert!(
            shows(&harness, "Kills by unit kind"),
            "the choice is kept after {screen:?}"
        );
        assert_eq!(
            focused_label(&harness).as_deref(),
            Some("Kills"),
            "after {screen:?}"
        );
    }

    // A rematch: the next match's Game over starts on "Dealt".
    harness.state_mut().view = sample.view(ban_phase(), OnlineView::default());
    harness.run_ok();
    harness.state_mut().view = over();
    harness.run_ok();
    assert!(shows(&harness, "Damage dealt by unit kind"));
    assert!(!shows(&harness, "Kills by unit kind"));
}
