//! Tests of the main menu and the Join panel against SPECS.md sections 10.2
//! and 7.3: the buttons and what they ask, the message line, the display
//! name, hosting that failed, and the Join panel's field, clipboard,
//! connecting and failures.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use protocol::event::JoinFailure;
use protocol::invite::{Invite, encode_invite};
use session::Command;
use session::view::{HostingState, JoinState, OnlineView, Place, View};

use super::*;
use crate::base::access::harness::{
    Driven, Fixture, Shown, check_screen, click_button, commands, driven_harness_from,
    focused_label, has_text, menu_view, painted_shapes, press, requests, screen_harness,
    small_targets, tab_cycle, unnamed_controls,
};
use crate::base::access::text_table_problems;
use crate::base::context::ScreenRequest;
use crate::base::scale::SMALLEST_WINDOW;
use crate::base::text::{TextOwner, TextPart};

/// Section 12.11 (A142): what Host and Play against the AI hand the
/// session first, from a settings file with no `[lobby]` table.
fn remembered_none() -> Command {
    Command::Remember(Box::default())
}

fn view(online: OnlineView<'static>) -> View<'static> {
    View {
        place: Place::Menu,
        online,
    }
}

/// An invite as the host shows it: 55 characters without a relay.
fn invite() -> String {
    encode_invite(&Invite {
        endpoint_id: [7; 32],
        relay: None,
    })
}

fn leaked(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The screen with what each of its frames gave and asked kept.
type Rec = Driven<State>;

/// The menu as it is once the tutorial has been seen (section 12.11), so
/// without its offer line, whose tests are in `tests_tutorial.rs`.
fn harness<'a>(view: &'a View<'a>, mut fixture: Fixture, state: State) -> Harness<'a, Shown<Rec>> {
    fixture.settings.interface.tutorial_seen = true;
    driven_harness_from(view, fixture, state, show)
}

fn named(name: &str) -> Fixture {
    let mut fixture = Fixture::default();
    fixture.settings.network.display_name = name.to_string();
    fixture
}

/// The panel open, as after Join match with nothing on the clipboard.
fn panel_open(invite: &str, attempted: bool) -> State {
    State {
        invite: invite.to_string(),
        join: Some(JoinPanel {
            attempted,
            ..JoinPanel::default()
        }),
        ..State::default()
    }
}

fn failed(failure: JoinFailure, host_version: Option<&'static str>) -> View<'static> {
    view(OnlineView {
        joining: JoinState::Failed {
            failure,
            host_version,
        },
        ..OnlineView::default()
    })
}

// ---------------------------------------------------------------------------
// The text table and the checks.
// ---------------------------------------------------------------------------

#[test]
fn the_texts_are_sound() {
    let part = TextPart {
        owner: TextOwner::Screen(crate::Screen::MainMenu),
        entries: TEXT,
    };
    assert_eq!(text_table_problems(&[part]), Vec::<String>::new());
}

/// R11.8: the menu, the Join panel in each of its states, a failed hosting
/// and a message line pass the checks at every scale; Tab stays inside the
/// open panel.
#[test]
fn r11_8_every_state_passes_the_checks() {
    let menu = menu_view();
    check_screen(&menu, State::default, show);
    let long = leaked(format!("{}{}", invite(), "x".repeat(400)));
    check_screen(&menu, move || panel_open(long, false), show);
    let hosting_failed = view(OnlineView {
        hosting: HostingState::Failed,
        notice: Some(JoinFailure::Lost),
        ..OnlineView::default()
    });
    check_screen(&hosting_failed, State::default, show);
    let connecting = view(OnlineView {
        joining: JoinState::Connecting,
        ..OnlineView::default()
    });
    check_screen(&connecting, || panel_open("mg1abc", true), show);
    let version = failed(JoinFailure::Version, Some("0.3.0"));
    check_screen(&version, || panel_open("mg1abc", true), show);
}

/// R11.8: the states the check above leaves out pass it too: hosting while
/// the session starts, with Host match disabled and out of the Tab order;
/// and the Join panel after "Could not reach the host", with Retry in
/// place of Connect.
#[test]
fn r11_8_hosting_and_an_unreachable_host_pass_the_checks() {
    let hosting = view(OnlineView {
        hosting: HostingState::Starting,
        ..OnlineView::default()
    });
    check_screen(&hosting, State::default, show);
    let unreachable = failed(JoinFailure::Unreachable, None);
    check_screen(&unreachable, || panel_open("mg1abc", true), show);
}

// ---------------------------------------------------------------------------
// The menu.
// ---------------------------------------------------------------------------

/// "Default: focus on Host match." The title, the buttons, the version and
/// the Display name field are there.
#[test]
fn section_10_2_the_menu() {
    let view = menu_view();
    let harness = harness(&view, Fixture::default(), State::default());
    assert_eq!(focused_label(&harness).as_deref(), Some("Host match"));
    for words in [
        "Mech Game Dev",
        "Host match",
        "Join match",
        "Play against the AI",
        "Tutorial",
        "Replays",
        "Settings",
        "Quit",
        "Version 0.2.0",
    ] {
        assert!(has_text(&harness, words), "{words}");
    }
    assert!(
        harness
            .query_by_role_and_label(Role::TextInput, "Display name")
            .is_some()
    );
    assert!(!has_text(&harness, "Sandbox"), "the debug tools are off");
}

/// Section 10.2: the kinds' shapes stand in one row above the title, no
/// wider than the menu's buttons.
#[test]
fn section_10_2_the_shapes_stand_in_one_row() {
    let view = view(OnlineView::default());
    let harness = harness(&view, Fixture::default(), State::default());
    let title = harness.get_by_label("Mech Game Dev").rect();
    let button = harness.get_by_label("Host match").rect();
    let shapes: Vec<Rect> = painted_shapes(&harness)
        .iter()
        .map(egui::Shape::visual_bounding_rect)
        .filter(|rect| rect.is_positive() && rect.bottom() <= title.top())
        .filter(|rect| rect.right() <= button.right() + BODY_POINTS)
        .collect();
    assert!(shapes.len() >= sim::UnitKind::COUNT, "{shapes:?}");
    let row = shapes
        .iter()
        .fold(Rect::NOTHING, |row, shape| row.union(*shape));
    assert!(row.height() <= BODY_POINTS + 1.0, "{row:?}");
    assert!(row.right() <= button.right() + 1.0, "{row:?}");
}

/// Host match, Play against the AI and Quit; each command carries the
/// display name.
#[test]
fn section_10_2_host_play_and_quit() {
    let view = menu_view();
    let mut harness = harness(&view, named("Kestrel"), State::default());
    click_button(&mut harness, "Host match");
    click_button(&mut harness, "Play against the AI");
    click_button(&mut harness, "Quit");
    assert_eq!(
        commands(&harness),
        [
            remembered_none(),
            Command::Host {
                name: "Kestrel".to_string()
            },
            remembered_none(),
            Command::PlayAgainstAi {
                name: "Kestrel".to_string()
            },
        ]
    );
    assert_eq!(requests(&harness), [AppRequest::Quit]);
}

/// Enter on the focused Host match hosts.
#[test]
fn section_10_2_enter_activates() {
    let view = menu_view();
    let mut harness = harness(&view, named("Kestrel"), State::default());
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        commands(&harness),
        [
            remembered_none(),
            Command::Host {
                name: "Kestrel".to_string()
            }
        ]
    );
}

/// Settings opens Settings over the menu.
#[test]
fn section_10_2_settings_opens_over_the_menu() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    click_button(&mut harness, "Settings");
    assert_eq!(
        harness.state().requests,
        [ScreenRequest::Open(crate::Screen::Settings)]
    );
}

/// Section 10.2: Replays, between Play against the AI and Settings, opens
/// the Replays screen over the menu (section 10.16).
#[test]
fn section_10_2_replays_opens_the_replays_screen() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    click_button(&mut harness, "Replays");
    assert_eq!(
        harness.state().requests,
        [ScreenRequest::Open(crate::Screen::Replays)]
    );
}

