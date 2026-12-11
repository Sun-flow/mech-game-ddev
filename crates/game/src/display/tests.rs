//! SPECS.md section 10.9: display modes (ST2), the keep-or-revert countdown,
//! and what Apply writes when.

use settings::{DisplayMode, DisplaySettings, Settings};
use ui::frame::VideoMode;

use super::{
    CONFIRMATION_MS, Confirmation, DisplayChoice, DisplayPlan, MonitorInfo, apply_staged,
    file_settings, resolve, toggled_mode, ui_monitors,
};

const FULL_HD_60: VideoMode = VideoMode {
    width: 1920,
    height: 1080,
    refresh_mhz: 60_000,
};
const FULL_HD_144: VideoMode = VideoMode {
    width: 1920,
    height: 1080,
    refresh_mhz: 144_000,
};
const HD_60: VideoMode = VideoMode {
    width: 1280,
    height: 720,
    refresh_mhz: 60_000,
};
const QHD_60: VideoMode = VideoMode {
    width: 2560,
    height: 1440,
    refresh_mhz: 59_951,
};

fn monitor(name: &str, primary: bool, current: VideoMode, modes: &[VideoMode]) -> MonitorInfo {
    MonitorInfo {
        name: name.to_string(),
        primary,
        width: current.width,
        height: current.height,
        refresh_mhz: Some(current.refresh_mhz),
        modes: modes.to_vec(),
    }
}

/// Two monitors; the system names the second as the primary one.
fn two_monitors() -> Vec<MonitorInfo> {
    vec![
        monitor("Left", false, QHD_60, &[QHD_60, FULL_HD_60]),
        monitor(
            "Right",
            true,
            FULL_HD_144,
            &[FULL_HD_144, FULL_HD_60, HD_60],
        ),
    ]
}

fn display(mode: DisplayMode, monitor: &str) -> DisplaySettings {
    DisplaySettings {
        mode,
        monitor: monitor.to_string(),
        ..Settings::default().display
    }
}

fn exclusive(monitor: &str, mode: VideoMode) -> DisplaySettings {
    DisplaySettings {
        exclusive_width: mode.width,
        exclusive_height: mode.height,
        exclusive_refresh_mhz: mode.refresh_mhz,
        ..display(DisplayMode::Exclusive, monitor)
    }
}

// ---------------------------------------------------------------------------
// Which monitor.
// ---------------------------------------------------------------------------

#[test]
fn an_empty_monitor_name_is_the_primary_monitor() {
    let plan = resolve(&display(DisplayMode::Borderless, ""), &two_monitors(), true);
    assert_eq!(plan.monitor, Some(1));
}

#[test]
fn a_named_monitor_is_used() {
    let plan = resolve(
        &display(DisplayMode::Borderless, "Left"),
        &two_monitors(),
        true,
    );
    assert_eq!(plan.monitor, Some(0));
}

#[test]
fn a_saved_monitor_that_is_gone_falls_back_to_the_primary_one() {
    let plan = resolve(
        &display(DisplayMode::Borderless, "Projector"),
        &two_monitors(),
        true,
    );
    assert_eq!(plan.monitor, Some(1));
}

#[test]
fn with_no_primary_named_the_first_listed_monitor_is_used() {
    let mut monitors = two_monitors();
    for monitor in &mut monitors {
        monitor.primary = false;
    }
    for name in ["", "Projector"] {
        let plan = resolve(&display(DisplayMode::Borderless, name), &monitors, true);
        assert_eq!(plan.monitor, Some(0), "{name:?}");
    }
}

#[test]
fn with_no_monitor_listed_none_is_chosen() {
    let plan = resolve(&display(DisplayMode::Borderless, ""), &[], true);
    assert_eq!(plan.monitor, None);
    assert_eq!(plan.mode, DisplayMode::Borderless);
}

// ---------------------------------------------------------------------------
// Which mode.
// ---------------------------------------------------------------------------

#[test]
fn windowed_keeps_the_remembered_window_size() {
    let settings = DisplaySettings {
        window_width: 1600,
        window_height: 900,
        ..display(DisplayMode::Windowed, "")
    };
    let plan = resolve(&settings, &two_monitors(), true);
    assert_eq!(
        plan,
        DisplayPlan {
            mode: DisplayMode::Windowed,
            monitor: Some(1),
            video_mode: None,
            window: (1600, 900),
        }
    );
    assert_eq!(plan.size(&two_monitors()), (1600, 900));
}

#[test]
fn a_remembered_window_is_never_smaller_than_1280_by_720() {
    let settings = DisplaySettings {
        window_width: 640,
        window_height: 2000,
        ..display(DisplayMode::Windowed, "")
    };
    assert_eq!(
        resolve(&settings, &two_monitors(), true).window,
        (1280, 2000)
    );
    let settings = DisplaySettings {
        window_width: 3000,
        window_height: 100,
        ..display(DisplayMode::Windowed, "")
    };
    assert_eq!(
        resolve(&settings, &two_monitors(), true).window,
        (3000, 720)
    );
}

