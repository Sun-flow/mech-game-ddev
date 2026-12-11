//! Tests of the Feedback screen against SPECS.md section 10.14 (with 10.1
//! and 11).

use egui::{Event, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::feedback::{
    AttachmentType, FeedbackKind, FeedbackScreen, Ratings, Repeats, Severity,
};
use session::view::{OnlineView, Place, View};

use super::*;
use crate::base::access::harness::{
    Fixture, Shown, check_screen, focused_stop, press, screen_harness, small_targets, tab_cycle,
    unnamed_controls,
};
use crate::base::context::ScreenRequest;
use crate::base::scale::{self, SMALLEST_WINDOW};
use crate::frame::{FeedbackSave, FeedbackStatus, OfferedFile};
use crate::screens::draft_ban::tests::{Driven, drive, focused, shows, shows_part, stops};

const FILE: &str = "feedback-20261211-101507.json";

fn menu_view() -> View<'static> {
    View {
        place: Place::Menu,
        online: OnlineView::default(),
    }
}

/// Files as `game` offers them for a match: the match file, a report, and
/// one day's logs, the diagnostics log holding network addresses.
fn offered() -> &'static [OfferedFile] {
    let files = vec![
        OfferedFile {
            kind: AttachmentType::Match,
            name: "match-20261211-101500-0a010203.mgm".to_string(),
            bytes: 2_049,
            holds_addresses: false,
        },
        OfferedFile {
            kind: AttachmentType::Report,
            name: "mismatch-0a010203-r1-a0.json".to_string(),
            bytes: 1_024,
            holds_addresses: false,
        },
        OfferedFile {
            kind: AttachmentType::Events,
            name: "events-20261211-main.jsonl".to_string(),
            bytes: 1,
            holds_addresses: false,
        },
        OfferedFile {
            kind: AttachmentType::Diagnostics,
            name: "diag-20261211-main.log".to_string(),
            bytes: 10_000,
            holds_addresses: true,
        },
    ];
    Box::leak(files.into_boxed_slice())
}

fn with_feedback(status: FeedbackStatus<'static>) -> Fixture {
    let mut fixture = Fixture::default();
    fixture.app.feedback = status;
    fixture
}

fn with_offered() -> Fixture {
    with_feedback(FeedbackStatus {
        offered: offered(),
        ..FeedbackStatus::default()
    })
}

fn saved(bytes: u64) -> Fixture {
    with_feedback(FeedbackStatus {
        offered: offered(),
        save: FeedbackSave::Saved { file: FILE, bytes },
        browser_failed: false,
    })
}

type Form<'a> = Harness<'a, Shown<Driven<State>>>;

/// A window tall enough for the whole form, so that a test clicks any
/// control without scrolling to it; the checks of R11.8 use the smallest.
const TALL_WINDOW: egui::Vec2 = egui::vec2(1_280.0, 2_400.0);

/// A harness at 100% showing the form with `opening` as its state.
fn form<'a>(view: &'a View<'a>, fixture: Fixture, opening: State) -> Form<'a> {
    let driven = Driven {
        state: opening,
        ..Driven::default()
    };
    let mut harness = screen_harness(view, fixture, 100, TALL_WINDOW, driven, drive(show));
    harness.run_ok();
    harness
}

fn opening() -> State {
    State::opening(FeedbackScreen::Build, false)
}

fn click(harness: &mut Form<'_>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_ok();
}

/// Clicks the choice `label` of a group: "Balance" is also a rating row's
/// name.
fn choose(harness: &mut Form<'_>, label: &str) {
    harness
        .get_by_role_and_label(egui::accesskit::Role::RadioButton, label)
        .click();
    harness.run_ok();
}

fn requests(harness: &Form<'_>) -> Vec<AppRequest> {
    harness.state().state.requests.clone()
}

fn closed(harness: &Form<'_>) -> bool {
    harness
        .state()
        .state
        .screens
        .contains(&ScreenRequest::Close)
}

fn is_disabled(harness: &Form<'_>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_disabled()
}

fn saved_answers(harness: &Form<'_>) -> Option<FeedbackAnswers> {
    requests(harness)
        .into_iter()
        .find_map(|request| match request {
            AppRequest::SaveFeedback(answers) => Some(*answers),
            _ => None,
        })
}

/// Types `text` into the field that has focus.
fn type_text(harness: &mut Form<'_>, text: &str) {
    harness.event(Event::Text(text.to_string()));
    harness.run_ok();
}

// ---------------------------------------------------------------------------
// R11.8.
// ---------------------------------------------------------------------------

