//! The settings and their ranges of SPECS.md section 12.11.

use settings::values::{FILE_VERSION, range};
use settings::{
    Bindings, DiagLevel, DisplayMode, EventLevel, HealthBars, NumberSetting, Settings,
    TeamPatterns, ValueRange,
};

fn expected(min: u32, max: u32, default: u32) -> ValueRange {
    ValueRange { min, max, default }
}

/// Section 12.11's rows: the lowest value, the highest and the default. A
/// row has no step (Q396).
#[test]
fn every_range_matches_the_table() {
    assert_eq!(range(NumberSetting::FrameCap), expected(30, 360, 0));
    assert_eq!(range(NumberSetting::InterfaceScale), expected(75, 150, 100));
    assert_eq!(range(NumberSetting::PanSpeed), expected(25, 300, 100));
    assert_eq!(range(NumberSetting::ZoomSpeed), expected(25, 300, 100));
    assert_eq!(range(NumberSetting::RotationSpeed), expected(30, 180, 90));
    assert_eq!(range(NumberSetting::CameraEasingMs), expected(0, 300, 100));
}

#[test]
fn the_file_version_is_two() {
    // R19.3: raised with the key `ai_level`.
    assert_eq!(FILE_VERSION, 2);
}

#[test]
fn the_defaults_are_those_of_the_spec() {
    let settings = Settings::default();
    let display = &settings.display;
    assert_eq!(display.mode, DisplayMode::Windowed);
    assert_eq!((display.window_width, display.window_height), (1280, 720));
    assert_eq!(display.monitor, "");
    assert_eq!(display.exclusive_width, 0);
    assert_eq!(display.exclusive_height, 0);
    assert_eq!(display.exclusive_refresh_mhz, 0);
    assert!(display.vsync);
    assert_eq!(display.frame_cap, 0);
    assert_eq!(display.interface_scale, 100);
    let controls = &settings.controls;
    assert_eq!(controls.pan_speed, 100);
    assert_eq!(controls.zoom_speed, 100);
    assert_eq!(controls.rotation_speed, 90);
    assert!(!controls.edge_scrolling);
    assert_eq!(controls.camera_easing_ms, 100);
    assert!(!controls.arrows_move_packs);
    assert_eq!(controls.bindings, Bindings::defaults());
    let interface = &settings.interface;
    assert!(!interface.reduced_motion);
    assert_eq!(interface.team_patterns, TeamPatterns::Normal);
    assert_eq!(interface.health_bars, HealthBars::Impaired);
    assert!(!interface.damage_numbers);
    assert!(interface.pack_names);
    assert!(interface.timer_alert);
    assert!(!interface.tutorial_seen);
    assert_eq!(settings.network.display_name, "");
    assert_eq!(settings.network.relay, "");
    // R22.1: off until the player says yes, and not yet asked.
    assert!(!settings.network.share_matches);
    assert!(!settings.network.share_asked);
    let logging = &settings.logging;
    assert_eq!(logging.event_level, EventLevel::Normal);
    assert_eq!(logging.diag_level, DiagLevel::Warn);
    assert_eq!(logging.log_dir, "");
    assert!(!logging.network_diagnostics);
}

#[test]
fn the_defaults_are_inside_their_ranges() {
    let mut settings = Settings::default();
    let before = settings.clone();
    settings.clamp();
    assert_eq!(settings, before);
}

fn clamped_frame_cap(value: u32) -> u32 {
    let mut settings = Settings::default();
    settings.display.frame_cap = value;
    settings.clamp();
    settings.display.frame_cap
}

fn clamped_scale(value: u32) -> u32 {
    let mut settings = Settings::default();
    settings.display.interface_scale = value;
    settings.clamp();
    settings.display.interface_scale
}

#[test]
fn the_frame_cap_is_off_or_30_to_360() {
    for (given, wanted) in [
        (0, 0),
        (1, 30),
        (29, 30),
        (30, 30),
        (144, 144),
        (360, 360),
        (361, 360),
        (u32::MAX, 360),
    ] {
        assert_eq!(clamped_frame_cap(given), wanted, "{given}");
    }
}

#[test]
fn the_interface_scale_is_75_to_150_and_keeps_any_whole_per_cent() {
    for (given, wanted) in [
        (0, 75),
        (74, 75),
        (75, 75),
        (77, 77),
        (78, 78),
        (100, 100),
        (103, 103),
        (148, 148),
        (150, 150),
        (151, 150),
        (200, 150),
        (500, 150),
        (u32::MAX, 150),
    ] {
        assert_eq!(clamped_scale(given), wanted, "{given}");
    }
}

#[test]
fn the_speeds_and_the_easing_are_clamped() {
    let mut settings = Settings::default();
    settings.controls.pan_speed = 24;
    settings.controls.zoom_speed = 301;
    settings.controls.rotation_speed = 29;
    settings.controls.camera_easing_ms = 301;
    settings.clamp();
    assert_eq!(settings.controls.pan_speed, 25);
    assert_eq!(settings.controls.zoom_speed, 300);
    assert_eq!(settings.controls.rotation_speed, 30);
    assert_eq!(settings.controls.camera_easing_ms, 300);

    settings.controls.pan_speed = 0;
    settings.controls.zoom_speed = 25;
    settings.controls.rotation_speed = 181;
    settings.controls.camera_easing_ms = 0;
    settings.clamp();
    assert_eq!(settings.controls.pan_speed, 25);
    assert_eq!(settings.controls.zoom_speed, 25);
    assert_eq!(settings.controls.rotation_speed, 180);
    assert_eq!(settings.controls.camera_easing_ms, 0);
}

/// Section 12.11 (Q74): a display name of more than 24 characters is
/// replaced by the default, never cut. Characters are counted, not bytes.
#[test]
fn a_display_name_over_24_characters_is_replaced_by_the_default_not_cut() {
    let default_name = Settings::default().network.display_name;
    let mut settings = Settings::default();
    settings.network.display_name = "a".repeat(30);
    settings.clamp();
    assert_eq!(settings.network.display_name, default_name);

    settings.network.display_name = "a".repeat(25);
    settings.clamp();
    assert_eq!(settings.network.display_name, default_name);

    settings.network.display_name = format!("{}\u{4e2d}", "\u{e9}".repeat(24));
    settings.clamp();
    assert_eq!(settings.network.display_name, default_name);

    // Exactly 24 characters stay as they are, however many bytes they take.
    let exactly = "\u{e9}\u{4e2d}".repeat(12);
    assert_eq!(exactly.chars().count(), 24);
    assert_eq!(exactly.len(), 60);
    settings.network.display_name = exactly.clone();
    settings.clamp();
    assert_eq!(settings.network.display_name, exactly);

    settings.network.display_name = "b".repeat(24);
    settings.clamp();
    assert_eq!(settings.network.display_name, "b".repeat(24));
}

#[test]
fn clamping_changes_nothing_else() {
    let mut settings = Settings::default();
    settings.display.window_width = 99_999;
    settings.display.monitor = "Monitor 1".to_string();
    settings.network.relay = "https://relay.example".to_string();
    settings.logging.log_dir = "x".repeat(500);
    let before = settings.clone();
    settings.clamp();
    assert_eq!(settings, before);
}
