//! Tests of the Feedback screen against SPECS.md section 10.14 (with 10.1,
//! 10.2 and 11) and the readings of package 60's answered questions (P60.4,
//! P60.5).

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::feedback::{
    AttachmentType, FeedbackForm, FeedbackKind, FeedbackScreen, Ratings, Repeats, Severity,
};
use session::view::View;
use sim::UnitKind;

use super::*;
use crate::base::access::harness::{
    Checks, Driven, Fixture, Shown, check_screen_with, click, drive, focused_label, focused_stop,
    menu_view, press, screen_harness, shows, shows_part, stops,
};
use crate::base::context::ScreenRequest;
use crate::frame::{FeedbackSave, FeedbackStatus, OfferedFile, UiInput};

const FILE: &str = "feedback-20261211-101507.json";
const MATCH_BOX: &str = "Match file: match-20261211-101500-0a010203.mgm (3 KB)";
const REPORT_BOX: &str = "Mismatch report: mismatch-0a010203-r1-a0.json (1 KB)";
const EVENTS_BOX: &str = "Event log: events-20261211-main.jsonl (1 KB)";
const DIAG_BOX: &str = "Diagnostics log: diag-20261211-main.log (10 KB)";
const SETTINGS_BOX_NAME: &str = "Settings (without your name)";
const INTRO_LINE: &str = "Send uploads your answers and the files you tick to the game's developers. Nothing is sent until you press Send.";
const NO_SERVICE_LINE: &str =
    "The game sends nothing. It saves a file, and you choose how to send it.";
const GITHUB_WORDS: &str = "Opens a public page in your browser. Your GitHub name shows with what you post. Drag feedback-20261211-101507.json into it.";
const MYSELF_WORDS: &str = "Shows the file. Send it the way your build's instructions say, for example attached to an email or a message.";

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

/// A build with a service address, the files offered, and the save as
/// `save` says.
fn with_save(save: FeedbackSave<'static>) -> Fixture {
    let mut fixture = Fixture::default();
    fixture.app.feedback = FeedbackStatus {
        offered: offered(),
        save,
        browser_failed: false,
        can_send: true,
    };
    fixture
}

fn with_offered() -> Fixture {
    with_save(FeedbackSave::Idle)
}

/// A build whose service address is empty (R18.16).
fn without_service(save: FeedbackSave<'static>) -> Fixture {
    let mut fixture = with_save(save);
    fixture.app.feedback.can_send = false;
    fixture
}

fn saved(bytes: u64) -> Fixture {
    with_save(FeedbackSave::Saved { file: FILE, bytes })
}

fn not_sent() -> Fixture {
    with_save(FeedbackSave::NotSent {
        file: FILE,
        bytes: 5_000,
    })
}

fn too_large(bytes: u64) -> Fixture {
    with_save(FeedbackSave::TooLarge { file: FILE, bytes })
}

type Form<'a> = Harness<'a, Shown<Driven<State>>>;

/// A window tall enough for the whole form, so that a test clicks any
/// control without scrolling to it; the checks of R11.8 use the smallest.
const TALL_WINDOW: egui::Vec2 = egui::vec2(1_280.0, 2_400.0);

/// A harness at 100% showing the screen with `opening` as its state.
fn form<'a>(view: &'a View<'a>, fixture: Fixture, opening: State) -> Form<'a> {
    let driven = Driven {
        state: opening,
        ..Driven::default()
    };
    let mut harness = screen_harness(view, fixture, 100, TALL_WINDOW, driven, drive(show));
    harness.run_ok();
    harness
}

/// The screen as it opens over the Build screen.
fn opening() -> State {
    State::opening(FeedbackScreen::Build, false)
}

/// The screen as it opens, changed to `form`.
fn opening_on(form: FeedbackForm) -> State {
    let mut state = opening();
    state.form = Some(form);
    state.form_group = Group::starting_at(form as usize);
    state
}

fn on_balance() -> State {
    opening_on(FeedbackForm::Balance)
}

fn on_problem() -> State {
    opening_on(FeedbackForm::Problem)
}

/// The problem form with About chosen, so that it can be sent.
fn a_bug() -> State {
    let mut state = on_problem();
    state.problem.kind = Some(FeedbackKind::Bug);
    state
}

/// The experience form with one answer, so that it can be sent.
fn an_experience() -> State {
    let mut state = opening();
    state.experience.enjoyed = "The battles".to_string();
    state
}

/// Clicks the choice `label` of a group.
fn choose(harness: &mut Form<'_>, label: &str) {
    harness
        .get_by_role_and_label(Role::RadioButton, label)
        .click();
    harness.run_ok();
}

fn the<'h>(harness: &'h Form<'_>) -> &'h State {
    &harness.state().state.state
}

fn the_mut<'h>(harness: &'h mut Form<'_>) -> &'h mut State {
    &mut harness.state_mut().state.state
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

/// The answers Send handed to `game`, when it was pressed.
fn sent_answers(harness: &Form<'_>) -> Option<FeedbackAnswers> {
    requests(harness)
        .into_iter()
        .find_map(|request| match request {
            AppRequest::SendFeedback(answers) => Some(*answers),
            _ => None,
        })
}

/// The answers "Save only" handed to `game`, when it was pressed.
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

/// Shows the tooltip of the control `label` and says whether it reads
/// `words`.
fn tooltip_reads(harness: &mut Form<'_>, label: &str, words: &str) -> bool {
    harness
        .ctx
        .all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
    harness.get_by_label(label).hover();
    harness.run_ok();
    harness.run_ok();
    shows(harness, words)
}

/// The answers of a form with nothing given, opened over the Build screen
/// with the offered files' starting ticks of the experience and balance
/// forms.
fn blank_answers(form: FeedbackForm, kind: FeedbackKind) -> FeedbackAnswers {
    FeedbackAnswers {
        form,
        kind,
        severity: None,
        screen: FeedbackScreen::Build,
        repeats: None,
        ratings: Ratings::default(),
        details: String::new(),
        wanted: String::new(),
        enjoyed: String::new(),
        frustrated: String::new(),
        too_strong: Vec::new(),
        too_weak: Vec::new(),
        attach: vec![true, false, false, false],
        settings: true,
    }
}

// ---------------------------------------------------------------------------
// R11.8.
// ---------------------------------------------------------------------------

/// R11.8: each form as it opens, with no file and with files offered, and
/// every state after Send and "Save only", passes the checks.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let view = menu_view();
    let check_with = |fixture: &Fixture, make_state: fn() -> State| {
        check_screen_with(
            &view,
            fixture,
            Checks::SETTLED_AT_EVERY_QUARTER,
            make_state,
            show,
        );
    };
    for make_state in [opening, on_balance, on_problem, a_bug, an_experience] {
        check_with(&Fixture::default(), make_state);
        check_with(&with_offered(), make_state);
    }
    check_with(&with_offered(), || {
        State::opening(FeedbackScreen::Other, true)
    });
    check_with(&without_service(FeedbackSave::Idle), an_experience);
    for save in [
        FeedbackSave::Saving,
        FeedbackSave::Sending,
        FeedbackSave::Sent { file: FILE },
        FeedbackSave::NotSaved,
    ] {
        check_with(&with_save(save), an_experience);
    }
    check_with(&not_sent(), an_experience);
    check_with(&too_large(9_000_000), an_experience);
    check_with(&too_large(30_000_000), on_balance);
    check_with(&saved(5_000), a_bug);
    check_with(&saved(30_000_000), a_bug);
}

