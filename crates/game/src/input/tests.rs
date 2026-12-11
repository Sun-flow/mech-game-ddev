//! SPECS.md section 5.4, step 1, and section 12.10: the order a key press is
//! handed on in, when an action fires, and what the camera is given.

use camera::{CameraInput, ScreenPoint, ViewRect};
use settings::{Action, Bindings, InputContext, InputState, KeyChord};

use super::{Gate, InputLayer, KeyPress, KeyRoute};

fn press(key: &str) -> KeyPress {
    KeyPress {
        key: key.to_string(),
        ctrl: false,
        alt: false,
        repeat: false,
    }
}

fn ctrl(key: &str) -> KeyPress {
    KeyPress {
        ctrl: true,
        ..press(key)
    }
}

fn alt(key: &str) -> KeyPress {
    KeyPress {
        alt: true,
        ..press(key)
    }
}

fn repeat(key: &str) -> KeyPress {
    KeyPress {
        repeat: true,
        ..press(key)
    }
}

/// The state with nothing open over it, against the AI, debug tools off.
fn gate(state: InputState) -> Gate {
    Gate {
        context: InputContext {
            state,
            online: false,
            debug_tools: false,
        },
        text_field: false,
        menu_open: false,
    }
}

fn in_text_field(state: InputState) -> Gate {
    Gate {
        text_field: true,
        ..gate(state)
    }
}

fn under_menu(state: InputState) -> Gate {
    Gate {
        menu_open: true,
        ..gate(state)
    }
}

fn online(state: InputState) -> Gate {
    let mut gate = gate(state);
    gate.context.online = true;
    gate
}

fn with_debug_tools(mut gate: Gate) -> Gate {
    gate.context.debug_tools = true;
    gate
}

fn route(press: &KeyPress, gate: Gate) -> KeyRoute {
    InputLayer::new().key_pressed(press, &Bindings::defaults(), gate)
}

/// The default bindings with `display.toggle_fullscreen` on Alt+Enter.
fn fullscreen_on_alt_enter() -> Bindings {
    let mut bindings = Bindings::defaults();
    bindings
        .set(
            Action::DisplayToggleFullscreen,
            0,
            Some(KeyChord {
                key: "Enter".to_string(),
                ctrl: false,
                alt: true,
            }),
            false,
        )
        .expect("Alt+Enter is free");
    bindings
}

const ARENA: ViewRect = ViewRect {
    x: 0.0,
    y: 40.0,
    width: 1000.0,
    height: 600.0,
};

const IN_ARENA: ScreenPoint = ScreenPoint { x: 500.0, y: 300.0 };
const ON_TOP_BAR: ScreenPoint = ScreenPoint { x: 500.0, y: 20.0 };

// ---------------------------------------------------------------------------
// Before the interface: Ctrl and Alt bindings of active actions.
// ---------------------------------------------------------------------------

#[test]
fn ctrl_enter_locks_in_before_the_interface_sees_it() {
    // Section 12.10: "so Ctrl+Enter locks in and does not activate the
    // focused control".
    assert_eq!(
        route(&ctrl("Enter"), gate(InputState::Build)),
        KeyRoute::Before(Action::BuildLockIn)
    );
    assert_eq!(
        route(&ctrl("KeyZ"), gate(InputState::Build)),
        KeyRoute::Before(Action::BuildUndo)
    );
}

#[test]
fn a_ctrl_binding_of_an_action_that_is_not_active_goes_to_the_interface() {
    for state in [
        InputState::Menu,
        InputState::Lobby,
        InputState::Ban,
        InputState::BuildWait,
        InputState::Battle,
        InputState::Result,
        InputState::GameOver,
    ] {
        assert_eq!(
            route(&ctrl("Enter"), gate(state)),
            KeyRoute::Interface(None),
            "{state:?}"
        );
    }
}

