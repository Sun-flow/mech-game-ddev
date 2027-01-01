//! `settings.toml` of SPECS.md sections 12.11 and 13.1.

use std::fs;
use std::path::{Path, PathBuf};

use settings::file::{BAD_FILE_NAME, FILE_NAME, default_path, load, parse, save, to_toml};
use settings::{
    Action, AiLevel, Bindings, DiagLevel, DisplayMode, EventLevel, FileError, HealthBars, KeyChord,
    LobbyMode, LobbyTable, ResetReason, Settings, TeamPatterns,
};

fn chord(text: &str) -> KeyChord {
    KeyChord::parse(text).expect("a valid chord in a test")
}

fn parsed(text: &str) -> Settings {
    parse(text).expect("usable text")
}

/// A unique empty folder for one test, removed when dropped.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new(test: &str) -> TempFolder {
        let path = std::env::temp_dir().join(format!("settings-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp folder");
        TempFolder(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join(FILE_NAME)
    }

    fn bad_file(&self) -> PathBuf {
        self.0.join(BAD_FILE_NAME)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn spec_default_file() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../SPECS.md");
    let text = fs::read_to_string(path).expect("SPECS.md");
    let mut lines = text.lines();
    lines
        .by_ref()
        .find(|line| line.starts_with("### 12.11 Client settings"))
        .expect("heading of section 12.11");
    lines
        .by_ref()
        .find(|line| *line == "```toml")
        .expect("opening fence");
    let mut block = String::new();
    for line in lines {
        if line == "```" {
            return block;
        }
        block.push_str(line);
        block.push('\n');
    }
    panic!("no closing fence");
}

#[test]
fn the_default_file_is_the_block_of_the_spec_byte_for_byte() {
    let expected = spec_default_file();
    assert!(expected.starts_with("version = 2\n"));
    assert!(expected.contains("# \"build.rotate\" = [\"KeyR\", \"\"]\n"));
    assert_eq!(to_toml(&Settings::default()), expected);
}

#[test]
fn the_default_file_parses_to_the_defaults() {
    assert_eq!(parse(&spec_default_file()), Ok(Settings::default()));
}

#[test]
fn empty_text_gives_the_defaults() {
    assert_eq!(parse(""), Ok(Settings::default()));
    assert_eq!(parse("\n\n# only a comment\n"), Ok(Settings::default()));
}

#[test]
fn every_value_is_read() {
    let text = r#"
version = 1
[display]
mode = "exclusive"
window_width = 1920
window_height = 1080
monitor = "Monitor 2"
exclusive_width = 2560
exclusive_height = 1440
exclusive_refresh_mhz = 143998
vsync = false
frame_cap = 144
interface_scale = 125
[controls]
pan_speed = 150
zoom_speed = 80
rotation_speed = 120
edge_scrolling = true
camera_easing_ms = 0
arrows_move_packs = true
[interface]
reduced_motion = true
team_patterns = "bold"
health_bars = "never"
damage_numbers = true
pack_names = false
timer_alert = false
tutorial_seen = true
[network]
display_name = "Player 1"
relay = "https://relay.example/"
share_matches = true
share_asked = true
[logging]
event_level = "detail"
diag_level = "debug"
log_dir = "C:\\logs\\mech"
network_diagnostics = true
"#;
    let settings = parsed(text);
    assert_eq!(settings.display.mode, DisplayMode::Exclusive);
    assert_eq!(settings.display.window_width, 1920);
    assert_eq!(settings.display.window_height, 1080);
    assert_eq!(settings.display.monitor, "Monitor 2");
    assert_eq!(settings.display.exclusive_width, 2560);
    assert_eq!(settings.display.exclusive_height, 1440);
    assert_eq!(settings.display.exclusive_refresh_mhz, 143_998);
    assert!(!settings.display.vsync);
    assert_eq!(settings.display.frame_cap, 144);
    assert_eq!(settings.display.interface_scale, 125);
    assert_eq!(settings.controls.pan_speed, 150);
    assert_eq!(settings.controls.zoom_speed, 80);
    assert_eq!(settings.controls.rotation_speed, 120);
    assert!(settings.controls.edge_scrolling);
    assert_eq!(settings.controls.camera_easing_ms, 0);
    assert!(settings.controls.arrows_move_packs);
    assert!(settings.interface.reduced_motion);
    assert_eq!(settings.interface.team_patterns, TeamPatterns::Bold);
    assert_eq!(settings.interface.health_bars, HealthBars::Never);
    assert!(settings.interface.damage_numbers);
    assert!(!settings.interface.pack_names);
    assert!(!settings.interface.timer_alert);
    assert!(settings.interface.tutorial_seen);
    assert_eq!(settings.network.display_name, "Player 1");
    assert_eq!(settings.network.relay, "https://relay.example/");
    assert!(settings.network.share_matches);
    assert!(settings.network.share_asked);
    assert_eq!(settings.logging.event_level, EventLevel::Detail);
    assert_eq!(settings.logging.diag_level, DiagLevel::Debug);
    assert_eq!(settings.logging.log_dir, "C:\\logs\\mech");
    assert!(settings.logging.network_diagnostics);
    assert_eq!(settings.controls.bindings, Bindings::defaults());
}

#[test]
fn a_wrong_typed_value_resets_that_key_only() {
    let text = r#"
[display]
mode = 3
window_width = "wide"
window_height = 900
monitor = 5
vsync = "yes"
frame_cap = 1.5
interface_scale = 150
[controls]
pan_speed = "fast"
zoom_speed = 200
edge_scrolling = 1
[interface]
reduced_motion = "no"
team_patterns = ["bold"]
health_bars = "never"
[network]
display_name = 12
relay = "r"
[logging]
event_level = true
diag_level = "info"
log_dir = 1
"#;
    let settings = parsed(text);
    let defaults = Settings::default();
    assert_eq!(settings.display.mode, defaults.display.mode);
    assert_eq!(settings.display.window_width, 1280);
    assert_eq!(settings.display.window_height, 900);
    assert_eq!(settings.display.monitor, "");
    assert!(settings.display.vsync);
    assert_eq!(settings.display.frame_cap, 0);
    assert_eq!(settings.display.interface_scale, 150);
    assert_eq!(settings.controls.pan_speed, 100);
    assert_eq!(settings.controls.zoom_speed, 200);
    assert!(!settings.controls.edge_scrolling);
    assert!(!settings.interface.reduced_motion);
    assert_eq!(settings.interface.team_patterns, TeamPatterns::Normal);
    assert_eq!(settings.interface.health_bars, HealthBars::Never);
    // A missing key takes its default (section 12.11): Timer alert is on.
    assert!(settings.interface.timer_alert);
    // The tutorial is offered until the file says it was seen.
    assert!(!settings.interface.tutorial_seen);
    assert_eq!(settings.network.display_name, "");
    assert_eq!(settings.network.relay, "r");
    // R22.1: a missing key takes its default, and no match is sent until
    // the player says yes.
    assert!(!settings.network.share_matches);
    assert!(!settings.network.share_asked);
    assert_eq!(settings.logging.event_level, EventLevel::Normal);
    assert_eq!(settings.logging.diag_level, DiagLevel::Info);
    assert_eq!(settings.logging.log_dir, "");
}

#[test]
fn a_wrong_typed_group_takes_the_defaults_of_the_group() {
    let text = "display = 5\ncontrols = \"x\"\n[interface]\ndamage_numbers = true\n";
    let settings = parsed(text);
    assert_eq!(settings.display, Settings::default().display);
    assert_eq!(settings.controls, Settings::default().controls);
    assert!(settings.interface.damage_numbers);
    // Section 12.11: a missing key takes its default; Pack names is on.
    assert!(settings.interface.pack_names);

    let settings = parsed("[display]\nwindow_width = 800\n[controls]\nbindings = 3\n");
    assert_eq!(settings.display.window_width, 800);
    assert_eq!(settings.controls.bindings, Bindings::defaults());
}

#[test]
fn an_unknown_enum_string_takes_the_default() {
    let settings = parsed(
        "[display]\nmode = \"fullscreen\"\n[interface]\nhealth_bars = \"Always\"\n[logging]\ndiag_level = \"trace\"\n",
    );
    assert_eq!(settings.display.mode, DisplayMode::Windowed);
    assert_eq!(settings.interface.health_bars, HealthBars::Impaired);
    assert_eq!(settings.logging.diag_level, DiagLevel::Warn);
}

#[test]
fn out_of_range_values_are_clamped() {
    let text = r#"
[display]
frame_cap = 10
interface_scale = 70
[controls]
pan_speed = 1000
zoom_speed = 0
rotation_speed = 500
camera_easing_ms = 301
[network]
display_name = "abcdefghijklmnopqrstuvwxyz0123"
"#;
    let settings = parsed(text);
    assert_eq!(settings.display.frame_cap, 30);
    assert_eq!(settings.display.interface_scale, 75);
    assert_eq!(settings.controls.pan_speed, 300);
    assert_eq!(settings.controls.zoom_speed, 25);
    assert_eq!(settings.controls.rotation_speed, 180);
    assert_eq!(settings.controls.camera_easing_ms, 300);
    // Q74: a name of 30 characters is not cut to 24; it takes the default.
    assert_eq!(
        settings.network.display_name,
        Settings::default().network.display_name
    );
}

/// Section 12.11 (Q74): a display name of more than 24 characters found in
/// the file is replaced by the default; one of exactly 24 is kept whole.
/// Characters are counted, not bytes.
#[test]
fn a_display_name_over_24_characters_in_the_file_takes_the_default() {
    let default_name = Settings::default().network.display_name;
    let with_name = |name: &str| parsed(&format!("[network]\ndisplay_name = \"{name}\"\n"));

    for too_long in [
        "a".repeat(25),
        "\u{e9}".repeat(25),
        format!("{}\u{1f600}", "a".repeat(24)),
        "\u{4e2d}".repeat(200),
    ] {
        let settings = with_name(&too_long);
        assert_eq!(settings.network.display_name, default_name, "{too_long}");
    }

    let emoji = "\u{1f600}".repeat(24);
    assert_eq!(emoji.len(), 96);
    for exactly in ["a".repeat(24), "\u{e9}\u{4e2d}".repeat(12), emoji] {
        let settings = with_name(&exactly);
        assert_eq!(settings.network.display_name, exactly);
    }

    // The rest of the file is still read.
    let settings = parsed(&format!(
        "[network]\ndisplay_name = \"{}\"\nrelay = \"https://relay.example/\"\n[display]\nvsync = false\n",
        "x".repeat(40)
    ));
    assert_eq!(settings.network.display_name, default_name);
    assert_eq!(settings.network.relay, "https://relay.example/");
    assert!(!settings.display.vsync);
}

#[test]
fn negative_and_huge_integers_are_read_as_the_nearest_value() {
    let text = r#"
[display]
window_width = -5
window_height = 99999999999
frame_cap = -1
interface_scale = 99999999999999
exclusive_width = 4294967296
exclusive_height = 4294967295
[controls]
pan_speed = -100
camera_easing_ms = 9223372036854775807
"#;
    let settings = parsed(text);
    assert_eq!(settings.display.window_width, 0);
    assert_eq!(settings.display.window_height, u32::MAX);
    assert_eq!(settings.display.frame_cap, 0);
    assert_eq!(settings.display.interface_scale, 150);
    assert_eq!(settings.display.exclusive_width, u32::MAX);
    assert_eq!(settings.display.exclusive_height, u32::MAX);
    assert_eq!(settings.controls.pan_speed, 25);
    assert_eq!(settings.controls.camera_easing_ms, 300);
}

#[test]
fn unknown_keys_and_groups_are_ignored() {
    let text = "future = 1\n[display]\nrefresh = 5\nvsync = false\n[extra]\na = 1\n";
    let settings = parsed(text);
    let mut expected = Settings::default();
    expected.display.vsync = false;
    assert_eq!(settings, expected);
}

#[test]
fn text_that_is_not_toml_is_refused() {
    for bad in [
        "[display",
        "a = ",
        "= 1",
        "not toml at all",
        "[[[",
        "a = 1\na = 2\n",
    ] {
        assert_eq!(parse(bad), Err(FileError::NotToml), "{bad:?}");
    }
}

#[test]
fn a_newer_version_is_refused_and_a_bad_version_counts_as_this_one() {
    assert_eq!(parse("version = 3\n"), Err(FileError::NewerVersion));
    assert_eq!(
        parse("version = 99999999999\n[display]\nvsync = false\n"),
        Err(FileError::NewerVersion)
    );
    assert!(parse("version = 2\n").is_ok());
    assert!(parse("version = 1\n").is_ok());
    assert!(parse("version = 0\n").is_ok());
    assert!(parse("version = -3\n").is_ok());
    assert_eq!(parse("version = \"x\"\n"), Ok(Settings::default()));
    assert_eq!(parse("version = 2.5\n"), Ok(Settings::default()));
    assert_eq!(parse("version = true\n"), Ok(Settings::default()));
    assert_eq!(
        parse("[display]\nvsync = false\nversion = 7\n").map(|_| ()),
        Ok(())
    );
}

fn bindings_of(text: &str) -> Bindings {
    parsed(&format!("[controls.bindings]\n{text}"))
        .controls
        .bindings
}

#[test]
fn a_good_binding_entry_replaces_both_slots() {
    let bindings = bindings_of("\"build.rotate\" = [\"KeyF\", \"Ctrl+Alt+KeyH\"]\n");
    assert_eq!(
        bindings.of(Action::BuildRotate),
        &[Some(chord("KeyF")), Some(chord("Ctrl+Alt+KeyH"))]
    );
    let bindings = bindings_of("\"build.rotate\" = [\"\", \"\"]\n");
    assert_eq!(bindings.of(Action::BuildRotate), &[None, None]);
    let mut expected = Bindings::defaults();
    expected.set(Action::BuildRotate, 0, None, false).unwrap();
    assert_eq!(bindings, expected);
}

#[test]
fn bad_binding_entries_are_ignored_and_the_action_keeps_its_defaults() {
    let entries = [
        "\"no.such_action\" = [\"KeyF\", \"\"]\n",
        "\"build.rotate\" = [\"KeyF\"]\n",
        "\"build.rotate\" = [\"KeyF\", \"\", \"\"]\n",
        "\"build.rotate\" = []\n",
        "\"build.rotate\" = \"KeyF\"\n",
        "\"build.rotate\" = [1, 2]\n",
        "\"build.rotate\" = [\"KeyF\", 2]\n",
        "\"build.rotate\" = [\"Shift+KeyF\", \"\"]\n",
        "\"build.rotate\" = [\"KeyF\", \"Ctrl+\"]\n",
        "\"build.rotate\" = 5\n",
    ];
    for entry in entries {
        assert_eq!(bindings_of(entry), Bindings::defaults(), "{entry}");
    }
}

#[test]
fn a_bad_entry_does_not_spoil_its_neighbours() {
    let bindings =
        bindings_of("\"build.rotate\" = [\"KeyF\"]\n\"build.refund\" = [\"KeyX\", \"\"]\n");
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyR")));
    assert_eq!(bindings.of(Action::BuildRefund)[0], Some(chord("KeyX")));
}

/// Section 12.10: "A settings file that names it `build.sell`, as it was
/// called until package 71, is read as naming it"; with both names the new
/// one counts.
#[test]
fn the_old_name_of_the_refund_action_is_read() {
    let bindings = bindings_of("\"build.sell\" = [\"KeyX\", \"\"]\n");
    assert_eq!(bindings.of(Action::BuildRefund)[0], Some(chord("KeyX")));
    // The new sell action's default is X too, and gives way.
    assert_eq!(bindings.of(Action::BuildSellPack), &[None, None]);

    let bindings =
        bindings_of("\"build.refund\" = [\"KeyJ\", \"\"]\n\"build.sell\" = [\"KeyL\", \"\"]\n");
    assert_eq!(bindings.of(Action::BuildRefund)[0], Some(chord("KeyJ")));
    assert_eq!(bindings.of(Action::BuildSellPack)[0], Some(chord("KeyX")));
}

/// Section 12.10, `build.sell_pack`: a file "that does not name it and gives
/// its default key to another action leaves it unbound", also where that
/// action comes later in the table; a file that names it keeps the order.
#[test]
fn the_new_sell_action_takes_no_key_from_an_older_file() {
    for later in [Action::BuildUndo, Action::BuildLockIn] {
        let bindings = bindings_of(&format!("\"{}\" = [\"KeyX\", \"\"]\n", later.name()));
        assert_eq!(bindings.of(later)[0], Some(chord("KeyX")));
        assert_eq!(bindings.of(Action::BuildSellPack), &[None, None]);
    }
    let named = "\"build.sell_pack\" = [\"KeyX\", \"\"]\n\"build.undo\" = [\"KeyX\", \"\"]\n";
    let bindings = bindings_of(named);
    assert_eq!(bindings.of(Action::BuildSellPack)[0], Some(chord("KeyX")));
    assert_eq!(bindings.of(Action::BuildUndo)[0], None);
}

#[test]
fn a_fixed_key_alone_is_emptied() {
    let bindings = bindings_of("\"build.refund\" = [\"Escape\", \"Ctrl+Tab\"]\n");
    assert_eq!(
        bindings.of(Action::BuildRefund),
        &[None, Some(chord("Ctrl+Tab"))]
    );
}

#[test]
fn a_conflicting_slot_is_emptied_in_table_order() {
    // build.refund comes after camera.pan_up, so it loses KeyW; pan_up keeps it.
    let bindings = bindings_of("\"build.refund\" = [\"KeyW\", \"KeyX\"]\n");
    assert_eq!(bindings.of(Action::CameraPanUp)[0], Some(chord("KeyW")));
    assert_eq!(
        bindings.of(Action::BuildRefund),
        &[None, Some(chord("KeyX"))]
    );

    // A later action that gives its key away to an earlier one is emptied too:
    // build.rotate takes KeyG, which build.toggle_grid (later) also holds.
    let bindings = bindings_of("\"build.rotate\" = [\"KeyG\", \"\"]\n");
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
    assert_eq!(bindings.of(Action::BuildToggleGrid)[0], None);

    // Two swapped actions keep a conflict-free result.
    let bindings = bindings_of(
        "\"build.rotate\" = [\"KeyG\", \"\"]\n\"build.toggle_grid\" = [\"KeyR\", \"\"]\n",
    );
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyG")));
    assert_eq!(bindings.of(Action::BuildToggleGrid)[0], Some(chord("KeyR")));
}

#[test]
fn the_same_key_in_actions_that_share_no_state_is_kept() {
    let bindings = bindings_of("\"battle.speed_up\" = [\"KeyR\", \"\"]\n");
    assert_eq!(bindings.of(Action::BattleSpeedUp)[0], Some(chord("KeyR")));
    assert_eq!(bindings.of(Action::BuildRotate)[0], Some(chord("KeyR")));
}

/// Section 12.10 (Q75): the file does not hold the debug tools setting, so
/// loading reads the bindings as with the setting off: a key that a debug
/// action and another action both hold is kept by both.
#[test]
fn loading_leaves_the_keys_of_the_debug_actions_free() {
    let bindings = bindings_of("\"build.refund\" = [\"F3\", \"F4\"]\n");
    assert_eq!(
        bindings.of(Action::BuildRefund),
        &[Some(chord("F3")), Some(chord("F4"))]
    );
    assert_eq!(bindings.of(Action::DebugOverlay)[0], Some(chord("F3")));
    assert_eq!(bindings.of(Action::DebugPanel)[0], Some(chord("F4")));

    let bindings =
        bindings_of("\"debug.overlay\" = [\"F11\", \"KeyW\"]\n\"debug.panel\" = [\"F11\", \"\"]\n");
    assert_eq!(
        bindings.of(Action::DebugOverlay),
        &[Some(chord("F11")), Some(chord("KeyW"))]
    );
    assert_eq!(bindings.of(Action::DebugPanel), &[Some(chord("F11")), None]);
    assert_eq!(
        bindings.of(Action::DisplayToggleFullscreen)[0],
        Some(chord("F11"))
    );
    assert_eq!(bindings.of(Action::CameraPanUp)[0], Some(chord("KeyW")));

    // A fixed key alone is emptied on a debug action as on any other.
    let bindings = bindings_of("\"debug.overlay\" = [\"Escape\", \"F3\"]\n");
    assert_eq!(
        bindings.of(Action::DebugOverlay),
        &[None, Some(chord("F3"))]
    );
}

/// When the debug tools are then on, the other action keeps the key and the
/// debug action's slot is emptied (Q75).
#[test]
fn switching_debug_tools_on_after_loading_empties_the_debug_slots() {
    let mut bindings =
        bindings_of("\"build.refund\" = [\"F3\", \"\"]\n\"debug.panel\" = [\"F11\", \"F4\"]\n");
    bindings.debug_tools_switched_on();
    assert_eq!(bindings.of(Action::BuildRefund)[0], Some(chord("F3")));
    assert_eq!(bindings.of(Action::DebugOverlay), &[None, None]);
    assert_eq!(bindings.of(Action::DebugPanel), &[None, Some(chord("F4"))]);
    assert_eq!(
        bindings.of(Action::DisplayToggleFullscreen)[0],
        Some(chord("F11"))
    );
}

/// Bindings made while the debug tools were off, sharing a debug key, are
/// the same after a save and a load.
#[test]
fn a_shared_debug_key_survives_the_file() {
    let mut settings = Settings::default();
    settings
        .controls
        .bindings
        .set(Action::BuildRefund, 1, Some(chord("F3")), false)
        .unwrap();
    settings
        .controls
        .bindings
        .set(Action::ChatOpen, 0, Some(chord("F4")), false)
        .unwrap();
    assert_eq!(parsed(&to_toml(&settings)), settings);
}

#[test]
fn garbage_never_panics() {
    let long_key = format!("a = {}\n", "9".repeat(5000));
    let deep = "[a".repeat(200);
    let nasty: Vec<&str> = vec![
        "",
        "\u{0}",
        "\u{feff}version = 1",
        "version = 1\r\n[display]\r\nvsync = false\r\n",
        "[display]\nwindow_width = 1e400\n",
        "[display]\nwindow_width = nan\nframe_cap = inf\n",
        "[controls.bindings]\n\"\" = [\"\", \"\"]\n",
        "[controls.bindings]\n\"build.undo\" = [\"Ctrl+\\u0000\", \"\\ud7ff\"]\n",
        "[controls]\nbindings = [[1]]\n",
        "[display]\nmonitor = \"\\u00e9\\u4e2d\"\n",
        "display = { mode = 1 }\n[display.x]\n",
        &long_key,
        &deep,
        "a = [[[[[[[[[[[[[[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]",
        "[network]\ndisplay_name = \"\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\u{1f600}\"\n",
    ];
    for text in nasty {
        let _ = parse(text);
    }
}

fn busy_settings() -> Settings {
    let mut settings = Settings::default();
    settings.display.mode = DisplayMode::Borderless;
    settings.display.window_width = 1600;
    settings.display.window_height = 900;
    settings.display.monitor = "Monitor \"A\" \u{e9}\u{4e2d}".to_string();
    settings.display.exclusive_width = 1920;
    settings.display.exclusive_height = 1080;
    settings.display.exclusive_refresh_mhz = 59_940;
    settings.display.vsync = false;
    settings.display.frame_cap = 240;
    settings.display.interface_scale = 135;
    settings.controls.pan_speed = 40;
    settings.controls.zoom_speed = 250;
    settings.controls.rotation_speed = 45;
    settings.controls.edge_scrolling = true;
    settings.controls.camera_easing_ms = 0;
    settings.interface.reduced_motion = true;
    settings.interface.team_patterns = TeamPatterns::Bold;
    settings.interface.health_bars = HealthBars::Always;
    settings.interface.damage_numbers = true;
    settings.interface.pack_names = false;
    settings.interface.timer_alert = false;
    settings.interface.tutorial_seen = true;
    settings.network.display_name = "Player 1 \u{e9}".to_string();
    settings.network.relay = "https://relay.example/a?b=\"c\"".to_string();
    settings.network.share_matches = true;
    settings.network.share_asked = true;
    settings.logging.event_level = EventLevel::Detail;
    settings.logging.diag_level = DiagLevel::Error;
    settings.logging.log_dir = "C:\\logs\\mech".to_string();
    settings.logging.network_diagnostics = true;
    let bindings = &mut settings.controls.bindings;
    bindings
        .set(Action::BuildRotate, 0, Some(chord("KeyF")), false)
        .unwrap();
    bindings
        .set(Action::BuildUndo, 1, Some(chord("Ctrl+Alt+KeyU")), false)
        .unwrap();
    bindings.set(Action::CameraPanUp, 0, None, false).unwrap();
    bindings.set(Action::DebugPanel, 0, None, false).unwrap();
    bindings
        .set(Action::DebugPanel, 1, Some(chord("F9")), false)
        .unwrap();
    settings
}

#[test]
fn settings_round_trip_through_the_file() {
    let settings = busy_settings();
    let text = to_toml(&settings);
    assert_eq!(parse(&text), Ok(settings.clone()), "{text}");
    assert_eq!(parse(&to_toml(&parse(&text).unwrap())), Ok(settings));
}

/// Every key away from its default, changed bindings and all six lobby
/// tables, one of them with keys missing: the whole file, byte for byte.
#[test]
fn the_whole_file_of_busy_settings_byte_for_byte() {
    let mut settings = busy_settings();
    settings.controls.arrows_move_packs = true;
    let full = |walls: u32| LobbyTable {
        walls: Some(walls),
        draft_ban: Some(true),
        build_timer_s: Some(0),
        last_player_timer: Some(true),
        starting_lp: Some(10_000),
        points_to_win: Some(5000),
        bans_per_player: Some(3),
        gold_per_round: Some(300),
        packs_per_round: Some(5),
        longest_battle_s: Some(360),
        starting_gold: Some(200),
        cards: Some(false),
    };
    settings.lobby.ai_level = AiLevel::Hard;
    settings.lobby.online = [Some(full(6)), Some(LobbyTable::default()), Some(full(8))];
    settings.lobby.against_ai = [
        Some(LobbyTable {
            draft_ban: Some(false),
            starting_lp: Some(1),
            ..LobbyTable::default()
        }),
        Some(full(7)),
        Some(full(0)),
    ];
    let text = to_toml(&settings);
    assert_eq!(text, BUSY_FILE, "{text}");
    assert_eq!(parse(&text), Ok(settings));
}

const BUSY_FILE: &str = r#"version = 2

[display]
mode = "borderless"          # "windowed", "borderless", "exclusive"
window_width = 1600
window_height = 900
monitor = 'Monitor "A" é中'   # the monitor's name as the system reports it; "" is the primary one
exclusive_width = 1920       # 0 in all three: the monitor's current mode
exclusive_height = 1080
exclusive_refresh_mhz = 59940
vsync = false
frame_cap = 240              # 0 is off; otherwise 30 to 360 (1 to 29 are read as 30)
interface_scale = 135        # per cent, 75 to 150

[controls]
pan_speed = 40               # per cent, 25 to 300
zoom_speed = 250             # per cent, 25 to 300
rotation_speed = 45          # degrees per second, 30 to 180
edge_scrolling = true
camera_easing_ms = 0         # 0 to 300
arrows_move_packs = true     # accessibility: the arrow keys move the selected packs on the Build screen

[controls.bindings]          # one entry per action that differs from its default
# "build.rotate" = ["KeyR", ""]
"camera.pan_up" = ["", "ArrowUp"]
"build.rotate" = ["KeyF", ""]
"build.undo" = ["Ctrl+KeyZ", "Ctrl+Alt+KeyU"]
"debug.panel" = ["", "F9"]

[interface]
reduced_motion = true
team_patterns = "bold"       # "normal", "bold"
health_bars = "always"       # "always", "damaged", "never"
damage_numbers = true
pack_names = false           # the Build screen writes each pack's name above it
timer_alert = false          # the large countdown for a timer's last 15 seconds
tutorial_seen = true         # the main menu no longer offers the tutorial

[network]
display_name = "Player 1 é"  # the first start fills in "Player" and four digits
relay = 'https://relay.example/a?b="c"' # "" is the library's public relays; otherwise a relay URL
share_matches = true         # send each finished match, without names, to the game's developers
share_asked = true           # the Game over screen no longer asks about share_matches

[logging]
event_level = "detail"       # "normal", "detail"
diag_level = "error"         # "error", "warn", "info", "debug"
log_dir = 'C:\logs\mech'     # "" is the default folder
network_diagnostics = true

[lobby]
ai_level = "hard"            # "easy", "medium", "hard": the level a new AI seat starts at

[lobby.online_duel]
walls = 6                    # the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows
draft_ban = true
build_timer_s = 0            # 30, 60, 90, 120, 180, or 0 for No limit
last_player_timer = true
starting_lp = 10000          # 1 to 10,000
points_to_win = 5000         # 2000, 3000, 5000
bans_per_player = 3          # 1 to 3
gold_per_round = 300         # 150, 200, 300
packs_per_round = 5          # 2 to 5
longest_battle_s = 360       # 180, 240, 360
starting_gold = 200          # 0, 100, 200
cards = false                # reinforcement cards (R20.1)

[lobby.online_ffa]

[lobby.online_rr]
walls = 8                    # the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows
draft_ban = true
build_timer_s = 0            # 30, 60, 90, 120, 180, or 0 for No limit
last_player_timer = true
starting_lp = 10000          # 1 to 10,000
points_to_win = 5000         # 2000, 3000, 5000
bans_per_player = 3          # 1 to 3
gold_per_round = 300         # 150, 200, 300
packs_per_round = 5          # 2 to 5
longest_battle_s = 360       # 180, 240, 360
starting_gold = 200          # 0, 100, 200
cards = false                # reinforcement cards (R20.1)

[lobby.ai_duel]
draft_ban = false
starting_lp = 1              # 1 to 10,000

[lobby.ai_ffa]
walls = 7                    # the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows
draft_ban = true
build_timer_s = 0            # 30, 60, 90, 120, 180, or 0 for No limit
last_player_timer = true
starting_lp = 10000          # 1 to 10,000
points_to_win = 5000         # 2000, 3000, 5000
bans_per_player = 3          # 1 to 3
gold_per_round = 300         # 150, 200, 300
packs_per_round = 5          # 2 to 5
longest_battle_s = 360       # 180, 240, 360
starting_gold = 200          # 0, 100, 200
cards = false                # reinforcement cards (R20.1)

[lobby.ai_rr]
walls = 0                    # the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows
draft_ban = true
build_timer_s = 0            # 30, 60, 90, 120, 180, or 0 for No limit
last_player_timer = true
starting_lp = 10000          # 1 to 10,000
points_to_win = 5000         # 2000, 3000, 5000
bans_per_player = 3          # 1 to 3
gold_per_round = 300         # 150, 200, 300
packs_per_round = 5          # 2 to 5
longest_battle_s = 360       # 180, 240, 360
starting_gold = 200          # 0, 100, 200
cards = false                # reinforcement cards (R20.1)
"#;

#[test]
fn the_file_lists_changed_bindings_only_in_table_order() {
    let text = to_toml(&busy_settings());
    let after_comments = text
        .split("# \"build.rotate\" = [\"KeyR\", \"\"]\n")
        .nth(1)
        .expect("bindings comment");
    let entries: Vec<&str> = after_comments
        .lines()
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        entries,
        [
            "\"camera.pan_up\" = [\"\", \"ArrowUp\"]",
            "\"build.rotate\" = [\"KeyF\", \"\"]",
            "\"build.undo\" = [\"Ctrl+KeyZ\", \"Ctrl+Alt+KeyU\"]",
            "\"debug.panel\" = [\"\", \"F9\"]",
        ]
    );
}

