//! The rows of the settings screen (SPECS.md sections 10.9 and 12.11): which
//! page each setting is on, how its value is shown and changed, whether it
//! differs between two sets of settings, and its default.
//!
//! Plain functions over `settings::Settings`, so staging, the "changed"
//! marks and the reset buttons are worked out the same way for every row.

use settings::values::{NumberSetting, range};
use settings::{DiagLevel, DisplayMode, EventLevel, HealthBars, Settings, TeamPatterns};

use crate::base::context::text as words;
use crate::base::controls::{Step, step_choice};
use crate::base::pieces::{MAX_NAME_CHARS, NUMBER, fill};
use crate::frame::{AppStatus, Monitor, VideoMode};

/// A page of the settings (section 10.9), in the order of the page list.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Page {
    /// Mode, monitor, resolution, vertical sync, frame-rate cap, scale.
    Display,
    /// The key bindings, the camera's speeds and "Arrow keys move packs".
    Controls,
    /// Reduced motion, team patterns, health bars, damage numbers.
    Interface,
    /// The display name and the relay address.
    Network,
    /// The logging levels and the data folder.
    Logging,
}

impl Page {
    /// The pages in the order of the page list.
    pub(crate) const ALL: [Page; 5] = [
        Page::Display,
        Page::Controls,
        Page::Interface,
        Page::Network,
        Page::Logging,
    ];

    /// The page at `index` of the list; the first for an index past the end.
    pub(crate) fn at(index: usize) -> Page {
        Page::ALL.get(index).copied().unwrap_or(Page::Display)
    }
}

/// A setting on the screen: every setting of section 12.11 whose last column
/// says "yes", the key bindings as one row.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Row {
    /// Display, Mode.
    Mode,
    /// Display, Monitor.
    Monitor,
    /// Display, Resolution and refresh rate (exclusive mode only).
    Resolution,
    /// Display, Vertical sync.
    Vsync,
    /// Display, Frame-rate cap.
    FrameCap,
    /// Display, Interface scale.
    InterfaceScale,
    /// Controls, the key-binding list.
    Bindings,
    /// Controls, Pan speed.
    PanSpeed,
    /// Controls, Zoom speed.
    ZoomSpeed,
    /// Controls, Rotation speed.
    RotationSpeed,
    /// Controls, Edge scrolling.
    EdgeScrolling,
    /// Controls, Camera easing.
    CameraEasing,
    /// Controls, Arrow keys move packs: the accessibility setting of
    /// section 12.11 (Q148).
    ArrowsMovePacks,
    /// Interface, Reduced motion.
    ReducedMotion,
    /// Interface, Team patterns.
    TeamPatterns,
    /// Interface, Health bars.
    HealthBars,
    /// Interface, Damage numbers.
    DamageNumbers,
    /// Network, Display name.
    DisplayName,
    /// Network, under "Advanced", the relay address.
    Relay,
    /// Logging, Game event level.
    EventLevel,
    /// Logging, Diagnostics level.
    DiagLevel,
    /// Logging, Network diagnostics.
    NetworkDiagnostics,
}

/// How a row's value is changed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Kind {
    /// One of a list of values, stepped through with Left, Right and Space.
    Choice,
    /// A number with a range and a step.
    Number(NumberSpec),
    /// Text typed in a field, at most this many characters.
    Text(usize),
    /// The key-binding list.
    Bindings,
}

/// The numbers a number row offers (section 10.9: rotation speed in steps of
/// 10, easing in steps of 10 ms, the frame-rate cap in steps of 10, with
/// "Off" as the step below 30; percentages step by 1, treemom's answer).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct NumberSpec {
    /// The lowest number.
    pub min: u32,
    /// The highest number.
    pub max: u32,
    /// The step between numbers.
    pub step: u32,
    /// Whether 0, "Off", is the step below the lowest number.
    pub off_below: bool,
}

/// R7.5: a relay address in an invite is at most 255 bytes, so the field
/// takes no more characters than that.
pub(crate) const RELAY_LIMIT: usize = 255;