#[test]
fn nothing_is_taken_before_the_interface_while_a_text_field_has_focus() {
    // "every key, Ctrl+V included, belongs to the field".
    assert_eq!(
        route(&ctrl("Enter"), in_text_field(InputState::Build)),
        KeyRoute::Interface(None)
    );
    assert_eq!(
        route(&ctrl("KeyZ"), in_text_field(InputState::Build)),
        KeyRoute::Interface(None)
    );
}

#[test]
fn nothing_is_taken_before_the_interface_while_a_menu_is_open() {
    assert_eq!(
        route(&ctrl("Enter"), under_menu(InputState::Build)),
        KeyRoute::Interface(None)
    );
}

#[test]
fn a_plain_key_is_never_taken_before_the_interface() {
    assert_eq!(
        route(&press("KeyR"), gate(InputState::Build)),
        KeyRoute::Interface(Some(Action::BuildRotate))
    );
}

// ---------------------------------------------------------------------------
// After the interface: the input-action table.
// ---------------------------------------------------------------------------

#[test]
fn an_action_fires_only_in_the_states_it_is_active_in() {
    let fired = |key: &str, state| route(&press(key), gate(state));
    // `build.rotate` and `gameover.rematch` share R.
    assert_eq!(
        fired("KeyR", InputState::Build),
        KeyRoute::Interface(Some(Action::BuildRotate))
    );
    assert_eq!(
        fired("KeyR", InputState::GameOver),
        KeyRoute::Interface(Some(Action::GameoverRematch))
    );
    for state in [
        InputState::Menu,
        InputState::Lobby,
        InputState::Ban,
        InputState::BuildWait,
        InputState::Battle,
        InputState::Result,
    ] {
        assert_eq!(fired("KeyR", state), KeyRoute::Interface(None), "{state:?}");
    }
    // `build.next_pack` and `battle.inspect_next` share the full stop.
    assert_eq!(
        fired("Period", InputState::Build),
        KeyRoute::Interface(Some(Action::BuildNextPack))
    );
    assert_eq!(
        fired("Period", InputState::Battle),
        KeyRoute::Interface(Some(Action::BattleInspectNext))
    );
    // "Build" includes the wait for plans for the camera, not for building.
    assert_eq!(
        fired("KeyW", InputState::BuildWait),
        KeyRoute::Interface(Some(Action::CameraPanUp))
    );
    assert_eq!(
        fired("KeyG", InputState::BuildWait),
        KeyRoute::Interface(None)
    );
    assert_eq!(fired("KeyW", InputState::Ban), KeyRoute::Interface(None));
}

#[test]
fn a_binding_needs_exactly_its_ctrl_and_alt() {
    let build = gate(InputState::Build);
    // R is bound alone.
    assert_eq!(route(&ctrl("KeyR"), build), KeyRoute::Interface(None));
    assert_eq!(route(&alt("KeyR"), build), KeyRoute::Interface(None));
    // Undo is Ctrl+Z: not Z, not Alt+Z, not Ctrl+Alt+Z. Plain Z may be
    // bound to another action by default, so only Undo is ruled out there.
    let undo = KeyRoute::Interface(Some(Action::BuildUndo));
    assert_eq!(
        route(&ctrl("KeyZ"), build),
        KeyRoute::Before(Action::BuildUndo)
    );
    assert_ne!(route(&press("KeyZ"), build), undo);
    assert_ne!(
        route(&press("KeyZ"), build),
        KeyRoute::Before(Action::BuildUndo)
    );
    assert_eq!(route(&alt("KeyZ"), build), KeyRoute::Interface(None));
    let both = KeyPress {
        alt: true,
        ..ctrl("KeyZ")
    };
    assert_eq!(route(&both, build), KeyRoute::Interface(None));
}

#[test]
fn no_action_fires_while_a_text_field_has_focus() {
    for key in ["KeyR", "KeyW", "F11", "Home", "Delete"] {
        assert_eq!(
            route(&press(key), in_text_field(InputState::Build)),
            KeyRoute::Interface(None),
            "{key}"
        );
    }
}