// ---------------------------------------------------------------------------
// Contents: the Form control and the three forms.
// ---------------------------------------------------------------------------

/// The heading, the line under it, the control "Form" with its three
/// choices, and the screen opening on "Your experience" with focus on it.
#[test]
fn section_10_14_the_heading_and_the_form_control() {
    let view = menu_view();
    let harness = form(&view, with_offered(), opening());
    assert!(shows(&harness, "Feedback"));
    assert!(shows(&harness, INTRO_LINE));
    assert!(!shows(&harness, NO_SERVICE_LINE));
    assert!(shows(&harness, "Form"));
    for name in ["Your experience", "Balance and units", "Report a problem"] {
        assert!(
            harness
                .query_by_role_and_label(Role::RadioButton, name)
                .is_some(),
            "{name}"
        );
    }
    assert_eq!(the(&harness).form_shown(), FeedbackForm::Experience);
    assert_eq!(focused_label(&harness).as_deref(), Some("Your experience"));
    assert!(harness.state().state.menu_open, "the screen is a menu");
    let stop = focused_stop(&harness).expect("focus on the first control");
    assert_eq!(stop.label, "Your experience");
}

/// "Your experience": the stops in the order of its table: Form, the six
/// ratings (Fun first), the four texts, the boxes, then the buttons. Send
/// and "Save only" are no stops until an answer is given.
#[test]
fn section_10_14_the_experience_form_in_order() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert!(shows(&harness, "How was it? (optional)"));
    assert_eq!(
        stops(&mut harness),
        [
            "Your experience",
            "Fun: Skip",
            "Feel: Skip",
            "Balance: Skip",
            "Interface: Skip",
            "Look: Skip",
            "Performance: Skip",
            "What did you enjoy?",
            "What frustrated or confused you?",
            "Anything specific about the game, the interface, balance or bugs?",
            "What would you like added or changed?",
            MATCH_BOX,
            REPORT_BOX,
            EVENTS_BOX,
            DIAG_BOX,
            SETTINGS_BOX_NAME,
            "Cancel",
        ]
    );
    // Each row offers 1 to 5, the number shown on each, 1 "Poor" and 5
    // "Great", and "Skip".
    for name in [
        "Fun: 1, Poor",
        "Fun: 2",
        "Fun: 3",
        "Fun: 4",
        "Fun: 5, Great",
        "Performance: 1, Poor",
        "Look: 5, Great",
    ] {
        assert!(shows(&harness, name), "{name}");
    }
    // The line about personal details stands once, under the first text.
    assert_eq!(
        harness
            .query_all_by_label("Please write no names, addresses or other personal details.")
            .count(),
        1
    );
    // Nothing of the other forms.
    for other in ["About", "How bad", "Which units felt too strong?"] {
        assert!(!shows(&harness, other), "{other}");
    }
}

/// "Balance and units": the two groups of kinds are one stop each, then the
/// two texts and the boxes. Each group has a box per kind, in the order of
/// section 12.1, named by the kind.
#[test]
fn section_10_14_the_balance_form_in_order() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_balance());
    assert!(shows(&harness, "Which units felt too strong?"));
    assert!(shows(&harness, "Which units felt too weak?"));
    assert_eq!(
        stops(&mut harness),
        [
            "Balance and units",
            "Too strong: Striker",
            "Too weak: Striker",
            "Why? Which matchups?",
            "What would you change?",
            MATCH_BOX,
            REPORT_BOX,
            EVENTS_BOX,
            DIAG_BOX,
            SETTINGS_BOX_NAME,
            "Cancel",
        ]
    );
    let names = [
        "Striker",
        "Sentinel",
        "Ranger",
        "Scout",
        "Bruiser",
        "Artillery",
        "Chaff",
        "Sniper",
        "Skirmisher",
        "Dragoon",
        "Berserker",
        "Shield",
        "Interceptor",
        "Echo",
        "Seeder",
        "Summoner",
    ];
    assert_eq!(names.len(), sim::UnitKind::COUNT);
    for group in ["Too strong", "Too weak"] {
        let mut tops_and_lefts = Vec::new();
        for name in names {
            let label = format!("{group}: {name}");
            let node = harness
                .query_by_role_and_label(Role::CheckBox, &label)
                .unwrap_or_else(|| panic!("{label}"));
            let rect = node.rect();
            tops_and_lefts.push((rect.top(), rect.left()));
        }
        // Three columns, filled row by row in the order of section 12.1.
        for (index, (top, left)) in tops_and_lefts.iter().enumerate() {
            let (first_top, first_left) = tops_and_lefts[index - index % 3];
            assert!(
                (top - first_top).abs() < 0.5,
                "{group} box {index}: its row"
            );
            let (_, column_left) = tops_and_lefts[index % 3];
            assert!(
                (left - column_left).abs() < 0.5,
                "{group} box {index}: its column"
            );
            if index % 3 > 0 {
                assert!(*left > first_left, "{group} box {index}");
            }
            if index >= 3 {
                assert!(*top > tops_and_lefts[index - 3].0, "{group} box {index}");
            }
        }
    }
    assert_eq!(
        harness
            .query_all_by_label("Please write no names, addresses or other personal details.")
            .count(),
        1
    );
    assert!(!shows(&harness, "How was it? (optional)"));
}

/// "Report a problem": About, How bad, Where, How often, the two texts and
/// the boxes; About offers the four problems only.
#[test]
fn section_10_14_the_problem_form_in_order() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_problem());
    for label in ["About", "How bad", "Where", "How often"] {
        assert!(shows(&harness, label), "{label}");
    }
    assert_eq!(
        stops(&mut harness),
        [
            "Report a problem",
            "Bug",
            "Not sure",
            "Build",
            "Not tried again",
            "What happened",
            "What you expected",
            MATCH_BOX,
            REPORT_BOX,
            EVENTS_BOX,
            DIAG_BOX,
            SETTINGS_BOX_NAME,
            "Cancel",
        ]
    );
    for name in [
        "Bug",
        "Crash or freeze",
        "Connection or results",
        "Slow or stuttering",
        "Can't play",
        "Wrong, but I can play",
        "A problem with a way round",
        "Only looks wrong",
        "Not sure",
        "Main menu",
        "Lobby",
        "Draft/ban",
        "Build",
        "Battle",
        "Round result",
        "Game over",
        "Settings",
        "Replay",
        "Somewhere else",
        "The whole game",
        "Every time",
        "Sometimes",
        "Once",
        "Not tried again",
    ] {
        assert!(
            harness
                .query_by_role_and_label(Role::RadioButton, name)
                .is_some(),
            "{name}"
        );
    }
    // The five feedback choices About once held are no longer on the
    // screen.
    for gone in ["Balance", "Feel", "Interface", "Idea", "General"] {
        assert!(
            harness
                .query_by_role_and_label(Role::RadioButton, gone)
                .is_none(),
            "{gone}"
        );
    }
}

