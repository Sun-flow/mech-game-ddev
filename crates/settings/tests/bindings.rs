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
    for name in ["Tab", "Enter", "Escape"] {
        assert!(key(name, false, false).is_fixed_alone(), "{name}");
        assert!(!key(name, true, false).is_fixed_alone(), "Ctrl+{name}");
        assert!(!key(name, false, true).is_fixed_alone(), "Alt+{name}");
        assert!(!key(name, true, true).is_fixed_alone(), "Ctrl+Alt+{name}");
    }
    // Section 12.10 (Q153, Q156): Space and the arrow keys may be bound
    // alone.
    for name in [
        "KeyR",
        "F11",
        "Home",
        "Delete",
        "Backspace",
        "Space",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
    ] {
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

/// Every slot of `bindings` can be given the key it holds again: no two
/// actions conflict under this debug tools setting.
fn assert_no_conflict(bindings: &Bindings, debug_tools: bool) {
    for action in Action::ALL {
        for slot in 0..2 {
            let mut copy = bindings.clone();
            let held = copy.of(action)[slot].clone();
            assert_eq!(
                copy.set(action, slot, held, debug_tools),
                Ok(()),
                "{action:?}, debug tools {debug_tools}"
            );
            assert_eq!(&copy, bindings);
        }
    }
}

#[test]
fn no_two_default_bindings_conflict() {
    let defaults = Bindings::defaults();
    assert_no_conflict(&defaults, false);
    assert_no_conflict(&defaults, true);
}

#[test]
fn a_conflict_names_the_other_action_and_slot_and_changes_nothing() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildRefund, 1, Some(chord("KeyJ")), false)
        .unwrap();
    let before = bindings.clone();
    let result = bindings.set(Action::BuildRotate, 0, Some(chord("KeyJ")), false);
    assert_eq!(
        result,
        Err(BindError::Conflict {
            with: Action::BuildRefund,
            slot: 1
        })
    );
    assert_eq!(bindings, before);
    let result = bindings.set(Action::CameraPanUp, 1, Some(chord("KeyS")), false);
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
        .set(Action::BuildRefund, 1, Some(chord("KeyY")), false)
        .unwrap();
    bindings
        .set(Action::BuildToggleGrid, 1, Some(chord("KeyY")), false)
        .unwrap_err();
    // chat.open shares a state with everything, so T conflicts with it.
    let result = bindings.set(Action::BuildRotate, 1, Some(chord("KeyT")), false);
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
        .set(Action::BuildRefund, 0, Some(chord("KeyY")), false)
        .unwrap();
    doubled
        .set(Action::BuildRefund, 1, Some(chord("KeyY")), false)
        .unwrap();
    assert_eq!(
        doubled.set(Action::BuildRotate, 1, Some(chord("KeyY")), false),
        Err(BindError::Conflict {
            with: Action::BuildRefund,
            slot: 0
        })
    );
}

#[test]
fn the_same_key_is_accepted_for_actions_that_share_no_state() {
    let mut bindings = Bindings::defaults();
    // R is held by build.rotate and gameover.rematch, which never share a state.
    assert_eq!(
        bindings.set(Action::BattleSpeedUp, 1, Some(chord("KeyR")), false),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::GameoverRematch, 1, Some(chord("KeyG")), false),
        Ok(())
    );
    // But a state-sharing action cannot take it.
    assert_eq!(
        bindings.set(Action::BuildRefund, 1, Some(chord("KeyG")), false),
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
        bindings.set(Action::BuildRotate, 1, Some(chord("KeyR")), false),
        Ok(())
    );
    assert_eq!(bindings.of(Action::BuildRotate)[1], Some(chord("KeyR")));
}

#[test]
fn a_fixed_key_alone_is_refused_before_any_conflict() {
    let mut bindings = Bindings::defaults();
    let before = bindings.clone();
    for name in ["Tab", "Enter", "Escape"] {
        assert_eq!(
            bindings.set(Action::BuildRefund, 1, Some(chord(name)), false),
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
        bindings.set(Action::BuildRefund, 1, Some(chord("Ctrl+Tab")), false),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::BattleSpeedUp, 1, Some(chord("Alt+Space")), false),
        Ok(())
    );
    assert_eq!(bindings.of(Action::BuildRefund)[1], Some(chord("Ctrl+Tab")));
}

