//! Display modes and the keep-or-revert countdown of a display change
//! (SPECS.md section 10.9, ST2 and ST4), as plain values with no window.

use settings::{DisplayMode, DisplaySettings, Settings};
use ui::frame::{Monitor, VideoMode};

#[cfg(test)]
mod tests;

/// How long "Keep these settings?" waits for an answer, in milliseconds.
pub const CONFIRMATION_MS: u64 = 10_000;

/// A monitor as the system reports it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MonitorInfo {
    /// Its name, the value of the `display.monitor` setting.
    pub name: String,
    /// Whether the system names it as the primary monitor.
    pub primary: bool,
    /// Its current width in physical pixels.
    pub width: u32,
    /// Its current height.
    pub height: u32,
    /// Its current refresh rate in millihertz, if the system says.
    pub refresh_mhz: Option<u32>,
    /// The modes it offers for exclusive fullscreen.
    pub modes: Vec<VideoMode>,
}

/// What the window is to be: the settings resolved against the monitors that
/// are there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DisplayPlan {
    /// The mode in effect, after the fallbacks.
    pub mode: DisplayMode,
    /// The chosen monitor, as an index into the list; `None` when the system
    /// lists none.
    pub monitor: Option<usize>,
    /// For exclusive mode, the monitor's mode to switch to.
    pub video_mode: Option<VideoMode>,
    /// The window's size in windowed mode, in logical pixels.
    pub window: (u32, u32),
}

impl DisplayPlan {
    /// The width and height the plan gives the picture, for the
    /// `display_changed` event.
    pub fn size(&self, monitors: &[MonitorInfo]) -> (u32, u32) {
        let _ = monitors;
        todo!()
    }
}

/// Resolves the display settings against the monitors.
pub fn resolve(
    display: &DisplaySettings,
    monitors: &[MonitorInfo],
    exclusive_available: bool,
) -> DisplayPlan {
    let _ = (display, monitors, exclusive_available);
    todo!()
}

/// `display.toggle_fullscreen`: the mode it switches to from `mode`.
pub fn toggled_mode(mode: DisplayMode) -> DisplayMode {
    let _ = mode;
    todo!()
}

/// The monitors as the settings screen lists them.
pub fn ui_monitors(monitors: &[MonitorInfo]) -> Vec<Monitor> {
    let _ = monitors;
    todo!()
}

/// Mode, Monitor and Resolution: the three settings a display change is
/// made of.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DisplayChoice {
    /// `display.mode`.
    pub mode: DisplayMode,
    /// `display.monitor`.
    pub monitor: String,
    /// `display.exclusive_width`, `exclusive_height` and
    /// `exclusive_refresh_mhz`.
    pub resolution: (u32, u32, u32),
}

impl DisplayChoice {
    /// The three values of some display settings.
    pub fn of(display: &DisplaySettings) -> DisplayChoice {
        let _ = display;
        todo!()
    }

    /// Writes the three values into some display settings.
    pub fn put_into(&self, display: &mut DisplaySettings) {
        let _ = display;
        todo!()
    }
}

/// The countdown of "Keep these settings?".
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Confirmation {
    /// What a Revert, Escape or no answer goes back to.
    pub previous: DisplayChoice,
    /// When it reverts, on the game's clock.
    deadline_ms: u64,
}

impl Confirmation {
    /// Starts the countdown at `now_ms`.
    pub fn start(now_ms: u64, previous: DisplayChoice) -> Confirmation {
        let _ = (now_ms, previous);
        todo!()
    }

    /// The seconds left, a part second counting as a whole one.
    pub fn seconds_left(&self, now_ms: u64) -> u32 {
        let _ = now_ms;
        todo!()
    }

    /// Whether the time is up: no answer reverts.
    pub fn expired(&self, now_ms: u64) -> bool {
        let _ = now_ms;
        todo!()
    }
}

/// What an Apply puts into effect.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Applied {
    /// The settings in effect from now on.
    pub settings: Settings,
    /// Whether Mode, Monitor or Resolution changed.
    pub display_changed: bool,
}

/// Section 10.9, Apply: the staged settings as they take effect.
pub fn apply_staged(in_effect: &Settings, staged: Settings) -> Applied {
    let _ = (in_effect, staged);
    todo!()
}

/// The settings as the file holds them.
pub fn file_settings(in_effect: &Settings, awaiting_answer: Option<&DisplayChoice>) -> Settings {
    let _ = (in_effect, awaiting_answer);
    todo!()
}