impl Row {
    /// Every row, in the order the pages show them.
    pub(crate) const ALL: [Row; 22] = [
        Row::Mode,
        Row::Monitor,
        Row::Resolution,
        Row::Vsync,
        Row::FrameCap,
        Row::InterfaceScale,
        Row::Bindings,
        Row::PanSpeed,
        Row::ZoomSpeed,
        Row::RotationSpeed,
        Row::EdgeScrolling,
        Row::CameraEasing,
        Row::ArrowsMovePacks,
        Row::ReducedMotion,
        Row::TeamPatterns,
        Row::HealthBars,
        Row::DamageNumbers,
        Row::DisplayName,
        Row::Relay,
        Row::EventLevel,
        Row::DiagLevel,
        Row::NetworkDiagnostics,
    ];

    /// The page the row is on.
    pub(crate) fn page(self) -> Page {
        match self {
            Row::Mode
            | Row::Monitor
            | Row::Resolution
            | Row::Vsync
            | Row::FrameCap
            | Row::InterfaceScale => Page::Display,
            Row::Bindings
            | Row::PanSpeed
            | Row::ZoomSpeed
            | Row::RotationSpeed
            | Row::EdgeScrolling
            | Row::CameraEasing
            | Row::ArrowsMovePacks => Page::Controls,
            Row::ReducedMotion | Row::TeamPatterns | Row::HealthBars | Row::DamageNumbers => {
                Page::Interface
            }
            Row::DisplayName | Row::Relay => Page::Network,
            Row::EventLevel | Row::DiagLevel | Row::NetworkDiagnostics => Page::Logging,
        }
    }

    /// The rows of a page, in the order it shows them.
    pub(crate) fn of_page(page: Page) -> impl Iterator<Item = Row> {
        Row::ALL.into_iter().filter(move |row| row.page() == page)
    }

    /// How the row's value is changed.
    pub(crate) fn kind(self) -> Kind {
        let number = |min, max, step, off_below| {
            Kind::Number(NumberSpec {
                min,
                max,
                step,
                off_below,
            })
        };
        let ranged = |setting, step| {
            let range = range(setting);
            number(range.min, range.max, step, false)
        };
        match self {
            Row::FrameCap => {
                let range = range(NumberSetting::FrameCap);
                number(range.min, range.max, 10, true)
            }
            Row::InterfaceScale => ranged(NumberSetting::InterfaceScale, 1),
            Row::PanSpeed => ranged(NumberSetting::PanSpeed, 1),
            Row::ZoomSpeed => ranged(NumberSetting::ZoomSpeed, 1),
            Row::RotationSpeed => ranged(NumberSetting::RotationSpeed, 10),
            Row::CameraEasing => ranged(NumberSetting::CameraEasingMs, 10),
            Row::DisplayName => Kind::Text(MAX_NAME_CHARS),
            Row::Relay => Kind::Text(RELAY_LIMIT),
            Row::Bindings => Kind::Bindings,
            Row::Mode
            | Row::Monitor
            | Row::Resolution
            | Row::Vsync
            | Row::EdgeScrolling
            | Row::ArrowsMovePacks
            | Row::ReducedMotion
            | Row::TeamPatterns
            | Row::HealthBars
            | Row::DamageNumbers
            | Row::EventLevel
            | Row::DiagLevel
            | Row::NetworkDiagnostics => Kind::Choice,
        }
    }

