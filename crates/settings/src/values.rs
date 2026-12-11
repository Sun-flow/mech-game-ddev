//! The client settings and their ranges (SPECS.md section 12.11).

use crate::bindings::Bindings;

/// The `version` of the settings file this game writes. A file with a higher
/// version is set aside (section 13.1).
pub const FILE_VERSION: u32 = 1;

/// Every client setting: the groups of `settings.toml`. [`Settings::default`]
/// is the file a first start writes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Settings {
    /// `[display]`.
    pub display: DisplaySettings,
    /// `[controls]`, with `[controls.bindings]`.
    pub controls: ControlSettings,
    /// `[interface]`.
    pub interface: InterfaceSettings,
    /// `[network]`.
    pub network: NetworkSettings,
    /// `[logging]`.
    pub logging: LoggingSettings,
}

/// `[display]`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DisplaySettings {
    /// `mode`; default windowed.
    pub mode: DisplayMode,
    /// `window_width`: the remembered window size; default 1280.
    pub window_width: u32,
    /// `window_height`; default 720.
    pub window_height: u32,
    /// `monitor`: the monitor's name as the system reports it; empty is the
    /// primary one.
    pub monitor: String,
    /// `exclusive_width`; 0 in all three: the monitor's current mode.
    pub exclusive_width: u32,
    /// `exclusive_height`.
    pub exclusive_height: u32,
    /// `exclusive_refresh_mhz`: the refresh rate in millihertz.
    pub exclusive_refresh_mhz: u32,
    /// `vsync`; default on.
    pub vsync: bool,
    /// `frame_cap`: 0 is off; otherwise 30 to 360 (1 to 29 are read as 30).
    pub frame_cap: u32,
    /// `interface_scale`: per cent, 75 to 200; default 100.
    pub interface_scale: u32,
}

/// `display.mode`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DisplayMode {
    /// "windowed".
    Windowed,
    /// "borderless".
    Borderless,
    /// "exclusive"; not on Wayland.
    Exclusive,
}

/// `[controls]`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ControlSettings {
    /// `pan_speed`: per cent, 25 to 300; default 100.
    pub pan_speed: u32,
    /// `zoom_speed`: per cent, 25 to 300; default 100.
    pub zoom_speed: u32,
    /// `rotation_speed`: degrees per second, 30 to 180; default 90.
    pub rotation_speed: u32,
    /// `edge_scrolling`; default off.
    pub edge_scrolling: bool,
    /// `camera_easing_ms`: 0 to 300; default 100.
    pub camera_easing_ms: u32,
    /// `arrows_move_packs`: the accessibility setting "Arrow keys move
    /// packs" of section 12.11 (Q148); default off.
    pub arrows_move_packs: bool,
    /// `[controls.bindings]`: the keys of every action. The file holds one
    /// entry per action that differs from its default.
    pub bindings: Bindings,
}

/// `[interface]`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InterfaceSettings {
    /// `reduced_motion`; default off.
    pub reduced_motion: bool,
    /// `team_patterns`; default normal.
    pub team_patterns: TeamPatterns,
    /// `health_bars`; default when damaged.
    pub health_bars: HealthBars,
    /// `damage_numbers`; default off.
    pub damage_numbers: bool,
}

/// `interface.team_patterns`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TeamPatterns {
    /// "normal".
    Normal,
    /// "bold": pattern lines twice as wide (section 12.6).
    Bold,
}

/// `interface.health_bars`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HealthBars {
    /// "always".
    Always,
    /// "damaged": when damaged.
    Damaged,
    /// "never".
    Never,
}

/// `[network]`.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct NetworkSettings {
    /// `display_name`: up to 24 characters. The first start fills in
    /// "Player" and four digits; `game` makes it, also in place of a longer
    /// name found in the settings file (Q74).
    pub display_name: String,
    /// `relay`: empty is the library's public relays; otherwise a relay URL.
    pub relay: String,
}

/// `[logging]`.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct LoggingSettings {
    /// `event_level`; default normal.
    pub event_level: EventLevel,
    /// `diag_level`: the level of our own crates; default warn.
    pub diag_level: DiagLevel,
    /// `log_dir`: empty is the default folder.
    pub log_dir: String,
    /// `network_diagnostics`; default off.
    pub network_diagnostics: bool,
}

/// `logging.event_level`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EventLevel {
    /// "normal".
    Normal,
    /// "detail".
    Detail,
}

/// `logging.diag_level`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum DiagLevel {
    /// "error".
    Error,
    /// "warn".
    Warn,
    /// "info".
    Info,
    /// "debug".
    Debug,
}

