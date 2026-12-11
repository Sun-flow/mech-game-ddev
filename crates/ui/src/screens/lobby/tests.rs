//! Tests of the lobby against SPECS.md sections 10.3 and 7.3: the seat
//! list, the invite, the match settings, the team entries, Ready, Start
//! match and Leave.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::invite::{Invite, encode_invite};
use protocol::message::Seat;
use session::view::{OnlineView, View};

use super::*;
use crate::base::access::harness::{
    Fixture, Shown, arrow_walk_across, check_screen, focused_stop, press, screen_harness,
};
use crate::base::access::text_table_problems;
use crate::base::context::ScreenRequest;
use crate::base::scale::SMALLEST_WINDOW;
use crate::base::text::{TextOwner, TextPart};

fn person(slot: u8, name: &str, colour: u8, ready: bool) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Person,
        name: name.to_string(),
        colour,
        ready,
    }
}

fn ai(slot: u8, colour: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Ai,
        name: String::new(),
        colour,
        ready: true,
    }
}

fn empty(slot: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Empty,
        name: String::new(),
        colour: 0,
        ready: false,
    }
}

fn settings(walls: u8, draft_ban: bool, ai_builder: AiBuilder) -> MatchSettings {
    MatchSettings {
        walls,
        draft_ban,
        ai_builder,
    }
}

/// A lobby as the view lends it, kept for the whole test.
fn lobby_state(seats: Vec<Seat>, settings: MatchSettings) -> &'static LobbyState {
    Box::leak(Box::new(LobbyState {
        layout: 1,
        settings,
        seats,
    }))
}

/// An invite as the host shows it.
fn invite() -> &'static str {
    Box::leak(
        encode_invite(&Invite {
            endpoint_id: [7; 32],
            relay: None,
        })
        .into_boxed_str(),
    )
}

fn view(
    mode: PlayMode,
    local: u8,
    lobby: &'static LobbyState,
    start: Result<(), StartBlocked>,
    invite: Option<&'static str>,
) -> View<'static> {
    View {
        place: Place::Lobby(LobbyView {
            mode,
            local_slot: Slot(local),
            lobby,
            start,
        }),
        online: OnlineView {
            invite,
            ..OnlineView::default()
        },
    }
}

/// The host of an online lobby: both seats taken, the joiner ready.
fn host_online(start: Result<(), StartBlocked>) -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 1, false), person(1, "Wren", 2, true)],
        settings(WALLS_OFF, false, AiBuilder::Random),
    );
    view(PlayMode::Online, 0, lobby, start, Some(invite()))
}

/// The host of an online lobby that waits for its joiner.
fn host_waiting() -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 1, false), empty(1)],
        settings(WALLS_RANDOM, true, AiBuilder::Random),
    );
    view(
        PlayMode::Online,
        0,
        lobby,
        Err(StartBlocked::SeatsNotFilled),
        Some(invite()),
    )
}

/// The joiner of an online lobby. The session keeps the invite it joined
/// with; the lobby must not show it.
fn joiner() -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 1, true), person(1, "Wren", 2, false)],
        settings(3, true, AiBuilder::Random),
    );
    view(
        PlayMode::Online,
        1,
        lobby,
        Err(StartBlocked::NotAllReady),
        Some(invite()),
    )
}

/// A lobby against the AI: seat 1 is the AI's, ready.
fn against_ai(start: Result<(), StartBlocked>) -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 3, false), ai(1, 2)],
        settings(WALLS_OFF, false, AiBuilder::CounterPicking),
    );
    view(PlayMode::AgainstAi, 0, lobby, start, None)
}

/// The screen with what each of its frames gave and asked kept.
#[derive(Debug, Default)]
struct Rec {
    state: State,
    commands: Vec<Command>,
    requests: Vec<AppRequest>,
}

fn recording(context: &mut ScreenContext<'_, '_>, rec: &mut Rec) {
    show(context, &mut rec.state);
    rec.commands.extend(context.out.commands.iter().cloned());
    rec.requests.extend(context.out.requests.iter().cloned());
}

fn harness<'a>(view: &'a View<'a>) -> Harness<'a, Shown<Rec>> {
    let mut harness = screen_harness(
        view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Rec::default(),
        recording,
    );
    harness.run_ok();
    harness
}