    /// Whether the row's value differs between `a` and `b`.
    pub(crate) fn differs(self, a: &Settings, b: &Settings) -> bool {
        let (da, db) = (&a.display, &b.display);
        let (ca, cb) = (&a.controls, &b.controls);
        let (ia, ib) = (&a.interface, &b.interface);
        let (na, nb) = (&a.network, &b.network);
        let (la, lb) = (&a.logging, &b.logging);
        match self {
            Row::Mode => da.mode != db.mode,
            Row::Monitor => da.monitor != db.monitor,
            Row::Resolution => {
                (
                    da.exclusive_width,
                    da.exclusive_height,
                    da.exclusive_refresh_mhz,
                ) != (
                    db.exclusive_width,
                    db.exclusive_height,
                    db.exclusive_refresh_mhz,
                )
            }
            Row::Vsync => da.vsync != db.vsync,
            Row::FrameCap => da.frame_cap != db.frame_cap,
            Row::InterfaceScale => da.interface_scale != db.interface_scale,
            Row::Bindings => ca.bindings != cb.bindings,
            Row::PanSpeed => ca.pan_speed != cb.pan_speed,
            Row::ZoomSpeed => ca.zoom_speed != cb.zoom_speed,
            Row::RotationSpeed => ca.rotation_speed != cb.rotation_speed,
            Row::EdgeScrolling => ca.edge_scrolling != cb.edge_scrolling,
            Row::CameraEasing => ca.camera_easing_ms != cb.camera_easing_ms,
            Row::ArrowsMovePacks => ca.arrows_move_packs != cb.arrows_move_packs,
            Row::ReducedMotion => ia.reduced_motion != ib.reduced_motion,
            Row::TeamPatterns => ia.team_patterns != ib.team_patterns,
            Row::HealthBars => ia.health_bars != ib.health_bars,
            Row::DamageNumbers => ia.damage_numbers != ib.damage_numbers,
            Row::DisplayName => na.display_name != nb.display_name,
            Row::Relay => na.relay != nb.relay,
            Row::EventLevel => la.event_level != lb.event_level,
            Row::DiagLevel => la.diag_level != lb.diag_level,
            Row::NetworkDiagnostics => la.network_diagnostics != lb.network_diagnostics,
        }
    }

    /// Copies the row's value from `from` into `to`, leaving the rest of
    /// `to` as it is.
    pub(crate) fn copy(self, from: &Settings, to: &mut Settings) {
        let (df, dt) = (&from.display, &mut to.display);
        let (cf, ct) = (&from.controls, &mut to.controls);
        let (if_, it) = (&from.interface, &mut to.interface);
        let (nf, nt) = (&from.network, &mut to.network);
        let (lf, lt) = (&from.logging, &mut to.logging);
        match self {
            Row::Mode => dt.mode = df.mode,
            Row::Monitor => dt.monitor.clone_from(&df.monitor),
            Row::Resolution => {
                dt.exclusive_width = df.exclusive_width;
                dt.exclusive_height = df.exclusive_height;
                dt.exclusive_refresh_mhz = df.exclusive_refresh_mhz;
            }
            Row::Vsync => dt.vsync = df.vsync,
            Row::FrameCap => dt.frame_cap = df.frame_cap,
            Row::InterfaceScale => dt.interface_scale = df.interface_scale,
            Row::Bindings => ct.bindings.clone_from(&cf.bindings),
            Row::PanSpeed => ct.pan_speed = cf.pan_speed,
            Row::ZoomSpeed => ct.zoom_speed = cf.zoom_speed,
            Row::RotationSpeed => ct.rotation_speed = cf.rotation_speed,
            Row::EdgeScrolling => ct.edge_scrolling = cf.edge_scrolling,
            Row::CameraEasing => ct.camera_easing_ms = cf.camera_easing_ms,
            Row::ArrowsMovePacks => ct.arrows_move_packs = cf.arrows_move_packs,
            Row::ReducedMotion => it.reduced_motion = if_.reduced_motion,
            Row::TeamPatterns => it.team_patterns = if_.team_patterns,
            Row::HealthBars => it.health_bars = if_.health_bars,
            Row::DamageNumbers => it.damage_numbers = if_.damage_numbers,
            Row::DisplayName => nt.display_name.clone_from(&nf.display_name),
            Row::Relay => nt.relay.clone_from(&nf.relay),
            Row::EventLevel => lt.event_level = lf.event_level,
            Row::DiagLevel => lt.diag_level = lf.diag_level,
            Row::NetworkDiagnostics => lt.network_diagnostics = lf.network_diagnostics,
        }
    }

    /// Whether "Reset this page" and "Reset everything" put the row back to
    /// its default: every row but the display name (section 10.9).
    pub(crate) fn resets(self) -> bool {
        self != Row::DisplayName
    }

    /// The row's number in `settings`, for a number row.
    pub(crate) fn number(self, settings: &Settings) -> u32 {
        let (d, c) = (&settings.display, &settings.controls);
        match self {
            Row::FrameCap => d.frame_cap,
            Row::InterfaceScale => d.interface_scale,
            Row::PanSpeed => c.pan_speed,
            Row::ZoomSpeed => c.zoom_speed,
            Row::RotationSpeed => c.rotation_speed,
            Row::CameraEasing => c.camera_easing_ms,
            _ => 0,
        }
    }

