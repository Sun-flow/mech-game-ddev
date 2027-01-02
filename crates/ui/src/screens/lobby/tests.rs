//! Tests of the lobby against SPECS.md sections 10.3 and 7.3: the seat
//! list, the invite, the match settings, the team entries, Ready, Start
//! match and Leave.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::invite::{Invite, encode_invite};
use protocol::message::{AiLevel, LobbyState, Seat};
use session::view::{OnlineView, View};

use super::*;
use crate::base::access::harness::{
    Driven, Fixture, Shown, arrow_walk_across, check_screen, commands, drive, driven_harness,
    focused_label, has_text, press, requests, screen_harness,
};
use crate::base::access::text_table_problems;
use crate::base::context::ScreenRequest;
use crate::base::scale::SMALLEST_WINDOW;
use crate::base::text::{TextOwner, TextPart};

mod lists;

fn person(slot: u8, name: &str, colour: u8, ready: bool) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Person,
        level: AiLevel::Random,
        name: name.to_string(),
        colour,
        ready,
        shares: false,
    }
}

fn ai(slot: u8, colour: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Ai,
        level: AiLevel::Medium,
        name: String::new(),
        colour,
        ready: true,
        shares: false,
    }
}

fn empty(slot: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Empty,
        level: AiLevel::Random,
        name: String::new(),
        colour: 0,
        ready: false,
        shares: false,
    }
}

fn settings(walls: u8, draft_ban: bool) -> MatchSettings {
    MatchSettings {
        walls,
        draft_ban,
        ..MatchSettings::online_start()
    }
}

/// A lobby as the view lends it, kept for the whole test.
fn lobby_state(seats: Vec<Seat>, settings: MatchSettings) -> &'static LobbyState {
    lobby_on(0, seats, settings)
}

/// A lobby on the layout numbered `layout` (section 16.1).
fn lobby_on(layout: u8, seats: Vec<Seat>, settings: MatchSettings) -> &'static LobbyState {
    Box::leak(Box::new(LobbyState {
        layout,
        settings,
        seats,
    }))
}

/// An AI seat with a made-up name (section 16.4).
fn named_ai(slot: u8, name: &str, colour: u8) -> Seat {
    Seat {
        name: name.to_string(),
        ..ai(slot, colour)
    }
}

/// The host of an online round robin (section 16.8, the mockup): five
/// people, an empty seat and two AI seats.
fn host_round_robin() -> View<'static> {
    let lobby = lobby_on(
        3,
        vec![
            person(0, "Kestrel", 1, false),
            person(1, "Halcyon", 2, true),
            person(2, "Marlin", 3, true),
            person(3, "Juniper", 4, false),
            person(4, "Osprey", 5, true),
            empty(5),
            named_ai(6, "Anvil", 7),
            named_ai(7, "Bastion", 8),
        ],
        settings(2, true),
    );
    view(
        PlayMode::Online,
        0,
        lobby,
        Err(StartBlocked::SeatsNotFilled),
        Some(invite()),
    )
}

/// The host of an online free-for-all: two people, an AI and an empty
/// seat, walls random.
fn host_free_for_all() -> View<'static> {
    let lobby = lobby_on(
        2,
        vec![
            person(0, "Kestrel", 1, false),
            person(1, "Halcyon", 2, true),
            named_ai(2, "Anvil", 3),
            empty(3),
        ],
        settings(WALLS_RANDOM, false),
    );
    view(
        PlayMode::Online,
        0,
        lobby,
        Err(StartBlocked::SeatsNotFilled),
        Some(invite()),
    )
}

/// A free-for-all against the AI with no network (section 16.4): three
/// named AI seats.
fn against_ai_free_for_all() -> View<'static> {
    let lobby = lobby_on(
        2,
        vec![
            person(0, "Kestrel", 1, false),
            named_ai(1, "Anvil", 2),
            named_ai(2, "Bastion", 3),
            named_ai(3, "Cinder", 4),
        ],
        settings(WALLS_OFF, false),
    );
    view(PlayMode::AgainstAi, 0, lobby, Ok(()), None)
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
        settings(WALLS_OFF, false),
    );
    view(PlayMode::Online, 0, lobby, start, Some(invite()))
}

/// The host of an online lobby that waits for its joiner.
fn host_waiting() -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 1, false), empty(1)],
        settings(WALLS_RANDOM, true),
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
        settings(3, true),
    );
    view(
        PlayMode::Online,
        1,
        lobby,
        Err(StartBlocked::NotAllReady),
        Some(invite()),
    )
}