#[test]
fn a_slot_is_cleared_with_none_and_clearing_always_works() {
    let mut bindings = Bindings::defaults();
    assert_eq!(bindings.set(Action::BuildRotate, 0, None, false), Ok(()));
    assert_eq!(bindings.of(Action::BuildRotate), &[None, None]);
    assert_eq!(bindings.set(Action::BuildRotate, 1, None, false), Ok(()));
}

#[test]
fn a_bad_slot_changes_nothing_and_does_not_panic() {
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.set(Action::BuildRotate, 2, Some(chord("KeyJ")), false),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::BuildRotate, usize::MAX, None, false),
        Ok(())
    );
    bindings.set_swapping(Action::BuildRotate, 5, chord("KeyJ"), false);
    assert_eq!(bindings, Bindings::defaults());
}

#[test]
fn swapping_gives_the_other_action_the_key_the_slot_held() {
    let mut bindings = Bindings::defaults();
    bindings.set_swapping(Action::BuildRotate, 0, chord("KeyG"), false);
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
    assert_eq!(bindings.of(Action::BuildToggleGrid)[0], Some(chord("KeyR")));
    // game over's rematch shares no state with build.rotate and keeps R.
    assert_eq!(bindings.of(Action::GameoverRematch)[0], Some(chord("KeyR")));
}

#[test]
fn swapping_with_an_empty_slot_empties_the_other_slot() {
    let mut bindings = Bindings::defaults();
    bindings.set(Action::BuildRotate, 0, None, false).unwrap();
    bindings.set_swapping(Action::BuildRotate, 0, chord("KeyG"), false);
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
    assert_eq!(bindings.of(Action::BuildToggleGrid)[0], None);
}

#[test]
fn swapping_a_fixed_key_alone_does_nothing() {
    let mut bindings = Bindings::defaults();
    bindings.set_swapping(Action::BuildRotate, 0, chord("Escape"), false);
    assert_eq!(bindings, Bindings::defaults());
}

#[test]
fn reset_restores_the_defaults() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildRotate, 0, Some(chord("KeyF")), false)
        .unwrap();
    bindings
        .set(Action::BattleSpeedUp, 1, Some(chord("KeyV")), false)
        .unwrap();
    bindings.set(Action::CameraPanUp, 0, None, false).unwrap();
    assert_ne!(bindings, Bindings::defaults());
    bindings.reset();
    assert_eq!(bindings, Bindings::defaults());
}

#[test]
fn a_binding_fires_only_with_exactly_its_modifiers() {
    let bindings = Bindings::defaults();
    let build = offline(InputState::Build);
    assert_eq!(
        bindings.action_for(&chord("KeyZ"), build),
        Some(Action::BuildRefund)
    );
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
        .set(Action::BuildRefund, 1, Some(chord("Backspace")), false)
        .unwrap();
    assert_eq!(
        bindings.action_for(&chord("Backspace"), offline(InputState::Build)),
        Some(Action::BuildRefund)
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

// ---------------------------------------------------------------------------
// Section 12.10 (Q75): the keys of the debug actions

const DEBUG_ACTIONS: [Action; 2] = [Action::DebugOverlay, Action::DebugPanel];

#[test]
fn rules_that_involve_no_debug_action_are_the_same_with_debug_tools_on() {
    for debug_tools in [false, true] {
        let mut bindings = Bindings::defaults();
        assert_eq!(
            bindings.set(Action::BuildRotate, 1, Some(chord("KeyG")), debug_tools),
            Err(BindError::Conflict {
                with: Action::BuildToggleGrid,
                slot: 0
            })
        );
        assert_eq!(
            bindings.set(Action::BattleSpeedUp, 1, Some(chord("KeyR")), debug_tools),
            Ok(())
        );
        assert_eq!(
            bindings.set(Action::BuildRefund, 1, Some(chord("Escape")), debug_tools),
            Err(BindError::FixedKey)
        );
        bindings.set_swapping(Action::BuildRotate, 0, chord("KeyG"), debug_tools);
        assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
        assert_eq!(bindings.of(Action::BuildToggleGrid)[0], Some(chord("KeyR")));
    }
}

/// "With the setting off its keys are free for other actions."
#[test]
fn with_debug_tools_off_the_debug_keys_are_free_for_other_actions() {
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.set(Action::BuildRefund, 1, Some(chord("F3")), false),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::DisplayToggleFullscreen, 1, Some(chord("F4")), false),
        Ok(())
    );
    assert_eq!(bindings.of(Action::BuildRefund)[1], Some(chord("F3")));
    assert_eq!(
        bindings.of(Action::DisplayToggleFullscreen)[1],
        Some(chord("F4"))
    );
    // The debug actions keep their keys while the setting stays off.
    assert_eq!(bindings.of(Action::DebugOverlay)[0], Some(chord("F3")));
    assert_eq!(bindings.of(Action::DebugPanel)[0], Some(chord("F4")));
    assert_no_conflict(&bindings, false);
    // The free key is still one key: two other actions conflict over it.
    assert_eq!(
        bindings.set(Action::BuildRotate, 1, Some(chord("F3")), false),
        Err(BindError::Conflict {
            with: Action::BuildRefund,
            slot: 1
        })
    );
}