    /// Sets the row's number in `settings`, for a number row.
    fn set_number(self, settings: &mut Settings, value: u32) {
        let (d, c) = (&mut settings.display, &mut settings.controls);
        match self {
            Row::FrameCap => d.frame_cap = value,
            Row::InterfaceScale => d.interface_scale = value,
            Row::PanSpeed => c.pan_speed = value,
            Row::ZoomSpeed => c.zoom_speed = value,
            Row::RotationSpeed => c.rotation_speed = value,
            Row::CameraEasing => c.camera_easing_ms = value,
            _ => {}
        }
    }

    /// The row's text in `settings`, for a text row.
    pub(crate) fn text_mut(self, settings: &mut Settings) -> Option<&mut String> {
        match self {
            Row::DisplayName => Some(&mut settings.network.display_name),
            Row::Relay => Some(&mut settings.network.relay),
            _ => None,
        }
    }

    /// Moves the row's value one step in `settings`: the next or previous
    /// choice, going round at either end, or the next or previous number,
    /// stopping at either end. Text and the bindings are not stepped.
    pub(crate) fn step(self, settings: &mut Settings, app: &AppStatus<'_>, step: Step) {
        match self.kind() {
            Kind::Choice => {
                let count = self.choices(settings, app).len();
                let index = self.choice_index(settings, app);
                self.set_choice(settings, app, step_choice(index, count, step));
            }
            Kind::Number(spec) => {
                let value = step_number(spec, self.number(settings), step);
                self.set_number(settings, value);
            }
            Kind::Text(_) | Kind::Bindings => {}
        }
    }

    /// The words the row's value is shown with in `settings`.
    pub(crate) fn value_text(self, settings: &Settings, app: &AppStatus<'_>) -> String {
        match self.kind() {
            Kind::Choice => {
                let choices = self.choices(settings, app);
                let index = self.choice_index(settings, app);
                choices.get(index).cloned().unwrap_or_default()
            }
            Kind::Number(_) => number_text(self, self.number(settings)),
            Kind::Text(_) | Kind::Bindings => String::new(),
        }
    }

    /// The words of every choice of a choice row, in order.
    pub(crate) fn choices(self, settings: &Settings, app: &AppStatus<'_>) -> Vec<String> {
        let own = |entries: &[&crate::base::text::TextEntry]| {
            entries
                .iter()
                .map(|entry| words(entry).to_string())
                .collect()
        };
        match self {
            Row::Mode => modes(app)
                .into_iter()
                .map(|mode| words(mode_text(mode)).to_string())
                .collect(),
            Row::Monitor => {
                let mut choices = vec![words(&super::PRIMARY_MONITOR).to_string()];
                choices.extend(app.monitors.iter().map(|monitor| monitor.name.clone()));
                choices
            }
            Row::Resolution => {
                let mut choices = vec![words(&super::CURRENT_MODE).to_string()];
                choices.extend(monitor_modes(settings, app).iter().map(video_mode_text));
                choices
            }
            Row::Vsync
            | Row::EdgeScrolling
            | Row::ArrowsMovePacks
            | Row::ReducedMotion
            | Row::DamageNumbers
            | Row::NetworkDiagnostics => own(&[&super::OFF, &super::ON]),
            Row::TeamPatterns => own(&[&super::PATTERNS_NORMAL, &super::PATTERNS_BOLD]),
            Row::HealthBars => own(&[
                &super::HEALTH_NEVER,
                &super::HEALTH_IMPAIRED,
                &super::HEALTH_ALWAYS,
            ]),
            Row::EventLevel => own(&[&super::EVENTS_NORMAL, &super::EVENTS_DETAIL]),
            Row::DiagLevel => own(&[
                &super::DIAG_ERROR,
                &super::DIAG_WARN,
                &super::DIAG_INFO,
                &super::DIAG_DEBUG,
            ]),
            _ => Vec::new(),
        }
    }