/// A lobby against the AI: seat 1 is the AI's, named and ready.
fn against_ai(start: Result<(), StartBlocked>) -> View<'static> {
    let lobby = lobby_state(
        vec![person(0, "Kestrel", 3, false), named_ai(1, "Anvil", 2)],
        settings(WALLS_OFF, false),
    );
    view(PlayMode::AgainstAi, 0, lobby, start, None)
}

/// The same lobby with other match settings.
fn view_with_settings(shown: &View<'static>, settings: MatchSettings) -> View<'static> {
    let Place::Lobby(lobby) = &shown.place else {
        panic!("a lobby view");
    };
    let state = lobby_on(lobby.lobby.layout, lobby.lobby.seats.clone(), settings);
    view(
        lobby.mode,
        lobby.local_slot.0,
        state,
        lobby.start,
        shown.online.invite,
    )
}

/// The screen with what each of its frames gave and asked kept.
type Rec = Driven<State>;

fn harness<'a>(view: &'a View<'a>) -> Harness<'a, Shown<Rec>> {
    driven_harness(view, Fixture::default(), show)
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

/// Opens the fold "More settings" (A142), whatever its heading lists.
fn open_more(harness: &mut Harness<'_, Shown<Rec>>) {
    harness.get_by_label_contains("More settings").click();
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

/// AC73 with R11.8: a round robin's eight seats, with Add AI and Remove,
/// and a free-for-all against the AI pass the checks at every scale.
#[test]
fn r11_8_the_larger_lobbies_pass_the_checks() {
    let round_robin = host_round_robin();
    check_screen(&round_robin, State::default, show);
    let free_for_all = against_ai_free_for_all();
    check_screen(&free_for_all, State::default, show);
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
        "Lobby", "Players", "Seat 1", "Seat 2", "Wren", "host", "READY", "...",
    ] {
        assert!(has_text(&harness, words), "{words}");
    }
    // The player's own name is a field (A190).
    assert_eq!(own_name(&harness), "Kestrel");
}

/// An empty seat waits for a player; in a lobby against the AI the AI's seat
/// reads its made-up name and "AI" after it, and has no "host" mark (A136).
#[test]
fn section_10_3_empty_and_ai_seats() {
    let waiting = host_waiting();
    let harness_waiting = harness(&waiting);
    assert!(has_text(&harness_waiting, "Waiting for a player..."));

    let ai = against_ai(Ok(()));
    let harness_ai = harness(&ai);
    assert!(has_text(&harness_ai, "Anvil"));
    assert_eq!(harness_ai.query_all_by_label("AI").count(), 1);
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
        vec![settings(WALLS_OFF, true)],
    );
}

/// Section 4.4: "The setting "AI builder" was removed with the
/// counter-picking builder (R19.2)": the lobby shows no such row, with an
/// AI seat or without.
#[test]
fn section_10_3_the_lobby_has_no_ai_builder_setting() {
    let online = host_online(Err(StartBlocked::NotAllReady));
    let mut harness_online = harness(&online);
    open_more(&mut harness_online);
    assert!(
        harness_online
            .query_by_role_and_label(Role::SpinButton, "AI builder")
            .is_none()
    );

    let view = against_ai(Ok(()));
    let mut harness = harness(&view);
    open_more(&mut harness);
    assert!(
        harness
            .query_by_role_and_label(Role::SpinButton, "AI builder")
            .is_none()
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
        settings(WALLS_OFF, false),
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
    // Section 12.11 (A142): the settings it starts with are remembered for
    // the duel against the AI.
    assert_eq!(
        requests(&harness),
        vec![AppRequest::RememberMatchSettings {
            against_ai: true,
            mode: settings::LobbyMode::Duel,
            settings: settings(WALLS_OFF, false),
        }]
    );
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
    drive(show)(context, rec);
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

// ---------------------------------------------------------------------------
// The modes and AI seats (sections 16.4, 16.5 and 16.8; AC73).
// ---------------------------------------------------------------------------

fn layouts_sent(harness: &Harness<'_, Shown<Rec>>) -> Vec<LayoutId> {
    commands(harness)
        .into_iter()
        .filter_map(|command| match command {
            Command::SetLayout(layout) => Some(layout),
            _ => None,
        })
        .collect()
}

/// Section 16.8: "A Mode setting, the first of the match settings", with
/// the three modes' names; the host steps it with the arrows, which asks
/// for the layout (section 16.5).
#[test]
fn section_16_8_the_mode_setting() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    let mode = harness
        .get_by_role_and_label(Role::SpinButton, "Mode")
        .value();
    assert_eq!(mode.as_deref(), Some("Duel (2 players)"));
    press_on_setting(&mut harness, "Mode", Key::ArrowRight);
    press_on_setting(&mut harness, "Mode", Key::ArrowLeft);
    assert_eq!(layouts_sent(&harness), [LayoutId::Ffa4, LayoutId::Rr8]);
    // The setting comes first: before Terrain walls in the Tab order.
    let spins: Vec<String> = harness
        .query_all_by_role(Role::SpinButton)
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(spins.first().map(String::as_str), Some("Mode"));

    let round_robin = host_round_robin();
    let harness = self::harness(&round_robin);
    let mode = harness
        .get_by_role_and_label(Role::SpinButton, "Mode")
        .value();
    assert_eq!(mode.as_deref(), Some("Round robin (8 players)"));
    let free_for_all = host_free_for_all();
    let harness = self::harness(&free_for_all);
    let mode = harness
        .get_by_role_and_label(Role::SpinButton, "Mode")
        .value();
    assert_eq!(mode.as_deref(), Some("Free-for-all (4 players)"));
}

/// Section 16.5: a layout that cannot be chosen is stepped over: with a
/// person in seat 5 of a round robin neither the duel nor the free-for-all
/// has their seat, so the Mode setting asks for nothing.
#[test]
fn section_16_5_a_layout_that_cannot_be_chosen_is_stepped_over() {
    let lobby = lobby_on(
        3,
        vec![
            person(0, "Kestrel", 1, false),
            empty(1),
            empty(2),
            empty(3),
            person(4, "Osprey", 5, false),
            empty(5),
            empty(6),
            empty(7),
        ],
        settings(WALLS_OFF, false),
    );
    let view = view(
        PlayMode::Online,
        0,
        lobby,
        Err(StartBlocked::SeatsNotFilled),
        None,
    );
    let mut harness = harness(&view);
    press_on_setting(&mut harness, "Mode", Key::ArrowRight);
    press_on_setting(&mut harness, "Mode", Key::ArrowLeft);
    assert!(layouts_sent(&harness).is_empty());

    // With the person in seat 3 only, the free-for-all can be chosen and
    // the duel is stepped over.
    let lobby = lobby_on(
        3,
        vec![
            person(0, "Kestrel", 1, false),
            empty(1),
            empty(2),
            person(3, "Juniper", 4, false),
            empty(4),
            empty(5),
            empty(6),
            empty(7),
        ],
        settings(WALLS_OFF, false),
    );
    let seated = self::view(
        PlayMode::Online,
        0,
        lobby,
        Err(StartBlocked::SeatsNotFilled),
        None,
    );
    let mut harness = self::harness(&seated);
    press_on_setting(&mut harness, "Mode", Key::ArrowRight);
    assert_eq!(layouts_sent(&harness), [LayoutId::Ffa4]);
}

/// The joiner sees the host's mode, disabled.
#[test]
fn section_16_8_the_joiner_sees_the_mode_disabled() {
    let view = joiner();
    let mut harness = harness(&view);
    assert!(is_disabled(&harness, Role::SpinButton, "Mode"));
    press_on_setting(&mut harness, "Mode", Key::ArrowRight);
    assert!(layouts_sent(&harness).is_empty());
}

/// Section 16.4: against the AI the player changes the layout there as a
/// host does.
#[test]
fn section_16_4_against_the_ai_the_player_chooses_the_layout() {
    let view = against_ai(Ok(()));
    let mut harness = harness(&view);
    assert!(!is_disabled(&harness, Role::SpinButton, "Mode"));
    press_on_setting(&mut harness, "Mode", Key::ArrowRight);
    assert_eq!(layouts_sent(&harness), [LayoutId::Ffa4]);
}

/// Section 16.8: "The seat list shows as many seats as the mode has", one
/// list in seat order; an AI seat reads "AI" after its made-up name.
#[test]
fn section_16_8_the_seat_list_of_a_round_robin() {
    let view = host_round_robin();
    let harness = harness(&view);
    for number in 1..=8 {
        assert!(
            has_text(&harness, &format!("Seat {number}")),
            "seat {number}"
        );
    }
    assert!(!has_text(&harness, "Seat 9"));
    for words in ["Anvil", "Bastion", "Waiting for a player..."] {
        assert!(has_text(&harness, words), "{words}");
    }
    assert_eq!(harness.query_all_by_label("AI").count(), 2);
}

/// R16.9 and section 16.8: the host has "Add AI" on an empty seat and
/// "Remove" on an AI seat, which ask for the seat.
#[test]
fn section_16_8_the_host_adds_and_removes_ai_seats() {
    let view = host_round_robin();
    let mut harness = harness(&view);
    assert_eq!(
        harness
            .query_all_by_role_and_label(Role::Button, "Add AI")
            .count(),
        1
    );
    assert_eq!(
        harness
            .query_all_by_role_and_label(Role::Button, "Remove")
            .count(),
        2
    );
    click(&mut harness, "Add AI");
    assert_eq!(commands(&harness), vec![Command::AddAi { slot: Slot(5) }]);
    harness
        .query_all_by_role_and_label(Role::Button, "Remove")
        .next()
        .expect("a Remove")
        .click();
    harness.run_ok();
    assert_eq!(
        commands(&harness),
        vec![
            Command::AddAi { slot: Slot(5) },
            Command::RemoveAi { slot: Slot(6) }
        ]
    );
}

/// R16.9: only the host of an online lobby adds and removes AI seats: a
/// joiner sees neither button, and against the AI every other seat is an
/// AI already (section 16.4).
#[test]
fn r16_9_no_ai_buttons_for_a_joiner_or_against_the_ai() {
    let lobby = lobby_on(
        2,
        vec![
            person(0, "Kestrel", 1, true),
            person(1, "Halcyon", 2, false),
            named_ai(2, "Anvil", 3),
            empty(3),
        ],
        settings(WALLS_OFF, false),
    );
    let joining = view(
        PlayMode::Online,
        1,
        lobby,
        Err(StartBlocked::SeatsNotFilled),
        None,
    );
    let offline = against_ai_free_for_all();
    for view in [joining, offline] {
        let harness = harness(&view);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Add AI")
                .is_none()
        );
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Remove")
                .is_none()
        );
    }
}