fn commands(harness: &Harness<'_, Shown<Rec>>) -> Vec<Command> {
    harness.state().state.commands.clone()
}

fn requests(harness: &Harness<'_, Shown<Rec>>) -> Vec<AppRequest> {
    harness.state().state.requests.clone()
}

fn focused_label(harness: &Harness<'_, Shown<Rec>>) -> Option<String> {
    focused_stop(harness).map(|stop| stop.label)
}

fn has_text(harness: &Harness<'_, Shown<Rec>>, words: &str) -> bool {
    harness.query_by_label(words).is_some()
}

/// Clicks the last button of that name: with the leave question open, the
/// question's Leave is drawn after the screen's.
fn click(harness: &mut Harness<'_, Shown<Rec>>, label: &str) {
    harness
        .query_all_by_role_and_label(Role::Button, label)
        .last()
        .unwrap_or_else(|| panic!("no button {label}"))
        .click();
    harness.run_ok();
}

fn press_on_setting(harness: &mut Harness<'_, Shown<Rec>>, label: &str, key: Key) {
    harness
        .get_by_role_and_label(Role::SpinButton, label)
        .focus();
    harness.run_ok();
    press(harness, Modifiers::NONE, key);
}

fn is_disabled(harness: &Harness<'_, Shown<Rec>>, role: Role, label: &str) -> bool {
    harness
        .get_by_role_and_label(role, label)
        .accesskit_node()
        .is_disabled()
}

fn match_settings_sent(harness: &Harness<'_, Shown<Rec>>) -> Vec<MatchSettings> {
    commands(harness)
        .into_iter()
        .filter_map(|command| match command {
            Command::SetMatchSettings(settings) => Some(settings),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The text table and the checks.
// ---------------------------------------------------------------------------

#[test]
fn the_texts_are_sound() {
    let part = TextPart {
        owner: TextOwner::Screen(crate::Screen::Lobby),
        entries: TEXT,
    };
    assert_eq!(text_table_problems(&[part]), Vec::<String>::new());
}

/// R11.8: the host's, the joiner's, a waiting and an AI lobby, and the
/// leave question, pass the checks at every scale.
#[test]
fn r11_8_every_state_passes_the_checks() {
    let host = host_online(Err(StartBlocked::NotAllReady));
    check_screen(&host, State::default, show);
    let waiting = host_waiting();
    check_screen(&waiting, State::default, show);
    let joiner = joiner();
    check_screen(&joiner, State::default, show);
    let ai = against_ai(Ok(()));
    check_screen(&ai, State::default, show);
    check_screen(
        &host,
        || State {
            confirm_leave: true,
            ..State::default()
        },
        show,
    );
}

/// Outside a lobby the screen draws and asks nothing.
#[test]
fn nothing_outside_a_lobby() {
    let view = View {
        place: Place::Menu,
        online: OnlineView::default(),
    };
    let harness = harness(&view);
    assert!(!has_text(&harness, "Lobby"));
    assert!(commands(&harness).is_empty());
    assert!(requests(&harness).is_empty());
}

// ---------------------------------------------------------------------------
// The seat list.
// ---------------------------------------------------------------------------

/// Section 10.3: each seat with its number, its name, "host" on seat 0,
/// and READY or "...".
#[test]
fn section_10_3_the_seat_list() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let harness = harness(&view);
    for words in [
        "Lobby", "Players", "Seat 1", "Seat 2", "Kestrel", "Wren", "host", "READY", "...",
    ] {
        assert!(has_text(&harness, words), "{words}");
    }
}

/// An empty seat waits for a player; the AI's seat is named as such and has
/// no "host" mark in a lobby against the AI.
#[test]
fn section_10_3_empty_and_ai_seats() {
    let waiting = host_waiting();
    let harness_waiting = harness(&waiting);
    assert!(has_text(&harness_waiting, "Waiting for a player..."));

    let ai = against_ai(Ok(()));
    let harness_ai = harness(&ai);
    assert!(has_text(&harness_ai, "AI opponent"));
    assert!(!has_text(&harness_ai, "host"));
}

/// treemom's answer on the lobby's focus: as in the approved mockup, focus
/// starts on Ready, for the host, a joiner and against the AI.
#[test]
fn section_10_3_focus_starts_on_ready() {
    for view in [
        host_online(Err(StartBlocked::NotAllReady)),
        joiner(),
        against_ai(Err(StartBlocked::NotAllReady)),
    ] {
        let harness = harness(&view);
        assert_eq!(focused_label(&harness).as_deref(), Some("Ready"));
    }
}

// ---------------------------------------------------------------------------
// The invite.
// ---------------------------------------------------------------------------

/// Section 7.3: hosting shows the invite. treemom's answer: nothing is
/// copied to the clipboard until Copy is pressed; Copy copies it and says so.
#[test]
fn section_7_3_the_host_sees_and_copies_the_invite() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    let code = invite();
    assert!(has_text(&harness, "Invite code"));
    assert!(has_text(&harness, "Share this code"));
    assert!(harness.query_by_role_and_label(Role::Label, code).is_some());
    assert!(requests(&harness).is_empty(), "not copied before Copy");
    assert!(!has_text(&harness, "Copied to clipboard"));
    click(&mut harness, "Copy");
    assert_eq!(
        requests(&harness),
        vec![AppRequest::CopyToClipboard(code.to_string())],
    );
    assert!(has_text(&harness, "Copied to clipboard"));
}

/// The joiner and the lobby against the AI show no invite.
#[test]
fn section_10_3_no_invite_for_the_joiner_or_against_the_ai() {
    for view in [joiner(), against_ai(Ok(()))] {
        let harness = harness(&view);
        assert!(!has_text(&harness, "Invite code"));
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Copy")
                .is_none()
        );
        assert!(requests(&harness).is_empty());
    }
}

