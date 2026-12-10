//! Keys and key bindings of SPECS.md section 12.10.

use settings::actions::action_table;
use settings::{Action, BindError, Bindings, InputContext, InputState, KeyChord};

fn chord(text: &str) -> KeyChord {
    KeyChord::parse(text).expect("a valid chord in a test")
}

fn key(name: &str, ctrl: bool, alt: bool) -> KeyChord {
    KeyChord {
        key: name.to_string(),
        ctrl,
        alt,
    }
}

fn context(state: InputState, online: bool, debug_tools: bool) -> InputContext {
    InputContext {
        state,
        online,
        debug_tools,
    }
}

fn offline(state: InputState) -> InputContext {
    context(state, false, false)
}

#[test]
fn chords_parse_and_write_back() {
    assert_eq!(chord("KeyR"), key("KeyR", false, false));
    assert_eq!(chord("Ctrl+KeyZ"), key("KeyZ", true, false));
    assert_eq!(chord("Alt+F4"), key("F4", false, true));
    assert_eq!(chord("Ctrl+Alt+KeyZ"), key("KeyZ", true, true));
    assert_eq!(chord("Alt+Ctrl+KeyZ"), key("KeyZ", true, true));
    assert_eq!(chord("Ctrl+Alt+KeyZ").to_text(), "Ctrl+Alt+KeyZ");
    assert_eq!(chord("Alt+Ctrl+KeyZ").to_text(), "Ctrl+Alt+KeyZ");
    assert_eq!(key("Equal", false, false).to_text(), "Equal");
    assert_eq!(key("Enter", true, false).to_text(), "Ctrl+Enter");
    assert_eq!(key("F11", false, true).to_text(), "Alt+F11");
}

#[test]
fn text_that_is_not_a_chord_is_refused() {
    for bad in [
        "",
        " ",
        "Shift+KeyA",
        "Ctrl+",
        "Alt+",
        "Ctrl+Ctrl+KeyA",
        "Alt+Alt+KeyA",
        "Key A",
        " KeyA",
        "KeyA ",
        "Ctrl +KeyA",
        "ctrl+KeyA+",
        "Ctrl++",
        "+",
        "KeyA+KeyB",
        "Key-A",
        "Ctrl+Key_A",
        "\u{e9}",
        "Ctrl+\u{e9}",
        "\0",
    ] {
        assert_eq!(KeyChord::parse(bad), None, "{bad:?}");
    }
}

#[test]
fn fixed_keys_alone_are_recognised() {
    for name in [
        "Tab",
        "Enter",
        "Space",
        "Escape",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
    ] {
        assert!(key(name, false, false).is_fixed_alone(), "{name}");
        assert!(!key(name, true, false).is_fixed_alone(), "Ctrl+{name}");
        assert!(!key(name, false, true).is_fixed_alone(), "Alt+{name}");
        assert!(!key(name, true, true).is_fixed_alone(), "Ctrl+Alt+{name}");
    }
    for name in ["KeyR", "F11", "Home", "Delete", "Backspace"] {
        assert!(!key(name, false, false).is_fixed_alone(), "{name}");
    }
}

#[test]
fn defaults_follow_the_action_table() {
    let defaults = Bindings::defaults();
    for row in action_table() {
        assert_eq!(defaults.of(row.action), &row.default_keys, "{}", row.name);
    }
    assert_eq!(defaults.of(Action::BuildUndo)[0], Some(chord("Ctrl+KeyZ")));
}

#[test]
fn no_two_default_bindings_conflict() {
    let defaults = Bindings::defaults();
    for action in Action::ALL {
        for slot in 0..2 {
            let mut copy = defaults.clone();
            let held = copy.of(action)[slot].clone();
            assert_eq!(copy.set(action, slot, held), Ok(()), "{action:?}");
            assert_eq!(copy, defaults);
        }
    }
}

#[test]
fn a_conflict_names_the_other_action_and_slot_and_changes_nothing() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildSell, 1, Some(chord("KeyX")))
        .unwrap();
    let before = bindings.clone();
    let result = bindings.set(Action::BuildRotate, 0, Some(chord("KeyX")));
    assert_eq!(
        result,
        Err(BindError::Conflict {
            with: Action::BuildSell,
            slot: 1
        })
    );
    assert_eq!(bindings, before);
    let result = bindings.set(Action::CameraPanUp, 1, Some(chord("KeyS")));
    assert_eq!(
        result,
        Err(BindError::Conflict {
            with: Action::CameraPanDown,
            slot: 0
        })
    );
    assert_eq!(bindings, before);
}

