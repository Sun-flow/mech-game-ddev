//! Key names (SPECS.md section 12.10): "Key names are the window library's
//! physical key names."

use egui_winit::egui;
use egui_winit::winit::keyboard::{ModifiersState, PhysicalKey};

/// The name of a physical key as the settings file writes it: `KeyR`,
/// `Equal`, `Home`, `F11`. `None` for a key the window library cannot name.
pub fn key_name(key: PhysicalKey) -> Option<String> {
    match key {
        PhysicalKey::Code(code) => Some(format!("{code:?}")),
        PhysicalKey::Unidentified(_) => None,
    }
}

/// Whether Ctrl and whether Alt is held. Shift is never part of a binding:
/// "A binding fires whether or not Shift is held."
pub fn ctrl_and_alt(modifiers: ModifiersState) -> (bool, bool) {
    (modifiers.control_key(), modifiers.alt_key())
}

/// Takes the typed characters out of the interface library's `events` from
/// index `from` on: what the window library's last event added. For the
/// press of a key that fired an action (section 5.4, step 1): the
/// interface sees the key, not its character.
pub fn drop_typed_text(events: &mut Vec<egui::Event>, from: usize) {
    let mut index = 0;
    events.retain(|event| {
        let added = index >= from;
        index += 1;
        !(added && matches!(event, egui::Event::Text(_)))
    });
}

#[cfg(test)]
mod tests {
    use egui_winit::winit::keyboard::{KeyCode, ModifiersState, NativeKeyCode, PhysicalKey};
    use settings::{KeyChord, actions::action_table};

    use super::{ctrl_and_alt, drop_typed_text, egui, key_name};

    /// The keys of the default bindings and of the fixed keys (section
    /// 12.10), and two the section names as examples.
    const KEYS: [(KeyCode, &str); 37] = [
        (KeyCode::KeyW, "KeyW"),
        (KeyCode::KeyS, "KeyS"),
        (KeyCode::KeyA, "KeyA"),
        (KeyCode::KeyD, "KeyD"),
        (KeyCode::KeyQ, "KeyQ"),
        (KeyCode::KeyE, "KeyE"),
        (KeyCode::Equal, "Equal"),
        (KeyCode::Minus, "Minus"),
        (KeyCode::Home, "Home"),
        (KeyCode::End, "End"),
        (KeyCode::KeyR, "KeyR"),
        (KeyCode::Delete, "Delete"),
        (KeyCode::KeyZ, "KeyZ"),
        (KeyCode::KeyX, "KeyX"),
        (KeyCode::KeyC, "KeyC"),
        (KeyCode::KeyG, "KeyG"),
        (KeyCode::Period, "Period"),
        (KeyCode::Comma, "Comma"),
        (KeyCode::Enter, "Enter"),
        (KeyCode::BracketRight, "BracketRight"),
        (KeyCode::BracketLeft, "BracketLeft"),
        (KeyCode::KeyT, "KeyT"),
        (KeyCode::F11, "F11"),
        (KeyCode::F3, "F3"),
        (KeyCode::F4, "F4"),
        (KeyCode::F8, "F8"),
        (KeyCode::Tab, "Tab"),
        (KeyCode::Space, "Space"),
        (KeyCode::Escape, "Escape"),
        (KeyCode::ArrowUp, "ArrowUp"),
        (KeyCode::ArrowDown, "ArrowDown"),
        (KeyCode::ArrowLeft, "ArrowLeft"),
        (KeyCode::ArrowRight, "ArrowRight"),
        (KeyCode::PageDown, "PageDown"),
        (KeyCode::PageUp, "PageUp"),
        (KeyCode::Numpad5, "Numpad5"),
        (KeyCode::ControlLeft, "ControlLeft"),
    ];

    #[test]
    fn a_key_is_named_by_its_physical_name() {
        for (code, name) in KEYS {
            assert_eq!(key_name(PhysicalKey::Code(code)).as_deref(), Some(name));
        }
    }

    #[test]
    fn every_name_is_one_the_settings_file_can_hold() {
        for (code, _) in KEYS {
            let name = key_name(PhysicalKey::Code(code)).expect("a named key");
            assert_eq!(
                KeyChord::parse(&name),
                Some(KeyChord {
                    key: name.clone(),
                    ctrl: false,
                    alt: false,
                })
            );
        }
    }

    #[test]
    fn every_default_key_of_the_action_table_is_a_key_the_window_library_names() {
        for row in action_table() {
            for chord in row.default_keys.iter().flatten() {
                assert!(
                    KEYS.iter().any(|(_, name)| *name == chord.key),
                    "{} is bound to {}",
                    row.name,
                    chord.key
                );
            }
        }
    }

    #[test]
    fn a_key_the_window_library_cannot_name_has_no_name() {
        let unknown = PhysicalKey::Unidentified(NativeKeyCode::Unidentified);
        assert_eq!(key_name(unknown), None);
    }

    #[test]
    fn shift_is_never_part_of_a_binding() {
        assert_eq!(ctrl_and_alt(ModifiersState::SHIFT), (false, false));
        assert_eq!(
            ctrl_and_alt(ModifiersState::SHIFT | ModifiersState::CONTROL),
            (true, false)
        );
        assert_eq!(
            ctrl_and_alt(ModifiersState::ALT | ModifiersState::SHIFT),
            (false, true)
        );
        assert_eq!(
            ctrl_and_alt(ModifiersState::CONTROL | ModifiersState::ALT),
            (true, true)
        );
        assert_eq!(ctrl_and_alt(ModifiersState::SUPER), (false, false));
    }

    #[test]
    fn the_character_of_a_key_that_fired_an_action_is_dropped_and_the_key_stays() {
        let key = egui::Event::Key {
            key: egui::Key::T,
            physical_key: Some(egui::Key::T),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let text = |text: &str| egui::Event::Text(text.to_string());
        // An earlier key typed "a"; then T fired `chat.open`.
        let mut events = vec![text("a"), key.clone(), text("t")];
        drop_typed_text(&mut events, 1);
        assert_eq!(events, vec![text("a"), key.clone()]);
        // Nothing was added, or nothing typed: nothing changes.
        drop_typed_text(&mut events, 2);
        assert_eq!(events, vec![text("a"), key.clone()]);
        let mut events = vec![key.clone()];
        drop_typed_text(&mut events, 0);
        assert_eq!(events, vec![key]);
    }
}