/// Section 10.2: Send feedback, after Settings, opens the Feedback screen
/// (section 10.14).
#[test]
fn section_10_2_send_feedback_opens_the_form() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    assert!(!has_text(
        &harness,
        "The game closed unexpectedly last time."
    ));
    assert_eq!(
        tab_cycle(&mut harness)
            .expect("a sound Tab cycle")
            .into_iter()
            .map(|stop| stop.label)
            .collect::<Vec<_>>(),
        [
            "Host match",
            "Join match",
            "Play against the AI",
            "Tutorial",
            "Replays",
            "Settings",
            "Send feedback",
            "Quit",
            "Display name",
            "Units",
        ]
    );
    click_button(&mut harness, "Send feedback");
    assert_eq!(
        harness.state().requests,
        [ScreenRequest::Open(crate::Screen::Feedback)]
    );
}

/// Section 10.2 (Q230): at a start that found the last run had not closed
/// cleanly, "The game closed unexpectedly last time." and its "Send
/// feedback", which opens the form for that run; the rest of the menu as
/// before. With them, the menu passes the checks of R11.8.
#[test]
fn section_10_2_the_crash_offer() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.crash_offer = true;
    let mut harness = harness(&view, fixture.clone(), State::default());
    assert!(has_text(
        &harness,
        "The game closed unexpectedly last time."
    ));
    let stops: Vec<String> = tab_cycle(&mut harness)
        .expect("a sound Tab cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect();
    assert_eq!(stops[..2], ["Send feedback", "Host match"]);
    assert_eq!(
        stops.iter().filter(|stop| *stop == "Send feedback").count(),
        2
    );
    let offer = harness
        .query_all_by_role_and_label(Role::Button, "Send feedback")
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("the offer's button");
    offer.click();
    harness.run_ok();
    assert_eq!(
        harness.state().requests,
        [ScreenRequest::OpenFeedbackAfterCrash]
    );

    for scale_percent in [75, 100, 125, 150] {
        let mut harness = screen_harness(
            &view,
            fixture.clone(),
            scale_percent,
            SMALLEST_WINDOW,
            State::default(),
            show,
        );
        harness.run_ok();
        assert_eq!(small_targets(&harness), Vec::<String>::new());
        assert_eq!(unnamed_controls(&harness), Vec::<String>::new());
        tab_cycle(&mut harness).expect("a sound Tab cycle");
    }
}