    /// Which choice of a choice row `settings` holds.
    pub(crate) fn choice_index(self, settings: &Settings, app: &AppStatus<'_>) -> usize {
        let (d, c, i, l) = (
            &settings.display,
            &settings.controls,
            &settings.interface,
            &settings.logging,
        );
        let flag = |on: bool| usize::from(on);
        match self {
            Row::Mode => {
                let offered = modes(app);
                // A saved exclusive mode where there is none falls back to
                // borderless (section 10.9, "Display modes").
                let shown = if offered.contains(&d.mode) {
                    d.mode
                } else {
                    DisplayMode::Borderless
                };
                offered.iter().position(|&mode| mode == shown).unwrap_or(0)
            }
            Row::Monitor => app
                .monitors
                .iter()
                .position(|monitor| !d.monitor.is_empty() && monitor.name == d.monitor)
                .map_or(0, |index| index + 1),
            Row::Resolution => {
                let current = (
                    d.exclusive_width,
                    d.exclusive_height,
                    d.exclusive_refresh_mhz,
                );
                monitor_modes(settings, app)
                    .iter()
                    .position(|mode| (mode.width, mode.height, mode.refresh_mhz) == current)
                    .map_or(0, |index| index + 1)
            }
            Row::Vsync => flag(d.vsync),
            Row::EdgeScrolling => flag(c.edge_scrolling),
            Row::ArrowsMovePacks => flag(c.arrows_move_packs),
            Row::ReducedMotion => flag(i.reduced_motion),
            Row::DamageNumbers => flag(i.damage_numbers),
            Row::NetworkDiagnostics => flag(l.network_diagnostics),
            Row::TeamPatterns => match i.team_patterns {
                TeamPatterns::Normal => 0,
                TeamPatterns::Bold => 1,
            },
            Row::HealthBars => match i.health_bars {
                HealthBars::Never => 0,
                HealthBars::Impaired => 1,
                HealthBars::Always => 2,
            },
            Row::EventLevel => match l.event_level {
                EventLevel::Normal => 0,
                EventLevel::Detail => 1,
            },
            Row::DiagLevel => match l.diag_level {
                DiagLevel::Error => 0,
                DiagLevel::Warn => 1,
                DiagLevel::Info => 2,
                DiagLevel::Debug => 3,
            },
            _ => 0,
        }
    }

    /// Puts choice `index` of a choice row into `settings`.
    fn set_choice(self, settings: &mut Settings, app: &AppStatus<'_>, index: usize) {
        let on = index == 1;
        match self {
            Row::Mode => {
                if let Some(&mode) = modes(app).get(index) {
                    settings.display.mode = mode;
                }
            }
            Row::Monitor => {
                settings.display.monitor = index
                    .checked_sub(1)
                    .and_then(|index| app.monitors.get(index))
                    .map_or_else(String::new, |monitor| monitor.name.clone());
            }
            Row::Resolution => {
                let mode = index
                    .checked_sub(1)
                    .and_then(|index| monitor_modes(settings, app).get(index).copied())
                    .unwrap_or(VideoMode {
                        width: 0,
                        height: 0,
                        refresh_mhz: 0,
                    });
                let d = &mut settings.display;
                d.exclusive_width = mode.width;
                d.exclusive_height = mode.height;
                d.exclusive_refresh_mhz = mode.refresh_mhz;
            }
            Row::Vsync => settings.display.vsync = on,
            Row::EdgeScrolling => settings.controls.edge_scrolling = on,
            Row::ArrowsMovePacks => settings.controls.arrows_move_packs = on,
            Row::ReducedMotion => settings.interface.reduced_motion = on,
            Row::DamageNumbers => settings.interface.damage_numbers = on,
            Row::NetworkDiagnostics => settings.logging.network_diagnostics = on,
            Row::TeamPatterns => {
                settings.interface.team_patterns = if on {
                    TeamPatterns::Bold
                } else {
                    TeamPatterns::Normal
                };
            }
            Row::HealthBars => {
                settings.interface.health_bars = match index {
                    0 => HealthBars::Never,
                    2 => HealthBars::Always,
                    _ => HealthBars::Impaired,
                };
            }
            Row::EventLevel => {
                settings.logging.event_level = if on {
                    EventLevel::Detail
                } else {
                    EventLevel::Normal
                };
            }
            Row::DiagLevel => {
                settings.logging.diag_level = match index {
                    0 => DiagLevel::Error,
                    2 => DiagLevel::Info,
                    3 => DiagLevel::Debug,
                    _ => DiagLevel::Warn,
                };
            }
            _ => {}
        }
    }