// ---------------------------------------------------------------------------
// The level of each AI seat (R19.2).
// ---------------------------------------------------------------------------

/// An AI seat at `level`.
fn levelled_ai(slot: u8, name: &str, colour: u8, level: AiLevel) -> Seat {
    Seat {
        level,
        ..named_ai(slot, name, colour)
    }
}

/// A free-for-all against the AI at Easy, Medium and Hard.
fn against_ai_mixed() -> View<'static> {
    let lobby = lobby_on(
        2,
        vec![
            person(0, "Kestrel", 1, false),
            levelled_ai(1, "Anvil", 2, AiLevel::Easy),
            levelled_ai(2, "Bastion", 3, AiLevel::Medium),
            levelled_ai(3, "Cinder", 4, AiLevel::Hard),
        ],
        settings(WALLS_OFF, false),
    );
    view(PlayMode::AgainstAi, 0, lobby, Ok(()), None)
}

/// A joiner's free-for-all with an AI at Hard and one at Easy.
fn joiner_with_ai_seats() -> View<'static> {
    let lobby = lobby_on(
        2,
        vec![
            person(0, "Kestrel", 1, true),
            person(1, "Halcyon", 2, false),
            levelled_ai(2, "Anvil", 3, AiLevel::Hard),
            levelled_ai(3, "Bastion", 4, AiLevel::Easy),
        ],
        settings(WALLS_OFF, false),
    );
    view(
        PlayMode::Online,
        1,
        lobby,
        Err(StartBlocked::NotAllReady),
        None,
    )
}