#[test]
fn an_open_menu_swallows_every_action_but_toggle_fullscreen() {
    for key in ["KeyR", "KeyW", "Home", "Delete", "KeyG", "Equal"] {
        assert_eq!(
            route(&press(key), under_menu(InputState::Build)),
            KeyRoute::Interface(None),
            "{key}"
        );
    }
    assert_eq!(
        route(&press("F11"), under_menu(InputState::Build)),
        KeyRoute::Interface(Some(Action::DisplayToggleFullscreen))
    );
}

#[test]
fn toggle_fullscreen_works_everywhere_but_in_a_text_field() {
    for state in [
        InputState::Menu,
        InputState::Lobby,
        InputState::Ban,
        InputState::Build,
        InputState::BuildWait,
        InputState::Battle,
        InputState::Result,
        InputState::GameOver,
    ] {
        assert_eq!(
            route(&press("F11"), gate(state)),
            KeyRoute::Interface(Some(Action::DisplayToggleFullscreen)),
            "{state:?}"
        );
        assert_eq!(
            route(&press("F11"), in_text_field(state)),
            KeyRoute::Interface(None),
            "{state:?}"
        );
    }
}

#[test]
fn toggle_fullscreen_with_alt_is_taken_first_but_only_with_no_menu_open() {
    let bindings = fullscreen_on_alt_enter();
    let route = |gate| InputLayer::new().key_pressed(&alt("Enter"), &bindings, gate);
    assert_eq!(
        route(gate(InputState::Menu)),
        KeyRoute::Before(Action::DisplayToggleFullscreen)
    );
    // Under a menu the interface sees the key first; the action still works.
    assert_eq!(
        route(under_menu(InputState::Battle)),
        KeyRoute::Interface(Some(Action::DisplayToggleFullscreen))
    );
    assert_eq!(
        route(in_text_field(InputState::Menu)),
        KeyRoute::Interface(None)
    );
}

#[test]
fn the_debug_actions_need_the_debug_tools() {
    assert_eq!(
        route(&press("F3"), gate(InputState::Battle)),
        KeyRoute::Interface(None)
    );
    assert_eq!(
        route(&press("F3"), with_debug_tools(gate(InputState::Battle))),
        KeyRoute::Interface(Some(Action::DebugOverlay))
    );
    assert_eq!(
        route(&press("F4"), with_debug_tools(gate(InputState::Battle))),
        KeyRoute::Interface(Some(Action::DebugPanel))
    );
    // "everywhere but in an online match".
    assert_eq!(
        route(&press("F4"), with_debug_tools(online(InputState::Battle))),
        KeyRoute::Interface(None)
    );
    assert_eq!(
        route(&press("F3"), with_debug_tools(online(InputState::Battle))),
        KeyRoute::Interface(Some(Action::DebugOverlay))
    );
}

#[test]
fn chat_opens_only_in_an_online_lobby_or_match() {
    assert_eq!(
        route(&press("KeyT"), online(InputState::Lobby)),
        KeyRoute::Interface(Some(Action::ChatOpen))
    );
    assert_eq!(
        route(&press("KeyT"), gate(InputState::Lobby)),
        KeyRoute::Interface(None)
    );
    assert_eq!(
        route(&press("KeyT"), online(InputState::Menu)),
        KeyRoute::Interface(None)
    );
}

