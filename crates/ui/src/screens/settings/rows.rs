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
use crate::base::text::TextEntry;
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

/// Where one value lives in the settings: how it is read and how it is
/// reached to be changed. [`place!`] writes both from the value's path.
struct Place<T: 'static> {
    /// Reads the value.
    get: fn(&Settings) -> &T,
    /// Reaches the value to change it.
    get_mut: fn(&mut Settings) -> &mut T,
}

impl<T: PartialEq + Clone> Place<T> {
    /// Whether the value differs between `a` and `b`.
    fn differs(&self, a: &Settings, b: &Settings) -> bool {
        (self.get)(a) != (self.get)(b)
    }

    /// Copies the value from `from` into `to`.
    fn copy(&self, from: &Settings, to: &mut Settings) {
        (self.get_mut)(to).clone_from((self.get)(from));
    }
}

/// The [`Place`] of `section.field` of the settings.
macro_rules! place {
    ($section:ident . $field:ident) => {
        Place {
            get: |settings| &settings.$section.$field,
            get_mut: |settings| &mut settings.$section.$field,
        }
    };
}

/// A value that is one of a fixed list: the words of its choices in order,
/// which of them the settings hold, and how one is put in. [`listed!`]
/// writes it from the value's path and its list.
struct Listed {
    /// The words of the choices, in order.
    names: &'static [&'static TextEntry],
    /// Which choice the settings hold.
    index: fn(&Settings) -> usize,
    /// Puts the choice at an index into the settings; an index past the
    /// list changes nothing.
    set: fn(&mut Settings, usize),
}

/// The [`Listed`] of `section.field`, from its values in the order they are
/// offered, each with its words in the screen's text table. Every value the
/// setting can hold must be in the list, which the compiler checks.
macro_rules! listed {
    ($section:ident . $field:ident, $($value:path => $name:ident),+ $(,)?) => {
        Listed {
            names: &[$(&super::$name),+],
            index: |settings| {
                let held = settings.$section.$field;
                match held {
                    $($value)|+ => {}
                }
                [$($value),+]
                    .iter()
                    .position(|value| *value == held)
                    .unwrap_or(0)
            },
            set: |settings, index| {
                if let Some(value) = [$($value),+].get(index) {
                    settings.$section.$field = *value;
                }
            },
        }
    };
}

/// A row's value: where it lives in the settings and how it is offered.
enum Value {
    /// The display mode, among those the display system offers.
    Mode,
    /// The monitor: the primary one, or one the system lists, by name.
    Monitor,
    /// The exclusive mode's resolution and refresh rate, three numbers
    /// stepped as one choice.
    Resolution,
    /// The key bindings, changed by the binding list and not by a control
    /// of the row.
    Bindings,
    /// Off or on.
    Flag(Place<bool>),
    /// A number with its range and step.
    Number(Place<u32>, NumberSpec),
    /// Text of at most this many characters.
    Text(Place<String>, usize),
    /// One of a fixed list of values.
    Listed(Listed),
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