#[test]
fn a_changed_value_keeps_its_line_and_comment() {
    let mut settings = Settings::default();
    settings.display.mode = DisplayMode::Exclusive;
    settings.display.frame_cap = 144;
    let text = to_toml(&settings);
    let expected_lines = [
        format!(
            "{:<29}# \"windowed\", \"borderless\", \"exclusive\"",
            "mode = \"exclusive\""
        ),
        format!(
            "{:<29}# 0 is off; otherwise 30 to 360 (1 to 29 are read as 30)",
            "frame_cap = 144"
        ),
    ];
    for line in expected_lines {
        assert!(
            text.lines().any(|found| found == line.as_str()),
            "{line}\n{text}"
        );
    }
    assert_eq!(
        text.lines().count(),
        to_toml(&Settings::default()).lines().count()
    );
}

#[test]
fn strings_are_escaped() {
    let mut settings = Settings::default();
    settings.logging.log_dir = "C:\\logs\\mech".to_string();
    settings.display.monitor = "a \"b\"\nc".to_string();
    let text = to_toml(&settings);
    let table: toml::Table = text.parse().expect("valid TOML");
    assert_eq!(table["logging"]["log_dir"].as_str(), Some("C:\\logs\\mech"));
    assert_eq!(table["display"]["monitor"].as_str(), Some("a \"b\"\nc"));
}