/// A setting that is a number with a range.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NumberSetting {
    /// `display.frame_cap`, when it is not 0.
    FrameCap,
    /// `display.interface_scale`.
    InterfaceScale,
    /// `controls.pan_speed`.
    PanSpeed,
    /// `controls.zoom_speed`.
    ZoomSpeed,
    /// `controls.rotation_speed`.
    RotationSpeed,
    /// `controls.camera_easing_ms`.
    CameraEasingMs,
}

/// The values a number setting may take.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ValueRange {
    /// The lowest value.
    pub min: u32,
    /// The highest value.
    pub max: u32,
    /// The step between values the settings screen offers.
    pub step: u32,
    /// The default.
    pub default: u32,
}

/// The range of a number setting, from the table of section 12.11. The
/// settings screen and the loader read the same row.
pub fn range(setting: NumberSetting) -> ValueRange {
    let (min, max, step, default) = match setting {
        NumberSetting::FrameCap => (30, 360, 1, 0),
        NumberSetting::InterfaceScale => (75, 200, 1, 100),
        NumberSetting::PanSpeed | NumberSetting::ZoomSpeed => (25, 300, 1, 100),
        NumberSetting::RotationSpeed => (30, 180, 1, 90),
        NumberSetting::CameraEasingMs => (0, 300, 1, 100),
    };
    ValueRange {
        min,
        max,
        step,
        default,
    }
}

/// The longest display name, in characters.
const DISPLAY_NAME_MAX_CHARS: usize = 24;

/// Whether a display name is within its limit of 24 characters (Unicode
/// scalar values).
pub(crate) fn is_display_name(name: &str) -> bool {
    name.chars().nth(DISPLAY_NAME_MAX_CHARS).is_none()
}

impl ValueRange {
    /// The value, brought inside the range.
    fn clamp(self, value: u32) -> u32 {
        value.clamp(self.min, self.max)
    }
}

/// The defaults of section 12.11: the file a first start writes.
impl Default for Settings {
    fn default() -> Settings {
        Settings {
            display: DisplaySettings {
                mode: DisplayMode::Windowed,
                window_width: 1280,
                window_height: 720,
                monitor: String::new(),
                exclusive_width: 0,
                exclusive_height: 0,
                exclusive_refresh_mhz: 0,
                vsync: true,
                frame_cap: range(NumberSetting::FrameCap).default,
                interface_scale: range(NumberSetting::InterfaceScale).default,
            },
            controls: ControlSettings {
                pan_speed: range(NumberSetting::PanSpeed).default,
                zoom_speed: range(NumberSetting::ZoomSpeed).default,
                rotation_speed: range(NumberSetting::RotationSpeed).default,
                edge_scrolling: false,
                camera_easing_ms: range(NumberSetting::CameraEasingMs).default,
                arrows_move_packs: false,
                bindings: Bindings::defaults(),
            },
            interface: InterfaceSettings {
                reduced_motion: false,
                team_patterns: TeamPatterns::Normal,
                health_bars: HealthBars::Damaged,
                damage_numbers: false,
            },
            network: NetworkSettings {
                display_name: String::new(),
                relay: String::new(),
            },
            logging: LoggingSettings {
                event_level: EventLevel::Normal,
                diag_level: DiagLevel::Warn,
                log_dir: String::new(),
                network_diagnostics: false,
            },
        }
    }
}

impl Settings {
    /// Section 12.11, loading: every value outside its range is clamped to
    /// it; a frame cap of 1 to 29 becomes 30; no number has a step when it
    /// is loaded, the interface scale included (Q119). A display name of more than 24 characters is replaced by
    /// the default, never cut (Q74).
    pub fn clamp(&mut self) {
        let display = &mut self.display;
        if display.frame_cap != 0 {
            display.frame_cap = range(NumberSetting::FrameCap).clamp(display.frame_cap);
        }
        display.interface_scale =
            range(NumberSetting::InterfaceScale).clamp(display.interface_scale);

        let controls = &mut self.controls;
        controls.pan_speed = range(NumberSetting::PanSpeed).clamp(controls.pan_speed);
        controls.zoom_speed = range(NumberSetting::ZoomSpeed).clamp(controls.zoom_speed);
        controls.rotation_speed =
            range(NumberSetting::RotationSpeed).clamp(controls.rotation_speed);
        controls.camera_easing_ms =
            range(NumberSetting::CameraEasingMs).clamp(controls.camera_easing_ms);

        if !is_display_name(&self.network.display_name) {
            self.network.display_name = Settings::default().network.display_name;
        }
    }
}