/// Each form keeps its own answers while the screen is open, and changing
/// the form shows the other's.
#[test]
fn section_10_14_each_form_keeps_its_own_answers() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Fun: 4");
    the_mut(&mut harness).experience.details = "Experience text".to_string();
    choose(&mut harness, "Balance and units");
    assert_eq!(the(&harness).form_shown(), FeedbackForm::Balance);
    assert!(shows(&harness, "Which units felt too strong?"));
    assert!(!shows(&harness, "How was it? (optional)"));
    click(&mut harness, "Too weak: Chaff");
    the_mut(&mut harness).balance.details = "Balance text".to_string();
    choose(&mut harness, "Report a problem");
    assert!(shows(&harness, "What happened"));
    choose(&mut harness, "Connection or results");
    the_mut(&mut harness).problem.details = "Problem text".to_string();

    // Back and forth: every form still holds what it was given.
    choose(&mut harness, "Your experience");
    choose(&mut harness, "Balance and units");
    choose(&mut harness, "Report a problem");
    choose(&mut harness, "Your experience");
    let state = the(&harness);
    assert_eq!(state.experience.ratings.fun, Some(4));
    assert_eq!(state.experience.details, "Experience text");
    assert!(state.balance.too_weak[UnitKind::Chaff as usize]);
    assert_eq!(state.balance.details, "Balance text");
    assert_eq!(state.problem.kind, Some(FeedbackKind::Net));
    assert_eq!(state.problem.details, "Problem text");

    // Send hands over the answers of the form shown only.
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("Send asks game to send");
    assert_eq!(answers.form, FeedbackForm::Experience);
    assert_eq!(answers.kind, FeedbackKind::Experience);
    assert_eq!(answers.details, "Experience text");
    assert!(answers.too_weak.is_empty());
}

// ---------------------------------------------------------------------------
// What each form hands over.
// ---------------------------------------------------------------------------

/// The experience form: `EXP`, the ratings by their names whatever their
/// order on the screen, the four texts, the screen it was opened over, and
/// `severity` and `repeats` `null`.
#[test]
fn section_10_14_the_experience_form_hands_over_its_answers() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Fun: 5, Great");
    choose(&mut harness, "Feel: 2");
    choose(&mut harness, "Balance: 1, Poor");
    choose(&mut harness, "Interface: 3");
    choose(&mut harness, "Look: 4");
    choose(&mut harness, "Performance: 5, Great");
    choose(&mut harness, "Look: Skip");
    {
        let form = &mut the_mut(&mut harness).experience;
        form.enjoyed = "Enjoyed".to_string();
        form.frustrated = "Frustrated".to_string();
        form.details = "Specific".to_string();
        form.wanted = "Wanted".to_string();
    }
    harness.run_ok();
    click(&mut harness, "Send");
    assert_eq!(
        sent_answers(&harness),
        Some(FeedbackAnswers {
            ratings: Ratings {
                balance: Some(1),
                feel: Some(2),
                interface: Some(3),
                look: None,
                performance: Some(5),
                fun: Some(5),
            },
            enjoyed: "Enjoyed".to_string(),
            frustrated: "Frustrated".to_string(),
            details: "Specific".to_string(),
            wanted: "Wanted".to_string(),
            ..blank_answers(FeedbackForm::Experience, FeedbackKind::Experience)
        })
    );
    assert!(saved_answers(&harness).is_none(), "Send, not Save only");
}

/// The balance form: `BAL`, the kinds ticked in each group in the order of
/// section 12.1 (a kind may be ticked in both), its two texts, and no
/// ratings.
#[test]
fn section_10_14_the_balance_form_hands_over_its_kinds() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_balance());
    click(&mut harness, "Too strong: Echo");
    click(&mut harness, "Too strong: Striker");
    click(&mut harness, "Too strong: Sniper");
    click(&mut harness, "Too strong: Sniper");
    click(&mut harness, "Too weak: Echo");
    click(&mut harness, "Too weak: Chaff");
    {
        let form = &mut the_mut(&mut harness).balance;
        form.details = "Why".to_string();
        form.wanted = "Change".to_string();
    }
    harness.run_ok();
    // A ticked box says so.
    let ticked = |harness: &Form<'_>, label: &str| {
        harness
            .get_by_role_and_label(Role::CheckBox, label)
            .accesskit_node()
            .toggled()
            == Some(egui::accesskit::Toggled::True)
    };
    assert!(ticked(&harness, "Too strong: Echo"));
    assert!(!ticked(&harness, "Too strong: Sniper"));
    assert!(ticked(&harness, "Too weak: Echo"));
    assert!(!ticked(&harness, "Too weak: Striker"));
    click(&mut harness, "Save only");
    assert_eq!(
        saved_answers(&harness),
        Some(FeedbackAnswers {
            too_strong: vec![UnitKind::Striker, UnitKind::Echo],
            too_weak: vec![UnitKind::Chaff, UnitKind::Echo],
            details: "Why".to_string(),
            wanted: "Change".to_string(),
            ..blank_answers(FeedbackForm::Balance, FeedbackKind::Balance)
        })
    );
    assert!(sent_answers(&harness).is_none(), "Save only, not Send");
}

/// The problem form's defaults, handed over as they are: How bad "Not
/// sure", How often "Not tried again", Where the screen it was opened
/// over, empty texts, and every box ticked but the diagnostics log that
/// holds network addresses.
#[test]
fn section_10_14_the_problem_form_hands_over_its_defaults() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_problem());
    choose(&mut harness, "Bug");
    click(&mut harness, "Send");
    assert_eq!(
        sent_answers(&harness),
        Some(FeedbackAnswers {
            repeats: Some(Repeats::NotTried),
            attach: vec![true, true, true, false],
            ..blank_answers(FeedbackForm::Problem, FeedbackKind::Bug)
        })
    );
}

