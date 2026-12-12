//! SPECS.md sections 10.2, 12.10 (Q75), 12.11 (Q74), 13.1 and 13.2: what
//! happens to the settings at start, and the events of a start.

use protocol::event::{Os, SettingsResetReason};
use protocol::{EventContext, EventKind, GameEvent};
use settings::{Action, KeyChord, ResetReason, Settings};

use super::{load_settings, mark_running, start_events};
use crate::logsink::test_support::temp_folder;
use crate::random::test_support::FixedBytes;

/// A random source whose first generated name is "Player1234".
fn random() -> FixedBytes {
    FixedBytes::new(&[0xD2, 0x04])
}

fn key(name: &str) -> KeyChord {
    KeyChord {
        key: name.to_string(),
        ctrl: false,
        alt: false,
    }
}

#[test]
fn a_first_start_makes_a_name_and_writes_the_settings_file() {
    let folder = temp_folder("first-start");
    let path = folder.join("settings.toml");
    let started = load_settings(Some(&path), false, &mut random());
    assert_eq!(started.settings.network.display_name, "Player1234");
    assert_eq!(started.reset, None);
    // Saved: the name is made once.
    let written = settings::file::load(&path);
    assert!(!written.first_start);
    assert_eq!(written.settings.network.display_name, "Player1234");
    // The rest of the file is the defaults of section 12.11.
    let mut expected = Settings::default();
    expected.network.display_name = "Player1234".to_string();
    assert_eq!(written.settings, expected);

    let again = load_settings(Some(&path), false, &mut FixedBytes::new(&[1, 0]));
    assert_eq!(again.settings.network.display_name, "Player1234");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_name_the_player_emptied_stays_empty() {
    // Section 10.2: "A player who empties the field is shown to others as
    // "Player" and their seat number".
    let folder = temp_folder("empty-name");
    let path = folder.join("settings.toml");
    settings::file::save(&Settings::default(), &path).expect("a settings file");
    let started = load_settings(Some(&path), false, &mut random());
    assert_eq!(started.settings.network.display_name, "");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_name_of_more_than_24_characters_is_replaced_by_a_fresh_one_and_saved() {
    // Q74.
    let folder = temp_folder("long-name");
    let path = folder.join("settings.toml");
    let mut long = Settings::default();
    long.network.display_name = "x".repeat(25);
    long.controls.pan_speed = 150;
    std::fs::write(&path, settings::file::to_toml(&long)).expect("a settings file");
    let started = load_settings(Some(&path), false, &mut random());
    assert_eq!(started.settings.network.display_name, "Player1234");
    assert_eq!(started.settings.controls.pan_speed, 150);
    assert_eq!(started.reset, None);
    assert_eq!(
        settings::file::load(&path).settings.network.display_name,
        "Player1234"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_file_that_cannot_be_used_is_set_aside_and_reported() {
    let folder = temp_folder("bad-file");
    let path = folder.join("settings.toml");
    std::fs::write(&path, "this is = not [ toml").expect("a bad settings file");
    let started = load_settings(Some(&path), false, &mut random());
    assert_eq!(started.reset, Some(ResetReason::Unreadable));
    assert!(folder.join("settings.toml.bad").is_file());
    // The defaults are used, and the default name is a generated one.
    let mut expected = Settings::default();
    expected.network.display_name = "Player1234".to_string();
    assert_eq!(started.settings, expected);
    assert_eq!(settings::file::load(&path).settings, expected);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_file_of_a_newer_version_is_set_aside_with_that_reason() {
    let folder = temp_folder("newer-file");
    let path = folder.join("settings.toml");
    std::fs::write(&path, "version = 2\n").expect("a newer settings file");
    let started = load_settings(Some(&path), false, &mut random());
    assert_eq!(started.reset, Some(ResetReason::NewerVersion));
    assert!(folder.join("settings.toml.bad").is_file());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn with_no_settings_folder_the_defaults_are_used_and_nothing_is_written() {
    let started = load_settings(None, false, &mut random());
    assert_eq!(started.settings.network.display_name, "Player1234");
    assert_eq!(started.reset, None);
}

#[test]
fn starting_with_the_debug_tools_on_empties_a_contested_debug_key() {
    // Section 12.10 (Q75): with the setting off F3 is free for another
    // action; "if the setting is then switched on while another action
    // holds such a key, that other action keeps the key and the debug
    // action's slot is emptied".
    let folder = temp_folder("debug-keys");
    let path = folder.join("settings.toml");
    let mut with_f3 = Settings::default();
    with_f3
        .controls
        .bindings
        .set(Action::CameraRecentre, 1, Some(key("F3")), false)
        .expect("F3 is free while the debug tools are off");
    settings::file::save(&with_f3, &path).expect("a settings file");

    let tools_off = load_settings(Some(&path), false, &mut random());
    let bindings = &tools_off.settings.controls.bindings;
    assert_eq!(bindings.of(Action::CameraRecentre)[1], Some(key("F3")));
    assert_eq!(bindings.of(Action::DebugOverlay)[0], Some(key("F3")));

    let tools_on = load_settings(Some(&path), true, &mut random());
    let bindings = &tools_on.settings.controls.bindings;
    assert_eq!(bindings.of(Action::CameraRecentre)[1], Some(key("F3")));
    assert_eq!(bindings.of(Action::DebugOverlay)[0], None);
    assert_eq!(bindings.of(Action::DebugPanel)[0], Some(key("F4")));

    // The file does not hold that setting: the bindings it holds are kept
    // for writing, and the start wrote nothing.
    assert_eq!(tools_off.file_bindings, None);
    assert_eq!(
        tools_on.file_bindings.as_ref(),
        Some(&with_f3.controls.bindings)
    );
    assert_eq!(settings::file::load(&path).settings, with_f3);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_debug_tools_change_nothing_where_no_debug_key_is_contested() {
    let folder = temp_folder("debug-keys-free");
    let path = folder.join("settings.toml");
    settings::file::save(&Settings::default(), &path).expect("a settings file");
    let started = load_settings(Some(&path), true, &mut random());
    assert_eq!(started.file_bindings, None);
    assert_eq!(started.settings, Settings::default());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_settings_file_that_cannot_be_written_at_start_is_reported_to_the_caller() {
    // The log starts after the settings are read: the caller writes the
    // warning once it runs.
    let folder = temp_folder("unwritable");
    let in_the_way = folder.join("not-a-folder");
    std::fs::write(&in_the_way, "a file where the folder would be").expect("a file");
    let path = in_the_way.join("settings.toml");
    let started = load_settings(Some(&path), false, &mut random());
    assert!(started.file_not_written);
    // The game runs with the settings it has.
    assert_eq!(started.settings.network.display_name, "Player1234");

    // Written, or nothing to write, or no place for it: no warning.
    let written = load_settings(Some(&folder.join("settings.toml")), false, &mut random());
    assert!(!written.file_not_written);
    let again = load_settings(Some(&folder.join("settings.toml")), false, &mut random());
    assert!(!again.file_not_written);
    assert!(!load_settings(None, false, &mut random()).file_not_written);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_start_writes_app_started() {
    let events = start_events(env!("CARGO_PKG_VERSION"), None);
    let os = if cfg!(windows) {
        Os::Windows
    } else {
        Os::Linux
    };
    assert_eq!(
        events,
        vec![GameEvent {
            context: EventContext::default(),
            kind: EventKind::AppStarted {
                version: env!("CARGO_PKG_VERSION").to_string(),
                protocol: 1,
                os,
            },
        }]
    );
}

#[test]
fn a_settings_file_that_was_reset_writes_settings_reset_after_app_started() {
    for (reason, written) in [
        (ResetReason::Unreadable, SettingsResetReason::Unreadable),
        (ResetReason::NewerVersion, SettingsResetReason::NewerVersion),
    ] {
        let events = start_events(env!("CARGO_PKG_VERSION"), Some(reason));
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0].kind, EventKind::AppStarted { .. }));
        assert_eq!(
            events[1],
            GameEvent {
                context: EventContext::default(),
                kind: EventKind::SettingsReset { reason: written },
            }
        );
    }
}

/// Section 13.1 (Q230): a start writes `INSTANCE.running`; one left by a run
/// that did not close cleanly gives `unclean_exit` with the start time it
/// held. A replay and the bench scene write no such file, and look for
/// none.
#[test]
fn section_13_1_the_running_marker() {
    use crate::logsink::test_support::{Entry, Recording};

    let log = Recording::default();
    assert_eq!(mark_running(&log, false), (None, Vec::new()));
    assert!(log.entries().is_empty());

    let log = Recording::default();
    assert_eq!(mark_running(&log, true), (None, Vec::new()));
    assert_eq!(log.entries(), [Entry::MarkedRunning]);

    for started in [Some("2026-12-11T09:00:00.000Z".to_string()), None] {
        let log = Recording {
            leftover_marker: Some(started.clone()),
            ..Recording::default()
        };
        let (leftover, events) = mark_running(&log, true);
        assert_eq!(leftover, Some(started.clone()));
        assert_eq!(
            events,
            [GameEvent {
                context: EventContext::default(),
                kind: EventKind::UncleanExit { started },
            }]
        );
        assert_eq!(log.entries(), [Entry::MarkedRunning]);
    }
}