// ---------------------------------------------------------------------------
// The match settings.
// ---------------------------------------------------------------------------

/// Terrain walls steps Off, Random, then the five layouts, and wraps.
#[test]
fn section_10_3_terrain_walls_steps_through_its_values() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    let walls = harness
        .get_by_role_and_label(Role::SpinButton, "Terrain walls")
        .value();
    assert_eq!(walls.as_deref(), Some("Off"));
    press_on_setting(&mut harness, "Terrain walls", Key::ArrowRight);
    press_on_setting(&mut harness, "Terrain walls", Key::ArrowLeft);
    let sent = match_settings_sent(&harness);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].walls, WALLS_RANDOM, "Off then Random");
    assert_eq!(sent[1].walls, 5, "Off wraps back to the last layout");
    assert!(!sent[0].draft_ban);
    assert_eq!(walls_text(3).english, "Three blocks");
}

/// Draft/ban turns on and off; the other settings go unchanged.
#[test]
fn section_10_3_draft_ban_toggles() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    press_on_setting(&mut harness, "Draft/ban", Key::Space);
    assert_eq!(
        match_settings_sent(&harness),
        vec![settings(WALLS_OFF, true, AiBuilder::Random)],
    );
}

/// AI builder shows only with an AI seat, and switches between Random and
/// Counter-picking.
#[test]
fn section_10_3_ai_builder_only_with_an_ai_seat() {
    let online = host_online(Err(StartBlocked::NotAllReady));
    let harness_online = harness(&online);
    assert!(
        harness_online
            .query_by_role_and_label(Role::SpinButton, "AI builder")
            .is_none()
    );

    let view = against_ai(Ok(()));
    let mut harness = harness(&view);
    let value = harness
        .get_by_role_and_label(Role::SpinButton, "AI builder")
        .value();
    assert_eq!(value.as_deref(), Some("Counter-picking"));
    press_on_setting(&mut harness, "AI builder", Key::ArrowRight);
    assert_eq!(
        match_settings_sent(&harness),
        vec![settings(WALLS_OFF, false, AiBuilder::Random)],
    );
}