fn levels_sent(harness: &Harness<'_, Shown<Rec>>) -> Vec<(u8, AiLevel)> {
    commands(harness)
        .into_iter()
        .filter_map(|command| match command {
            Command::SetAiLevel { slot, level } => Some((slot.0, level)),
            _ => None,
        })
        .collect()
}

fn levels_remembered(harness: &Harness<'_, Shown<Rec>>) -> Vec<settings::AiLevel> {
    requests(harness)
        .into_iter()
        .filter_map(|request| match request {
            AppRequest::RememberAiLevel(level) => Some(level),
            _ => None,
        })
        .collect()
}

/// R19.2 and section 10.3: "an AI seat shows its level after its name, and
/// the host changes it there as a setting is changed: Left and Right or a
/// click go round Easy, Medium, Hard". Against the AI the player owns the
/// lobby. Each change asks the session for that seat's level and the
/// settings file to keep it as `ai_level` (section 12.11).
#[test]
fn r19_2_an_ai_seat_shows_its_level_and_the_owner_changes_it() {
    let view = against_ai(Ok(()));
    let mut harness = harness(&view);
    assert_eq!(
        value_of(&harness, "Level of Anvil").as_deref(),
        Some("Medium")
    );
    // The view stays at Medium, so each key steps from there.
    press_on_setting(&mut harness, "Level of Anvil", Key::ArrowRight);
    press_on_setting(&mut harness, "Level of Anvil", Key::ArrowLeft);
    press_on_setting(&mut harness, "Level of Anvil", Key::Space);
    harness
        .get_by_role_and_label(Role::SpinButton, "Level of Anvil")
        .click();
    harness.run_ok();
    assert_eq!(
        levels_sent(&harness),
        [
            (1, AiLevel::Hard),
            (1, AiLevel::Easy),
            (1, AiLevel::Hard),
            (1, AiLevel::Hard)
        ]
    );
    assert_eq!(
        levels_remembered(&harness),
        [
            settings::AiLevel::Hard,
            settings::AiLevel::Easy,
            settings::AiLevel::Hard,
            settings::AiLevel::Hard
        ]
    );
    // A level is no match setting: nothing else is asked.
    assert!(match_settings_sent(&harness).is_empty());
}