/// "Escape does nothing on the main menu when no panel is open."
#[test]
fn section_10_2_escape_does_nothing() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(commands(&harness).is_empty());
    assert!(requests(&harness).is_empty());
    assert!(harness.state().requests.is_empty());
    assert!(harness.state().state.state.join.is_none());
}

/// Section 13.7: with the debug tools on, an extra button opens the
/// Sandbox.
#[test]
fn section_13_7_the_sandbox_button() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.debug_tools = true;
    let mut harness = harness(&view, fixture, State::default());
    click_button(&mut harness, "Sandbox");
    assert_eq!(
        harness.state().requests,
        [ScreenRequest::Open(crate::Screen::Sandbox)]
    );
}

/// The Display name field holds the saved name; "Enter, or moving focus
/// away, saves", at most 24 characters.
#[test]
fn section_10_2_the_display_name_is_saved() {
    let view = menu_view();
    let mut harness = harness(&view, named("Player 4821"), State::default());
    let field = harness.get_by_role_and_label(Role::TextInput, "Display name");
    assert_eq!(field.value().as_deref(), Some("Player 4821"));
    field.focus();
    harness.run_ok();
    harness
        .get_by_role_and_label(Role::TextInput, "Display name")
        .type_text(" and a name that is far too long");
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        requests(&harness),
        [AppRequest::SaveDisplayName(
            "Player 4821 and a name t".to_string()
        )]
    );
    // Hosting now uses the name in the field, which is being saved.
    click_button(&mut harness, "Host match");
    assert_eq!(
        commands(&harness),
        [
            remembered_none(),
            Command::Host {
                name: "Player 4821 and a name t".to_string()
            }
        ]
    );
}