/// "Takes part in conflicts only while the debug tools setting is on."
#[test]
fn with_debug_tools_on_a_debug_key_conflicts_as_any_other() {
    let mut bindings = Bindings::defaults();
    let before = bindings.clone();
    assert_eq!(
        bindings.set(Action::BuildRefund, 1, Some(chord("F3")), true),
        Err(BindError::Conflict {
            with: Action::DebugOverlay,
            slot: 0
        })
    );
    // debug.panel is active everywhere but in an online match, so it shares
    // the menu with the full-screen action and the online lobby with chat.
    assert_eq!(
        bindings.set(Action::DisplayToggleFullscreen, 1, Some(chord("F4")), true),
        Err(BindError::Conflict {
            with: Action::DebugPanel,
            slot: 0
        })
    );
    assert_eq!(
        bindings.set(Action::ChatOpen, 1, Some(chord("F4")), true),
        Err(BindError::Conflict {
            with: Action::DebugPanel,
            slot: 0
        })
    );
    assert_eq!(
        bindings.set(Action::DebugOverlay, 1, Some(chord("KeyW")), true),
        Err(BindError::Conflict {
            with: Action::CameraPanUp,
            slot: 0
        })
    );
    assert_eq!(
        bindings.set(Action::DebugPanel, 1, Some(chord("F3")), true),
        Err(BindError::Conflict {
            with: Action::DebugOverlay,
            slot: 0
        })
    );
    assert_eq!(bindings, before);
}

/// With the setting off a debug action takes part in no conflict at all:
/// not as the action that holds the key, and not as the one that asks.
#[test]
fn with_debug_tools_off_a_debug_action_conflicts_with_nothing() {
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.set(Action::DebugOverlay, 1, Some(chord("KeyW")), false),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::DebugPanel, 1, Some(chord("F3")), false),
        Ok(())
    );
    assert_eq!(bindings.of(Action::CameraPanUp)[0], Some(chord("KeyW")));
    assert_eq!(
        bindings.of(Action::DebugOverlay),
        &[Some(chord("F3")), Some(chord("KeyW"))]
    );
    assert_eq!(
        bindings.of(Action::DebugPanel),
        &[Some(chord("F4")), Some(chord("F3"))]
    );
    // The fixed keys are refused all the same.
    assert_eq!(
        bindings.set(Action::DebugOverlay, 0, Some(chord("Enter")), false),
        Err(BindError::FixedKey)
    );
}

#[test]
fn swapping_with_debug_tools_off_leaves_the_debug_action_its_key() {
    let mut bindings = Bindings::defaults();
    bindings.set_swapping(Action::BuildRefund, 0, chord("F3"), false);
    assert_eq!(bindings.of(Action::BuildRefund)[0], Some(chord("F3")));
    assert_eq!(bindings.of(Action::DebugOverlay)[0], Some(chord("F3")));
}

#[test]
fn swapping_with_debug_tools_on_gives_the_debug_action_the_other_key() {
    let mut bindings = Bindings::defaults();
    bindings.set_swapping(Action::BuildRefund, 0, chord("F3"), true);
    assert_eq!(bindings.of(Action::BuildRefund)[0], Some(chord("F3")));
    assert_eq!(bindings.of(Action::DebugOverlay)[0], Some(chord("KeyZ")));
    assert_no_conflict(&bindings, true);
}