#[test]
fn the_key_that_opens_the_chat_types_nothing_into_it() {
    // Section 5.4, step 1: "What the interface does not use is translated
    // ... into actions": a key press is one or the other. The interface
    // still sees the key, but not the character it types.
    let opens = route(&press("KeyT"), online(InputState::Build));
    assert_eq!(opens, KeyRoute::Interface(Some(Action::ChatOpen)));
    assert!(!opens.types_text());

    // In the field that then has focus, the same key is a letter.
    let typed = route(&press("KeyT"), in_text_field(InputState::Build));
    assert_eq!(typed, KeyRoute::Interface(None));
    assert!(typed.types_text());
    // So is a key no action is bound to, and one whose action is not
    // active: against the AI there is no chat.
    assert!(route(&press("KeyP"), gate(InputState::Build)).types_text());
    let no_chat = route(&press("KeyT"), gate(InputState::Build));
    assert_eq!(no_chat, KeyRoute::Interface(None));
    assert!(no_chat.types_text());
    // Under a menu no action fires, and the key is the menu's.
    assert!(route(&press("KeyT"), under_menu(InputState::Build)).types_text());

    // A key that never reaches the interface types nothing there.
    let taken = route(&ctrl("Enter"), gate(InputState::Build));
    assert_eq!(taken, KeyRoute::Before(Action::BuildLockIn));
    assert!(!taken.types_text());
    assert!(!KeyRoute::Swallowed.types_text());
}

#[test]
fn a_key_that_repeats_fires_nothing() {
    // "a binding fires when its key goes down".
    assert_eq!(
        route(&repeat("KeyR"), gate(InputState::Build)),
        KeyRoute::Interface(None)
    );
}

#[test]
fn the_repeats_and_the_release_of_a_key_taken_first_do_not_reach_the_interface() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let build = gate(InputState::Build);
    assert_eq!(
        input.key_pressed(&ctrl("Enter"), &bindings, build),
        KeyRoute::Before(Action::BuildLockIn)
    );
    let held = KeyPress {
        repeat: true,
        ..ctrl("Enter")
    };
    assert_eq!(
        input.key_pressed(&held, &bindings, build),
        KeyRoute::Swallowed
    );
    assert!(!input.key_released("Enter"));
    // The next press of Enter alone is the interface's again.
    assert_eq!(
        input.key_pressed(&press("Enter"), &bindings, build),
        KeyRoute::Interface(None)
    );
    assert!(input.key_released("Enter"));
}

#[test]
fn the_actions_that_began_are_handed_over_once_in_order() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let build = gate(InputState::Build);
    let _ = input.key_pressed(&press("KeyR"), &bindings, build);
    let _ = input.key_pressed(&ctrl("KeyZ"), &bindings, build);
    let _ = input.key_pressed(&press("Tab"), &bindings, build);
    let _ = input.key_pressed(&press("KeyG"), &bindings, build);
    assert_eq!(
        input.take_actions(),
        vec![
            Action::BuildRotate,
            Action::BuildUndo,
            Action::BuildToggleGrid
        ]
    );
    assert_eq!(input.take_actions(), Vec::new());
}

// ---------------------------------------------------------------------------
// Capturing a key for the Controls page (section 10.9).
// ---------------------------------------------------------------------------

#[test]
fn the_next_key_press_is_captured_and_reaches_nothing_else() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let menu = under_menu(InputState::Menu);
    input.start_capture();
    assert_eq!(
        input.key_pressed(&ctrl("KeyK"), &bindings, menu),
        KeyRoute::Swallowed
    );
    assert_eq!(
        input.take_captured(),
        Some(KeyChord {
            key: "KeyK".to_string(),
            ctrl: true,
            alt: false,
        })
    );
    // Handed over once: for one frame.
    assert_eq!(input.take_captured(), None);
    assert_eq!(input.take_actions(), Vec::new());
    assert!(!input.key_released("KeyK"));
    // One key is captured; the next goes its usual way.
    assert_eq!(
        input.key_pressed(&press("F11"), &bindings, menu),
        KeyRoute::Interface(Some(Action::DisplayToggleFullscreen))
    );
}

#[test]
fn a_captured_key_fires_no_action_even_when_it_is_bound() {
    let mut input = InputLayer::new();
    input.start_capture();
    assert_eq!(
        input.key_pressed(
            &press("F11"),
            &Bindings::defaults(),
            under_menu(InputState::Menu)
        ),
        KeyRoute::Swallowed
    );
    assert_eq!(input.take_actions(), Vec::new());
    assert_eq!(
        input.take_captured().map(|chord| chord.key),
        Some("F11".to_string())
    );
}