/// The checks of R11.8 (b, c) and section 10.13 with `fixture`.
fn check_with(view: &View<'_>, fixture: &Fixture, make_state: impl Fn() -> State) {
    let mut problems = Vec::new();
    for scale_percent in scale::every_scale().filter(|percent| percent % 25 == 0) {
        let mut harness = screen_harness(
            view,
            fixture.clone(),
            scale_percent,
            SMALLEST_WINDOW,
            make_state(),
            show,
        );
        harness.run_ok();
        if scale_percent == 100 {
            problems.extend(unnamed_controls(&harness));
        }
        problems.extend(small_targets(&harness));
        if let Err(problem) = tab_cycle(&mut harness) {
            problems.push(format!("{scale_percent}%: {problem}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// R11.8: the form as it opens, with no file and with files offered, for a
/// problem, saving and saved, passes the checks.
#[test]
fn r11_8_the_form_passes_the_checks() {
    let view = menu_view();
    check_screen(&view, opening, show);
    check_with(&view, &with_offered(), opening);
    check_with(&view, &with_offered(), || {
        State::opening(FeedbackScreen::Other, true)
    });
    check_with(
        &view,
        &with_feedback(FeedbackStatus {
            offered: offered(),
            save: FeedbackSave::Saving,
            browser_failed: false,
        }),
        opening,
    );
    check_with(&view, &saved(5_000), opening);
    check_with(&view, &saved(30_000_000), opening);
}

// ---------------------------------------------------------------------------
// Contents and defaults.
// ---------------------------------------------------------------------------

/// The heading, the line under it, and the stops in their order: About,
/// How bad and How often disabled until a problem is chosen, Where, the six
/// ratings, the two texts, the boxes, Save and Cancel.
#[test]
fn section_10_14_the_contents_in_order() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert!(shows(&harness, "Feedback"));
    assert!(shows(
        &harness,
        "The game sends nothing. It saves a file, and you choose how to send it."
    ));
    for label in [
        "About",
        "How bad",
        "Where",
        "How often",
        "How is it so far? (optional)",
    ] {
        assert!(shows(&harness, label), "{label}");
    }
    assert_eq!(
        stops(&mut harness),
        [
            "Bug",
            "Build",
            "Balance: Skip",
            "Feel: Skip",
            "Interface: Skip",
            "Look: Skip",
            "Performance: Skip",
            "Fun: Skip",
            "What do you think",
            "What would make it better",
            "Match file: match-20261211-101500-0a010203.mgm (3 KB)",
            "Mismatch report: mismatch-0a010203-r1-a0.json (1 KB)",
            "Event log: events-20261211-main.jsonl (1 KB)",
            "Diagnostics log: diag-20261211-main.log (10 KB)",
            "Settings (without your name)",
            "Cancel",
        ]
    );
    assert!(shows(
        &harness,
        "Please write no names, addresses or other personal details."
    ));
}

/// About's nine choices, the four problems then the five kinds of
/// feedback; "Feel" names what it covers.
#[test]
fn section_10_14_about_offers_problems_and_feedback() {
    let view = menu_view();
    let harness = form(&view, with_offered(), opening());
    for name in [
        "Bug",
        "Crash or freeze",
        "Connection or results",
        "Slow or stuttering",
        "Balance",
        "Feel",
        "Interface",
        "Idea",
        "General",
        "Problems",
    ] {
        assert!(shows(&harness, name), "{name}");
    }
    assert!(harness.query_all_by_label("Feedback").count() >= 2);
    // Every How bad, Where and How often choice.
    for name in [
        "Can't play",
        "Wrong, but I can play",
        "A problem with a way round",
        "Only looks wrong",
        "Not sure",
        "Main menu",
        "Lobby",
        "Draft/ban",
        "Round result",
        "Game over",
        "Replay",
        "Somewhere else",
        "The whole game",
        "Every time",
        "Sometimes",
        "Once",
        "Not tried again",
        "Balance: 1, Poor",
        "Balance: 5, Great",
        "Fun: 3",
    ] {
        assert!(shows(&harness, name), "{name}");
    }
}

/// Every offered file is ticked except a diagnostics log that holds network
/// addresses, which carries the words "Holds network addresses"; the
/// settings box is ticked.
#[test]
fn section_10_14_the_boxes_and_their_defaults() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert!(shows(&harness, "Holds network addresses"));
    choose(&mut harness, "Bug");
    click(&mut harness, "Save");
    let answers = saved_answers(&harness).expect("Save asks game to save");
    assert_eq!(answers.attach, [true, true, true, false]);
    assert!(answers.settings);
}

/// With no file to offer, only the settings box and "No logs to attach."
#[test]
fn section_10_14_no_logs_to_attach() {
    let view = menu_view();
    let harness = form(&view, Fixture::default(), opening());
    assert!(shows(&harness, "No logs to attach."));
    assert!(shows(&harness, "Settings (without your name)"));
    assert!(!shows_part(&harness, "Event log"));
}

/// The defaults: nothing chosen, How bad "Not sure", How often "Not tried
/// again", every rating "Skip", empty texts, Where the screen opened over.
#[test]
fn section_10_14_the_defaults_saved_as_they_are() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Bug");
    click(&mut harness, "Save");
    assert_eq!(
        saved_answers(&harness),
        Some(FeedbackAnswers {
            kind: FeedbackKind::Bug,
            severity: None,
            screen: FeedbackScreen::Build,
            repeats: Some(Repeats::NotTried),
            ratings: Ratings::default(),
            details: String::new(),
            wanted: String::new(),
            attach: vec![true, true, true, false],
            settings: true,
        })
    );
}

/// From the crash offer: About "Crash or freeze" and Where "Somewhere
/// else".
#[test]
fn section_10_14_the_crash_offer_opens_on_crash_or_freeze() {
    let view = menu_view();
    let mut harness = form(
        &view,
        with_offered(),
        State::opening(FeedbackScreen::MainMenu, true),
    );
    assert!(!is_disabled(&harness, "Save"));
    click(&mut harness, "Save");
    let answers = saved_answers(&harness).expect("saved");
    assert_eq!(answers.kind, FeedbackKind::Crash);
    assert_eq!(answers.screen, FeedbackScreen::Other);
}

// ---------------------------------------------------------------------------
// Choosing.
// ---------------------------------------------------------------------------

/// Not ready: Save is disabled until About is chosen, with the tooltip
/// "Choose what this is about first".
#[test]
fn section_10_14_save_waits_for_about() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert!(is_disabled(&harness, "Save"));
    click(&mut harness, "Save");
    assert!(saved_answers(&harness).is_none());
    harness
        .ctx
        .all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
    harness.get_by_label("Save").hover();
    harness.run_ok();
    harness.run_ok();
    assert!(shows(&harness, "Choose what this is about first"));
    choose(&mut harness, "Idea");
    assert!(!is_disabled(&harness, "Save"));
}

/// How bad and How often are enabled only for the four problems, and
/// changing About keeps what was typed; only the labels change.
#[test]
fn section_10_14_problems_enable_how_bad_and_how_often_and_change_the_labels() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert!(is_disabled(&harness, "Not sure"));
    assert!(is_disabled(&harness, "Not tried again"));
    harness.state_mut().state.state.answers.details = "Typed first".to_string();
    harness.state_mut().state.state.answers.wanted = "Typed second".to_string();
    choose(&mut harness, "Bug");
    assert!(!is_disabled(&harness, "Not sure"));
    assert!(!is_disabled(&harness, "Not tried again"));
    assert!(shows(&harness, "What happened"));
    assert!(shows(&harness, "What you expected"));
    assert!(!shows(&harness, "What do you think"));
    choose(&mut harness, "Balance");
    assert!(is_disabled(&harness, "Not sure"));
    assert!(shows(&harness, "What do you think"));
    assert!(shows(&harness, "What would make it better"));
    assert_eq!(harness.state().state.state.answers.details, "Typed first");
    assert_eq!(harness.state().state.state.answers.wanted, "Typed second");
}