#[test]
fn the_default_path_is_a_settings_file_in_a_mech_game_folder() {
    if let Some(path) = default_path() {
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("settings.toml")
        );
        // The application's folder is the file's own folder on Linux and
        // the one above it on Windows (`mech-game\config`).
        let in_application_folder =
            path.ancestors().skip(1).take(2).any(|folder| {
                folder.file_name().and_then(|name| name.to_str()) == Some("mech-game")
            });
        assert!(in_application_folder);
    }
}

#[test]
fn a_missing_file_is_a_first_start() {
    let folder = TempFolder::new("missing");
    let loaded = load(&folder.file());
    assert_eq!(loaded.settings, Settings::default());
    assert!(loaded.first_start);
    assert_eq!(loaded.reset, None);
    assert!(!loaded.display_name_replaced);
    assert!(!folder.bad_file().exists());
}

#[test]
fn a_good_file_is_loaded() {
    let folder = TempFolder::new("good");
    fs::write(folder.file(), "[display]\nvsync = false\nframe_cap = 5\n").unwrap();
    let loaded = load(&folder.file());
    let mut expected = Settings::default();
    expected.display.vsync = false;
    expected.display.frame_cap = 30;
    assert_eq!(loaded.settings, expected);
    assert!(!loaded.first_start);
    assert_eq!(loaded.reset, None);
    assert!(folder.file().exists());
    assert!(!folder.bad_file().exists());
}