/// R19.2: "Each AI seat has a level of its own": each seat's control shows
/// and changes its own seat, and goes round from Hard back to Easy.
#[test]
fn r19_2_each_ai_seat_has_a_control_of_its_own() {
    let view = against_ai_mixed();
    let mut harness = harness(&view);
    for (label, level) in [
        ("Level of Anvil", "Easy"),
        ("Level of Bastion", "Medium"),
        ("Level of Cinder", "Hard"),
    ] {
        assert_eq!(value_of(&harness, label).as_deref(), Some(level), "{label}");
    }
    press_on_setting(&mut harness, "Level of Cinder", Key::ArrowRight);
    press_on_setting(&mut harness, "Level of Anvil", Key::ArrowLeft);
    press_on_setting(&mut harness, "Level of Bastion", Key::ArrowRight);
    assert_eq!(
        levels_sent(&harness),
        [(3, AiLevel::Easy), (1, AiLevel::Hard), (2, AiLevel::Hard)]
    );

    // The host of an online lobby has one on each AI seat too.
    let online = host_round_robin();
    let mut harness_online = self::harness(&online);
    press_on_setting(&mut harness_online, "Level of Bastion", Key::ArrowLeft);
    assert_eq!(levels_sent(&harness_online), [(7, AiLevel::Easy)]);
    assert_eq!(
        value_of(&harness_online, "Level of Anvil").as_deref(),
        Some("Medium")
    );
}

/// Section 10.3: everyone but the owner of the lobby reads an AI seat's
/// level as text and has no control for it.
#[test]
fn r19_2_a_joiner_reads_the_levels_and_cannot_change_them() {
    let view = joiner_with_ai_seats();
    let harness = harness(&view);
    assert!(has_text(&harness, "Hard"));
    assert!(has_text(&harness, "Easy"));
    assert!(!has_text(&harness, "Medium"));
    for label in ["Level of Anvil", "Level of Bastion"] {
        assert!(
            harness
                .query_by_role_and_label(Role::SpinButton, label)
                .is_none(),
            "{label}"
        );
    }
    assert!(levels_sent(&harness).is_empty());
}

/// R11.8: the lobbies with levels on their AI seats pass the checks at
/// every scale, for the owner and for a joiner.
#[test]
fn r11_8_the_levels_pass_the_checks() {
    let mixed = against_ai_mixed();
    check_screen(&mixed, State::default, show);
    let joiner = joiner_with_ai_seats();
    check_screen(&joiner, State::default, show);
}

/// R19.1: "The random builder stays, for tests and the harness only: no
/// lobby offers it", and the three levels are named.
#[test]
fn r19_1_the_lobby_offers_easy_medium_and_hard() {
    assert_eq!(AI_LEVELS, [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard]);
    let names: Vec<&str> = AI_LEVELS
        .iter()
        .filter_map(|&level| level_text(level))
        .map(|entry| entry.english)
        .collect();
    assert_eq!(names, ["Easy", "Medium", "Hard"]);
    assert!(level_text(AiLevel::Random).is_none());
    assert_eq!(remembered::file_level(AiLevel::Random), None);
    for level in AI_LEVELS {
        let kept = remembered::file_level(level).expect("a level of the file");
        assert_eq!(remembered::seat_level(kept), level);
    }
}

/// Section 16.8: "Terrain walls lists only the wall layouts of the chosen
/// mode": in a free-for-all Off, Random, Centre block (7) and Four pillars
/// (8).
#[test]
fn section_16_8_terrain_walls_lists_the_modes_wall_layouts() {
    let view = host_free_for_all();
    let mut harness = harness(&view);
    let walls = harness
        .get_by_role_and_label(Role::SpinButton, "Terrain walls")
        .value();
    assert_eq!(walls.as_deref(), Some("Random"));
    press_on_setting(&mut harness, "Terrain walls", Key::ArrowRight);
    press_on_setting(&mut harness, "Terrain walls", Key::ArrowLeft);
    let sent: Vec<u8> = match_settings_sent(&harness)
        .iter()
        .map(|settings| settings.walls)
        .collect();
    assert_eq!(sent, [7, WALLS_OFF]);
    assert_eq!(walls_text(7).english, "Centre block");
    assert_eq!(walls_text(8).english, "Four pillars");
    assert_eq!(walls_order(LayoutId::Ffa4), [WALLS_OFF, WALLS_RANDOM, 7, 8]);
    assert_eq!(
        walls_order(LayoutId::Rr8),
        [WALLS_OFF, WALLS_RANDOM, 1, 2, 3, 4, 5]
    );
    assert_eq!(
        walls_order(LayoutId::Duel),
        [WALLS_OFF, WALLS_RANDOM, 1, 2, 3, 4, 5]
    );
}