/// "If the setting is then switched on while another action holds such a
/// key, that other action keeps the key and the debug action's slot is
/// emptied."
#[test]
fn switching_debug_tools_on_empties_the_debug_slot_and_the_other_action_keeps_the_key() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildRefund, 1, Some(chord("F3")), false)
        .unwrap();
    let mut expected = bindings.clone();
    bindings.debug_tools_switched_on();
    expected.slots[Action::DebugOverlay as usize][0] = None;
    assert_eq!(bindings, expected);
    assert_eq!(bindings.of(Action::BuildRefund)[1], Some(chord("F3")));
    assert_eq!(bindings.of(Action::DebugOverlay), &[None, None]);
    assert_eq!(bindings.of(Action::DebugPanel)[0], Some(chord("F4")));
    assert_no_conflict(&bindings, true);
    // The key now fires the action that kept it, with debug tools on.
    assert_eq!(
        bindings.action_for(&chord("F3"), context(InputState::Build, false, true)),
        Some(Action::BuildRefund)
    );
    assert_eq!(
        bindings.action_for(&chord("F3"), context(InputState::Menu, false, true)),
        None
    );
}

#[test]
fn switching_debug_tools_on_changes_nothing_when_no_key_is_shared() {
    let mut bindings = Bindings::defaults();
    bindings.debug_tools_switched_on();
    assert_eq!(bindings, Bindings::defaults());

    bindings
        .set(Action::BuildRefund, 1, Some(chord("F9")), false)
        .unwrap();
    bindings
        .set(Action::DebugOverlay, 1, Some(chord("F10")), false)
        .unwrap();
    let before = bindings.clone();
    bindings.debug_tools_switched_on();
    assert_eq!(bindings, before);
}

/// Only the slot that holds the shared key is emptied; the debug action's
/// other slot, and the other debug action, keep theirs.
#[test]
fn switching_debug_tools_on_empties_only_the_slots_that_hold_a_shared_key() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::DebugOverlay, 1, Some(chord("KeyW")), false)
        .unwrap();
    bindings.debug_tools_switched_on();
    assert_eq!(
        bindings.of(Action::DebugOverlay),
        &[Some(chord("F3")), None]
    );
    assert_eq!(bindings.of(Action::CameraPanUp)[0], Some(chord("KeyW")));
    assert_eq!(bindings.of(Action::DebugPanel)[0], Some(chord("F4")));

    // Both slots, when both hold keys of other actions.
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::DebugPanel, 0, Some(chord("KeyW")), false)
        .unwrap();
    bindings
        .set(Action::DebugPanel, 1, Some(chord("F11")), false)
        .unwrap();
    bindings.debug_tools_switched_on();
    assert_eq!(bindings.of(Action::DebugPanel), &[None, None]);
    assert_eq!(bindings.of(Action::CameraPanUp)[0], Some(chord("KeyW")));
    assert_eq!(
        bindings.of(Action::DisplayToggleFullscreen)[0],
        Some(chord("F11"))
    );
    assert_no_conflict(&bindings, true);
}

/// The same key with other modifiers is another key.
#[test]
fn switching_debug_tools_on_compares_the_modifiers_too() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::BuildRefund, 1, Some(chord("Ctrl+F3")), false)
        .unwrap();
    let before = bindings.clone();
    bindings.debug_tools_switched_on();
    assert_eq!(bindings, before);
}

/// Every action shares a state with each debug action once the setting is
/// on: chat is active only online, and debug.panel not in an online match,
/// but both are in the online lobby; debug.overlay is active everywhere.
#[test]
fn switching_debug_tools_on_counts_every_action_that_shares_a_state() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::ChatOpen, 1, Some(chord("F4")), false)
        .unwrap();
    bindings
        .set(Action::GameoverRematch, 1, Some(chord("F3")), false)
        .unwrap();
    bindings.debug_tools_switched_on();
    assert_eq!(bindings.of(Action::DebugPanel)[0], None);
    assert_eq!(bindings.of(Action::DebugOverlay)[0], None);
    assert_eq!(bindings.of(Action::ChatOpen)[1], Some(chord("F4")));
    assert_eq!(bindings.of(Action::GameoverRematch)[1], Some(chord("F3")));
    assert_no_conflict(&bindings, true);
}

/// Two debug actions that came to hold one key while the setting was off:
/// the earlier one in the table keeps it.
#[test]
fn switching_debug_tools_on_lets_the_earlier_debug_action_keep_a_key_both_hold() {
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::DebugPanel, 1, Some(chord("F3")), false)
        .unwrap();
    bindings
        .set(Action::DebugOverlay, 1, Some(chord("F4")), false)
        .unwrap();
    bindings.debug_tools_switched_on();
    assert_eq!(
        bindings.of(Action::DebugOverlay),
        &[Some(chord("F3")), Some(chord("F4"))]
    );
    assert_eq!(bindings.of(Action::DebugPanel), &[None, None]);
    assert_no_conflict(&bindings, true);
}