/// Each choice of the problem form goes into the answers.
#[test]
fn section_10_14_the_problem_form_hands_over_its_choices() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_problem());
    choose(&mut harness, "Slow or stuttering");
    choose(&mut harness, "Wrong, but I can play");
    choose(&mut harness, "Battle");
    choose(&mut harness, "Every time");
    {
        let form = &mut the_mut(&mut harness).problem;
        form.details = "Happened".to_string();
        form.wanted = "Expected".to_string();
    }
    harness.run_ok();
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("sent");
    assert_eq!(answers.kind, FeedbackKind::Perf);
    assert_eq!(answers.severity, Some(Severity::Sev2));
    assert_eq!(answers.screen, FeedbackScreen::Battle);
    assert_eq!(answers.repeats, Some(Repeats::Always));
    assert_eq!(answers.details, "Happened");
    assert_eq!(answers.wanted, "Expected");
    assert_eq!(answers.ratings, Ratings::default());
    assert!(answers.enjoyed.is_empty() && answers.frustrated.is_empty());
}

/// Section 10.2: from the crash offer the screen opens on "Report a
/// problem" with About "Crash or freeze" and Where "Somewhere else", ready
/// to send; the other forms are a choice away and are of `other` too.
#[test]
fn section_10_2_the_crash_offer_opens_on_report_a_problem() {
    let view = menu_view();
    let mut harness = form(
        &view,
        with_offered(),
        State::opening(FeedbackScreen::MainMenu, true),
    );
    assert_eq!(the(&harness).form_shown(), FeedbackForm::Problem);
    assert_eq!(focused_label(&harness).as_deref(), Some("Report a problem"));
    assert!(!is_disabled(&harness, "Send"));
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("sent");
    assert_eq!(answers.form, FeedbackForm::Problem);
    assert_eq!(answers.kind, FeedbackKind::Crash);
    assert_eq!(answers.screen, FeedbackScreen::Other);

    let mut harness = form(
        &view,
        with_offered(),
        State::opening(FeedbackScreen::MainMenu, true),
    );
    choose(&mut harness, "Your experience");
    choose(&mut harness, "Fun: 3");
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("sent");
    assert_eq!(answers.kind, FeedbackKind::Experience);
    assert_eq!(answers.screen, FeedbackScreen::Other);
}

// ---------------------------------------------------------------------------
// Not ready.
// ---------------------------------------------------------------------------

/// The experience form can be sent once one rating is given or one text is
/// not empty; until then Send and "Save only" are disabled with the
/// tooltip "Answer at least one question first".
#[test]
fn section_10_14_the_experience_form_waits_for_an_answer() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert!(is_disabled(&harness, "Send"));
    assert!(is_disabled(&harness, "Save only"));
    click(&mut harness, "Send");
    click(&mut harness, "Save only");
    assert!(requests(&harness).is_empty());
    assert!(tooltip_reads(
        &mut harness,
        "Send",
        "Answer at least one question first"
    ));
    let mut harness = form(&view, with_offered(), opening());
    assert!(tooltip_reads(
        &mut harness,
        "Save only",
        "Answer at least one question first"
    ));

    // One rating.
    choose(&mut harness, "Look: 2");
    assert!(!is_disabled(&harness, "Send"));
    assert!(!is_disabled(&harness, "Save only"));
    choose(&mut harness, "Look: Skip");
    assert!(is_disabled(&harness, "Send"));

    // Any one of the four texts.
    for set in [
        (|form: &mut Experience| &mut form.enjoyed) as fn(&mut Experience) -> &mut String,
        |form| &mut form.frustrated,
        |form| &mut form.details,
        |form| &mut form.wanted,
    ] {
        let mut harness = form(&view, with_offered(), opening());
        *set(&mut the_mut(&mut harness).experience) = "x".to_string();
        harness.run_ok();
        assert!(!is_disabled(&harness, "Send"));
        assert!(!is_disabled(&harness, "Save only"));
    }
}

/// The balance form can be sent once one box of its two groups is ticked
/// or one text is not empty.
#[test]
fn section_10_14_the_balance_form_waits_for_an_answer() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_balance());
    assert!(is_disabled(&harness, "Send"));
    assert!(is_disabled(&harness, "Save only"));
    assert!(tooltip_reads(
        &mut harness,
        "Send",
        "Answer at least one question first"
    ));
    click(&mut harness, "Too weak: Seeder");
    assert!(!is_disabled(&harness, "Send"));
    click(&mut harness, "Too weak: Seeder");
    assert!(is_disabled(&harness, "Send"));
    click(&mut harness, "Too strong: Striker");
    assert!(!is_disabled(&harness, "Save only"));
    click(&mut harness, "Too strong: Striker");
    the_mut(&mut harness).balance.wanted = "x".to_string();
    harness.run_ok();
    assert!(!is_disabled(&harness, "Send"));
    the_mut(&mut harness).balance.wanted.clear();
    the_mut(&mut harness).balance.details = "x".to_string();
    harness.run_ok();
    assert!(!is_disabled(&harness, "Send"));
}

/// The problem form can be sent once About is chosen; until then the
/// tooltip reads "Choose what this is about first". An answer on another
/// form does not make this one ready.
#[test]
fn section_10_14_the_problem_form_waits_for_about() {
    let view = menu_view();
    let mut state = on_problem();
    state.experience.enjoyed = "given on the other form".to_string();
    state.problem.details = "typed, but About is not chosen".to_string();
    let mut harness = form(&view, with_offered(), state);
    assert!(is_disabled(&harness, "Send"));
    assert!(is_disabled(&harness, "Save only"));
    click(&mut harness, "Send");
    assert!(requests(&harness).is_empty());
    assert!(tooltip_reads(
        &mut harness,
        "Send",
        "Choose what this is about first"
    ));
    choose(&mut harness, "Crash or freeze");
    assert!(!is_disabled(&harness, "Send"));
    assert!(!is_disabled(&harness, "Save only"));
}

// ---------------------------------------------------------------------------
// Attach.
// ---------------------------------------------------------------------------

/// The ticks each form starts with: on the problem form every box but a
/// diagnostics log that holds network addresses, which carries "Holds
/// network addresses" on every form; on the other two the match file and
/// the settings box only. Until a tick is changed, they follow the form
/// shown (P60.4).
#[test]
fn section_10_14_the_ticks_each_form_starts_with() {
    let view = menu_view();
    let ticks = |harness: &Form<'_>| {
        let ticks = the(harness).ticks(offered());
        (ticks.files, ticks.settings)
    };
    let mut harness = form(&view, with_offered(), opening());
    assert!(shows(&harness, "Holds network addresses"));
    assert_eq!(ticks(&harness), (vec![true, false, false, false], true));
    choose(&mut harness, "Report a problem");
    assert!(shows(&harness, "Holds network addresses"));
    assert_eq!(ticks(&harness), (vec![true, true, true, false], true));
    choose(&mut harness, "Balance and units");
    assert!(shows(&harness, "Holds network addresses"));
    assert_eq!(ticks(&harness), (vec![true, false, false, false], true));
    // What the screen shows is what is handed over.
    let checked = |harness: &Form<'_>, label: &str| {
        harness.get_by_label(label).accesskit_node().toggled()
            == Some(egui::accesskit::Toggled::True)
    };
    assert!(checked(&harness, MATCH_BOX));
    assert!(!checked(&harness, REPORT_BOX));
    assert!(!checked(&harness, EVENTS_BOX));
    assert!(!checked(&harness, DIAG_BOX));
    assert!(checked(&harness, SETTINGS_BOX_NAME));
    choose(&mut harness, "Report a problem");
    assert!(checked(&harness, REPORT_BOX));
    assert!(checked(&harness, EVENTS_BOX));
    assert!(!checked(&harness, DIAG_BOX));
}