// ---------------------------------------------------------------------------
// The host's match settings of section 4.4 (A142).
// ---------------------------------------------------------------------------

fn value_of(harness: &Harness<'_, Shown<Rec>>, label: &str) -> Option<String> {
    harness
        .get_by_role_and_label(Role::SpinButton, label)
        .value()
}

/// Build timer stands in the list and goes round 30 s, 60 s, 90 s, 2 min,
/// 3 min and No limit.
#[test]
fn section_4_4_the_build_timer_goes_round_its_values() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    assert_eq!(value_of(&harness, "Build timer").as_deref(), Some("60 s"));
    press_on_setting(&mut harness, "Build timer", Key::ArrowLeft);
    let sent = match_settings_sent(&harness);
    assert_eq!(sent.last().map(|settings| settings.build_timer_s), Some(30));

    let ai = against_ai(Ok(()));
    let mut harness = self::harness(&ai);
    let mut no_limit = settings(WALLS_OFF, false);
    no_limit.build_timer_s = 0;
    let shown = view_with_settings(&ai, no_limit);
    let mut harness_no_limit = self::harness(&shown);
    assert_eq!(
        value_of(&harness_no_limit, "Build timer").as_deref(),
        Some("No limit")
    );
    press_on_setting(&mut harness_no_limit, "Build timer", Key::ArrowRight);
    let sent = match_settings_sent(&harness_no_limit);
    assert_eq!(sent.last().map(|settings| settings.build_timer_s), Some(30));
    press_on_setting(&mut harness, "Build timer", Key::ArrowRight);
    let sent = match_settings_sent(&harness);
    assert_eq!(sent.last().map(|settings| settings.build_timer_s), Some(90));
}

/// The rest stand under the fold, closed when the lobby opens; its heading
/// lists those that differ from where an online lobby starts.
#[test]
fn section_10_3_the_fold_holds_the_rest_and_lists_what_differs() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    assert!(
        harness
            .query_by_role_and_label(Role::SpinButton, "Packs per round")
            .is_none()
    );
    open_more(&mut harness);
    for label in [
        "Last player timer",
        "Starting life points",
        "Gold per round",
        "Starting gold",
        "Packs per round",
        "Longest battle",
    ] {
        assert!(
            harness
                .query_by_role_and_label(Role::SpinButton, label)
                .is_some(),
            "{label}"
        );
    }
    // Draft/ban is off and this is a duel.
    assert!(
        harness
            .query_by_role_and_label(Role::SpinButton, "Bans per player")
            .is_none()
    );
    assert!(
        harness
            .query_by_role_and_label(Role::SpinButton, "Points to win")
            .is_none()
    );
    assert_eq!(
        value_of(&harness, "Gold per round").as_deref(),
        Some("200 x round")
    );
    press_on_setting(&mut harness, "Packs per round", Key::ArrowRight);
    let sent = match_settings_sent(&harness);
    assert_eq!(
        sent.last().map(|settings| settings.packs_per_round),
        Some(4)
    );

    let mut changed = settings(WALLS_OFF, false);
    changed.packs_per_round = 4;
    changed.longest_battle_s = 360;
    let shown = view_with_settings(&view, changed);
    let harness = self::harness(&shown);
    assert!(has_text(
        &harness,
        "More settings (Packs per round 4, Longest battle 6 min)"
    ));
}

/// R17.13: Starting gold stands under the fold after Gold per round, at
/// 100 when a lobby opens, and goes round 0, 100 and 200.
#[test]
fn r17_13_starting_gold_stands_after_gold_per_round_and_goes_round_its_values() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    assert!(
        harness
            .query_by_role_and_label(Role::SpinButton, "Starting gold")
            .is_none(),
        "the fold is closed when the lobby opens"
    );
    open_more(&mut harness);
    assert_eq!(value_of(&harness, "Starting gold").as_deref(), Some("100"));
    let top_of = |label: &str| {
        harness
            .get_by_role_and_label(Role::SpinButton, label)
            .rect()
            .top()
    };
    assert!(top_of("Gold per round") < top_of("Starting gold"));
    assert!(top_of("Starting gold") < top_of("Packs per round"));

    press_on_setting(&mut harness, "Starting gold", Key::ArrowRight);
    let sent = match_settings_sent(&harness);
    assert_eq!(
        sent.last().map(|settings| settings.starting_gold),
        Some(200)
    );
    press_on_setting(&mut harness, "Starting gold", Key::ArrowLeft);
    let sent = match_settings_sent(&harness);
    assert_eq!(sent.last().map(|settings| settings.starting_gold), Some(0));

    // From the last value it goes back to the first, and the fold's
    // heading names a value that differs from where a lobby starts.
    let mut changed = settings(WALLS_OFF, false);
    changed.starting_gold = 200;
    let shown = view_with_settings(&view, changed);
    let mut harness = self::harness(&shown);
    assert!(has_text(&harness, "More settings (Starting gold 200)"));
    open_more(&mut harness);
    press_on_setting(&mut harness, "Starting gold", Key::ArrowRight);
    let sent = match_settings_sent(&harness);
    assert_eq!(sent.last().map(|settings| settings.starting_gold), Some(0));
}