/// Each choice by a click, and a rating, go into the answers.
#[test]
fn section_10_14_choices_go_into_the_answers() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Slow or stuttering");
    choose(&mut harness, "Wrong, but I can play");
    choose(&mut harness, "Battle");
    choose(&mut harness, "Every time");
    choose(&mut harness, "Balance: 1, Poor");
    choose(&mut harness, "Fun: 5, Great");
    choose(&mut harness, "Look: 3");
    click(
        &mut harness,
        "Diagnostics log: diag-20261211-main.log (10 KB)",
    );
    click(&mut harness, "Event log: events-20261211-main.jsonl (1 KB)");
    click(&mut harness, "Settings (without your name)");
    click(&mut harness, "Save");
    let answers = saved_answers(&harness).expect("saved");
    assert_eq!(answers.kind, FeedbackKind::Perf);
    assert_eq!(answers.severity, Some(Severity::Sev2));
    assert_eq!(answers.screen, FeedbackScreen::Battle);
    assert_eq!(answers.repeats, Some(Repeats::Always));
    assert_eq!(
        answers.ratings,
        Ratings {
            balance: Some(1),
            look: Some(3),
            fun: Some(5),
            ..Ratings::default()
        }
    );
    assert_eq!(answers.attach, [true, true, false, true]);
    assert!(!answers.settings);
}