/// Moving focus away saves too; leaving the name as it was saves nothing.
#[test]
fn section_10_2_moving_away_saves() {
    let view = menu_view();
    let mut harness = harness(&view, named("Kestrel"), State::default());
    harness
        .get_by_role_and_label(Role::TextInput, "Display name")
        .focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert!(requests(&harness).is_empty(), "nothing changed");
    harness
        .get_by_role_and_label(Role::TextInput, "Display name")
        .focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Backspace);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        requests(&harness),
        [AppRequest::SaveDisplayName("Kestre".to_string())]
    );
}

/// The message line, and "cleared by the next key press or click".
#[test]
fn section_10_2_the_message_line() {
    for (failure, words) in [
        (JoinFailure::Closed, "The host closed the lobby."),
        (JoinFailure::Lost, "Connection lost."),
    ] {
        let view = view(OnlineView {
            notice: Some(failure),
            ..OnlineView::default()
        });
        let mut harness = harness(&view, Fixture::default(), State::default());
        assert!(has_text(&harness, words), "{words}");
        assert!(commands(&harness).is_empty());
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
        assert!(commands(&harness).contains(&Command::DismissNotice));
    }
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.match_file_unreadable = true;
    let mut harness = harness(&view, fixture, State::default());
    assert!(has_text(&harness, "That match file could not be read."));
    click_button(&mut harness, "Settings");
    assert!(requests(&harness).contains(&AppRequest::DismissNotice));
}

/// "Hosting failed: a line under Host match reads "Could not start a
/// session. Check your connection." with Retry."
#[test]
fn section_10_2_hosting_failed_offers_retry() {
    let view = view(OnlineView {
        hosting: HostingState::Failed,
        ..OnlineView::default()
    });
    let mut harness = harness(&view, named("Kestrel"), State::default());
    assert!(has_text(
        &harness,
        "Could not start a session. Check your connection."
    ));
    click_button(&mut harness, "Retry");
    assert_eq!(
        commands(&harness),
        [
            remembered_none(),
            Command::Host {
                name: "Kestrel".to_string()
            }
        ]
    );
}

/// While a session starts, Host match cannot be pressed again.
#[test]
fn section_7_3_host_match_is_one_action() {
    let view = view(OnlineView {
        hosting: HostingState::Starting,
        ..OnlineView::default()
    });
    let mut harness = harness(&view, Fixture::default(), State::default());
    click_button(&mut harness, "Host match");
    assert!(commands(&harness).is_empty());
}

// ---------------------------------------------------------------------------
// The Join panel.
// ---------------------------------------------------------------------------

/// Join match opens the panel and reads the clipboard; with a valid invite
/// there the field is filled and focus is on Connect, so joining is two
/// actions (NE1).
#[test]
fn section_10_2_a_copied_invite_fills_the_field() {
    let view = menu_view();
    let code = invite();
    let mut fixture = named("Halcyon");
    fixture.app.clipboard = Some(leaked(format!("  {code}\n")));
    let mut harness = harness(&view, fixture, State::default());
    click_button(&mut harness, "Join match");
    assert_eq!(requests(&harness), [AppRequest::ReadClipboard]);
    for words in ["Invite code", "Paste", "Connect", "Cancel"] {
        assert!(has_text(&harness, words), "{words}");
    }
    assert_eq!(
        harness.query_all_by_label("Join match").count(),
        2,
        "the button and the panel's heading"
    );
    assert_eq!(harness.state().state.state.invite, code);
    assert_eq!(focused_label(&harness).as_deref(), Some("Connect"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        commands(&harness),
        [Command::Join {
            invite: code,
            name: "Halcyon".to_string()
        }]
    );
}

/// Without a valid invite on the clipboard the field stays as it was and
/// focus is in the field; Enter in the field connects.
#[test]
fn section_10_2_otherwise_focus_is_in_the_field() {
    let view = menu_view();
    let mut fixture = named("Halcyon");
    fixture.app.clipboard = Some("a shopping list");
    let mut harness = harness(&view, fixture, State::default());
    click_button(&mut harness, "Join match");
    assert_eq!(harness.state().state.state.invite, "");
    assert_eq!(focused_label(&harness).as_deref(), Some("Invite code"));
    harness
        .get_by_role_and_label(Role::TextInput, "Invite code")
        .type_text("mg1typed");
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        commands(&harness),
        [Command::Join {
            invite: "mg1typed".to_string(),
            name: "Halcyon".to_string()
        }]
    );
}