/// Starting life points: Custom shows a number field; a typed value is
/// clamped to 1 to 10,000.
#[test]
fn section_10_3_custom_starting_life_points_are_clamped() {
    let mut high = settings(WALLS_OFF, false);
    high.starting_lp = 5_000;
    let view = view_with_settings(&host_online(Err(StartBlocked::NotAllReady)), high);
    let mut harness = harness(&view);
    open_more(&mut harness);
    assert_eq!(
        value_of(&harness, "Starting life points").as_deref(),
        Some("5,000")
    );
    press_on_setting(&mut harness, "Starting life points", Key::ArrowRight);
    assert_eq!(
        value_of(&harness, "Starting life points").as_deref(),
        Some("Custom")
    );
    assert!(
        match_settings_sent(&harness).is_empty(),
        "Custom alone sends nothing"
    );
    let field = harness.get_by_role_and_label(Role::TextInput, "Life points (1 to 10,000)");
    field.focus();
    harness.run_ok();
    harness
        .get_by_role_and_label(Role::TextInput, "Life points (1 to 10,000)")
        .type_text("0");
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let sent = match_settings_sent(&harness);
    assert_eq!(
        sent.last().map(|settings| settings.starting_lp),
        Some(10_000)
    );
}

/// In a free-for-all, Points to win stands in place of the starting life
/// points; with Draft/ban on, Bans per player shows.
#[test]
fn section_10_3_points_in_a_free_for_all_and_bans_with_draft_ban() {
    let view = host_free_for_all();
    let mut harness = harness(&view);
    open_more(&mut harness);
    assert_eq!(
        value_of(&harness, "Points to win").as_deref(),
        Some("3,000")
    );
    assert!(
        harness
            .query_by_role_and_label(Role::SpinButton, "Starting life points")
            .is_none()
    );
    let banning = host_round_robin();
    let mut harness = self::harness(&banning);
    open_more(&mut harness);
    assert_eq!(value_of(&harness, "Bans per player").as_deref(), Some("2"));
    press_on_setting(&mut harness, "Bans per player", Key::ArrowRight);
    let sent = match_settings_sent(&harness);
    assert_eq!(
        sent.last().map(|settings| settings.bans_per_player),
        Some(3)
    );
}

// ---------------------------------------------------------------------------
// The player's own name (section 10.3, A190).
// ---------------------------------------------------------------------------

/// The label of the field of the player's own name.
const OWN_NAME_FIELD: &str = "Your display name";

/// The text the field of the player's own name holds.
fn own_name(harness: &Harness<'_, Shown<Rec>>) -> String {
    harness
        .get_by_role_and_label(Role::TextInput, OWN_NAME_FIELD)
        .value()
        .unwrap_or_default()
}

/// Gives the field focus and types `typed` after what it holds.
fn type_in_own_name(harness: &mut Harness<'_, Shown<Rec>>, typed: &str) {
    harness
        .get_by_role_and_label(Role::TextInput, OWN_NAME_FIELD)
        .focus();
    harness.run_ok();
    if !typed.is_empty() {
        harness
            .get_by_role_and_label(Role::TextInput, OWN_NAME_FIELD)
            .type_text(typed);
        harness.run_ok();
    }
}

/// The names the screen asked the session to set.
fn names_sent(harness: &Harness<'_, Shown<Rec>>) -> Vec<String> {
    commands(harness)
        .into_iter()
        .filter_map(|command| match command {
            Command::SetName(name) => Some(name),
            _ => None,
        })
        .collect()
}

/// Section 10.3 (A190): the player's own seat holds their name in a text
/// field, for the host, a joiner and against the AI; another player's name
/// is not a field.
#[test]
fn section_10_3_the_own_name_is_a_field_in_the_own_seat() {
    for (view, own) in [
        (host_online(Err(StartBlocked::NotAllReady)), "Kestrel"),
        (joiner(), "Wren"),
        (against_ai(Ok(())), "Kestrel"),
    ] {
        let harness = harness(&view);
        assert_eq!(own_name(&harness), own);
        assert_eq!(
            harness.query_all_by_role(Role::TextInput).count(),
            1,
            "one field: the own name"
        );
    }
    let view = joiner();
    let harness = harness(&view);
    assert!(has_text(&harness, "Kestrel"), "the host's name is a label");
}

