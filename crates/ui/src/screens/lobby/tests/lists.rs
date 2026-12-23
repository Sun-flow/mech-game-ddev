//! Tests of the lists of values of Mode and Terrain walls and of the
//! setting Reinforcement cards (SPECS.md sections 10.3 and 20.10; A224,
//! P71.16).

use egui::Pos2;

use super::*;

const WALLS_NAMES: [&str; 7] = [
    "Off",
    "Random",
    "Centre block",
    "Two pillars",
    "Three blocks",
    "Offset pair",
    "Two bars",
];

/// The values the open list shows, top to bottom.
fn listed(harness: &Harness<'_, Shown<Driven<State>>>) -> Vec<String> {
    let mut found: Vec<(f32, String)> = harness
        .query_all_by_role(Role::ListBoxOption)
        .filter_map(|node| Some((node.rect().top(), node.accesskit_node().label()?)))
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, words)| words).collect()
}

fn bar(harness: &Harness<'_, Shown<Driven<State>>>, setting: &str) -> egui::Rect {
    harness
        .get_by_role_and_label(Role::SpinButton, setting)
        .rect()
}

fn click_at(harness: &mut Harness<'_, Shown<Driven<State>>>, at: Pos2) {
    harness.hover_at(at);
    harness.run_ok();
    for pressed in [true, false] {
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run_ok();
}

/// "On Mode and Terrain walls a click on the bar ... opens a list of every
/// value under it, the current one marked"; a click chooses and closes it.
#[test]
fn a224_a_click_opens_the_list_and_a_click_chooses() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    assert!(listed(&harness).is_empty());
    let walls = bar(&harness, "Terrain walls");
    click_at(&mut harness, walls.center());
    assert_eq!(listed(&harness), WALLS_NAMES);
    assert!(match_settings_sent(&harness).is_empty());
    for name in WALLS_NAMES {
        let item = harness.get_by_role_and_label(Role::ListBoxOption, name);
        let selected = item.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True);
        assert_eq!(selected, name == "Off", "{name}");
        assert!(item.rect().top() >= walls.bottom());
    }
    let pillars = harness
        .get_by_role_and_label(Role::ListBoxOption, "Two pillars")
        .rect();
    click_at(&mut harness, pillars.center());
    let sent = match_settings_sent(&harness);
    assert_eq!(sent, [settings(2, false)]);
    assert!(listed(&harness).is_empty());
}

/// "Enter or Space opens"; "Up and Down move in it, Enter, Space or a click
/// chooses, Escape ... closes it", which does not ask to leave the lobby;
/// the marks go round at the ends.
#[test]
fn a224_the_list_by_keyboard() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    press_on_setting(&mut harness, "Terrain walls", Key::Space);
    assert_eq!(listed(&harness), WALLS_NAMES);
    // Off, then up round to the last.
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(listed(&harness).is_empty());
    assert_eq!(match_settings_sent(&harness), [settings(5, false)]);

    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(listed(&harness), WALLS_NAMES);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(listed(&harness).is_empty());
    assert_eq!(match_settings_sent(&harness).len(), 1);
    assert!(!harness.state().state.state.confirm_leave);
    assert_eq!(focused_label(&harness).as_deref(), Some("Terrain walls"));

    // Left and Right still go round the values, and the list stays open.
    press(&mut harness, Modifiers::NONE, Key::Space);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(match_settings_sent(&harness).len(), 2);
    assert_eq!(listed(&harness), WALLS_NAMES);
    // Moving the focus away closes it.
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert!(listed(&harness).is_empty());
}

/// "a click outside closes it", and so does a second click on the bar; the
/// arrows of the bar step as before; one list is open at a time.
#[test]
fn a224_what_closes_the_list() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    let walls = bar(&harness, "Terrain walls");
    click_at(&mut harness, walls.center());
    click_at(&mut harness, walls.center());
    assert!(listed(&harness).is_empty());
    click_at(&mut harness, walls.center());
    let outside = egui::pos2(walls.left() - 60.0, walls.top());
    click_at(&mut harness, outside);
    assert!(listed(&harness).is_empty());
    assert!(match_settings_sent(&harness).is_empty());

    click_at(&mut harness, walls.center());
    let mode = bar(&harness, "Mode");
    click_at(&mut harness, mode.center());
    assert_eq!(
        listed(&harness),
        [
            "Duel (2 players)",
            "Free-for-all (4 players)",
            "Round robin (8 players)"
        ]
    );
    let right = egui::pos2(mode.right() - 8.0, mode.center().y);
    click_at(&mut harness, right);
    assert_eq!(layouts_sent(&harness), [LayoutId::Ffa4]);
}

/// P71.16: a mode that cannot be chosen now is listed, cannot be clicked
/// and is stepped over.
#[test]
fn a224_a_mode_that_cannot_be_chosen() {
    let mut seats: Vec<Seat> = (0..8).map(empty).collect();
    seats[0] = person(0, "Kestrel", 1, false);
    seats[3] = person(3, "Juniper", 4, false);
    let lobby = lobby_on(3, seats, settings(WALLS_OFF, false));
    let blocked = Err(StartBlocked::SeatsNotFilled);
    let view = view(PlayMode::Online, 0, lobby, blocked, None);
    let mut harness = harness(&view);
    let mode = bar(&harness, "Mode");
    click_at(&mut harness, mode.center());
    let duel = harness
        .get_by_role_and_label(Role::ListBoxOption, "Duel (2 players)")
        .rect();
    assert!(is_disabled(
        &harness,
        Role::ListBoxOption,
        "Duel (2 players)"
    ));
    click_at(&mut harness, duel.center());
    assert!(layouts_sent(&harness).is_empty());
    assert_eq!(listed(&harness).len(), 3);
    // From the round robin, down goes round over the duel.
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(layouts_sent(&harness), [LayoutId::Ffa4]);
}

/// A joiner's bar opens no list.
#[test]
fn a224_a_joiner_opens_no_list() {
    let view = joiner();
    let mut harness = harness(&view);
    let walls = bar(&harness, "Terrain walls");
    click_at(&mut harness, walls.center());
    assert!(listed(&harness).is_empty());
}

/// Section 20.10, "Lobby": "Reinforcement cards: On / Off", the last under
/// "More settings", whose heading names it once it is off.
#[test]
fn section_20_10_the_card_setting() {
    let view = host_online(Err(StartBlocked::NotAllReady));
    let mut harness = harness(&view);
    open_more(&mut harness);
    let last = harness
        .query_all_by_role(Role::SpinButton)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .and_then(|node| node.accesskit_node().label());
    assert_eq!(last.as_deref(), Some("Reinforcement cards"));
    press_on_setting(&mut harness, "Reinforcement cards", Key::Space);
    let off = MatchSettings {
        cards: false,
        ..settings(WALLS_OFF, false)
    };
    assert_eq!(match_settings_sent(&harness), [off]);
    let shown = super::super::Shown {
        points: false,
        bans: false,
    };
    assert_eq!(
        more_heading(&off, shown),
        "More settings (Reinforcement cards Off)"
    );
}
