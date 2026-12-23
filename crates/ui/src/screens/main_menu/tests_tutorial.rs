//! Tests of the tutorial's button and offer line (SPECS.md section 10.2;
//! UI26).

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

const OFFER: &str = "New here? The tutorial takes about five minutes.";

/// The settings of a first start: the tutorial has not been seen.
fn first_start(name: &str) -> Fixture {
    let mut fixture = Fixture::default();
    fixture.settings.interface.tutorial_seen = false;
    fixture.settings.network.display_name = name.to_string();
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

/// "The main menu gains the button "Tutorial", after "Play against the
/// AI"": it asks `game` for the tutorial's match, with the display name.
#[test]
fn section_10_2_tutorial_stands_after_play_against_the_ai() {
    let view = menu_view();
    let mut harness = harness(&view, {
        let mut fixture = first_start("Kestrel");
        fixture.settings.interface.tutorial_seen = true;
        fixture
    });
    let stops = stops(&mut harness);
    let at = stops
        .iter()
        .position(|stop| stop == "Play against the AI")
        .expect("Play against the AI");
    assert_eq!(stops[at + 1], "Tutorial");
    assert_eq!(stops[at + 2], "Replays");

    click_button(&mut harness, "Tutorial");
    assert_eq!(
        requests(&harness),
        [AppRequest::StartTutorial {
            name: "Kestrel".to_string()
        }]
    );
    assert_eq!(commands(&harness), [], "no command: `game` starts it");
}

/// "At the first start ... the main menu shows, on a line of its own under
/// the message line, "New here? The tutorial takes about five minutes."
/// with the buttons "Play the tutorial" and "Not now", and the menu's focus
/// starts on "Play the tutorial"."
#[test]
fn section_10_2_the_first_start_offers_the_tutorial() {
    let view = menu_view();
    let mut harness = harness(&view, first_start("Kestrel"));
    assert!(has_text(&harness, OFFER));
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Play the tutorial")
    );
    let stops = stops(&mut harness);
    assert_eq!(
        stops[..3],
        ["Play the tutorial", "Not now", "Host match"],
        "the line stands above the buttons"
    );
    assert!(stops.contains(&"Tutorial".to_string()));

    // Enter on the focused button starts the tutorial.
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        requests(&harness),
        [AppRequest::StartTutorial {
            name: "Kestrel".to_string()
        }]
    );
}

/// "The line is not cleared by a key press or a click".
#[test]
fn section_10_2_the_offer_stays_through_keys_and_clicks() {
    let view = menu_view();
    let mut harness = harness(&view, first_start("Kestrel"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::A);
    click_button(&mut harness, "Settings");
    assert!(has_text(&harness, OFFER));
    assert_eq!(requests(&harness), []);
}

/// "Not now" asks `game` to set `tutorial_seen`; with it set the line is
/// gone, the menu starts on Host match as before, and Tutorial stays.
#[test]
fn section_10_2_not_now_takes_the_offer_away() {
    let view = menu_view();
    let mut harness = harness(&view, first_start("Kestrel"));
    click_button(&mut harness, "Not now");
    assert_eq!(requests(&harness), [AppRequest::TutorialSeen]);

    let mut seen = first_start("Kestrel");
    seen.settings.interface.tutorial_seen = true;
    let mut harness = self::harness(&view, seen);
    assert!(!has_text(&harness, OFFER));
    assert!(!has_text(&harness, "Play the tutorial"));
    assert!(!has_text(&harness, "Not now"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Host match"));
    assert!(stops(&mut harness).contains(&"Tutorial".to_string()));
}

/// "The message line and the crash line of section 10.2 stand above it as
/// before", and focus still starts on "Play the tutorial" (P61.9).
#[test]
fn section_10_2_the_crash_line_stands_above_the_offer() {
    let view = menu_view();
    let mut fixture = first_start("Kestrel");
    fixture.app.crash_offer = true;
    let mut harness = harness(&view, fixture);
    assert!(has_text(
        &harness,
        "The game closed unexpectedly last time."
    ));
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Play the tutorial")
    );
    // The Tab cycle starts at the focused stop: the crash line's button,
    // the stop before it, is the cycle's last.
    let stops = stops(&mut harness);
    assert_eq!(stops[..3], ["Play the tutorial", "Not now", "Host match"]);
    assert_eq!(stops.last().map(String::as_str), Some("Send feedback"));
}

/// R11.8: the menu with the offer line passes the checks at every scale.
#[test]
fn r11_8_the_menu_with_the_offer_passes_the_checks() {
    let view = menu_view();
    check_screen_with(
        &view,
        &first_start("Kestrel"),
        Checks::STANDARD,
        State::default,
        show,
    );
}