/// The joiner sees the host's values, disabled, and cannot change them.
#[test]
fn section_10_3_the_joiner_sees_the_settings_disabled() {
    let view = joiner();
    let mut harness = harness(&view);
    let walls = harness
        .get_by_role_and_label(Role::SpinButton, "Terrain walls")
        .value();
    assert_eq!(walls.as_deref(), Some("Three blocks"));
    assert!(is_disabled(&harness, Role::SpinButton, "Terrain walls"));
    assert!(is_disabled(&harness, Role::SpinButton, "Draft/ban"));
    harness
        .get_by_role_and_label(Role::SpinButton, "Draft/ban")
        .click();
    harness.run_ok();
    assert!(match_settings_sent(&harness).is_empty());
}

// ---------------------------------------------------------------------------
// The team entries.
// ---------------------------------------------------------------------------

/// The local player's entry is "yours"; one another seat holds is "taken".
#[test]
fn section_10_3_team_entries_are_marked() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let harness = harness(&view);
    assert!(
        harness
            .query_by_role_and_label(Role::RadioButton, "Orange, yours")
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::RadioButton, "Sky blue, taken")
            .is_some()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::RadioButton, "Green")
            .is_some()
    );
}

/// A click or Enter on a free entry asks for it; a taken entry and the
/// player's own ask nothing.
#[test]
fn section_10_3_picking_a_team_entry() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    harness
        .get_by_role_and_label(Role::RadioButton, "Sky blue, taken")
        .click();
    harness.run_ok();
    harness
        .get_by_role_and_label(Role::RadioButton, "Orange, yours")
        .click();
    harness.run_ok();
    assert!(commands(&harness).is_empty());
    harness
        .get_by_role_and_label(Role::RadioButton, "Green")
        .click();
    harness.run_ok();
    assert_eq!(commands(&harness), vec![Command::SetColour(3)]);

    // The keyboard: the group starts on the player's own entry; Right
    // reaches the taken one, Right again a free one, Enter picks it.
    let mut keys = self::harness(&view);
    keys.get_by_role_and_label(Role::RadioButton, "Orange, yours")
        .focus();
    keys.run_ok();
    press(&mut keys, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&keys).as_deref(), Some("Sky blue, taken"));
    press(&mut keys, Modifiers::NONE, Key::Enter);
    assert!(commands(&keys).is_empty());
    press(&mut keys, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&keys).as_deref(), Some("Green"));
    press(&mut keys, Modifiers::NONE, Key::Enter);
    assert_eq!(commands(&keys), vec![Command::SetColour(3)]);
}

/// R11.8 (b) with section 10.1 and Q115: inside the row of team entries the
/// arrow keys reach all eight, the taken one included, and stop at the
/// first and the last.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_team_entry() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    harness
        .get_by_role_and_label(Role::RadioButton, "Orange, yours")
        .focus();
    harness.run_ok();
    assert_eq!(
        arrow_walk_across(&mut harness).expect("a sound group"),
        [
            "Orange, yours",
            "Sky blue, taken",
            "Green",
            "Yellow",
            "Blue",
            "Vermilion",
            "Purple",
            "Grey"
        ]
    );
}

// ---------------------------------------------------------------------------
// Ready, Start match, Settings.
// ---------------------------------------------------------------------------

/// Ready asks to flip the player's ready flag.
#[test]
fn section_10_3_ready() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    click(&mut harness, "Ready");
    assert_eq!(commands(&harness), vec![Command::SetReady(true)]);

    let ready = joiner_ready();
    let mut harness = self::harness(&ready);
    click(&mut harness, "Ready");
    assert_eq!(commands(&harness), vec![Command::SetReady(false)]);
}

fn joiner_ready() -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 1, false), person(1, "Wren", 2, true)],
        settings(WALLS_OFF, false, AiBuilder::Random),
    );
    view(
        PlayMode::Online,
        1,
        lobby,
        Err(StartBlocked::NotAllReady),
        None,
    )
}

/// Start match is disabled, with its reason, until every seat is filled
/// and ready; then it starts the match.
#[test]
fn section_10_3_start_match() {
    let waiting = host_waiting();
    let harness_waiting = harness(&waiting);
    assert!(is_disabled(&harness_waiting, Role::Button, "Start match"));
    assert!(has_text(
        &harness_waiting,
        "Waiting for all seats to be filled"
    ));

    let not_ready = host_online(Err(StartBlocked::NotAllReady));
    let harness_not_ready = harness(&not_ready);
    assert!(is_disabled(&harness_not_ready, Role::Button, "Start match"));
    assert!(has_text(
        &harness_not_ready,
        "Waiting for all players to be ready"
    ));

    let ready = against_ai(Ok(()));
    let mut harness = harness(&ready);
    assert!(!is_disabled(&harness, Role::Button, "Start match"));
    assert!(!has_text(&harness, "Waiting for all players to be ready"));
    click(&mut harness, "Start match");
    assert_eq!(commands(&harness), vec![Command::StartMatch]);
}