/// The arrow keys move inside a group and choose (sections 10.1, 10.14);
/// Tab leaves it.
#[test]
fn section_10_14_the_arrow_keys_choose_inside_a_group() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert_eq!(focused(&harness).as_deref(), Some("Bug"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused(&harness).as_deref(), Some("Connection or results"));
    assert_eq!(
        harness.state().state.state.answers.kind,
        Some(FeedbackKind::Net)
    );
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Not sure"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(
        harness.state().state.state.answers.severity,
        Some(Severity::Sev4)
    );
}

// ---------------------------------------------------------------------------
// The texts.
// ---------------------------------------------------------------------------

/// The first text takes up to 1,000 characters and shows its count from
/// 900 on; the second up to 500, from 450. Enter starts a new line; Tab
/// leaves the field.
#[test]
fn section_10_14_the_texts_their_limits_and_counts() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    harness.state_mut().state.state.answers.details = "a".repeat(899);
    harness.run_ok();
    assert!(!shows_part(&harness, "of 1000 characters"));
    harness.state_mut().state.state.answers.details = "a".repeat(900);
    harness.run_ok();
    assert!(shows(&harness, "900 of 1000 characters"));
    harness.state_mut().state.state.answers.wanted = "b".repeat(449);
    harness.run_ok();
    assert!(!shows_part(&harness, "of 500 characters"));
    harness.state_mut().state.state.answers.wanted = "b".repeat(450);
    harness.run_ok();
    assert!(shows(&harness, "450 of 500 characters"));

    harness.state_mut().state.state.answers.details = "a".repeat(998);
    harness.run_ok();
    click(&mut harness, "What do you think");
    harness.get_by_label("What do you think").focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    type_text(&mut harness, "xyz");
    let details = harness.state().state.state.answers.details.clone();
    assert_eq!(details.chars().count(), 1000);
    assert!(details.contains('\n'));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused(&harness).as_deref(),
        Some("What would make it better")
    );
    harness.state_mut().state.state.answers.wanted = "b".repeat(499);
    harness.run_ok();
    type_text(&mut harness, "cd");
    assert_eq!(
        harness.state().state.state.answers.wanted.chars().count(),
        500
    );
}

// ---------------------------------------------------------------------------
// States.
// ---------------------------------------------------------------------------

/// Saving: "Saving..." with Save and Cancel disabled, from the press of
/// Save until `game` says how it went; Escape does nothing.
#[test]
fn section_10_14_saving() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "General");
    click(&mut harness, "Save");
    assert!(shows(&harness, "Saving..."));
    assert!(is_disabled(&harness, "Save"));
    assert!(is_disabled(&harness, "Cancel"));
    let mut harness = form(
        &view,
        with_feedback(FeedbackStatus {
            offered: offered(),
            save: FeedbackSave::Saving,
            browser_failed: false,
        }),
        opening(),
    );
    assert!(shows(&harness, "Saving..."));
    assert!(is_disabled(&harness, "Save"));
    assert!(is_disabled(&harness, "Cancel"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!closed(&harness));
    assert!(!shows(&harness, "Discard this feedback?"));
}

/// Saved: the message names the file and its size; Save and Cancel give
/// way to "Send on GitHub", "Send it myself" and Done, with focus on "Send
/// on GitHub"; either can be pressed, and again; Done returns.
#[test]
fn section_10_14_saved() {
    let view = menu_view();
    let mut harness = form(&view, saved(5_000), opening());
    harness.run_ok();
    assert!(shows(
        &harness,
        "Saved as feedback-20261211-101507.json (5 KB). How do you want to send it?"
    ));
    assert!(!shows(&harness, "Save"));
    assert!(!shows(&harness, "Cancel"));
    assert_eq!(focused(&harness).as_deref(), Some("Send on GitHub"));
    assert!(shows(
        &harness,
        "Opens a public page in your browser. Your GitHub name shows with what you post. Drag feedback-20261211-101507.json into it."
    ));
    assert!(shows(
        &harness,
        "Shows the file. Send it the way your build's instructions say, for example attached to an email or a message."
    ));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    click(&mut harness, "Send it myself");
    click(&mut harness, "Send on GitHub");
    assert_eq!(
        requests(&harness),
        [
            AppRequest::SendFeedbackOnGitHub,
            AppRequest::ShowFeedbackFile,
            AppRequest::SendFeedbackOnGitHub,
        ]
    );
    assert!(!closed(&harness));
    click(&mut harness, "Done");
    assert!(closed(&harness));

    // Escape is Done's key once saved.
    let mut harness = form(&view, saved(5_000), opening());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(closed(&harness));
    assert!(!shows(&harness, "Discard this feedback?"));
}