/// Section 12.11 (Q74): loading tells `game` that a too-long display name
/// was replaced, so that it fills in a fresh default as on a first start.
/// The file is usable: it is not set aside and nothing else is reset.
#[test]
fn a_too_long_display_name_in_the_file_is_reported_as_replaced() {
    let folder = TempFolder::new("long-name");
    let text = format!(
        "[display]\nvsync = false\n[network]\ndisplay_name = \"{}\"\nrelay = \"https://relay.example/\"\n",
        "\u{e9}".repeat(25)
    );
    fs::write(folder.file(), &text).unwrap();
    let loaded = load(&folder.file());
    let mut expected = Settings::default();
    expected.display.vsync = false;
    expected.network.relay = "https://relay.example/".to_string();
    assert_eq!(loaded.settings, expected);
    assert!(loaded.display_name_replaced);
    assert!(!loaded.first_start);
    assert_eq!(loaded.reset, None);
    assert_eq!(fs::read_to_string(folder.file()).unwrap(), text);
    assert!(!folder.bad_file().exists());
}

/// A name within the limit, an empty one, a missing one and one of the wrong
/// type are not "replaced": only a too-long name is.
#[test]
fn any_other_display_name_in_the_file_is_not_reported_as_replaced() {
    let folder = TempFolder::new("other-names");
    let exactly = "\u{e9}".repeat(24);
    let cases = [
        (
            format!("[network]\ndisplay_name = \"{exactly}\"\n"),
            exactly,
        ),
        (
            "[network]\ndisplay_name = \"\"\n".to_string(),
            String::new(),
        ),
        ("[network]\nrelay = \"\"\n".to_string(), String::new()),
        ("[network]\ndisplay_name = 12\n".to_string(), String::new()),
        ("network = 3\n".to_string(), String::new()),
    ];
    for (text, name) in cases {
        fs::write(folder.file(), &text).unwrap();
        let loaded = load(&folder.file());
        assert_eq!(loaded.settings.network.display_name, name, "{text}");
        assert!(!loaded.display_name_replaced, "{text}");
        assert!(!loaded.first_start);
        assert_eq!(loaded.reset, None);
    }
}

