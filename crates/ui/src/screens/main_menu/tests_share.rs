//! Tests of the prompt that asks whether finished matches may be sent to
//! the game's developers (SPECS.md section 22.1, R22.2; section 10.2).

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use session::view::View;

use super::*;
use crate::base::access::harness::{
    Checks, Driven, Fixture, Shown, check_screen_with, click_button, commands, driven_harness_from,
    focused_label, has_text, menu_view, press, requests, tab_cycle,
};
use crate::frame::AppRequest;

type Rec = Driven<State>;

const QUESTION: &str =
    "Share your finished matches with the game's developers, for improving and balancing the game?";
const NOTE: &str = "A match is sent with the display names of the players who share, and without chat. You can change this in Settings, under Network.";

/// The menu as `game` gives it while the player has not answered; with
/// `first_start`, the tutorial has not been seen either.
fn asking(first_start: bool) -> Fixture {
    let mut fixture = Fixture::default();
    fixture.settings.interface.tutorial_seen = !first_start;
    fixture.app.ask_share_matches = true;
    fixture
}

fn harness<'a>(view: &'a View<'a>, fixture: Fixture) -> Harness<'a, Shown<Rec>> {
    driven_harness_from(view, fixture, State::default(), show)
}

fn stops(harness: &mut Harness<'_, Shown<Rec>>) -> Vec<String> {
    tab_cycle(harness)
        .expect("a sound Tab cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect()
}

/// "The main menu asks in a dialog over it while both keys are off": the
/// question, the small text that says names are sent, and the two buttons,
/// with focus on "No thanks". Tab stays inside the dialog.
#[test]
fn r22_2_the_menu_opens_with_the_prompt() {
    let view = menu_view();
    for first_start in [true, false] {
        let mut harness = harness(&view, asking(first_start));
        assert!(has_text(&harness, QUESTION));
        assert!(has_text(&harness, NOTE));
        assert_eq!(focused_label(&harness).as_deref(), Some("No thanks"));
        assert_eq!(stops(&mut harness), ["No thanks", "Share matches"]);
        assert_eq!(requests(&harness), []);
    }
}

/// Without `game`'s word there is no prompt: the player has answered, or
/// this run sends nothing.
#[test]
fn r22_2_no_prompt_when_it_is_not_asked() {
    let view = menu_view();
    let mut fixture = asking(false);
    fixture.app.ask_share_matches = false;
    let harness = harness(&view, fixture);
    assert!(!has_text(&harness, QUESTION));
    assert!(!has_text(&harness, "No thanks"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Host match"));
}

/// "Share matches" hands `game` the yes; the prompt is gone and focus is
/// where the menu would have started it: at a first start on "Play the
/// tutorial".
#[test]
fn r22_2_share_matches_says_yes() {
    let view = menu_view();
    let mut harness = harness(&view, asking(true));
    click_button(&mut harness, "Share matches");
    assert_eq!(
        requests(&harness),
        [AppRequest::AnswerShareMatches { share: true }]
    );
    assert_eq!(commands(&harness), []);
    harness.run();
    assert!(!has_text(&harness, QUESTION));
    assert!(!has_text(&harness, "No thanks"));
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Play the tutorial")
    );
    assert_eq!(
        requests(&harness),
        [AppRequest::AnswerShareMatches { share: true }],
        "it is answered once"
    );
}

/// "No thanks" hands `game` the no, and focus is on Host match once the
/// tutorial has been seen.
#[test]
fn r22_2_no_thanks_says_no() {
    let view = menu_view();
    let mut harness = harness(&view, asking(false));
    click_button(&mut harness, "No thanks");
    assert_eq!(
        requests(&harness),
        [AppRequest::AnswerShareMatches { share: false }]
    );
    harness.run();
    assert!(!has_text(&harness, QUESTION));
    assert_eq!(focused_label(&harness).as_deref(), Some("Host match"));
}

/// "Focus starts on "No thanks", which Escape also answers, ... so a key
/// pressed to get on does not give consent": Enter, Space and Escape each
/// answer no.
#[test]
fn r22_2_a_key_pressed_to_get_on_does_not_consent() {
    let view = menu_view();
    for key in [Key::Enter, Key::Space, Key::Escape] {
        let mut harness = harness(&view, asking(true));
        press(&mut harness, Modifiers::NONE, key);
        assert_eq!(
            requests(&harness),
            [AppRequest::AnswerShareMatches { share: false }],
            "{key:?}"
        );
        harness.run();
        assert!(!has_text(&harness, QUESTION), "{key:?}");
    }
}

/// "Once it is answered, focus is back on the control the menu started it
/// on": with the crash line showing and the tutorial seen, that is the
/// crash line's "Send feedback", the menu's first control.
#[test]
fn section_10_2_focus_goes_back_to_where_the_menu_started_it() {
    let view = menu_view();
    let mut plain = asking(false);
    plain.app.ask_share_matches = false;
    plain.app.crash_offer = true;
    let started_on = focused_label(&harness(&view, plain));
    assert_eq!(started_on.as_deref(), Some("Send feedback"));

    let mut fixture = asking(false);
    fixture.app.crash_offer = true;
    let mut harness = harness(&view, fixture);
    assert_eq!(focused_label(&harness).as_deref(), Some("No thanks"));
    click_button(&mut harness, "No thanks");
    harness.run();
    assert_eq!(focused_label(&harness), started_on);
    assert_eq!(
        requests(&harness),
        [AppRequest::AnswerShareMatches { share: false }],
        "the crash line's button was not pressed"
    );
}

/// "The message line, when one shows under it, is not cleared by the key
/// or the click that answers it."
#[test]
fn section_10_2_the_answer_does_not_clear_the_message_line() {
    let view = View {
        place: session::view::Place::Menu,
        online: session::view::OnlineView {
            notice: Some(protocol::event::JoinFailure::Lost),
            ..session::view::OnlineView::default()
        },
    };
    let mut harness = harness(&view, asking(false));
    assert!(has_text(&harness, "Connection lost."));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    click_button(&mut harness, "No thanks");
    assert_eq!(
        requests(&harness),
        [AppRequest::AnswerShareMatches { share: false }],
        "no DismissNotice"
    );
    assert_eq!(commands(&harness), []);
}

/// The menu behind the prompt takes no input: a click on one of its
/// buttons does nothing.
#[test]
fn r22_2_the_menu_behind_takes_no_input() {
    let view = menu_view();
    let mut harness = harness(&view, asking(false));
    // Play against the AI would push a command.
    click_button(&mut harness, "Play against the AI");
    assert_eq!(commands(&harness), []);
    assert_eq!(requests(&harness), []);
    assert!(has_text(&harness, QUESTION));
}

/// R11.8: the menu under the prompt passes the checks at every scale, at
/// a first start and after.
#[test]
fn r11_8_the_menu_with_the_prompt_passes_the_checks() {
    let view = menu_view();
    for first_start in [true, false] {
        check_screen_with(
            &view,
            &asking(first_start),
            Checks::STANDARD,
            State::default,
            show,
        );
    }
}