    /// Where the row's value lives in the settings and how it is offered:
    /// the one table every question about a row's value is answered from.
    fn value(self) -> Value {
        let number = |place, setting, step, off_below| {
            let range = range(setting);
            Value::Number(
                place,
                NumberSpec {
                    min: range.min,
                    max: range.max,
                    step,
                    off_below,
                },
            )
        };
        match self {
            Row::Mode => Value::Mode,
            Row::Monitor => Value::Monitor,
            Row::Resolution => Value::Resolution,
            Row::Vsync => Value::Flag(place!(display.vsync)),
            Row::FrameCap => number(place!(display.frame_cap), NumberSetting::FrameCap, 10, true),
            Row::InterfaceScale => number(
                place!(display.interface_scale),
                NumberSetting::InterfaceScale,
                1,
                false,
            ),
            Row::Bindings => Value::Bindings,
            Row::PanSpeed => number(
                place!(controls.pan_speed),
                NumberSetting::PanSpeed,
                1,
                false,
            ),
            Row::ZoomSpeed => number(
                place!(controls.zoom_speed),
                NumberSetting::ZoomSpeed,
                1,
                false,
            ),
            Row::RotationSpeed => number(
                place!(controls.rotation_speed),
                NumberSetting::RotationSpeed,
                10,
                false,
            ),
            Row::EdgeScrolling => Value::Flag(place!(controls.edge_scrolling)),
            Row::CameraEasing => number(
                place!(controls.camera_easing_ms),
                NumberSetting::CameraEasingMs,
                10,
                false,
            ),
            Row::ArrowsMovePacks => Value::Flag(place!(controls.arrows_move_packs)),
            Row::ReducedMotion => Value::Flag(place!(interface.reduced_motion)),
            Row::TeamPatterns => Value::Listed(listed!(
                interface.team_patterns,
                TeamPatterns::Normal => PATTERNS_NORMAL,
                TeamPatterns::Bold => PATTERNS_BOLD,
            )),
            Row::HealthBars => Value::Listed(listed!(
                interface.health_bars,
                HealthBars::Never => HEALTH_NEVER,
                HealthBars::Impaired => HEALTH_IMPAIRED,
                HealthBars::Always => HEALTH_ALWAYS,
            )),
            Row::DamageNumbers => Value::Flag(place!(interface.damage_numbers)),
            Row::DisplayName => Value::Text(place!(network.display_name), MAX_NAME_CHARS),
            Row::Relay => Value::Text(place!(network.relay), RELAY_LIMIT),
            Row::EventLevel => Value::Listed(listed!(
                logging.event_level,
                EventLevel::Normal => EVENTS_NORMAL,
                EventLevel::Detail => EVENTS_DETAIL,
            )),
            Row::DiagLevel => Value::Listed(listed!(
                logging.diag_level,
                DiagLevel::Error => DIAG_ERROR,
                DiagLevel::Warn => DIAG_WARN,
                DiagLevel::Info => DIAG_INFO,
                DiagLevel::Debug => DIAG_DEBUG,
            )),
            Row::NetworkDiagnostics => Value::Flag(place!(logging.network_diagnostics)),
        }
    }

    /// How the row's value is changed.
    pub(crate) fn kind(self) -> Kind {
        match self.value() {
            Value::Number(_, spec) => Kind::Number(spec),
            Value::Text(_, limit) => Kind::Text(limit),
            Value::Bindings => Kind::Bindings,
            Value::Mode
            | Value::Monitor
            | Value::Resolution
            | Value::Flag(_)
            | Value::Listed(_) => Kind::Choice,
        }
    }

    /// Whether the row's value differs between `a` and `b`.
    pub(crate) fn differs(self, a: &Settings, b: &Settings) -> bool {
        match self.value() {
            Value::Mode => a.display.mode != b.display.mode,
            Value::Monitor => a.display.monitor != b.display.monitor,
            Value::Resolution => exclusive_mode(a) != exclusive_mode(b),
            Value::Bindings => a.controls.bindings != b.controls.bindings,
            Value::Flag(place) => place.differs(a, b),
            Value::Number(place, _) => place.differs(a, b),
            Value::Text(place, _) => place.differs(a, b),
            Value::Listed(listed) => (listed.index)(a) != (listed.index)(b),
        }
    }

    /// Copies the row's value from `from` into `to`, leaving the rest of
    /// `to` as it is.
    pub(crate) fn copy(self, from: &Settings, to: &mut Settings) {
        match self.value() {
            Value::Mode => to.display.mode = from.display.mode,
            Value::Monitor => to.display.monitor.clone_from(&from.display.monitor),
            Value::Resolution => set_exclusive_mode(to, exclusive_mode(from)),
            Value::Bindings => to.controls.bindings.clone_from(&from.controls.bindings),
            Value::Flag(place) => place.copy(from, to),
            Value::Number(place, _) => place.copy(from, to),
            Value::Text(place, _) => place.copy(from, to),
            Value::Listed(listed) => (listed.set)(to, (listed.index)(from)),
        }
    }

    /// Whether "Reset this page" and "Reset everything" put the row back to
    /// its default: every row but the display name (section 10.9).
    pub(crate) fn resets(self) -> bool {
        self != Row::DisplayName
    }

    /// The row's number in `settings`, for a number row.
    pub(crate) fn number(self, settings: &Settings) -> u32 {
        match self.value() {
            Value::Number(place, _) => *(place.get)(settings),
            _ => 0,
        }
    }

    /// Sets the row's number in `settings`, for a number row.
    fn set_number(self, settings: &mut Settings, value: u32) {
        if let Value::Number(place, _) = self.value() {
            *(place.get_mut)(settings) = value;
        }
    }