#[test]
fn a_file_that_is_not_toml_is_set_aside() {
    let folder = TempFolder::new("not-toml");
    fs::write(folder.file(), "this is [not toml").unwrap();
    let loaded = load(&folder.file());
    assert_eq!(loaded.settings, Settings::default());
    assert!(!loaded.first_start);
    assert_eq!(loaded.reset, Some(ResetReason::Unreadable));
    assert!(!loaded.display_name_replaced);
    assert!(!folder.file().exists());
    assert_eq!(
        fs::read_to_string(folder.bad_file()).unwrap(),
        "this is [not toml"
    );
}

#[test]
fn an_older_bad_file_is_replaced() {
    let folder = TempFolder::new("older-bad");
    fs::write(folder.bad_file(), "old").unwrap();
    fs::write(folder.file(), "new = [").unwrap();
    let loaded = load(&folder.file());
    assert_eq!(loaded.reset, Some(ResetReason::Unreadable));
    assert_eq!(fs::read_to_string(folder.bad_file()).unwrap(), "new = [");
    assert!(!folder.file().exists());
}

#[test]
fn a_newer_version_is_set_aside() {
    let folder = TempFolder::new("newer");
    fs::write(folder.file(), "version = 3\n[display]\nvsync = false\n").unwrap();
    let loaded = load(&folder.file());
    assert_eq!(loaded.settings, Settings::default());
    assert!(!loaded.first_start);
    assert_eq!(loaded.reset, Some(ResetReason::NewerVersion));
    assert!(!folder.file().exists());
    assert!(folder.bad_file().exists());
}