#[test]
fn the_first_conflicting_action_in_table_order_is_reported() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildSell, 1, Some(chord("KeyY")))
        .unwrap();
    bindings
        .set(Action::BuildToggleGrid, 1, Some(chord("KeyY")))
        .unwrap_err();
    // chat.open shares a state with everything, so T conflicts with it.
    let result = bindings.set(Action::BuildRotate, 1, Some(chord("KeyT")));
    assert_eq!(
        result,
        Err(BindError::Conflict {
            with: Action::ChatOpen,
            slot: 0
        })
    );
    // Lowest slot first: an action holding the key in both slots reports slot 0.
    let mut doubled = Bindings::defaults();
    doubled
        .set(Action::BuildSell, 0, Some(chord("KeyY")))
        .unwrap();
    doubled
        .set(Action::BuildSell, 1, Some(chord("KeyY")))
        .unwrap();
    assert_eq!(
        doubled.set(Action::BuildRotate, 1, Some(chord("KeyY"))),
        Err(BindError::Conflict {
            with: Action::BuildSell,
            slot: 0
        })
    );
}

#[test]
fn the_same_key_is_accepted_for_actions_that_share_no_state() {
    let mut bindings = Bindings::defaults();
    // R is held by build.rotate and gameover.rematch, which never share a state.
    assert_eq!(
        bindings.set(Action::BattleSpeedUp, 1, Some(chord("KeyR"))),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::GameoverRematch, 1, Some(chord("KeyG"))),
        Ok(())
    );
    // But a state-sharing action cannot take it.
    assert_eq!(
        bindings.set(Action::BuildSell, 1, Some(chord("KeyG"))),
        Err(BindError::Conflict {
            with: Action::BuildToggleGrid,
            slot: 0
        })
    );
}

#[test]
fn an_action_may_hold_the_same_key_in_both_slots() {
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.set(Action::BuildRotate, 1, Some(chord("KeyR"))),
        Ok(())
    );
    assert_eq!(bindings.of(Action::BuildRotate)[1], Some(chord("KeyR")));
}

#[test]
fn a_fixed_key_alone_is_refused_before_any_conflict() {
    let mut bindings = Bindings::defaults();
    let before = bindings.clone();
    for name in ["Tab", "Enter", "Space", "Escape", "ArrowUp", "ArrowRight"] {
        assert_eq!(
            bindings.set(Action::BuildSell, 1, Some(chord(name))),
            Err(BindError::FixedKey),
            "{name}"
        );
    }
    assert_eq!(bindings, before);
}

#[test]
fn a_fixed_key_with_ctrl_or_alt_is_accepted() {
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.set(Action::BuildSell, 1, Some(chord("Ctrl+Tab"))),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::BattleSpeedUp, 1, Some(chord("Alt+Space"))),
        Ok(())
    );
    assert_eq!(bindings.of(Action::BuildSell)[1], Some(chord("Ctrl+Tab")));
}

#[test]
fn a_slot_is_cleared_with_none_and_clearing_always_works() {
    let mut bindings = Bindings::defaults();
    assert_eq!(bindings.set(Action::BuildRotate, 0, None), Ok(()));
    assert_eq!(bindings.of(Action::BuildRotate), &[None, None]);
    assert_eq!(bindings.set(Action::BuildRotate, 1, None), Ok(()));
}

#[test]
fn a_bad_slot_changes_nothing_and_does_not_panic() {
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.set(Action::BuildRotate, 2, Some(chord("KeyX"))),
        Ok(())
    );
    assert_eq!(bindings.set(Action::BuildRotate, usize::MAX, None), Ok(()));
    bindings.set_swapping(Action::BuildRotate, 5, chord("KeyX"));
    assert_eq!(bindings, Bindings::defaults());
}

#[test]
fn swapping_gives_the_other_action_the_key_the_slot_held() {
    let mut bindings = Bindings::defaults();
    bindings.set_swapping(Action::BuildRotate, 0, chord("KeyG"));
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
    assert_eq!(bindings.of(Action::BuildToggleGrid)[0], Some(chord("KeyR")));
    // game over's rematch shares no state with build.rotate and keeps R.
    assert_eq!(bindings.of(Action::GameoverRematch)[0], Some(chord("KeyR")));
}