#[test]
fn escape_and_the_other_fixed_keys_are_captured_like_any_key() {
    // The Controls page decides: Escape alone cancels, another fixed key
    // alone shows a note (section 12.10).
    for key in ["Escape", "Enter", "Tab", "ArrowUp"] {
        let mut input = InputLayer::new();
        input.start_capture();
        assert_eq!(
            input.key_pressed(
                &press(key),
                &Bindings::defaults(),
                under_menu(InputState::Menu)
            ),
            KeyRoute::Swallowed,
            "{key}"
        );
        assert_eq!(
            input.take_captured(),
            Some(KeyChord {
                key: key.to_string(),
                ctrl: false,
                alt: false,
            })
        );
    }
}

#[test]
fn a_modifier_alone_is_not_the_captured_key() {
    // "Change waits for a key (with or without Ctrl and Alt)"; Shift is
    // never part of a binding.
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let menu = under_menu(InputState::Menu);
    input.start_capture();
    for modifier in [
        "ControlLeft",
        "ControlRight",
        "AltLeft",
        "AltRight",
        "ShiftLeft",
        "ShiftRight",
    ] {
        assert_eq!(
            input.key_pressed(&press(modifier), &bindings, menu),
            KeyRoute::Swallowed,
            "{modifier}"
        );
        assert_eq!(input.take_captured(), None, "{modifier}");
    }
    let chord = KeyPress {
        ctrl: true,
        alt: true,
        ..press("Digit1")
    };
    assert_eq!(
        input.key_pressed(&chord, &bindings, menu),
        KeyRoute::Swallowed
    );
    assert_eq!(
        input.take_captured(),
        Some(KeyChord {
            key: "Digit1".to_string(),
            ctrl: true,
            alt: true,
        })
    );
}

#[test]
fn a_key_held_down_does_not_end_the_wait() {
    let mut input = InputLayer::new();
    input.start_capture();
    assert_eq!(
        input.key_pressed(
            &repeat("Enter"),
            &Bindings::defaults(),
            under_menu(InputState::Menu)
        ),
        KeyRoute::Swallowed
    );
    assert_eq!(input.take_captured(), None);
    assert!(input.is_capturing());
}

#[test]
fn a_cancelled_capture_takes_no_key() {
    let mut input = InputLayer::new();
    input.start_capture();
    assert!(input.is_capturing());
    input.cancel_capture();
    assert!(!input.is_capturing());
    assert_eq!(
        input.key_pressed(
            &press("KeyK"),
            &Bindings::defaults(),
            under_menu(InputState::Menu)
        ),
        KeyRoute::Interface(None)
    );
    assert_eq!(input.take_captured(), None);
}

// ---------------------------------------------------------------------------
// The camera's input (section 10.12).
// ---------------------------------------------------------------------------

#[test]
fn a_held_pan_key_pans_until_it_is_released() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let battle = gate(InputState::Battle);
    let _ = input.key_pressed(&press("KeyW"), &bindings, battle);
    let _ = input.key_pressed(&press("KeyD"), &bindings, battle);
    let held = input.camera_input(battle, &[]);
    assert!(held.pan_up && held.pan_right);
    assert!(!held.pan_down && !held.pan_left);
    // Still held on the next frame.
    assert!(input.camera_input(battle, &[]).pan_up);
    assert!(input.key_released("KeyW"));
    let after = input.camera_input(battle, &[]);
    assert!(!after.pan_up && after.pan_right);
}