#[test]
fn bytes_that_are_not_utf8_are_set_aside() {
    let folder = TempFolder::new("not-utf8");
    fs::write(folder.file(), [0x76, 0xff, 0xfe, 0x00, 0x80]).unwrap();
    let loaded = load(&folder.file());
    assert_eq!(loaded.settings, Settings::default());
    assert!(!loaded.first_start);
    assert_eq!(loaded.reset, Some(ResetReason::Unreadable));
    assert_eq!(
        fs::read(folder.bad_file()).unwrap(),
        [0x76, 0xff, 0xfe, 0x00, 0x80]
    );
}

#[test]
fn saving_creates_the_folder_and_loading_reads_the_same_settings() {
    let folder = TempFolder::new("save");
    let path = folder.0.join("nested").join("deeper").join(FILE_NAME);
    let settings = busy_settings();
    save(&settings, &path).expect("save");
    assert!(path.exists());
    assert!(!path.with_file_name("settings.toml.tmp").exists());
    let loaded = load(&path);
    assert_eq!(loaded.settings, settings);
    assert!(!loaded.first_start);
    assert_eq!(loaded.reset, None);
    save(&Settings::default(), &path).expect("save again");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        to_toml(&Settings::default())
    );
}

/// Section 13.1 (Q391): a save whose replacing fails removes its temporary
/// file. Here the settings file's place is taken by a folder that is not
/// empty, which no file can replace.
#[test]
fn section_13_1_a_save_that_cannot_replace_the_file_leaves_no_temporary_file() {
    let folder = TempFolder::new("save-no-rename");
    let path = folder.file();
    fs::create_dir_all(path.join("in-the-way")).unwrap();
    assert!(save(&busy_settings(), &path).is_err());
    assert!(!path.with_file_name("settings.toml.tmp").exists());
    assert!(path.join("in-the-way").is_dir());
}