    /// The row's text in `settings`, for a text row.
    pub(crate) fn text_mut(self, settings: &mut Settings) -> Option<&mut String> {
        match self.value() {
            Value::Text(place, _) => Some((place.get_mut)(settings)),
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
        let own = |entries: &[&TextEntry]| {
            entries
                .iter()
                .map(|entry| words(entry).to_string())
                .collect()
        };
        match self.value() {
            Value::Mode => modes(app)
                .into_iter()
                .map(|mode| words(mode_text(mode)).to_string())
                .collect(),
            Value::Monitor => {
                let mut choices = vec![words(&super::PRIMARY_MONITOR).to_string()];
                choices.extend(app.monitors.iter().map(|monitor| monitor.name.clone()));
                choices
            }
            Value::Resolution => {
                let mut choices = vec![words(&super::CURRENT_MODE).to_string()];
                choices.extend(monitor_modes(settings, app).iter().map(video_mode_text));
                choices
            }
            Value::Flag(_) => own(&[&super::OFF, &super::ON]),
            Value::Listed(listed) => own(listed.names),
            Value::Number(..) | Value::Text(..) | Value::Bindings => Vec::new(),
        }
    }

    /// Which choice of a choice row `settings` holds.
    pub(crate) fn choice_index(self, settings: &Settings, app: &AppStatus<'_>) -> usize {
        match self.value() {
            Value::Mode => {
                let offered = modes(app);
                // A saved exclusive mode where there is none falls back to
                // borderless (section 10.9, "Display modes").
                let shown = if offered.contains(&settings.display.mode) {
                    settings.display.mode
                } else {
                    DisplayMode::Borderless
                };
                offered.iter().position(|&mode| mode == shown).unwrap_or(0)
            }
            Value::Monitor => {
                let named = &settings.display.monitor;
                app.monitors
                    .iter()
                    .position(|monitor| !named.is_empty() && monitor.name == *named)
                    .map_or(0, |index| index + 1)
            }
            Value::Resolution => {
                let current = exclusive_mode(settings);
                monitor_modes(settings, app)
                    .iter()
                    .position(|mode| *mode == current)
                    .map_or(0, |index| index + 1)
            }
            Value::Flag(place) => usize::from(*(place.get)(settings)),
            Value::Listed(listed) => (listed.index)(settings),
            Value::Number(..) | Value::Text(..) | Value::Bindings => 0,
        }
    }

    /// Puts choice `index` of a choice row into `settings`.
    fn set_choice(self, settings: &mut Settings, app: &AppStatus<'_>, index: usize) {
        match self.value() {
            Value::Mode => {
                if let Some(&mode) = modes(app).get(index) {
                    settings.display.mode = mode;
                }
            }
            Value::Monitor => {
                settings.display.monitor = index
                    .checked_sub(1)
                    .and_then(|index| app.monitors.get(index))
                    .map_or_else(String::new, |monitor| monitor.name.clone());
            }
            Value::Resolution => {
                let mode = index
                    .checked_sub(1)
                    .and_then(|index| monitor_modes(settings, app).get(index).copied())
                    .unwrap_or(VideoMode {
                        width: 0,
                        height: 0,
                        refresh_mhz: 0,
                    });
                set_exclusive_mode(settings, mode);
            }
            Value::Flag(place) => *(place.get_mut)(settings) = index == 1,
            Value::Listed(listed) => (listed.set)(settings, index),
            Value::Number(..) | Value::Text(..) | Value::Bindings => {}
        }
    }

    /// Whether the row is shown with these staged settings: the resolution
    /// only in exclusive mode (section 10.9).
    pub(crate) fn shown(self, settings: &Settings) -> bool {
        self != Row::Resolution || settings.display.mode == DisplayMode::Exclusive
    }
}

/// The exclusive mode `settings` hold: the Resolution row's value.
fn exclusive_mode(settings: &Settings) -> VideoMode {
    let display = &settings.display;
    VideoMode {
        width: display.exclusive_width,
        height: display.exclusive_height,
        refresh_mhz: display.exclusive_refresh_mhz,
    }
}

/// Puts `mode` into `settings` as the exclusive mode.
fn set_exclusive_mode(settings: &mut Settings, mode: VideoMode) {
    let display = &mut settings.display;
    display.exclusive_width = mode.width;
    display.exclusive_height = mode.height;
    display.exclusive_refresh_mhz = mode.refresh_mhz;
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
fn mode_text(mode: DisplayMode) -> &'static TextEntry {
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