/// From the first change of a tick on, the ticks stay as they are,
/// whichever form is shown (P60.4): they are one set, shared by the three
/// forms.
#[test]
fn section_10_14_a_changed_tick_stays_on_every_form() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    click(&mut harness, EVENTS_BOX);
    let changed = (vec![true, false, true, false], true);
    let ticks = |harness: &Form<'_>| {
        let ticks = the(harness).ticks(offered());
        (ticks.files, ticks.settings)
    };
    assert_eq!(ticks(&harness), changed);
    choose(&mut harness, "Report a problem");
    assert_eq!(ticks(&harness), changed, "not the problem form's own");
    choose(&mut harness, "Balance and units");
    assert_eq!(ticks(&harness), changed);
    // A later change, on another form, changes the same set.
    click(&mut harness, DIAG_BOX);
    click(&mut harness, SETTINGS_BOX_NAME);
    choose(&mut harness, "Report a problem");
    choose(&mut harness, "Bug");
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("sent");
    assert_eq!(answers.attach, [true, false, true, true]);
    assert!(!answers.settings);

    // Changed first on the problem form, they stay on the others too.
    let mut harness = form(&view, with_offered(), on_problem());
    click(&mut harness, MATCH_BOX);
    choose(&mut harness, "Your experience");
    assert_eq!(ticks(&harness), (vec![false, true, true, false], true));
}

/// With no file to offer, only the settings box and "No logs to attach."
#[test]
fn section_10_14_no_logs_to_attach() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.feedback.can_send = true;
    for state in [opening(), on_balance(), on_problem()] {
        let harness = form(&view, fixture.clone(), state);
        assert!(shows(&harness, "No logs to attach."));
        assert!(shows(&harness, SETTINGS_BOX_NAME));
        assert!(!shows_part(&harness, "Event log"));
    }
}

// ---------------------------------------------------------------------------
// The keyboard.
// ---------------------------------------------------------------------------

/// The arrow keys move inside the Form group and choose (sections 10.1 and
/// 10.14); Tab leaves it for the form's first control.
#[test]
fn section_10_14_the_arrow_keys_choose_the_form() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    assert_eq!(focused_label(&harness).as_deref(), Some("Your experience"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Balance and units")
    );
    assert_eq!(the(&harness).form_shown(), FeedbackForm::Balance);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Report a problem"));
    assert_eq!(the(&harness).form_shown(), FeedbackForm::Problem);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Bug"));
    // Inside About and How bad the arrows choose too.
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Connection or results")
    );
    assert_eq!(the(&harness).problem.kind, Some(FeedbackKind::Net));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Not sure"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(the(&harness).problem.severity, Some(Severity::Sev4));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(the(&harness).form_shown(), FeedbackForm::Problem);
}

/// Each rating row is one stop: the arrow keys choose inside it, and Tab
/// goes on to the next row.
#[test]
fn section_10_14_the_arrow_keys_choose_a_rating() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Fun: Skip"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused_label(&harness).as_deref(), Some("Fun: 5, Great"));
    assert_eq!(the(&harness).experience.ratings.fun, Some(5));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(the(&harness).experience.ratings.fun, Some(4));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Feel: Skip"));
    assert_eq!(the(&harness).experience.ratings.feel, None);
}

/// A group of kinds is one stop: the arrow keys move between its boxes,
/// Left and Right to the box before and after, Up and Down by a row of
/// three, and tick nothing; Space or Enter ticks or unticks the box with
/// focus; Tab leaves the group.
#[test]
fn section_10_14_the_arrow_keys_move_between_the_boxes_of_kinds() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_balance());
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Striker")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Sentinel")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Bruiser")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Sniper")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Chaff")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Scout")
    );
    assert_eq!(
        the(&harness).balance,
        Balance::default(),
        "moving ticks nothing"
    );

    // Space and Enter tick and untick.
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert!(the(&harness).balance.too_strong[UnitKind::Scout as usize]);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(!the(&harness).balance.too_strong[UnitKind::Scout as usize]);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(the(&harness).balance.too_strong[UnitKind::Scout as usize]);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Scout")
    );

    // The ends of the group hold: no key leaves it but Tab.
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Striker")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Striker")
    );
    for _ in 0..6 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Summoner")
    );
    for _ in 0..4 {
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too strong: Summoner")
    );

    // Tab: the second group, on its own current box; then the first text.
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too weak: Striker")
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert!(the(&harness).balance.too_weak[UnitKind::Sentinel as usize]);
    assert!(!the(&harness).balance.too_strong[UnitKind::Sentinel as usize]);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Why? Which matchups?")
    );
    // Shift+Tab comes back to the group's current box.
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Too weak: Sentinel")
    );
}

// ---------------------------------------------------------------------------
// The texts.
// ---------------------------------------------------------------------------

/// The experience and balance forms' texts take 500 characters, their
/// `details` 1,000, and each shows its count from 50 characters before its
/// limit.
#[test]
fn section_10_14_the_texts_of_the_experience_and_balance_forms() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    the_mut(&mut harness).experience.enjoyed = "a".repeat(449);
    the_mut(&mut harness).experience.details = "a".repeat(949);
    harness.run_ok();
    assert!(!shows_part(&harness, "characters"));
    the_mut(&mut harness).experience.enjoyed = "a".repeat(450);
    harness.run_ok();
    assert!(shows(&harness, "450 of 500 characters"));
    the_mut(&mut harness).experience.details = "a".repeat(950);
    harness.run_ok();
    assert!(shows(&harness, "950 of 1000 characters"));
    the_mut(&mut harness).experience.frustrated = "a".repeat(451);
    the_mut(&mut harness).experience.wanted = "a".repeat(500);
    harness.run_ok();
    assert!(shows(&harness, "451 of 500 characters"));
    assert!(shows(&harness, "500 of 500 characters"));

    // The limit holds while typing; Enter starts a new line; Tab leaves.
    the_mut(&mut harness).experience.enjoyed = "a".repeat(498);
    harness.run_ok();
    click(&mut harness, "What did you enjoy?");
    harness.get_by_label("What did you enjoy?").focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    type_text(&mut harness, "xyz");
    let enjoyed = the(&harness).experience.enjoyed.clone();
    assert_eq!(enjoyed.chars().count(), 500);
    assert!(enjoyed.contains('\n'));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("What frustrated or confused you?")
    );

    let mut harness = form(&view, with_offered(), on_balance());
    the_mut(&mut harness).balance.details = "a".repeat(949);
    the_mut(&mut harness).balance.wanted = "a".repeat(449);
    harness.run_ok();
    assert!(!shows_part(&harness, "characters"));
    the_mut(&mut harness).balance.details = "a".repeat(950);
    the_mut(&mut harness).balance.wanted = "a".repeat(450);
    harness.run_ok();
    assert!(shows(&harness, "950 of 1000 characters"));
    assert!(shows(&harness, "450 of 500 characters"));
    the_mut(&mut harness).balance.details = "a".repeat(999);
    harness.run_ok();
    click(&mut harness, "Why? Which matchups?");
    harness.get_by_label("Why? Which matchups?").focus();
    harness.run_ok();
    type_text(&mut harness, "xyz");
    assert_eq!(the(&harness).balance.details.chars().count(), 1000);
}