/// Section 13.1 (Q391): a save whose write fails after the temporary file
/// was made removes it, and the settings file stays as it was. The
/// temporary name is made a link to the device that is always full, so the
/// file opens and the write fails; the link itself is what must be gone.
#[cfg(target_os = "linux")]
#[test]
fn section_13_1_a_save_whose_write_fails_leaves_no_temporary_file() {
    let folder = TempFolder::new("save-no-write");
    let path = folder.file();
    save(&Settings::default(), &path).expect("a first save");
    let temporary = path.with_file_name("settings.toml.tmp");
    std::os::unix::fs::symlink("/dev/full", &temporary).unwrap();
    assert!(save(&busy_settings(), &path).is_err());
    assert!(fs::symlink_metadata(&temporary).is_err());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        to_toml(&Settings::default())
    );
}

/// The settings as plain data, for the feedback file (section 13.10): the
/// groups and keys of the file in its order, with its values; the bindings
/// a table under `controls`, one entry per action that differs from its
/// default; no `version`.
#[test]
fn the_groups_of_the_file_as_plain_data() {
    use settings::FileValue::{Bool, Integer, Slots, Table, Text};
    let mut settings = Settings::default();
    settings.network.display_name = "NAME".to_string();
    settings.display.vsync = false;
    settings.interface.health_bars = HealthBars::Always;
    settings
        .controls
        .bindings
        .set(Action::BuildRotate, 0, Some(chord("KeyY")), false)
        .expect("a free key");
    let groups = settings::file::to_groups(&settings);
    let group_names: Vec<&str> = groups.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        group_names,
        ["display", "controls", "interface", "network", "logging"]
    );
    let keys = |group: usize| -> Vec<&str> {
        groups[group]
            .1
            .iter()
            .map(|(key, _)| key.as_str())
            .collect()
    };
    assert_eq!(
        keys(0),
        [
            "mode",
            "window_width",
            "window_height",
            "monitor",
            "exclusive_width",
            "exclusive_height",
            "exclusive_refresh_mhz",
            "vsync",
            "frame_cap",
            "interface_scale"
        ]
    );
    assert_eq!(
        keys(1),
        [
            "pan_speed",
            "zoom_speed",
            "rotation_speed",
            "edge_scrolling",
            "camera_easing_ms",
            "arrows_move_packs",
            "bindings"
        ]
    );
    assert_eq!(
        keys(2),
        [
            "reduced_motion",
            "team_patterns",
            "health_bars",
            "damage_numbers",
            "pack_names",
            "timer_alert",
            "tutorial_seen"
        ]
    );
    assert_eq!(
        keys(3),
        ["display_name", "relay", "share_matches", "share_asked"]
    );
    assert_eq!(
        keys(4),
        [
            "event_level",
            "diag_level",
            "log_dir",
            "network_diagnostics"
        ]
    );
    assert_eq!(groups[0].1[0].1, Text("windowed".to_string()));
    assert_eq!(groups[0].1[1].1, Integer(1280));
    assert_eq!(groups[0].1[7].1, Bool(false));
    assert_eq!(groups[2].1[2].1, Text("always".to_string()));
    assert_eq!(groups[3].1[0].1, Text("NAME".to_string()));
    assert_eq!(groups[4].1[1].1, Text("warn".to_string()));
    assert_eq!(
        groups[1].1[6].1,
        Table(vec![(
            "build.rotate".to_string(),
            Slots(["KeyY".to_string(), String::new()])
        )])
    );
}