/// Enter sends what was typed, once, and asks for it to be saved in the
/// settings file; the field keeps it.
#[test]
fn section_10_3_enter_sends_the_new_name_and_saves_it() {
    let view = joiner();
    let mut harness = harness(&view);
    type_in_own_name(&mut harness, " Fox ");
    assert!(names_sent(&harness).is_empty(), "nothing before Enter");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    harness.run_ok();
    assert_eq!(names_sent(&harness), vec!["Wren Fox".to_string()]);
    assert_eq!(
        requests(&harness),
        vec![AppRequest::SaveDisplayName("Wren Fox".to_string())]
    );
    assert_eq!(own_name(&harness), "Wren Fox");
}

/// Moving focus away sends it too; a name that was not changed sends
/// nothing.
#[test]
fn section_10_3_moving_focus_away_sends_a_changed_name_only() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    type_in_own_name(&mut harness, "");
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert!(names_sent(&harness).is_empty(), "unchanged");
    assert!(requests(&harness).is_empty());

    type_in_own_name(&mut harness, "2");
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(names_sent(&harness), vec!["Kestrel2".to_string()]);
}

/// An emptied field sends the empty name, which the lobby shows as
/// "Player" and the seat's number, and the field then shows that.
#[test]
fn section_10_3_an_emptied_name_is_player_and_the_seat_number() {
    let view = joiner();
    let mut harness = harness(&view);
    type_in_own_name(&mut harness, "");
    press(&mut harness, Modifiers::COMMAND, Key::A);
    press(&mut harness, Modifiers::NONE, Key::Backspace);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    harness.run_ok();
    assert_eq!(names_sent(&harness), vec![String::new()]);
    assert_eq!(own_name(&harness), "Player 2");
}

/// Escape in the field puts the seat's name back and sends nothing, and
/// that press does not ask to leave the lobby.
#[test]
fn section_10_3_escape_in_the_name_field_puts_the_name_back() {
    let view = joiner();
    let mut harness = harness(&view);
    type_in_own_name(&mut harness, "Fox");
    assert_eq!(own_name(&harness), "WrenFox");
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.run_ok();
    assert_eq!(own_name(&harness), "Wren");
    assert!(names_sent(&harness).is_empty());
    assert!(requests(&harness).is_empty());
    assert!(!has_text(&harness, "Leave the lobby?"));
    // With the field left, Escape is Leave again.
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(has_text(&harness, "Leave the lobby?"));
}

/// Section 10.3: "the level's control ends before the seat's READY and
/// Remove": in a hosted lobby with ready AI seats the control meets
/// neither, at 100% and at 150% of the interface scale, and still changes
/// the level.
#[test]
fn section_10_3_an_ai_seats_level_meets_neither_ready_nor_remove() {
    let lobby = lobby_on(
        2,
        vec![
            person(0, "Kestrel", 1, true),
            levelled_ai(1, "Anvil", 2, AiLevel::Medium),
            levelled_ai(2, "Bastion", 3, AiLevel::Medium),
            levelled_ai(3, "Cinder", 4, AiLevel::Medium),
        ],
        settings(WALLS_OFF, false),
    );
    let view = view(PlayMode::Online, 0, lobby, Ok(()), Some(invite()));
    for scale in [1.0, 1.5] {
        let mut harness = harness(&view);
        harness.set_pixels_per_point(scale);
        harness.run_ok();
        let levels: Vec<egui::Rect> = ["Anvil", "Bastion", "Cinder"]
            .iter()
            .map(|name| {
                harness
                    .get_by_role_and_label(Role::SpinButton, &format!("Level of {name}"))
                    .rect()
            })
            .collect();
        assert_eq!(levels.len(), 3);
        let others: Vec<egui::Rect> = harness
            .query_all_by_label("READY")
            .chain(harness.query_all_by_role_and_label(Role::Button, "Remove"))
            .map(|node| node.rect())
            .collect();
        assert_eq!(others.len(), 7, "four READY and three Remove");
        for level in &levels {
            assert!(level.width() >= 100.0, "at {scale}: a control of {level:?}");
            for other in &others {
                assert!(
                    !level.intersects(*other),
                    "at {scale}: {level:?} meets {other:?}"
                );
            }
        }
        press_on_setting(&mut harness, "Level of Bastion", Key::ArrowRight);
        assert_eq!(levels_sent(&harness), [(2, AiLevel::Hard)]);
    }
}