/// The problem form: "What happened" takes up to 1,000 characters and
/// shows its count from 900 on; "What you expected" up to 500, from 450.
/// Enter starts a new line; Tab leaves the field.
#[test]
fn section_10_14_the_texts_of_the_problem_form() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), on_problem());
    the_mut(&mut harness).problem.details = "a".repeat(899);
    harness.run_ok();
    assert!(!shows_part(&harness, "of 1000 characters"));
    the_mut(&mut harness).problem.details = "a".repeat(900);
    harness.run_ok();
    assert!(shows(&harness, "900 of 1000 characters"));
    the_mut(&mut harness).problem.wanted = "b".repeat(449);
    harness.run_ok();
    assert!(!shows_part(&harness, "of 500 characters"));
    the_mut(&mut harness).problem.wanted = "b".repeat(450);
    harness.run_ok();
    assert!(shows(&harness, "450 of 500 characters"));

    the_mut(&mut harness).problem.details = "a".repeat(998);
    harness.run_ok();
    click(&mut harness, "What happened");
    harness.get_by_label("What happened").focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    type_text(&mut harness, "xyz");
    let details = the(&harness).problem.details.clone();
    assert_eq!(details.chars().count(), 1000);
    assert!(details.contains('\n'));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("What you expected")
    );
    the_mut(&mut harness).problem.wanted = "b".repeat(499);
    harness.run_ok();
    type_text(&mut harness, "cd");
    assert_eq!(the(&harness).problem.wanted.chars().count(), 500);
}

// ---------------------------------------------------------------------------
// States.
// ---------------------------------------------------------------------------

/// With no press nothing is asked of `game`: showing the screen, choosing
/// and typing send and save nothing (R18.19, AC114).
#[test]
fn r18_19_nothing_is_sent_until_send_is_pressed() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Fun: 4");
    choose(&mut harness, "Balance and units");
    click(&mut harness, "Too strong: Echo");
    click(&mut harness, EVENTS_BOX);
    choose(&mut harness, "Report a problem");
    choose(&mut harness, "Bug");
    for _ in 0..5 {
        harness.run_ok();
    }
    assert!(requests(&harness).is_empty(), "{:?}", requests(&harness));
}

/// Sending: from the press of Send until `game` says how it went, the
/// message line reads "Sending..." and Send, "Save only" and Cancel are
/// disabled; Escape does nothing.
#[test]
fn section_10_14_sending() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), an_experience());
    click(&mut harness, "Send");
    assert!(shows(&harness, "Sending..."));
    assert!(!shows(&harness, "Saving..."));
    for button in ["Send", "Save only", "Cancel"] {
        assert!(is_disabled(&harness, button), "{button}");
    }
    assert_eq!(requests(&harness).len(), 1, "one press, one request");

    let mut harness = form(&view, with_save(FeedbackSave::Sending), an_experience());
    assert!(shows(&harness, "Sending..."));
    for button in ["Send", "Save only", "Cancel"] {
        assert!(is_disabled(&harness, button), "{button}");
    }
    // The answers cannot be changed meanwhile.
    assert!(is_disabled(&harness, "Balance and units"));
    assert!(is_disabled(&harness, "What did you enjoy?"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!closed(&harness));
    assert!(!shows(&harness, "Discard this feedback?"));
}

/// Saving: "Save only" asks `game` to save and to send nothing; the
/// message line reads "Saving..." and the three buttons are disabled.
#[test]
fn section_10_14_saving() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), an_experience());
    click(&mut harness, "Save only");
    assert!(shows(&harness, "Saving..."));
    assert!(!shows(&harness, "Sending..."));
    for button in ["Send", "Save only", "Cancel"] {
        assert!(is_disabled(&harness, button), "{button}");
    }
    assert!(saved_answers(&harness).is_some());
    assert!(sent_answers(&harness).is_none());

    let mut harness = form(&view, with_save(FeedbackSave::Saving), an_experience());
    assert!(shows(&harness, "Saving..."));
    for button in ["Send", "Save only", "Cancel"] {
        assert!(is_disabled(&harness, button), "{button}");
    }
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!closed(&harness));
}