#[test]
fn every_held_camera_action_reaches_the_camera() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let build = gate(InputState::Build);
    for key in [
        "KeyW", "KeyS", "KeyA", "KeyD", "KeyQ", "KeyE", "Equal", "Minus",
    ] {
        let _ = input.key_pressed(&press(key), &bindings, build);
    }
    assert_eq!(
        input.camera_input(build, &[]),
        CameraInput {
            pan_up: true,
            pan_down: true,
            pan_left: true,
            pan_right: true,
            rotate_left: true,
            rotate_right: true,
            zoom_in: true,
            zoom_out: true,
            ..CameraInput::default()
        }
    );
}

#[test]
fn a_zoom_key_let_go_before_the_frame_still_zooms_in_that_frame() {
    // Section 10.12: "A zoom key steps at once when pressed."
    let bindings = Bindings::defaults();
    let build = gate(InputState::Build);
    for (key, zooms_in) in [("Equal", true), ("Minus", false)] {
        let mut input = InputLayer::new();
        let _ = input.key_pressed(&press(key), &bindings, build);
        assert!(input.key_released(key));
        let began = input.take_actions();
        let tapped = input.camera_input(build, &began);
        assert_eq!((tapped.zoom_in, tapped.zoom_out), (zooms_in, !zooms_in));
        // Once: the next frame has no press and nothing held.
        let began = input.take_actions();
        assert_eq!(input.camera_input(build, &began), CameraInput::default());
    }
}

#[test]
fn a_zoom_press_under_a_menu_zooms_nothing() {
    let mut input = InputLayer::new();
    let build = under_menu(InputState::Build);
    let tapped = input.camera_input(build, &[Action::CameraZoomIn]);
    assert_eq!(tapped, CameraInput::default());
}

#[test]
fn recentre_and_reset_rotation_are_presses() {
    let mut input = InputLayer::new();
    let result = gate(InputState::Result);
    let began = [Action::CameraRecentre, Action::CameraResetRotation];
    let pressed = input.camera_input(result, &began);
    assert!(pressed.recentre && pressed.reset_rotation);
    let next = input.camera_input(result, &[]);
    assert!(!next.recentre && !next.reset_rotation);
}

#[test]
fn the_camera_gets_nothing_while_a_menu_or_a_text_field_has_the_input() {
    // Section 10.12, "Blocked by menus".
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let battle = gate(InputState::Battle);
    let _ = input.key_pressed(&press("KeyW"), &bindings, battle);
    input.cursor_moved(Some(IN_ARENA));
    input.middle_button(true, ARENA, false);
    input.wheel(2.0, ARENA, false);
    let began = [Action::CameraRecentre];
    assert_eq!(
        input.camera_input(under_menu(InputState::Battle), &began),
        CameraInput::default()
    );
    input.wheel(2.0, ARENA, false);
    assert_eq!(
        input.camera_input(in_text_field(InputState::Battle), &began),
        CameraInput::default()
    );
    // The wheel turned under the menu is not kept for later.
    let after = input.camera_input(battle, &[]);
    assert_eq!(after.zoom_notches, 0.0);
    // The key is still down when the menu closes.
    assert!(after.pan_up);
}

#[test]
fn the_camera_gets_nothing_where_the_camera_actions_are_not_active() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let _ = input.key_pressed(&press("KeyW"), &bindings, gate(InputState::Battle));
    input.cursor_moved(Some(IN_ARENA));
    input.wheel(1.0, ARENA, false);
    for state in [
        InputState::Menu,
        InputState::Lobby,
        InputState::Ban,
        InputState::GameOver,
    ] {
        assert_eq!(
            input.camera_input(gate(state), &[]),
            CameraInput::default(),
            "{state:?}"
        );
    }
}