/// Section 12.11 (A142): the block of a `[lobby]` table in the spec.
const LOBBY_BLOCK: &str = r#"[lobby.online_duel]
walls = 0                    # the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows
draft_ban = false
build_timer_s = 60           # 30, 60, 90, 120, 180, or 0 for No limit
last_player_timer = false
starting_lp = 3000           # 1 to 10,000
points_to_win = 3000         # 2000, 3000, 5000
bans_per_player = 2          # 1 to 3
gold_per_round = 200         # 150, 200, 300
packs_per_round = 3          # 2 to 5
longest_battle_s = 180       # 180, 240, 360
starting_gold = 100          # 0, 100, 200
cards = true                 # reinforcement cards (R20.1)
"#;

#[test]
fn section_12_11_a_lobby_table_is_written_as_the_spec_shows_it() {
    let mut settings = Settings::default();
    settings.lobby.online[LobbyMode::Duel as usize] = Some(LobbyTable {
        walls: Some(0),
        draft_ban: Some(false),
        build_timer_s: Some(60),
        last_player_timer: Some(false),
        starting_lp: Some(3000),
        points_to_win: Some(3000),
        bans_per_player: Some(2),
        gold_per_round: Some(200),
        packs_per_round: Some(3),
        longest_battle_s: Some(180),
        starting_gold: Some(100),
        cards: Some(true),
    });
    let text = to_toml(&settings);
    assert!(text.ends_with(&format!("\n{LOBBY_BLOCK}")), "{text}");
    assert_eq!(parsed(&text), settings);
    // A first start writes no lobby table, only `[lobby]` itself.
    assert!(!to_toml(&Settings::default()).contains("[lobby."));
}

/// Section 12.11 (R19.2): `ai_level` under `[lobby]` holds "easy", "medium"
/// or "hard" and starts at "medium"; any other value, the reserved level's
/// number and the random builder's name included, leaves it there. The
/// tables under `[lobby]` are read beside it.
#[test]
fn r19_2_ai_level_is_read_and_written_under_lobby() {
    assert_eq!(Settings::default().lobby.ai_level, AiLevel::Medium);
    for (name, level) in [
        ("easy", AiLevel::Easy),
        ("medium", AiLevel::Medium),
        ("hard", AiLevel::Hard),
    ] {
        let text = format!("[lobby]\nai_level = \"{name}\"\n\n[lobby.ai_duel]\nwalls = 6\n");
        let settings = parsed(&text);
        assert_eq!(settings.lobby.ai_level, level, "{name}");
        assert!(settings.lobby.against_ai[LobbyMode::Duel as usize].is_some());
        let written = to_toml(&settings);
        assert!(
            written.contains(&format!("\n[lobby]\nai_level = \"{name}\"")),
            "{written}"
        );
        assert_eq!(parsed(&written), settings);
    }
    for bad in ["\"random\"", "\"Hard\"", "\"\"", "3", "4", "true"] {
        let settings = parsed(&format!("[lobby]\nai_level = {bad}\n"));
        assert_eq!(settings.lobby.ai_level, AiLevel::Medium, "{bad}");
    }
}

/// Section 12.11: a file of version 1, which has no `ai_level`, is read as
/// before, and what is written from it is version 2 with the key.
#[test]
fn r19_3_a_version_1_file_is_read_and_written_as_version_2() {
    let old = parsed(
        "version = 1\n[display]\nvsync = false\n\n[lobby.online_duel]\nwalls = 6\n\
         ai_builder = \"counter\"\n",
    );
    assert!(!old.display.vsync);
    assert_eq!(old.lobby.ai_level, AiLevel::Medium);
    assert_eq!(
        old.lobby.online[LobbyMode::Duel as usize]
            .as_ref()
            .and_then(|table| table.walls),
        Some(6)
    );
    let written = to_toml(&old);
    assert!(written.starts_with("version = 2\n"), "{written}");
    assert!(written.contains("ai_level = \"medium\""), "{written}");
}

#[test]
fn section_12_11_lobby_tables_are_read_per_kind_and_mode_with_wrong_keys_left_out() {
    let settings = parsed(
        "[lobby.ai_ffa]\nbuild_timer_s = 0\nstarting_lp = -4\nai_builder = \"counter\"\n\
         points_to_win = \"many\"\n\n[lobby.online_rr]\nlast_player_timer = true\n\
         ai_builder = \"clever\"\n\n[lobby.nowhere]\nwalls = 1\n",
    );
    let ffa = settings.lobby.against_ai[LobbyMode::Ffa as usize]
        .clone()
        .expect("the ai_ffa table");
    assert_eq!(
        ffa,
        LobbyTable {
            build_timer_s: Some(0),
            starting_lp: Some(0),
            ..LobbyTable::default()
        }
    );
    let rr = settings.lobby.online[LobbyMode::Rr as usize]
        .clone()
        .expect("the online_rr table");
    // `ai_builder` went with the setting (R19.2): it is an unknown key now,
    // whatever it holds, and is not written again.
    assert_eq!(
        rr,
        LobbyTable {
            last_player_timer: Some(true),
            ..LobbyTable::default()
        }
    );
    assert!(!to_toml(&settings).contains("ai_builder"));
    let present = |tables: &[Option<LobbyTable>; 3]| tables.iter().filter(|t| t.is_some()).count();
    assert_eq!(present(&settings.lobby.online), 1);
    assert_eq!(present(&settings.lobby.against_ai), 1);
}

/// Section 12.11 (A169): the choice the Settings screen names Impaired is
/// the value `damaged` in the file, as it was when the choice read "When
/// damaged", so a file an older build wrote reads as before, the file is
/// written as before and its version did not rise for it.
#[test]
fn a169_the_file_keeps_damaged_for_impaired() {
    let old = parsed("version = 1\n[interface]\nhealth_bars = \"damaged\"\n");
    assert_eq!(old.interface.health_bars, HealthBars::Impaired);
    let mut settings = Settings::default();
    settings.interface.health_bars = HealthBars::Impaired;
    assert!(to_toml(&settings).contains("health_bars = \"damaged\""));
    assert_eq!(parse(&to_toml(&settings)), Ok(settings));
}
