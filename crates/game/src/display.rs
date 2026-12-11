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
    /// `display_changed` event: the window's in windowed mode, the
    /// monitor's in borderless mode, the mode's in exclusive mode.
    pub fn size(&self, monitors: &[MonitorInfo]) -> (u32, u32) {
        let monitor = self.monitor.and_then(|index| monitors.get(index));
        match (self.mode, self.video_mode, monitor) {
            (DisplayMode::Exclusive, Some(mode), _) => (mode.width, mode.height),
            (DisplayMode::Borderless | DisplayMode::Exclusive, _, Some(monitor)) => {
                (monitor.width, monitor.height)
            }
            _ => self.window,
        }
    }
}

/// The smallest window (section 10.9), in logical pixels.
pub const SMALLEST_WINDOW: (u32, u32) = (1280, 720);

/// Resolves the display settings against the monitors that are there
/// (section 10.9, ST2). A saved monitor that is gone gives the primary one,
/// or the first listed when the system names no primary. Exclusive mode
/// falls back to borderless on a system without it, and on a monitor that
/// reports no mode.
pub fn resolve(
    display: &DisplaySettings,
    monitors: &[MonitorInfo],
    exclusive_available: bool,
) -> DisplayPlan {
    let monitor = chosen_monitor(&display.monitor, monitors);
    let video_mode = (display.mode == DisplayMode::Exclusive && exclusive_available)
        .then(|| monitor.and_then(|index| monitors.get(index)))
        .flatten()
        .and_then(|monitor| exclusive_mode(display, monitor));
    let mode = match (display.mode, video_mode) {
        (DisplayMode::Exclusive, None) => DisplayMode::Borderless,
        (mode, _) => mode,
    };
    DisplayPlan {
        mode,
        monitor,
        video_mode,
        window: (
            display.window_width.max(SMALLEST_WINDOW.0),
            display.window_height.max(SMALLEST_WINDOW.1),
        ),
    }
}

/// The monitor of a name: that monitor, else the primary one, else the
/// first listed.
fn chosen_monitor(name: &str, monitors: &[MonitorInfo]) -> Option<usize> {
    let named = monitors
        .iter()
        .position(|monitor| !name.is_empty() && monitor.name == name);
    let primary = || monitors.iter().position(|monitor| monitor.primary);
    let first = || (!monitors.is_empty()).then_some(0);
    named.or_else(primary).or_else(first)
}

/// The mode exclusive fullscreen switches a monitor to: the saved one when
/// the monitor reports it, else the monitor's current mode.
fn exclusive_mode(display: &DisplaySettings, monitor: &MonitorInfo) -> Option<VideoMode> {
    let saved = VideoMode {
        width: display.exclusive_width,
        height: display.exclusive_height,
        refresh_mhz: display.exclusive_refresh_mhz,
    };
    if monitor.modes.contains(&saved) {
        return Some(saved);
    }
    current_mode(monitor)
}

/// The mode a monitor is in now, among the modes it reports: the one of its
/// size and refresh rate, else the first of its size, else the first.
fn current_mode(monitor: &MonitorInfo) -> Option<VideoMode> {
    let same_size =
        |mode: &&VideoMode| mode.width == monitor.width && mode.height == monitor.height;
    let exact = monitor
        .modes
        .iter()
        .filter(same_size)
        .find(|mode| Some(mode.refresh_mhz) == monitor.refresh_mhz);
    exact
        .or_else(|| monitor.modes.iter().find(same_size))
        .or_else(|| monitor.modes.first())
        .copied()
}

/// `display.toggle_fullscreen`: the mode it switches to from `mode`, the
/// mode in effect: between windowed and borderless, and from exclusive to
/// windowed.
pub fn toggled_mode(mode: DisplayMode) -> DisplayMode {
    match mode {
        DisplayMode::Windowed => DisplayMode::Borderless,
        DisplayMode::Borderless | DisplayMode::Exclusive => DisplayMode::Windowed,
    }
}

/// The monitors as the settings screen lists them: the primary one first,
/// because the screen reads the first one's modes for "Primary monitor".
pub fn ui_monitors(monitors: &[MonitorInfo]) -> Vec<Monitor> {
    let listed = |monitor: &MonitorInfo| Monitor {
        name: monitor.name.clone(),
        modes: monitor.modes.clone(),
    };
    let primary = monitors.iter().filter(|monitor| monitor.primary);
    let others = monitors.iter().filter(|monitor| !monitor.primary);
    primary.chain(others).map(listed).collect()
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
        DisplayChoice {
            mode: display.mode,
            monitor: display.monitor.clone(),
            resolution: (
                display.exclusive_width,
                display.exclusive_height,
                display.exclusive_refresh_mhz,
            ),
        }
    }

    /// Writes the three values into some display settings.
    pub fn put_into(&self, display: &mut DisplaySettings) {
        display.mode = self.mode;
        display.monitor.clone_from(&self.monitor);
        (
            display.exclusive_width,
            display.exclusive_height,
            display.exclusive_refresh_mhz,
        ) = self.resolution;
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
        Confirmation {
            previous,
            deadline_ms: now_ms + CONFIRMATION_MS,
        }
    }

    /// The seconds left, a part second counting as a whole one (section
    /// 10.1, "Times").
    pub fn seconds_left(&self, now_ms: u64) -> u32 {
        let left_ms = self.deadline_ms.saturating_sub(now_ms);
        u32::try_from(left_ms.div_ceil(1_000)).unwrap_or(u32::MAX)
    }

    /// Whether the time is up: no answer reverts.
    pub fn expired(&self, now_ms: u64) -> bool {
        now_ms >= self.deadline_ms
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

/// Section 10.9, Apply: the staged settings as they take effect. The
/// window's size and the log folder stay as they are in effect (Q121).
pub fn apply_staged(in_effect: &Settings, staged: Settings) -> Applied {
    let mut settings = staged;
    settings.display.window_width = in_effect.display.window_width;
    settings.display.window_height = in_effect.display.window_height;
    settings
        .logging
        .log_dir
        .clone_from(&in_effect.logging.log_dir);
    let display_changed =
        DisplayChoice::of(&settings.display) != DisplayChoice::of(&in_effect.display);
    Applied {
        settings,
        display_changed,
    }
}

/// The settings as the file holds them: those in effect, but while "Keep
/// these settings?" awaits its answer, with Mode, Monitor and Resolution as
/// they were before, because those three are written only on Keep.
pub fn file_settings(in_effect: &Settings, awaiting_answer: Option<&DisplayChoice>) -> Settings {
    let mut settings = in_effect.clone();
    if let Some(previous) = awaiting_answer {
        previous.put_into(&mut settings.display);
    }
    settings
}
