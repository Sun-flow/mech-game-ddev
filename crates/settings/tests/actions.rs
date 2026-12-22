//! The action table of SPECS.md section 12.10.

use settings::actions::{action_table, is_active, share_a_state};
use settings::{Action, ActiveWhen, InputContext, InputState, KeyChord};

use ActiveWhen::{
    Battle, Build, BuildAndWait, Chat, Debug, DebugOffline, Everywhere, Field, GameOver,
};

/// The table of section 12.10, row by row, in the table's order: the name,
/// the first and second default keys ("" for an empty slot), and when it is
/// active.
const TABLE: [(&str, &str, &str, ActiveWhen); 31] = [
    ("camera.pan_up", "KeyW", "ArrowUp", Field),
    ("camera.pan_down", "KeyS", "ArrowDown", Field),
    ("camera.pan_left", "KeyA", "ArrowLeft", Field),
    ("camera.pan_right", "KeyD", "ArrowRight", Field),
    ("camera.rotate_left", "KeyQ", "", Field),
    ("camera.rotate_right", "KeyE", "", Field),
    ("camera.zoom_in", "Equal", "", Field),
    ("camera.zoom_out", "Minus", "", Field),
    ("camera.recentre", "Space", "", Field),
    ("camera.reset_rotation", "End", "", Field),
    ("build.rotate", "KeyR", "", Build),
    ("build.refund", "KeyZ", "", Build),
    ("build.sell_pack", "KeyX", "", Build),
    ("build.undo", "Ctrl+KeyZ", "", Build),
    ("build.toggle_grid", "KeyG", "", BuildAndWait),
    ("build.next_pack", "Period", "", BuildAndWait),
    ("build.previous_pack", "Comma", "", BuildAndWait),
    ("build.lock_in", "Ctrl+Enter", "", Build),
    ("build.cards", "KeyC", "", BuildAndWait),
    ("battle.speed_up", "BracketRight", "", Battle),
    ("battle.speed_down", "BracketLeft", "", Battle),
    ("battle.inspect_next", "Period", "", Battle),
    ("battle.inspect_previous", "Comma", "", Battle),
    ("battle.next_board", "PageDown", "", Battle),
    ("battle.previous_board", "PageUp", "", Battle),
    ("chat.open", "KeyT", "", Chat),
    ("gameover.rematch", "KeyR", "", GameOver),
    ("display.toggle_fullscreen", "F11", "", Everywhere),
    ("feedback.open", "F8", "", Everywhere),
    ("debug.overlay", "F3", "", Debug),
    ("debug.panel", "F4", "", DebugOffline),
];

const ALL_STATES: [InputState; 8] = [
    InputState::Menu,
    InputState::Lobby,
    InputState::Ban,
    InputState::Build,
    InputState::BuildWait,
    InputState::Battle,
    InputState::Result,
    InputState::GameOver,
];

fn context(state: InputState, online: bool, debug_tools: bool) -> InputContext {
    InputContext {
        state,
        online,
        debug_tools,
    }
}

fn chord(text: &str) -> KeyChord {
    KeyChord::parse(text).expect("a valid chord in a test")
}

#[test]
fn the_table_has_one_row_per_action_in_order() {
    let rows = action_table();
    assert_eq!(rows.len(), 31);
    for (row, action) in rows.iter().zip(Action::ALL) {
        assert_eq!(row.action, action);
    }
}

#[test]
fn every_row_matches_the_table_of_the_spec() {
    for (index, (name, key, second, when)) in TABLE.iter().enumerate() {
        let row = &action_table()[index];
        assert_eq!(row.name, *name);
        assert_eq!(row.active_when, *when, "{name}");
        assert_eq!(row.default_keys[0], Some(chord(key)), "{name}");
        let second = (!second.is_empty()).then(|| chord(second));
        assert_eq!(row.default_keys[1], second, "{name}");
        assert_eq!(Action::ALL[index].row(), row);
        assert_eq!(Action::ALL[index].name(), *name);
    }
}

#[test]
fn names_round_trip_and_unknown_names_are_refused() {
    for action in Action::ALL {
        assert_eq!(Action::from_name(action.name()), Some(action));
    }
    for bad in [
        "",
        "camera.pan",
        "Camera.pan_up",
        "camera.pan_up ",
        "build",
        "CameraPanUp",
        "camera.pan_up\0",
    ] {
        assert_eq!(Action::from_name(bad), None, "{bad:?}");
    }
}

#[test]
fn field_actions_are_active_in_build_wait_battle_and_result() {
    for state in ALL_STATES {
        let expected = matches!(
            state,
            InputState::Build | InputState::BuildWait | InputState::Battle | InputState::Result
        );
        for online in [false, true] {
            assert_eq!(
                is_active(Action::CameraPanUp, context(state, online, false)),
                expected,
                "{state:?}"
            );
        }
    }
}

#[test]
fn build_actions_are_active_in_build_only() {
    for state in ALL_STATES {
        let expected = state == InputState::Build;
        assert_eq!(
            is_active(Action::BuildRotate, context(state, false, false)),
            expected,
            "{state:?}"
        );
        assert_eq!(
            is_active(Action::BuildLockIn, context(state, true, false)),
            expected,
            "{state:?}"
        );
    }
}

#[test]
fn battle_and_game_over_actions_are_active_in_their_state_only() {
    for state in ALL_STATES {
        assert_eq!(
            is_active(Action::BattleSpeedUp, context(state, false, false)),
            state == InputState::Battle
        );
        assert_eq!(
            is_active(Action::GameoverRematch, context(state, true, false)),
            state == InputState::GameOver
        );
    }
}