/// Whatever was bound while the setting was off, switching it on leaves no
/// conflict, and takes nothing from an action that is not a debug action.
#[test]
fn after_switching_debug_tools_on_no_two_bindings_conflict() {
    let keys = ["F3", "F4", "KeyW", "KeyT", "F11", "Ctrl+KeyZ", "F9"];
    for (first, overlay_key) in keys.iter().enumerate() {
        for (second, panel_key) in keys.iter().enumerate() {
            let mut bindings = Bindings::defaults();
            bindings
                .set(Action::BattleSpeedUp, 1, Some(chord("F3")), false)
                .unwrap();
            bindings
                .set(Action::BuildRefund, 1, Some(chord("F4")), false)
                .unwrap();
            bindings
                .set(
                    Action::DebugOverlay,
                    first % 2,
                    Some(chord(overlay_key)),
                    false,
                )
                .unwrap();
            bindings
                .set(
                    Action::DebugPanel,
                    second % 2,
                    Some(chord(panel_key)),
                    false,
                )
                .unwrap();
            let before = bindings.clone();
            bindings.debug_tools_switched_on();
            assert_no_conflict(&bindings, true);
            for action in Action::ALL {
                if DEBUG_ACTIONS.contains(&action) {
                    for slot in 0..2 {
                        let now = &bindings.of(action)[slot];
                        assert!(
                            now.is_none() || *now == before.of(action)[slot],
                            "a debug slot is emptied or kept, never changed"
                        );
                    }
                } else {
                    assert_eq!(bindings.of(action), before.of(action), "{action:?}");
                }
            }
            // Switching on again changes nothing more.
            let once = bindings.clone();
            bindings.debug_tools_switched_on();
            assert_eq!(bindings, once);
        }
    }
}

/// Q75: the chat key can be rebound like any other action's.
#[test]
fn the_chat_key_can_be_rebound() {
    let lobby = context(InputState::Lobby, true, false);
    let battle = context(InputState::Battle, true, false);
    let mut bindings = Bindings::defaults();
    assert_eq!(
        bindings.action_for(&chord("KeyT"), lobby),
        Some(Action::ChatOpen)
    );
    assert_eq!(
        bindings.set(Action::ChatOpen, 0, Some(chord("KeyY")), false),
        Ok(())
    );
    assert_eq!(
        bindings.set(Action::ChatOpen, 1, Some(chord("Ctrl+Enter")), false),
        Err(BindError::Conflict {
            with: Action::BuildLockIn,
            slot: 0
        })
    );
    assert_eq!(
        bindings.set(Action::ChatOpen, 1, Some(chord("Alt+KeyC")), false),
        Ok(())
    );
    assert_eq!(
        bindings.of(Action::ChatOpen),
        &[Some(chord("KeyY")), Some(chord("Alt+KeyC"))]
    );
    for context in [lobby, battle] {
        assert_eq!(bindings.action_for(&chord("KeyT"), context), None);
        assert_eq!(
            bindings.action_for(&chord("KeyY"), context),
            Some(Action::ChatOpen)
        );
        assert_eq!(
            bindings.action_for(&chord("Alt+KeyC"), context),
            Some(Action::ChatOpen)
        );
    }
    // T is free for another action now.
    assert_eq!(
        bindings.set(Action::BuildRefund, 1, Some(chord("KeyT")), false),
        Ok(())
    );
    // Both slots can be cleared.
    assert_eq!(bindings.set(Action::ChatOpen, 0, None, false), Ok(()));
    assert_eq!(bindings.set(Action::ChatOpen, 1, None, false), Ok(()));
    assert_eq!(bindings.of(Action::ChatOpen), &[None, None]);
}

/// Section 12.10 (Q153, Q156): Space and the arrow keys bind alone; the
/// arrows are the pan actions' second keys and Space recentres by default.
#[test]
fn space_and_the_arrow_keys_bind_alone() {
    let bindings = Bindings::defaults();
    let build = offline(InputState::Build);
    assert_eq!(
        bindings.action_for(&chord("Space"), build),
        Some(Action::CameraRecentre)
    );
    assert_eq!(
        bindings.action_for(&chord("ArrowLeft"), build),
        Some(Action::CameraPanLeft)
    );
    let mut bindings = Bindings::defaults();
    bindings
        .set(Action::CameraRecentre, 0, None, false)
        .unwrap();
    assert_eq!(
        bindings.set(Action::BuildRotate, 1, Some(chord("Space")), false),
        Ok(())
    );
}