#[test]
fn swapping_with_an_empty_slot_empties_the_other_slot() {
    let mut bindings = Bindings::defaults();
    bindings.set(Action::BuildRotate, 0, None).unwrap();
    bindings.set_swapping(Action::BuildRotate, 0, chord("KeyG"));
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
    assert_eq!(bindings.of(Action::BuildToggleGrid)[0], None);
}

#[test]
fn swapping_a_fixed_key_alone_does_nothing() {
    let mut bindings = Bindings::defaults();
    bindings.set_swapping(Action::BuildRotate, 0, chord("Escape"));
    assert_eq!(bindings, Bindings::defaults());
}

#[test]
fn reset_restores_the_defaults() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildRotate, 0, Some(chord("KeyF")))
        .unwrap();
    bindings
        .set(Action::BattleSpeedUp, 1, Some(chord("KeyV")))
        .unwrap();
    bindings.set(Action::CameraPanUp, 0, None).unwrap();
    assert_ne!(bindings, Bindings::defaults());
    bindings.reset();
    assert_eq!(bindings, Bindings::defaults());
}

#[test]
fn a_binding_fires_only_with_exactly_its_modifiers() {
    let bindings = Bindings::defaults();
    let build = offline(InputState::Build);
    assert_eq!(bindings.action_for(&chord("KeyZ"), build), None);
    assert_eq!(
        bindings.action_for(&chord("Ctrl+KeyZ"), build),
        Some(Action::BuildUndo)
    );
    assert_eq!(bindings.action_for(&chord("Ctrl+Alt+KeyZ"), build), None);
    assert_eq!(bindings.action_for(&chord("Alt+KeyZ"), build), None);
    assert_eq!(
        bindings.action_for(&chord("Ctrl+Enter"), build),
        Some(Action::BuildLockIn)
    );
    assert_eq!(bindings.action_for(&chord("Enter"), build), None);
    assert_eq!(bindings.action_for(&chord("Ctrl+KeyR"), build), None);
}

#[test]
fn a_binding_fires_only_where_its_action_is_active() {
    let bindings = Bindings::defaults();
    assert_eq!(
        bindings.action_for(&chord("Ctrl+KeyZ"), offline(InputState::Battle)),
        None
    );
    assert_eq!(
        bindings.action_for(&chord("Ctrl+KeyZ"), offline(InputState::BuildWait)),
        None
    );
    assert_eq!(
        bindings.action_for(&chord("KeyW"), offline(InputState::BuildWait)),
        Some(Action::CameraPanUp)
    );
    assert_eq!(
        bindings.action_for(&chord("KeyW"), offline(InputState::Menu)),
        None
    );
}

#[test]
fn the_same_key_fires_the_action_active_in_the_state() {
    let bindings = Bindings::defaults();
    assert_eq!(
        bindings.action_for(&chord("KeyR"), offline(InputState::Build)),
        Some(Action::BuildRotate)
    );
    assert_eq!(
        bindings.action_for(&chord("KeyR"), offline(InputState::GameOver)),
        Some(Action::GameoverRematch)
    );
    assert_eq!(
        bindings.action_for(&chord("KeyR"), offline(InputState::Battle)),
        None
    );
    assert_eq!(
        bindings.action_for(&chord("Period"), offline(InputState::Build)),
        Some(Action::BuildNextPack)
    );
    assert_eq!(
        bindings.action_for(&chord("Period"), offline(InputState::Battle)),
        Some(Action::BattleInspectNext)
    );
}

#[test]
fn the_second_slot_fires_too_and_gates_apply() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildSell, 1, Some(chord("Backspace")))
        .unwrap();
    assert_eq!(
        bindings.action_for(&chord("Backspace"), offline(InputState::Build)),
        Some(Action::BuildSell)
    );
    assert_eq!(
        bindings.action_for(&chord("KeyT"), offline(InputState::Lobby)),
        None
    );
    assert_eq!(
        bindings.action_for(&chord("KeyT"), context(InputState::Lobby, true, false)),
        Some(Action::ChatOpen)
    );
    assert_eq!(
        bindings.action_for(&chord("F3"), offline(InputState::Menu)),
        None
    );
    assert_eq!(
        bindings.action_for(&chord("F3"), context(InputState::Menu, false, true)),
        Some(Action::DebugOverlay)
    );
    assert_eq!(
        bindings.action_for(&chord("F11"), offline(InputState::Menu)),
        Some(Action::DisplayToggleFullscreen)
    );
}