#[test]
fn borderless_covers_the_chosen_monitor() {
    let plan = resolve(
        &display(DisplayMode::Borderless, "Left"),
        &two_monitors(),
        true,
    );
    assert_eq!(plan.mode, DisplayMode::Borderless);
    assert_eq!(plan.video_mode, None);
    assert_eq!(plan.size(&two_monitors()), (2560, 1440));
}

#[test]
fn exclusive_switches_the_monitor_to_the_chosen_mode() {
    let plan = resolve(&exclusive("Right", HD_60), &two_monitors(), true);
    assert_eq!(plan.mode, DisplayMode::Exclusive);
    assert_eq!(plan.monitor, Some(1));
    assert_eq!(plan.video_mode, Some(HD_60));
    assert_eq!(plan.size(&two_monitors()), (1280, 720));
}

#[test]
fn exclusive_with_zeros_is_the_monitors_current_mode() {
    // Section 12.11: "0 in all three: the monitor's current mode".
    let plan = resolve(
        &display(DisplayMode::Exclusive, "Right"),
        &two_monitors(),
        true,
    );
    assert_eq!(plan.video_mode, Some(FULL_HD_144));
    let plan = resolve(
        &display(DisplayMode::Exclusive, "Left"),
        &two_monitors(),
        true,
    );
    assert_eq!(plan.video_mode, Some(QHD_60));
}

#[test]
fn exclusive_with_a_mode_the_monitor_does_not_report_is_its_current_mode() {
    // The saved mode belongs to a monitor that is gone.
    let plan = resolve(&exclusive("Projector", QHD_60), &two_monitors(), true);
    assert_eq!(plan.monitor, Some(1));
    assert_eq!(plan.video_mode, Some(FULL_HD_144));
}

#[test]
fn the_current_mode_is_found_by_size_when_the_refresh_rate_is_not_listed() {
    let mut monitors = two_monitors();
    monitors[1].refresh_mhz = None;
    let plan = resolve(&display(DisplayMode::Exclusive, "Right"), &monitors, true);
    // The first listed mode of the monitor's current size.
    assert_eq!(plan.video_mode, Some(FULL_HD_144));
}

#[test]
fn a_saved_exclusive_mode_falls_back_to_borderless_where_there_is_none() {
    // Section 10.9: "A saved exclusive mode on a system without it falls
    // back to borderless."
    let plan = resolve(&exclusive("Right", HD_60), &two_monitors(), false);
    assert_eq!(plan.mode, DisplayMode::Borderless);
    assert_eq!(plan.monitor, Some(1));
    assert_eq!(plan.video_mode, None);
    assert_eq!(plan.size(&two_monitors()), (1920, 1080));
}

#[test]
fn exclusive_on_a_monitor_that_reports_no_modes_is_borderless() {
    let monitors = vec![monitor("Only", true, FULL_HD_60, &[])];
    let plan = resolve(&display(DisplayMode::Exclusive, ""), &monitors, true);
    assert_eq!(plan.mode, DisplayMode::Borderless);
    assert_eq!(plan.video_mode, None);
}

// ---------------------------------------------------------------------------
// `display.toggle_fullscreen`.
// ---------------------------------------------------------------------------

#[test]
fn toggle_fullscreen_switches_between_windowed_and_borderless() {
    assert_eq!(toggled_mode(DisplayMode::Windowed), DisplayMode::Borderless);
    assert_eq!(toggled_mode(DisplayMode::Borderless), DisplayMode::Windowed);
}

#[test]
fn toggle_fullscreen_leaves_exclusive_for_windowed() {
    assert_eq!(toggled_mode(DisplayMode::Exclusive), DisplayMode::Windowed);
}

// ---------------------------------------------------------------------------
// The monitors as the settings screen lists them.
// ---------------------------------------------------------------------------

#[test]
fn the_primary_monitor_is_listed_first_for_the_settings_screen() {
    // The Resolution row reads the first listed monitor's modes for
    // "Primary monitor".
    let listed = ui_monitors(&two_monitors());
    let names: Vec<&str> = listed.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Right", "Left"]);
    assert_eq!(listed[0].modes, vec![FULL_HD_144, FULL_HD_60, HD_60]);
}

// ---------------------------------------------------------------------------
// The keep-or-revert countdown.
// ---------------------------------------------------------------------------

fn choice(mode: DisplayMode) -> DisplayChoice {
    DisplayChoice::of(&display(mode, ""))
}

#[test]
fn the_countdown_lasts_10_seconds() {
    assert_eq!(CONFIRMATION_MS, 10_000);
    let confirmation = Confirmation::start(50_000, choice(DisplayMode::Windowed));
    assert!(!confirmation.expired(50_000));
    assert!(!confirmation.expired(59_999));
    assert!(confirmation.expired(60_000));
    assert!(confirmation.expired(75_000));
}