/// Paste fills the field from the clipboard, whatever it holds; control
/// characters are left out (R5.5).
#[test]
fn section_10_2_paste_fills_the_field() {
    let view = menu_view();
    let mut fixture = Fixture::default();
    fixture.app.clipboard = Some("not\u{7} a code");
    let mut harness = harness(&view, fixture, panel_open("", false));
    click_button(&mut harness, "Paste");
    assert_eq!(requests(&harness), [AppRequest::ReadClipboard]);
    assert_eq!(harness.state().state.state.invite, "not a code");
}

/// Cancel, and Escape, close the panel; focus goes back to Join match;
/// the text is kept for the next time.
#[test]
fn section_10_2_cancel_closes_the_panel() {
    let view = menu_view();
    let mut harness = harness(&view, Fixture::default(), State::default());
    click_button(&mut harness, "Join match");
    harness
        .get_by_role_and_label(Role::TextInput, "Invite code")
        .type_text("mg1kept");
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(harness.state().state.state.join.is_none());
    assert_eq!(focused_label(&harness).as_deref(), Some("Join match"));
    assert!(commands(&harness).is_empty(), "nothing to cancel");
    click_button(&mut harness, "Join match");
    assert_eq!(harness.state().state.state.invite, "mg1kept");
    click_button(&mut harness, "Cancel");
    assert!(harness.state().state.state.join.is_none());
}