#[test]
fn chat_is_active_in_the_lobby_and_online_matches_only() {
    for state in ALL_STATES {
        assert!(
            !is_active(Action::ChatOpen, context(state, false, false)),
            "offline {state:?}"
        );
        let online_expected = state != InputState::Menu;
        assert_eq!(
            is_active(Action::ChatOpen, context(state, true, false)),
            online_expected,
            "online {state:?}"
        );
    }
    assert!(is_active(
        Action::ChatOpen,
        context(InputState::Lobby, true, false)
    ));
}

#[test]
fn fullscreen_is_active_everywhere() {
    for state in ALL_STATES {
        for online in [false, true] {
            for debug in [false, true] {
                assert!(is_active(
                    Action::DisplayToggleFullscreen,
                    context(state, online, debug)
                ));
            }
        }
    }
}

#[test]
fn the_debug_overlay_needs_debug_tools() {
    for state in ALL_STATES {
        for online in [false, true] {
            assert!(is_active(
                Action::DebugOverlay,
                context(state, online, true)
            ));
            assert!(!is_active(
                Action::DebugOverlay,
                context(state, online, false)
            ));
        }
    }
}

#[test]
fn the_debug_panel_needs_debug_tools_and_no_online_match() {
    for state in ALL_STATES {
        assert!(!is_active(Action::DebugPanel, context(state, false, false)));
        assert!(!is_active(Action::DebugPanel, context(state, true, false)));
        assert!(is_active(Action::DebugPanel, context(state, false, true)));
        let online_match = !matches!(state, InputState::Menu | InputState::Lobby);
        assert_eq!(
            is_active(Action::DebugPanel, context(state, true, true)),
            !online_match,
            "{state:?}"
        );
    }
}

/// Section 12.10 (Q130, A192): after Lock in the camera, the grid toggle
/// and the pack stepping stay active; the build actions that edit do not.
#[test]
fn the_wait_for_plans_keeps_the_camera_and_drops_the_build_actions_that_edit() {
    let wait = context(InputState::BuildWait, false, false);
    assert!(is_active(Action::CameraRecentre, wait));
    for action in [
        Action::BuildRotate,
        Action::BuildRefund,
        Action::BuildSellPack,
        Action::BuildUndo,
        Action::BuildLockIn,
    ] {
        assert!(!is_active(action, wait), "{action:?}");
    }
    for action in [
        Action::BuildToggleGrid,
        Action::BuildNextPack,
        Action::BuildPreviousPack,
        Action::BuildCards,
    ] {
        for state in ALL_STATES {
            let expected = matches!(state, InputState::Build | InputState::BuildWait);
            for online in [false, true] {
                assert_eq!(
                    is_active(action, context(state, online, false)),
                    expected,
                    "{action:?} in {state:?}"
                );
            }
        }
    }
}

#[test]
fn actions_share_a_state_when_some_context_makes_both_active() {
    for debug_tools in [false, true] {
        let share = |a, b| share_a_state(a, b, debug_tools);
        assert!(!share(Action::BuildRotate, Action::GameoverRematch));
        assert!(!share(Action::BuildNextPack, Action::BattleInspectNext));
        assert!(!share(Action::BattleSpeedUp, Action::BuildRefund));
        assert!(share(Action::CameraPanUp, Action::BuildRotate));
        assert!(share(Action::CameraPanUp, Action::BattleSpeedUp));
        assert!(share(Action::BuildRotate, Action::BuildRefund));
        assert!(share(Action::BuildRotate, Action::BuildRotate));
        assert!(!share(Action::CameraPanUp, Action::GameoverRematch));
        for other in Action::ALL {
            if DEBUG_ACTIONS.contains(&other) {
                continue;
            }
            assert!(share(Action::ChatOpen, other), "{other:?}");
            assert!(share(other, Action::ChatOpen), "{other:?}");
            assert!(share(Action::DisplayToggleFullscreen, other));
        }
    }
}

const DEBUG_ACTIONS: [Action; 2] = [Action::DebugOverlay, Action::DebugPanel];

/// Section 12.10 (Q75): an action that is active only when debug tools are
/// on takes part in conflicts only while that setting is on. With it on, the
/// two debug actions share a state with every action.
#[test]
fn with_debug_tools_on_the_debug_actions_share_a_state_with_every_action() {
    for other in Action::ALL {
        for debug_action in DEBUG_ACTIONS {
            assert!(share_a_state(debug_action, other, true), "{other:?}");
            assert!(share_a_state(other, debug_action, true), "{other:?}");
        }
    }
}

/// With the setting off they share a state with no action: not with each
/// other, and not with themselves.
#[test]
fn with_debug_tools_off_the_debug_actions_share_a_state_with_no_action() {
    for other in Action::ALL {
        for debug_action in DEBUG_ACTIONS {
            assert!(!share_a_state(debug_action, other, false), "{other:?}");
            assert!(!share_a_state(other, debug_action, false), "{other:?}");
        }
    }
}

/// The debug tools setting changes nothing between two actions that do not
/// need it.
#[test]
fn the_debug_tools_setting_changes_nothing_between_other_actions() {
    for a in Action::ALL {
        for b in Action::ALL {
            if DEBUG_ACTIONS.contains(&a) || DEBUG_ACTIONS.contains(&b) {
                continue;
            }
            assert_eq!(
                share_a_state(a, b, false),
                share_a_state(a, b, true),
                "{a:?} and {b:?}"
            );
        }
    }
}