#[test]
fn the_number_counts_down_each_second() {
    // "Reverting in 10 seconds."; a part second counts as a whole one
    // (section 10.1, "Times").
    let confirmation = Confirmation::start(50_000, choice(DisplayMode::Windowed));
    assert_eq!(confirmation.seconds_left(50_000), 10);
    assert_eq!(confirmation.seconds_left(50_001), 10);
    assert_eq!(confirmation.seconds_left(50_999), 10);
    assert_eq!(confirmation.seconds_left(51_000), 9);
    assert_eq!(confirmation.seconds_left(58_999), 2);
    assert_eq!(confirmation.seconds_left(59_000), 1);
    assert_eq!(confirmation.seconds_left(59_999), 1);
    assert_eq!(confirmation.seconds_left(60_000), 0);
    assert_eq!(confirmation.seconds_left(99_000), 0);
}

#[test]
fn the_countdown_remembers_what_to_revert_to() {
    let before = choice(DisplayMode::Windowed);
    let confirmation = Confirmation::start(0, before.clone());
    assert_eq!(confirmation.previous, before);
}

// ---------------------------------------------------------------------------
// Apply: what takes effect and what is written.
// ---------------------------------------------------------------------------

/// Settings in effect that differ from the defaults where Apply must keep
/// them.
fn in_effect() -> Settings {
    let mut settings = Settings::default();
    settings.display.window_width = 1500;
    settings.display.window_height = 800;
    settings.logging.log_dir = "elsewhere".to_string();
    settings
}

#[test]
fn apply_keeps_the_window_size_and_the_log_folder_as_in_effect() {
    // Q121.
    let mut staged = Settings::default();
    staged.display.vsync = false;
    staged.controls.pan_speed = 250;
    let applied = apply_staged(&in_effect(), staged);
    assert_eq!(applied.settings.display.window_width, 1500);
    assert_eq!(applied.settings.display.window_height, 800);
    assert_eq!(applied.settings.logging.log_dir, "elsewhere");
    // Everything else is the staged value.
    assert!(!applied.settings.display.vsync);
    assert_eq!(applied.settings.controls.pan_speed, 250);
    assert!(!applied.display_changed);
}

#[test]
fn a_change_of_mode_monitor_or_resolution_is_a_display_change() {
    let changes: [fn(&mut Settings); 5] = [
        |s| s.display.mode = DisplayMode::Borderless,
        |s| s.display.monitor = "Left".to_string(),
        |s| s.display.exclusive_width = 1280,
        |s| s.display.exclusive_height = 720,
        |s| s.display.exclusive_refresh_mhz = 60_000,
    ];
    for change in changes {
        let mut staged = in_effect();
        change(&mut staged);
        assert!(apply_staged(&in_effect(), staged).display_changed);
    }
}

#[test]
fn the_other_display_settings_are_no_display_change() {
    let changes: [fn(&mut Settings); 3] = [
        |s| s.display.vsync = false,
        |s| s.display.frame_cap = 120,
        |s| s.display.interface_scale = 150,
    ];
    for change in changes {
        let mut staged = in_effect();
        change(&mut staged);
        assert!(!apply_staged(&in_effect(), staged).display_changed);
    }
}

#[test]
fn the_three_display_values_are_written_only_on_keep() {
    // "Those three values are written to the file only on Keep; the other
    // changes of the same Apply are written at once."
    let mut staged = in_effect();
    staged.display.mode = DisplayMode::Exclusive;
    staged.display.monitor = "Left".to_string();
    staged.display.exclusive_width = 1920;
    staged.display.exclusive_height = 1080;
    staged.display.exclusive_refresh_mhz = 60_000;
    staged.display.frame_cap = 144;
    staged.interface.damage_numbers = true;
    let applied = apply_staged(&in_effect(), staged.clone());
    assert!(applied.display_changed);
    let previous = DisplayChoice::of(&in_effect().display);

    // While the answer is awaited the file holds the old three values and
    // the new rest.
    let waiting = file_settings(&applied.settings, Some(&previous));
    assert_eq!(waiting.display.mode, DisplayMode::Windowed);
    assert_eq!(waiting.display.monitor, "");
    assert_eq!(waiting.display.exclusive_width, 0);
    assert_eq!(waiting.display.exclusive_height, 0);
    assert_eq!(waiting.display.exclusive_refresh_mhz, 0);
    assert_eq!(waiting.display.frame_cap, 144);
    assert!(waiting.interface.damage_numbers);

    // On Keep the file holds everything.
    let kept = file_settings(&applied.settings, None);
    assert_eq!(kept, applied.settings);
    assert_eq!(kept.display.mode, DisplayMode::Exclusive);
    assert_eq!(kept.display.monitor, "Left");
}

#[test]
fn reverting_puts_the_three_values_back_and_keeps_the_rest() {
    let mut staged = in_effect();
    staged.display.mode = DisplayMode::Borderless;
    staged.display.vsync = false;
    let mut applied = apply_staged(&in_effect(), staged).settings;
    let previous = DisplayChoice::of(&in_effect().display);
    previous.put_into(&mut applied.display);
    assert_eq!(applied.display.mode, DisplayMode::Windowed);
    assert!(!applied.display.vsync);
}