/// "Connecting: the panel shows "Connecting..." and Cancel"; Cancel
/// cancels the attempt.
#[test]
fn section_10_2_connecting() {
    let view = view(OnlineView {
        joining: JoinState::Connecting,
        ..OnlineView::default()
    });
    let mut harness = harness(&view, Fixture::default(), panel_open("mg1abc", true));
    assert!(has_text(&harness, "Connecting..."));
    assert!(!has_text(&harness, "Connect"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(commands(&harness), [Command::CancelJoin]);
    assert!(harness.state().state.state.join.is_none());
}

/// Every failure of section 7.3 that leaves the player on the Join panel
/// shows its message there, with the field's text kept.
#[test]
fn section_7_3_the_failures_on_the_join_panel() {
    for (failure, words) in [
        (
            JoinFailure::InvalidInvite,
            "That code is not valid. Check that you copied all of it.",
        ),
        (
            JoinFailure::Unreachable,
            "Could not reach the host. They may have closed the game.",
        ),
        (JoinFailure::Full, "That match is full."),
        (JoinFailure::Started, "That match has already started."),
        (
            JoinFailure::Version,
            "The host is on version 0.3.0 and you are on version 0.2.0. Both players need the same version.",
        ),
    ] {
        let view = failed(failure, Some("0.3.0"));
        let harness = harness(&view, Fixture::default(), panel_open("mg1kept", true));
        assert!(has_text(&harness, words), "{words}");
        assert_eq!(harness.state().state.state.invite, "mg1kept");
    }
}

/// A failure from before the panel was opened again is not shown.
#[test]
fn section_10_2_an_old_failure_is_not_shown() {
    let view = failed(JoinFailure::Full, None);
    let harness = harness(&view, Fixture::default(), panel_open("mg1kept", false));
    assert!(!has_text(&harness, "That match is full."));
}

/// The version message names "another version" when the host gave none or
/// one that is not at most 32 bytes of ASCII.
#[test]
fn section_7_3_another_version() {
    let words = |version: Option<&str>| failure_text(JoinFailure::Version, version, "0.2.0");
    let another = "The host is on version another version and you are on version 0.2.0. Both players need the same version.";
    assert_eq!(words(None), another);
    assert_eq!(words(Some("0.2.ü")), another);
    assert_eq!(words(Some(&"9".repeat(33))), another);
    assert_eq!(
        words(Some(&"9".repeat(32))),
        format!(
            "The host is on version {} and you are on version 0.2.0. Both players need the same version.",
            "9".repeat(32)
        )
    );
}

/// "After "Could not reach the host" the Connect button reads "Retry" until
/// the field is edited."
#[test]
fn section_10_2_retry_until_the_field_is_edited() {
    let view = failed(JoinFailure::Unreachable, None);
    let mut harness = harness(&view, named("Halcyon"), panel_open("mg1abc", true));
    assert!(has_text(&harness, "Retry"));
    assert!(!has_text(&harness, "Connect"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Retry"));
    harness
        .get_by_role_and_label(Role::TextInput, "Invite code")
        .focus();
    harness.run_ok();
    harness
        .get_by_role_and_label(Role::TextInput, "Invite code")
        .type_text("d");
    harness.run_ok();
    assert!(has_text(&harness, "Connect"));
    assert!(!has_text(&harness, "Retry"));
    click_button(&mut harness, "Connect");
    assert_eq!(
        commands(&harness),
        [Command::Join {
            invite: "mg1abcd".to_string(),
            name: "Halcyon".to_string()
        }]
    );
}

/// The field draws the code at heading size and wraps it onto a second
/// line where it does not fit: an invite of 55 characters at 150% in a
/// window 960 wide.
#[test]
fn section_10_2_a_code_wraps_onto_a_second_line() {
    let view = menu_view();
    let code = leaked(invite());
    let field_height = |code: &'static str| {
        let mut harness = screen_harness(
            &view,
            Fixture::default(),
            150,
            egui::vec2(960.0, 720.0),
            panel_open(code, false),
            show,
        );
        harness.run_ok();
        harness
            .get_by_role_and_label(Role::TextInput, "Invite code")
            .rect()
            .height()
    };
    let line = field_height("mg1");
    assert!(line >= crate::base::theme::HEADING_POINTS, "{line}");
    let height = field_height(code);
    assert!(
        height > line * 1.5 && height < line * 2.5,
        "not two lines: {height} for a line of {line}"
    );
}

/// A code too long for two lines is shown on one line that scrolls
/// sideways, so the panel's controls stay in view.
#[test]
fn section_10_13_a_code_longer_than_two_lines_stays_on_one() {
    let view = menu_view();
    let code = leaked(encode_invite(&Invite {
        endpoint_id: [7; 32],
        relay: Some(format!("https://relay.example.org/{}", "p".repeat(200))),
    }));
    let harness = harness(&view, Fixture::default(), panel_open(code, false));
    let field = harness.get_by_role_and_label(Role::TextInput, "Invite code");
    assert!(field.rect().height() < crate::base::theme::HEADING_POINTS * 2.0);
}

/// Back from the lobby, the panel is closed and keeps its text.
#[test]
fn section_7_3_back_from_the_lobby_the_panel_is_closed() {
    let view = view(OnlineView {
        notice: Some(JoinFailure::Lost),
        ..OnlineView::default()
    });
    let mut state = panel_open("mg1kept", true);
    if let Some(panel) = state.join.as_mut() {
        panel.shown = super::Shown::Connecting;
    }
    let harness = harness(&view, Fixture::default(), state);
    assert!(harness.state().state.state.join.is_none());
    assert_eq!(harness.state().state.state.invite, "mg1kept");
    assert!(has_text(&harness, "Connection lost."));
}