/// Saved over 25 MB: "Send on GitHub" is disabled with its note.
#[test]
fn section_10_14_a_file_too_large_for_github() {
    let view = menu_view();
    let harness = form(&view, saved(GITHUB_FILE_LIMIT), opening());
    assert!(!is_disabled(&harness, "Send on GitHub"));
    let mut harness = form(&view, saved(GITHUB_FILE_LIMIT + 1), opening());
    harness.run_ok();
    assert!(is_disabled(&harness, "Send on GitHub"));
    assert!(shows(
        &harness,
        "Too large for a GitHub issue. Send it yourself."
    ));
    assert_eq!(focused(&harness).as_deref(), Some("Send it myself"));
}

/// The browser could not be started: "Could not open the browser."
#[test]
fn section_10_14_the_browser_could_not_be_started() {
    let view = menu_view();
    let harness = form(
        &view,
        with_feedback(FeedbackStatus {
            offered: offered(),
            save: FeedbackSave::Saved {
                file: FILE,
                bytes: 10,
            },
            browser_failed: true,
        }),
        opening(),
    );
    assert!(shows(&harness, "Could not open the browser."));
}

/// Not saved: "The file could not be saved."; the answers stay and Save
/// can be pressed again.
#[test]
fn section_10_14_not_saved() {
    let view = menu_view();
    let mut state = opening();
    state.answers.kind = Some(FeedbackKind::Idea);
    state.answers.details = "kept".to_string();
    let mut harness = form(
        &view,
        with_feedback(FeedbackStatus {
            offered: offered(),
            save: FeedbackSave::NotSaved,
            browser_failed: false,
        }),
        state,
    );
    assert!(shows(&harness, "The file could not be saved."));
    assert!(!is_disabled(&harness, "Save"));
    click(&mut harness, "Save");
    let answers = saved_answers(&harness).expect("saved again");
    assert_eq!(answers.kind, FeedbackKind::Idea);
    assert_eq!(answers.details, "kept");
    // `game` answered before the next frame: that save failed too, and the
    // form says so again rather than "Saving..." for ever.
    harness.run_ok();
    assert!(shows(&harness, "The file could not be saved."));
    assert!(!shows(&harness, "Saving..."));
    assert!(!is_disabled(&harness, "Save"));
}

/// Cancel or Escape with nothing given returns at once; after a choice or
/// some text it asks "Discard this feedback?" with focus on "Keep
/// editing", which keeps the form; Discard returns.
#[test]
fn section_10_14_leaving_with_answers_asks_first() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    click(&mut harness, "Cancel");
    assert!(closed(&harness));
    let mut harness = form(&view, with_offered(), opening());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(closed(&harness));

    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Feel");
    click(&mut harness, "Cancel");
    harness.run_ok();
    assert!(!closed(&harness));
    assert!(shows(&harness, "Discard this feedback?"));
    assert_eq!(focused(&harness).as_deref(), Some("Keep editing"));
    click(&mut harness, "Keep editing");
    assert!(!shows(&harness, "Discard this feedback?"));
    assert!(!closed(&harness));
    assert_eq!(
        harness.state().state.state.answers.kind,
        Some(FeedbackKind::Feel)
    );
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.run_ok();
    assert!(shows(&harness, "Discard this feedback?"));
    // Escape answers the question with its safe button.
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!shows(&harness, "Discard this feedback?"));
    assert!(!closed(&harness));
    click(&mut harness, "Cancel");
    harness.run_ok();
    click(&mut harness, "Discard");
    assert!(closed(&harness));

    // Some text alone also asks.
    let mut harness = form(&view, with_offered(), opening());
    harness.state_mut().state.state.answers.wanted = "x".to_string();
    click(&mut harness, "Cancel");
    harness.run_ok();
    assert!(shows(&harness, "Discard this feedback?"));
}

/// The screen counts as a menu: nothing of it reaches the game.
#[test]
fn section_10_14_the_form_is_a_menu() {
    let view = menu_view();
    let harness = form(&view, with_offered(), opening());
    assert!(harness.state().state.menu_open);
    let stop = focused_stop(&harness).expect("focus on the first control");
    assert_eq!(stop.label, "Bug");
}