/// Start match is the host's: the joiner is not shown it.
#[test]
fn section_10_3_the_joiner_has_no_start() {
    let view = joiner();
    let harness = harness(&view);
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Start match")
            .is_none()
    );
}

/// Settings opens the settings screen over the lobby.
#[test]
fn section_10_3_settings() {
    let view = joiner();
    let mut harness = harness(&view);
    click(&mut harness, "Settings");
    assert!(
        harness
            .state()
            .requests
            .contains(&ScreenRequest::Open(crate::Screen::Settings))
    );
    assert!(commands(&harness).is_empty());
}

// ---------------------------------------------------------------------------
// Leave.
// ---------------------------------------------------------------------------

/// The host of an online lobby is asked whether to close it; Leave then
/// leaves.
#[test]
fn section_10_3_the_host_is_asked_before_closing() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    click(&mut harness, "Leave");
    assert!(has_text(
        &harness,
        "Close the lobby? The other player returns to the main menu."
    ));
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    assert!(commands(&harness).is_empty());
    click(&mut harness, "Leave");
    assert_eq!(commands(&harness), vec![Command::Leave]);
    assert!(!has_text(
        &harness,
        "Close the lobby? The other player returns to the main menu."
    ));
}

/// Escape is Leave: it asks. Cancel, or Escape again, keeps the lobby.
#[test]
fn section_10_3_escape_asks_and_cancel_stays() {
    let view = joiner();
    let mut harness = harness(&view);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(has_text(&harness, "Leave the lobby?"));
    click(&mut harness, "Cancel");
    assert!(!has_text(&harness, "Leave the lobby?"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(has_text(&harness, "Leave the lobby?"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!has_text(&harness, "Leave the lobby?"));
    assert!(commands(&harness).is_empty());
}

/// Against the AI the question is the plain one.
#[test]
fn section_10_3_leaving_the_ai_lobby() {
    let view = against_ai(Ok(()));
    let mut harness = harness(&view);
    click(&mut harness, "Leave");
    assert!(has_text(&harness, "Leave the lobby?"));
    click(&mut harness, "Leave");
    assert_eq!(commands(&harness), vec![Command::Leave]);
}

// ---------------------------------------------------------------------------
// Docked chat.
// ---------------------------------------------------------------------------

/// The width of the panel the router docks on the right in these tests.
const DOCKED_POINTS: f32 = 480.0;

/// Draws a panel on the right, as the router docks chat (section 10.3:
/// treemom's choice of a chat docked at the right of an online lobby), then
/// the lobby.
fn beside_docked_panel(context: &mut ScreenContext<'_, '_>, rec: &mut Rec) {
    egui::Panel::right("docked_for_test")
        .resizable(false)
        .exact_size(DOCKED_POINTS)
        .show(context.ui, |ui| ui.label("docked"));
    recording(context, rec);
}

/// Section 10.3: the lobby lays out in the space left of the docked chat;
/// none of its controls reach under the panel.
#[test]
fn section_10_3_the_lobby_stays_left_of_the_docked_chat() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Rec::default(),
        beside_docked_panel,
    );
    harness.run_ok();
    let edge = SMALLEST_WINDOW.x - DOCKED_POINTS;
    for role in [Role::Button, Role::RadioButton, Role::Label] {
        for node in harness.query_all_by_role(role) {
            let label = node.accesskit_node().label().unwrap_or_default();
            if node.accesskit_node().value().as_deref() == Some("docked") {
                continue;
            }
            let Some(rect) = node.accesskit_node().bounding_box() else {
                continue;
            };
            assert!(
                rect.x1 as f32 <= edge + 0.5,
                "{role:?} {label:?} reaches {} past the docked edge {edge}",
                rect.x1,
            );
        }
    }
}