/// Sent: "Sent. Thank you. A copy is saved as FILE.", and the buttons are
/// replaced by Done, with focus on it.
#[test]
fn section_10_14_sent() {
    let view = menu_view();
    let mut harness = form(
        &view,
        with_save(FeedbackSave::Sent { file: FILE }),
        an_experience(),
    );
    harness.run_ok();
    assert!(shows(
        &harness,
        "Sent. Thank you. A copy is saved as feedback-20261211-101507.json."
    ));
    for gone in [
        "Send",
        "Save only",
        "Cancel",
        "Try again",
        "Send on GitHub",
        "Send it myself",
    ] {
        assert!(!shows(&harness, gone), "{gone}");
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Done"));
    assert!(is_disabled(&harness, "What did you enjoy?"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(closed(&harness));
    assert!(requests(&harness).is_empty());

    // Escape is Done's key, and asks nothing.
    let mut harness = form(
        &view,
        with_save(FeedbackSave::Sent { file: FILE }),
        an_experience(),
    );
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(closed(&harness));
    assert!(!shows(&harness, "Discard this feedback?"));
}

/// Not sent: "Could not send it. It is saved as FILE."; the buttons are
/// "Try again", "Send on GitHub", "Send it myself" and Done, with focus on
/// "Try again", which uploads the same file again, through Sending.
#[test]
fn section_10_14_not_sent() {
    let view = menu_view();
    let mut harness = form(&view, not_sent(), an_experience());
    harness.run_ok();
    assert!(shows(
        &harness,
        "Could not send it. It is saved as feedback-20261211-101507.json."
    ));
    for gone in ["Send", "Save only", "Cancel"] {
        assert!(!shows(&harness, gone), "{gone}");
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Try again"));
    assert!(shows(&harness, GITHUB_WORDS));
    assert!(shows(&harness, MYSELF_WORDS));
    // The form stays as it is until Done.
    assert!(is_disabled(&harness, "What did you enjoy?"));
    assert!(is_disabled(&harness, "Report a problem"));
    let mut stops_now = stops(&mut harness);
    stops_now.sort();
    assert_eq!(
        stops_now,
        ["Done", "Send it myself", "Send on GitHub", "Try again"]
    );

    // Either other way can be pressed, and pressed again.
    click(&mut harness, "Send it myself");
    click(&mut harness, "Send on GitHub");
    click(&mut harness, "Send on GitHub");
    assert_eq!(
        requests(&harness),
        [
            AppRequest::ShowFeedbackFile,
            AppRequest::SendFeedbackOnGitHub,
            AppRequest::SendFeedbackOnGitHub,
        ]
    );
    assert!(!closed(&harness));

    // "Try again": the same file, no new answers.
    click(&mut harness, "Try again");
    assert_eq!(
        requests(&harness).last(),
        Some(&AppRequest::SendFeedbackAgain)
    );
    assert!(sent_answers(&harness).is_none(), "no new file is saved");
    // `game` answered before the next frame: not sent again, and the form
    // says so again rather than "Sending..." for ever.
    harness.run_ok();
    assert!(shows(
        &harness,
        "Could not send it. It is saved as feedback-20261211-101507.json."
    ));
    assert!(!shows(&harness, "Sending..."));
    click(&mut harness, "Done");
    assert!(closed(&harness));
}

/// "Try again" goes through Sending: while `game` uploads, "Sending..."
/// with nothing to press; then Sent, with focus on Done.
#[test]
fn section_10_14_try_again_goes_through_sending() {
    use std::cell::Cell;
    use std::rc::Rc;

    let view = menu_view();
    // What `game` says of the save, which the test changes as `game` would:
    // a press of "Try again" is carried out before the next frame, and the
    // status is Sending from then until the worker answers.
    let save = Rc::new(Cell::new(not_sent().app.feedback.save));
    let status = Rc::clone(&save);
    let inner = drive(show);
    let shown = move |context: &mut ScreenContext<'_, '_>, driven: &mut Driven<State>| {
        let mut app = *context.input.app;
        app.feedback.save = status.get();
        let input = UiInput {
            app: &app,
            ..*context.input
        };
        let mut own = ScreenContext {
            egui: context.egui,
            input: &input,
            out: &mut *context.out,
            ui: &mut *context.ui,
            opened: context.opened,
            screen_requests: &mut *context.screen_requests,
            looks: context.looks,
        };
        inner(&mut own, driven);
        if context
            .out
            .requests
            .contains(&AppRequest::SendFeedbackAgain)
        {
            status.set(FeedbackSave::Sending);
        }
    };
    let driven = Driven {
        state: an_experience(),
        ..Driven::default()
    };
    let mut harness = screen_harness(&view, not_sent(), 100, TALL_WINDOW, driven, shown);
    harness.run_ok();
    assert!(shows(
        &harness,
        "Could not send it. It is saved as feedback-20261211-101507.json."
    ));

    click(&mut harness, "Try again");
    assert_eq!(requests(&harness), [AppRequest::SendFeedbackAgain]);
    assert!(sent_answers(&harness).is_none(), "no new file is saved");
    assert!(shows(&harness, "Sending..."));
    assert!(!shows_part(&harness, "Could not send it."));
    for gone in ["Try again", "Send on GitHub", "Send it myself", "Done"] {
        assert!(!shows(&harness, gone), "{gone}");
    }
    for button in ["Send", "Save only", "Cancel"] {
        assert!(is_disabled(&harness, button), "{button}");
    }

    // The service stored it.
    save.set(FeedbackSave::Sent { file: FILE });
    harness.run_ok();
    assert!(shows(
        &harness,
        "Sent. Thank you. A copy is saved as feedback-20261211-101507.json."
    ));
    assert!(!shows(&harness, "Sending..."));
    assert_eq!(focused_label(&harness).as_deref(), Some("Done"));
    assert_eq!(requests(&harness).len(), 1, "one press, one request");
}

/// Too large: "Saved as FILE, but it is too large to send. Send it
/// yourself, or untick a log and send again."; the buttons are Send, "Send
/// on GitHub", "Send it myself" and Done; the answers stay and can be
/// changed, and Send saves a new file and sends that (P60.5).
#[test]
fn section_10_14_too_large_to_send() {
    let view = menu_view();
    let mut harness = form(&view, too_large(9_000_000), an_experience());
    harness.run_ok();
    assert!(shows(
        &harness,
        "Saved as feedback-20261211-101507.json, but it is too large to send. Send it yourself, or untick a log and send again."
    ));
    for label in ["Send", "Send on GitHub", "Send it myself", "Done"] {
        assert!(!is_disabled(&harness, label), "{label}");
    }
    for gone in ["Save only", "Cancel", "Try again"] {
        assert!(!shows(&harness, gone), "{gone}");
    }
    assert!(shows(&harness, GITHUB_WORDS));
    assert!(shows(&harness, MYSELF_WORDS));
    assert_eq!(focused_label(&harness).as_deref(), Some("Send"));

    // The answers and the ticks can be changed.
    assert!(!is_disabled(&harness, "What did you enjoy?"));
    assert!(!is_disabled(&harness, "Balance and units"));
    choose(&mut harness, "Fun: 2");
    click(&mut harness, MATCH_BOX);
    click(&mut harness, "Send it myself");
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("Send saves a new file and sends that");
    assert_eq!(answers.ratings.fun, Some(2));
    assert_eq!(answers.enjoyed, "The battles");
    assert_eq!(answers.attach, [false, false, false, false]);
    assert_eq!(
        requests(&harness)
            .iter()
            .filter(|request| matches!(request, AppRequest::SendFeedbackAgain))
            .count(),
        0,
        "not the same file again"
    );

    // Done, and Escape, leave without a question: the file is saved.
    let mut harness = form(&view, too_large(9_000_000), an_experience());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(closed(&harness));
    assert!(!shows(&harness, "Discard this feedback?"));

    // Send still waits for an answer on a form that has none.
    let mut harness = form(&view, too_large(9_000_000), on_balance());
    assert!(is_disabled(&harness, "Send"));
    click(&mut harness, "Too strong: Echo");
    assert!(!is_disabled(&harness, "Send"));
}

/// Saved: the message names the file and its size; the buttons are
/// replaced by "Send on GitHub", "Send it myself" and Done, with focus on
/// "Send on GitHub"; either can be pressed, and again; Done returns.
#[test]
fn section_10_14_saved() {
    let view = menu_view();
    let mut harness = form(&view, saved(5_000), a_bug());
    harness.run_ok();
    assert!(shows(
        &harness,
        "Saved as feedback-20261211-101507.json (5 KB). How do you want to send it?"
    ));
    for gone in ["Send", "Save only", "Cancel", "Try again"] {
        assert!(!shows(&harness, gone), "{gone}");
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Send on GitHub"));
    assert!(shows(&harness, GITHUB_WORDS));
    assert!(shows(&harness, MYSELF_WORDS));
    assert!(is_disabled(&harness, "What happened"));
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
    let mut harness = form(&view, saved(5_000), a_bug());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(closed(&harness));
    assert!(!shows(&harness, "Discard this feedback?"));
}

/// A file over 25 MB: "Send on GitHub" is disabled with its note, once
/// saved and after "too large to send" alike.
#[test]
fn section_10_14_a_file_too_large_for_github() {
    let view = menu_view();
    let harness = form(&view, saved(GITHUB_FILE_LIMIT), a_bug());
    assert!(!is_disabled(&harness, "Send on GitHub"));
    let mut harness = form(&view, saved(GITHUB_FILE_LIMIT + 1), a_bug());
    harness.run_ok();
    assert!(is_disabled(&harness, "Send on GitHub"));
    assert!(shows(
        &harness,
        "Too large for a GitHub issue. Send it yourself."
    ));
    assert_eq!(focused_label(&harness).as_deref(), Some("Send it myself"));

    let harness = form(&view, too_large(GITHUB_FILE_LIMIT), an_experience());
    assert!(!is_disabled(&harness, "Send on GitHub"));
    let harness = form(&view, too_large(GITHUB_FILE_LIMIT + 1), an_experience());
    assert!(is_disabled(&harness, "Send on GitHub"));
    assert!(shows(
        &harness,
        "Too large for a GitHub issue. Send it yourself."
    ));
    assert!(!is_disabled(&harness, "Send it myself"));
}

/// The browser could not be started: "Could not open the browser.", in
/// each state that offers "Send on GitHub".
#[test]
fn section_10_14_the_browser_could_not_be_started() {
    let view = menu_view();
    for mut fixture in [saved(10), not_sent(), too_large(9_000_000)] {
        fixture.app.feedback.browser_failed = true;
        let harness = form(&view, fixture, an_experience());
        assert!(shows(&harness, "Could not open the browser."));
    }
    let harness = form(&view, not_sent(), an_experience());
    assert!(!shows(&harness, "Could not open the browser."));
}

/// Not saved: "The file could not be saved."; nothing is uploaded, the
/// answers stay and Send can be pressed again.
#[test]
fn section_10_14_not_saved() {
    let view = menu_view();
    let mut state = an_experience();
    state.experience.details = "kept".to_string();
    let mut harness = form(&view, with_save(FeedbackSave::NotSaved), state);
    assert!(shows(&harness, "The file could not be saved."));
    for button in ["Send", "Save only", "Cancel"] {
        assert!(!is_disabled(&harness, button), "{button}");
    }
    assert!(!is_disabled(&harness, "What did you enjoy?"));
    click(&mut harness, "Send");
    let answers = sent_answers(&harness).expect("sent again");
    assert_eq!(answers.enjoyed, "The battles");
    assert_eq!(answers.details, "kept");
    // `game` answered before the next frame: that save failed too, and the
    // form says so again rather than "Sending..." for ever.
    harness.run_ok();
    assert!(shows(&harness, "The file could not be saved."));
    assert!(!shows(&harness, "Sending..."));
    assert!(!is_disabled(&harness, "Send"));
}

/// Cancel or Escape with nothing given returns at once; when a form holds
/// a choice or some text it asks "Discard this feedback?" with focus on
/// "Keep editing", which keeps the form; Discard returns.
#[test]
fn section_10_14_leaving_with_answers_asks_first() {
    let view = menu_view();
    let mut harness = form(&view, with_offered(), opening());
    click(&mut harness, "Cancel");
    assert!(closed(&harness));
    let mut harness = form(&view, with_offered(), opening());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(closed(&harness));
    // Looking at another form is no answer.
    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Report a problem");
    choose(&mut harness, "Balance and units");
    click(&mut harness, "Cancel");
    assert!(closed(&harness));

    let mut harness = form(&view, with_offered(), opening());
    choose(&mut harness, "Feel: 3");
    click(&mut harness, "Cancel");
    harness.run_ok();
    assert!(!closed(&harness));
    assert!(shows(&harness, "Discard this feedback?"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Keep editing"));
    click(&mut harness, "Keep editing");
    assert!(!shows(&harness, "Discard this feedback?"));
    assert!(!closed(&harness));
    assert_eq!(the(&harness).experience.ratings.feel, Some(3));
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

    // An answer on a form that is not shown also asks: a text, a kind, a
    // choice of the problem form.
    let given: [fn(&mut State); 4] = [
        |state| state.experience.wanted = "x".to_string(),
        |state| state.balance.too_weak[0] = true,
        |state| state.problem.kind = Some(FeedbackKind::Bug),
        |state| state.problem.severity = Some(Severity::Sev1),
    ];
    for give in given {
        let mut state = on_balance();
        give(&mut state);
        let mut harness = form(&view, with_offered(), state);
        choose(&mut harness, "Your experience");
        click(&mut harness, "Cancel");
        harness.run_ok();
        assert!(shows(&harness, "Discard this feedback?"));
        assert!(!closed(&harness));
    }

    // From the crash offer, what the offer filled in is no answer.
    let mut harness = form(
        &view,
        with_offered(),
        State::opening(FeedbackScreen::MainMenu, true),
    );
    click(&mut harness, "Cancel");
    assert!(closed(&harness));
}

/// No service: a build whose service address is empty shows no Send, and
/// its other button reads Save; the line under the heading is the old one;
/// Save saves, and what follows is Saved as before (P60.5).
#[test]
fn section_10_14_a_build_with_no_service_address_has_no_send() {
    let view = menu_view();
    let mut harness = form(&view, without_service(FeedbackSave::Idle), opening());
    assert!(shows(&harness, NO_SERVICE_LINE));
    assert!(!shows(&harness, INTRO_LINE));
    assert!(!shows(&harness, "Send"));
    assert!(!shows(&harness, "Save only"));
    assert!(is_disabled(&harness, "Save"));
    assert!(tooltip_reads(
        &mut harness,
        "Save",
        "Answer at least one question first"
    ));
    choose(&mut harness, "Fun: 4");
    assert!(!is_disabled(&harness, "Save"));
    click(&mut harness, "Save");
    assert!(shows(&harness, "Saving..."));
    assert!(saved_answers(&harness).is_some());
    assert!(sent_answers(&harness).is_none(), "nothing is sent");
    assert!(is_disabled(&harness, "Save"));
    assert!(is_disabled(&harness, "Cancel"));

    let mut harness = form(
        &view,
        without_service(FeedbackSave::Saved {
            file: FILE,
            bytes: 5_000,
        }),
        an_experience(),
    );
    harness.run_ok();
    assert!(shows(
        &harness,
        "Saved as feedback-20261211-101507.json (5 KB). How do you want to send it?"
    ));
    assert_eq!(focused_label(&harness).as_deref(), Some("Send on GitHub"));
    for gone in ["Send", "Save", "Save only", "Try again"] {
        assert!(!shows(&harness, gone), "{gone}");
    }
}