#[test]
fn the_wheel_zooms_over_the_arena_only() {
    let mut input = InputLayer::new();
    let battle = gate(InputState::Battle);
    input.cursor_moved(Some(IN_ARENA));
    input.wheel(1.0, ARENA, false);
    input.wheel(0.5, ARENA, false);
    assert_eq!(input.camera_input(battle, &[]).zoom_notches, 1.5);
    // Taken: the next frame starts at nothing.
    assert_eq!(input.camera_input(battle, &[]).zoom_notches, 0.0);

    input.cursor_moved(Some(ON_TOP_BAR));
    input.wheel(1.0, ARENA, false);
    assert_eq!(input.camera_input(battle, &[]).zoom_notches, 0.0);

    // Over a panel of the interface that floats over the arena.
    input.cursor_moved(Some(IN_ARENA));
    input.wheel(1.0, ARENA, true);
    assert_eq!(input.camera_input(battle, &[]).zoom_notches, 0.0);

    // With the cursor outside the window there is nothing to zoom.
    input.cursor_moved(None);
    input.wheel(1.0, ARENA, false);
    assert_eq!(input.camera_input(battle, &[]).zoom_notches, 0.0);
}

#[test]
fn the_middle_button_drags_from_the_arena() {
    let mut input = InputLayer::new();
    let battle = gate(InputState::Battle);
    input.cursor_moved(Some(IN_ARENA));
    assert_eq!(input.camera_input(battle, &[]).drag, None);
    input.middle_button(true, ARENA, false);
    assert_eq!(input.camera_input(battle, &[]).drag, Some(IN_ARENA));
    // The drag goes on outside the arena view, where the cursor is.
    input.cursor_moved(Some(ON_TOP_BAR));
    assert_eq!(input.camera_input(battle, &[]).drag, Some(ON_TOP_BAR));
    input.middle_button(false, ARENA, false);
    assert_eq!(input.camera_input(battle, &[]).drag, None);
}

#[test]
fn a_middle_press_outside_the_arena_or_on_the_interface_drags_nothing() {
    let mut input = InputLayer::new();
    let battle = gate(InputState::Battle);
    input.cursor_moved(Some(ON_TOP_BAR));
    input.middle_button(true, ARENA, false);
    input.cursor_moved(Some(IN_ARENA));
    assert_eq!(input.camera_input(battle, &[]).drag, None);
    input.middle_button(false, ARENA, false);

    input.middle_button(true, ARENA, true);
    assert_eq!(input.camera_input(battle, &[]).drag, None);
}

#[test]
fn the_cursor_is_handed_over_while_it_is_inside_the_window() {
    // For edge scrolling, which the camera works out (section 10.12).
    let mut input = InputLayer::new();
    let battle = gate(InputState::Battle);
    assert_eq!(input.camera_input(battle, &[]).cursor, None);
    let edge = ScreenPoint { x: 0.0, y: 300.0 };
    input.cursor_moved(Some(edge));
    assert_eq!(input.camera_input(battle, &[]).cursor, Some(edge));
    input.cursor_moved(None);
    assert_eq!(input.camera_input(battle, &[]).cursor, None);
}

#[test]
fn losing_the_window_focus_lets_go_of_everything() {
    let mut input = InputLayer::new();
    let bindings = Bindings::defaults();
    let battle = gate(InputState::Battle);
    let _ = input.key_pressed(&press("KeyW"), &bindings, battle);
    input.cursor_moved(Some(IN_ARENA));
    input.middle_button(true, ARENA, false);
    input.focus_lost();
    let after = input.camera_input(battle, &[]);
    assert!(!after.pan_up);
    assert_eq!(after.drag, None);
}

#[test]
fn a_camera_key_bound_with_ctrl_is_held_until_its_key_is_released() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(
            Action::CameraPanUp,
            1,
            Some(KeyChord {
                key: "KeyI".to_string(),
                ctrl: true,
                alt: false,
            }),
            false,
        )
        .expect("Ctrl+I is free");
    let mut input = InputLayer::new();
    let battle = gate(InputState::Battle);
    assert_eq!(
        input.key_pressed(&ctrl("KeyI"), &bindings, battle),
        KeyRoute::Before(Action::CameraPanUp)
    );
    assert!(input.camera_input(battle, &[]).pan_up);
    assert!(!input.key_released("KeyI"));
    assert!(!input.camera_input(battle, &[]).pan_up);
}