    /// Whether the row is shown with these staged settings: the resolution
    /// only in exclusive mode (section 10.9).
    pub(crate) fn shown(self, settings: &Settings) -> bool {
        self != Row::Resolution || settings.display.mode == DisplayMode::Exclusive
    }
}

/// The display modes offered: exclusive only where the display system has
/// it (section 10.9, "Exclusive mode unavailable").
pub(crate) fn modes(app: &AppStatus<'_>) -> Vec<DisplayMode> {
    let mut offered = vec![DisplayMode::Windowed, DisplayMode::Borderless];
    if app.exclusive_available {
        offered.push(DisplayMode::Exclusive);
    }
    offered
}

/// The words of a display mode.
fn mode_text(mode: DisplayMode) -> &'static crate::base::text::TextEntry {
    match mode {
        DisplayMode::Windowed => &super::MODE_WINDOWED,
        DisplayMode::Borderless => &super::MODE_BORDERLESS,
        DisplayMode::Exclusive => &super::MODE_EXCLUSIVE,
    }
}

/// The modes of the staged monitor: the one of that name, else the first
/// the system lists (the staged monitor is the primary one, or is gone).
fn monitor_modes<'a>(settings: &Settings, app: &AppStatus<'a>) -> &'a [VideoMode] {
    let named = app
        .monitors
        .iter()
        .find(|monitor| monitor.name == settings.display.monitor);
    named
        .or_else(|| app.monitors.first())
        .map_or(&[], |monitor: &'a Monitor| monitor.modes.as_slice())
}

/// A video mode as it is shown: "1920 x 1080, 59.94 Hz".
pub(crate) fn video_mode_text(mode: &VideoMode) -> String {
    // Section 10.9: a mode whose monitor reports no rate shows none.
    if mode.refresh_mhz == 0 {
        return fill(
            &super::VIDEO_MODE_NO_RATE,
            &[
                ("W", &mode.width.to_string()),
                ("H", &mode.height.to_string()),
            ],
        );
    }
    let whole = mode.refresh_mhz / 1000;
    let part = mode.refresh_mhz % 1000;
    let hertz = if part == 0 {
        whole.to_string()
    } else {
        let hundredths = (part + 5) / 10;
        if hundredths >= 100 {
            (whole + 1).to_string()
        } else if hundredths == 0 {
            whole.to_string()
        } else {
            format!("{whole}.{hundredths:02}")
                .trim_end_matches('0')
                .to_string()
        }
    };
    fill(
        &super::VIDEO_MODE,
        &[
            ("W", &mode.width.to_string()),
            ("H", &mode.height.to_string()),
            ("R", &hertz),
        ],
    )
}

/// The number one step from `value`: the next multiple of the step above or
/// below it, kept inside the range; below the lowest number, "Off" (0)
/// where the row has it, and from "Off" forward the lowest number.
pub(crate) fn step_number(spec: NumberSpec, value: u32, step: Step) -> u32 {
    let NumberSpec {
        min,
        max,
        step: size,
        off_below,
    } = spec;
    let size = size.max(1);
    match step {
        Step::Forward => {
            if off_below && value < min {
                return min;
            }
            let next = (value / size + 1) * size;
            next.clamp(min, max)
        }
        Step::Back => {
            if off_below && value <= min {
                return 0;
            }
            let below = if value.is_multiple_of(size) {
                value.saturating_sub(size)
            } else {
                value - value % size
            };
            below.clamp(min, max)
        }
    }
}

/// A number as its row shows it: "100%", "90° per second", "100 ms", "Off"
/// or "60 fps".
pub(crate) fn number_text(row: Row, value: u32) -> String {
    let entry = match row {
        Row::FrameCap if value == 0 => return words(&super::OFF).to_string(),
        Row::FrameCap => &super::UNIT_FPS,
        Row::RotationSpeed => &super::UNIT_DEGREES,
        Row::CameraEasing => &super::UNIT_MS,
        _ => &super::UNIT_PERCENT,
    };
    fill(entry, &[(NUMBER, &value.to_string())])
}
