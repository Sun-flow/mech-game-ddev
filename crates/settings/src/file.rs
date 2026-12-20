//! `settings.toml`: reading, writing and where it lives (SPECS.md sections
//! 12.11 and 13.1).
//!
//! A settings file is input from a file: nothing here may panic on its
//! contents (R5.5).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use toml::{Table, Value};

use crate::actions::Action;
use crate::bindings::{Bindings, KeyChord};
use crate::values::{
    DiagLevel, DisplayMode, EventLevel, FILE_VERSION, HealthBars, LobbyAiBuilder, LobbyMode,
    LobbyTable, LobbyTables, Settings, TeamPatterns, is_display_name,
};

/// The name of the temporary file a save is written to before it replaces the
/// settings file.
const TEMPORARY_FILE_NAME: &str = "settings.toml.tmp";

/// The column the comment of a line starts in, in the layout of section 12.11.
const COMMENT_COLUMN: usize = 29;

/// The names of an enum setting's values in the file.
const DISPLAY_MODES: [(&str, DisplayMode); 3] = [
    ("windowed", DisplayMode::Windowed),
    ("borderless", DisplayMode::Borderless),
    ("exclusive", DisplayMode::Exclusive),
];
const TEAM_PATTERNS: [(&str, TeamPatterns); 2] = [
    ("normal", TeamPatterns::Normal),
    ("bold", TeamPatterns::Bold),
];
const HEALTH_BARS: [(&str, HealthBars); 3] = [
    ("always", HealthBars::Always),
    ("damaged", HealthBars::Impaired),
    ("never", HealthBars::Never),
];
const EVENT_LEVELS: [(&str, EventLevel); 2] = [
    ("normal", EventLevel::Normal),
    ("detail", EventLevel::Detail),
];
const AI_BUILDERS: [(&str, LobbyAiBuilder); 2] = [
    ("random", LobbyAiBuilder::Random),
    ("counter", LobbyAiBuilder::Counter),
];

/// The `[lobby.*]` tables (section 12.11, A142): each table's name under
/// `[lobby]`, whether it is a lobby against the AI, and its mode.
const LOBBY_TABLES: [(&str, bool, LobbyMode); 6] = [
    ("online_duel", false, LobbyMode::Duel),
    ("online_ffa", false, LobbyMode::Ffa),
    ("online_rr", false, LobbyMode::Rr),
    ("ai_duel", true, LobbyMode::Duel),
    ("ai_ffa", true, LobbyMode::Ffa),
    ("ai_rr", true, LobbyMode::Rr),
];

const DIAG_LEVELS: [(&str, DiagLevel); 4] = [
    ("error", DiagLevel::Error),
    ("warn", DiagLevel::Warn),
    ("info", DiagLevel::Info),
    ("debug", DiagLevel::Debug),
];

/// The settings file's name.
pub const FILE_NAME: &str = "settings.toml";

/// The name a file that cannot be used is renamed to.
pub const BAD_FILE_NAME: &str = "settings.toml.bad";

/// The application name the per-user folders are found by, with no
/// organisation name (section 13.1).
pub(crate) const APPLICATION_NAME: &str = "mech-game";

/// Why the text of a settings file cannot be used (section 12.11).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FileError {
    /// It is not valid TOML.
    NotToml,
    /// Its `version` is higher than 1.
    NewerVersion,
}

/// Why defaults replaced a settings file: the `reason` of the
/// `settings_reset` event (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResetReason {
    /// "unreadable".
    Unreadable,
    /// "newer_version".
    NewerVersion,
}

/// The outcome of loading the settings at start.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Loaded {
    /// The settings to use.
    pub settings: Settings,
    /// Whether there was no file: this is a first start, and `game` fills in
    /// the display name and writes the file.
    pub first_start: bool,
    /// Set when the file could not be used: it was renamed
    /// `settings.toml.bad` and these are the defaults. `game` writes the
    /// `settings_reset` event.
    pub reset: Option<ResetReason>,
    /// Set when the file held a display name of more than 24 characters
    /// (section 12.11, Q74): the name was replaced by the default, which is
    /// empty here, and `game` fills in a fresh "Player" and four digits and
    /// writes the file, as on a first start.
    pub display_name_replaced: bool,
}

/// Section 12.11, loading: reads the text of a settings file. A value outside
/// its range is clamped; a value of the wrong type, or a missing key, takes
/// its default; unknown keys are ignored. A display name of more than 24
/// characters takes its default too (Q74), which is empty here; [`load`]
/// tells `game` so.
pub fn parse(text: &str) -> Result<Settings, FileError> {
    parse_noting(text).map(|parsed| parsed.settings)
}

/// What the text of a settings file gave.
struct Parsed {
    settings: Settings,
    /// Whether the file's display name was over the limit and was replaced
    /// by the default.
    display_name_replaced: bool,
}

/// [`parse`], also saying whether the display name was replaced.
fn parse_noting(text: &str) -> Result<Parsed, FileError> {
    let root: Table = text.parse().map_err(|_| FileError::NotToml)?;
    if let Some(Value::Integer(version)) = root.get("version")
        && *version > i64::from(FILE_VERSION)
    {
        return Err(FileError::NewerVersion);
    }
    let mut settings = Settings::default();
    read_display(&group(&root, "display"), &mut settings);
    read_controls(&group(&root, "controls"), &mut settings);
    read_interface(&group(&root, "interface"), &mut settings);
    let display_name_replaced = read_network(&group(&root, "network"), &mut settings);
    read_logging(&group(&root, "logging"), &mut settings);
    read_lobby(&group(&root, "lobby"), &mut settings.lobby);
    settings.clamp();
    Ok(Parsed {
        settings,
        display_name_replaced,
    })
}

/// The table of a group, or an empty one when it is missing or not a table.
fn group(table: &Table, name: &str) -> Table {
    table
        .get(name)
        .and_then(Value::as_table)
        .cloned()
        .unwrap_or_default()
}

/// An integer read as a `u32`: below 0 is 0 and above `u32::MAX` is
/// `u32::MAX`. Any other type takes the default.
fn read_u32(table: &Table, key: &str, default: u32) -> u32 {
    match table.get(key) {
        Some(Value::Integer(value)) => {
            u32::try_from((*value).clamp(0, i64::from(u32::MAX))).unwrap_or(default)
        }
        _ => default,
    }
}

fn read_bool(table: &Table, key: &str, default: bool) -> bool {
    table.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn read_string(table: &Table, key: &str, default: &str) -> String {
    table
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_string()
}

/// A string naming one of the values of an enum setting; anything else takes
/// the default.
fn read_choice<T: Copy>(table: &Table, key: &str, names: &[(&str, T)], default: T) -> T {
    let Some(text) = table.get(key).and_then(Value::as_str) else {
        return default;
    };
    names
        .iter()
        .find(|(name, _)| *name == text)
        .map_or(default, |&(_, value)| value)
}

fn read_display(table: &Table, settings: &mut Settings) {
    let display = &mut settings.display;
    display.mode = read_choice(table, "mode", &DISPLAY_MODES, display.mode);
    display.window_width = read_u32(table, "window_width", display.window_width);
    display.window_height = read_u32(table, "window_height", display.window_height);
    display.monitor = read_string(table, "monitor", &display.monitor);
    display.exclusive_width = read_u32(table, "exclusive_width", display.exclusive_width);
    display.exclusive_height = read_u32(table, "exclusive_height", display.exclusive_height);
    display.exclusive_refresh_mhz = read_u32(
        table,
        "exclusive_refresh_mhz",
        display.exclusive_refresh_mhz,
    );
    display.vsync = read_bool(table, "vsync", display.vsync);
    display.frame_cap = read_u32(table, "frame_cap", display.frame_cap);
    display.interface_scale = read_u32(table, "interface_scale", display.interface_scale);
}

fn read_controls(table: &Table, settings: &mut Settings) {
    let controls = &mut settings.controls;
    controls.pan_speed = read_u32(table, "pan_speed", controls.pan_speed);
    controls.zoom_speed = read_u32(table, "zoom_speed", controls.zoom_speed);
    controls.rotation_speed = read_u32(table, "rotation_speed", controls.rotation_speed);
    controls.edge_scrolling = read_bool(table, "edge_scrolling", controls.edge_scrolling);
    controls.camera_easing_ms = read_u32(table, "camera_easing_ms", controls.camera_easing_ms);
    controls.arrows_move_packs = read_bool(table, "arrows_move_packs", controls.arrows_move_packs);
    read_bindings(&group(table, "bindings"), &mut controls.bindings);
}

fn read_interface(table: &Table, settings: &mut Settings) {
    let interface = &mut settings.interface;
    interface.reduced_motion = read_bool(table, "reduced_motion", interface.reduced_motion);
    interface.team_patterns = read_choice(
        table,
        "team_patterns",
        &TEAM_PATTERNS,
        interface.team_patterns,
    );
    interface.health_bars = read_choice(table, "health_bars", &HEALTH_BARS, interface.health_bars);
    interface.damage_numbers = read_bool(table, "damage_numbers", interface.damage_numbers);
}

/// Reads `[network]`. Returns whether the file's display name was over the
/// limit of 24 characters: it is then not cut, and the default stays (Q74).
fn read_network(table: &Table, settings: &mut Settings) -> bool {
    let network = &mut settings.network;
    let name = read_string(table, "display_name", &network.display_name);
    let name_too_long = !is_display_name(&name);
    if !name_too_long {
        network.display_name = name;
    }
    network.relay = read_string(table, "relay", &network.relay);
    name_too_long
}

fn read_logging(table: &Table, settings: &mut Settings) {
    let logging = &mut settings.logging;
    logging.event_level = read_choice(table, "event_level", &EVENT_LEVELS, logging.event_level);
    logging.diag_level = read_choice(table, "diag_level", &DIAG_LEVELS, logging.diag_level);
    logging.log_dir = read_string(table, "log_dir", &logging.log_dir);
    logging.network_diagnostics =
        read_bool(table, "network_diagnostics", logging.network_diagnostics);
}

/// The `[lobby.*]` tables: a table that is missing, or is not a table,
/// stays `None`; within one, a key that is missing or of the wrong type is
/// `None`.
fn read_lobby(table: &Table, tables: &mut LobbyTables) {
    for (name, against_ai, mode) in LOBBY_TABLES {
        let Some(entries) = table.get(name).and_then(Value::as_table) else {
            continue;
        };
        let number = |key: &str| {
            entries
                .get(key)
                .and_then(Value::as_integer)
                .map(|value| u32::try_from(value.clamp(0, i64::from(u32::MAX))).unwrap_or(u32::MAX))
        };
        let flag = |key: &str| entries.get(key).and_then(Value::as_bool);
        let ai_builder = entries
            .get("ai_builder")
            .and_then(Value::as_str)
            .and_then(|text| {
                AI_BUILDERS
                    .iter()
                    .find(|(name, _)| *name == text)
                    .map(|&(_, builder)| builder)
            });
        let read = LobbyTable {
            walls: number("walls"),
            draft_ban: flag("draft_ban"),
            ai_builder,
            build_timer_s: number("build_timer_s"),
            last_player_timer: flag("last_player_timer"),
            starting_lp: number("starting_lp"),
            points_to_win: number("points_to_win"),
            bans_per_player: number("bans_per_player"),
            gold_per_round: number("gold_per_round"),
            packs_per_round: number("packs_per_round"),
            longest_battle_s: number("longest_battle_s"),
            starting_gold: number("starting_gold"),
        };
        let slots = if against_ai {
            &mut tables.against_ai
        } else {
            &mut tables.online
        };
        slots[mode as usize] = Some(read);
    }
}

/// One slot as the file writes it: `""` is an empty slot. `None` for text
/// that is neither.
fn read_slot(value: &Value) -> Option<Option<KeyChord>> {
    let text = value.as_str()?;
    if text.is_empty() {
        return Some(None);
    }
    KeyChord::parse(text).map(Some)
}

/// The two slots of one `[controls.bindings]` entry: an array of exactly two
/// strings, each empty or a chord.
fn read_slot_pair(value: &Value) -> Option<[Option<KeyChord>; 2]> {
    let [first, second] = value.as_array()?.as_slice() else {
        return None;
    };
    Some([read_slot(first)?, read_slot(second)?])
}

fn read_bindings(table: &Table, bindings: &mut Bindings) {
    for (name, value) in table {
        let (Some(action), Some(pair)) = (Action::from_name(name), read_slot_pair(value)) else {
            continue;
        };
        bindings.slots[action as usize] = pair;
    }
    empty_unusable_slots(bindings);
}

/// Visits every slot in table order and empties a fixed key alone and a key
/// that conflicts with a slot visited earlier.
///
/// The file does not hold the debug tools setting (it is a command-line
/// option and the kind of build, section 13.7), so conflicts are read as with
/// the setting off: a key of an action that is active only when debug tools
/// are on conflicts with nothing here (section 12.10, Q75). When the tools
/// are on, `game` then calls [`Bindings::debug_tools_switched_on`].
fn empty_unusable_slots(bindings: &mut Bindings) {
    for action in Action::ALL {
        for slot in 0..2 {
            let Some(chord) = bindings.of(action)[slot].clone() else {
                continue;
            };
            let earlier = |other: Action| other < action;
            let unusable = chord.is_fixed_alone()
                || bindings
                    .find_conflict(action, &chord, false, earlier)
                    .is_some();
            if unusable {
                bindings.slots[action as usize][slot] = None;
            }
        }
    }
}

/// A string as a TOML value, with the escaping the format needs.
fn quoted(text: &str) -> String {
    Value::String(text.to_string()).to_string()
}

/// An enum setting's value as the name the file writes for it.
fn choice<T: Copy + PartialEq>(names: &[(&str, T)], value: T) -> FileValue {
    let name = names
        .iter()
        .find(|(_, candidate)| *candidate == value)
        .map_or("", |&(name, _)| name);
    FileValue::Text(name.to_string())
}

/// One line of the file: `key = value`, and its comment, if it has one, from
/// the comment column, or after one space when the value is too long for
/// that.
fn setting_line(key: &str, value: &str, comment: &str) -> String {
    let assignment = format!("{key} = {value}");
    if comment.is_empty() {
        return format!("{assignment}\n");
    }
    let padding = COMMENT_COLUMN
        .saturating_sub(assignment.chars().count())
        .max(1);
    format!("{assignment}{}{comment}\n", " ".repeat(padding))
}

/// The comment of each key that has one in the layout of section 12.11. No
/// two groups share a key.
const COMMENTS: &[(&str, &str)] = &[
    ("mode", "# \"windowed\", \"borderless\", \"exclusive\""),
    (
        "monitor",
        "# the monitor's name as the system reports it; \"\" is the primary one",
    ),
    (
        "exclusive_width",
        "# 0 in all three: the monitor's current mode",
    ),
    (
        "frame_cap",
        "# 0 is off; otherwise 30 to 360 (1 to 29 are read as 30)",
    ),
    ("interface_scale", "# per cent, 75 to 150"),
    ("pan_speed", "# per cent, 25 to 300"),
    ("zoom_speed", "# per cent, 25 to 300"),
    ("rotation_speed", "# degrees per second, 30 to 180"),
    ("camera_easing_ms", "# 0 to 300"),
    (
        "arrows_move_packs",
        "# accessibility: the arrow keys move the selected packs on the Build screen",
    ),
    ("team_patterns", "# \"normal\", \"bold\""),
    ("health_bars", "# \"always\", \"damaged\", \"never\""),
    (
        "display_name",
        "# the first start fills in \"Player\" and four digits",
    ),
    (
        "relay",
        "# \"\" is the library's public relays; otherwise a relay URL",
    ),
    ("event_level", "# \"normal\", \"detail\""),
    ("diag_level", "# \"error\", \"warn\", \"info\", \"debug\""),
    ("log_dir", "# \"\" is the default folder"),
    (
        "walls",
        "# the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows",
    ),
    ("ai_builder", "# \"random\", \"counter\""),
    ("build_timer_s", "# 30, 60, 90, 120, 180, or 0 for No limit"),
    ("starting_lp", "# 1 to 10,000"),
    ("points_to_win", "# 2000, 3000, 5000"),
    ("bans_per_player", "# 1 to 3"),
    ("gold_per_round", "# 150, 200, 300"),
    ("packs_per_round", "# 2 to 5"),
    ("longest_battle_s", "# 90, 120, 180"),
    ("starting_gold", "# 0, 100, 200"),
];

/// One value of the settings file, as plain data: what another crate needs
/// to hand the settings on without the TOML library (the feedback file,
/// section 13.10).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FileValue {
    /// `true` or `false`.
    Bool(bool),
    /// A whole number.
    Integer(u32),
    /// Text, such as the name of an enum setting's value.
    Text(String),
    /// The two slots of a binding, `""` for an empty one.
    Slots([String; 2]),
    /// A table: `[controls.bindings]`.
    Table(Vec<(String, FileValue)>),
}

/// The groups of the settings file and their keys and values, in the order
/// and with the names and values of [`to_toml`]; `[controls.bindings]` is a
/// table under the key `bindings` of `controls`, with one entry per action
/// that differs from its default. `version` is not a group and is left out.
pub fn to_groups(settings: &Settings) -> Vec<(&'static str, Vec<(String, FileValue)>)> {
    use FileValue::{Bool, Integer, Table, Text};
    let entry = |key: &str, value: FileValue| (key.to_string(), value);
    let display = &settings.display;
    let controls = &settings.controls;
    let interface = &settings.interface;
    let network = &settings.network;
    let logging = &settings.logging;
    let defaults = Bindings::defaults();
    let bindings = Action::ALL
        .into_iter()
        .filter(|&action| controls.bindings.of(action) != defaults.of(action))
        .map(|action| {
            let [first, second] = controls
                .bindings
                .of(action)
                .clone()
                .map(|slot| slot.as_ref().map(KeyChord::to_text).unwrap_or_default());
            entry(action.name(), FileValue::Slots([first, second]))
        })
        .collect();
    vec![
        (
            "display",
            vec![
                entry("mode", choice(&DISPLAY_MODES, display.mode)),
                entry("window_width", Integer(display.window_width)),
                entry("window_height", Integer(display.window_height)),
                entry("monitor", Text(display.monitor.clone())),
                entry("exclusive_width", Integer(display.exclusive_width)),
                entry("exclusive_height", Integer(display.exclusive_height)),
                entry(
                    "exclusive_refresh_mhz",
                    Integer(display.exclusive_refresh_mhz),
                ),
                entry("vsync", Bool(display.vsync)),
                entry("frame_cap", Integer(display.frame_cap)),
                entry("interface_scale", Integer(display.interface_scale)),
            ],
        ),
        (
            "controls",
            vec![
                entry("pan_speed", Integer(controls.pan_speed)),
                entry("zoom_speed", Integer(controls.zoom_speed)),
                entry("rotation_speed", Integer(controls.rotation_speed)),
                entry("edge_scrolling", Bool(controls.edge_scrolling)),
                entry("camera_easing_ms", Integer(controls.camera_easing_ms)),
                entry("arrows_move_packs", Bool(controls.arrows_move_packs)),
                entry("bindings", Table(bindings)),
            ],
        ),
        (
            "interface",
            vec![
                entry("reduced_motion", Bool(interface.reduced_motion)),
                entry(
                    "team_patterns",
                    choice(&TEAM_PATTERNS, interface.team_patterns),
                ),
                entry("health_bars", choice(&HEALTH_BARS, interface.health_bars)),
                entry("damage_numbers", Bool(interface.damage_numbers)),
            ],
        ),
        (
            "network",
            vec![
                entry("display_name", Text(network.display_name.clone())),
                entry("relay", Text(network.relay.clone())),
            ],
        ),
        (
            "logging",
            vec![
                entry("event_level", choice(&EVENT_LEVELS, logging.event_level)),
                entry("diag_level", choice(&DIAG_LEVELS, logging.diag_level)),
                entry("log_dir", Text(logging.log_dir.clone())),
                entry("network_diagnostics", Bool(logging.network_diagnostics)),
            ],
        ),
    ]
}

/// The `[lobby.*]` tables the settings hold, as groups named
/// `lobby.online_duel` and so on, in the order of section 12.11, each with
/// the keys it has. [`to_groups`] leaves them out: they are not settings of
/// the settings screen.
pub fn lobby_groups(settings: &Settings) -> Vec<(&'static str, Vec<(String, FileValue)>)> {
    const NAMES: [&str; 6] = [
        "lobby.online_duel",
        "lobby.online_ffa",
        "lobby.online_rr",
        "lobby.ai_duel",
        "lobby.ai_ffa",
        "lobby.ai_rr",
    ];
    let tables = settings
        .lobby
        .online
        .iter()
        .chain(&settings.lobby.against_ai);
    NAMES
        .into_iter()
        .zip(tables)
        .filter_map(|(name, table)| {
            let table = table.as_ref()?;
            let number = |value: Option<u32>| value.map(FileValue::Integer);
            let flag = |value: Option<bool>| value.map(FileValue::Bool);
            let values = [
                ("walls", number(table.walls)),
                ("draft_ban", flag(table.draft_ban)),
                (
                    "ai_builder",
                    table
                        .ai_builder
                        .map(|builder| choice(&AI_BUILDERS, builder)),
                ),
                ("build_timer_s", number(table.build_timer_s)),
                ("last_player_timer", flag(table.last_player_timer)),
                ("starting_lp", number(table.starting_lp)),
                ("points_to_win", number(table.points_to_win)),
                ("bans_per_player", number(table.bans_per_player)),
                ("gold_per_round", number(table.gold_per_round)),
                ("packs_per_round", number(table.packs_per_round)),
                ("longest_battle_s", number(table.longest_battle_s)),
                ("starting_gold", number(table.starting_gold)),
            ];
            let entries = values
                .into_iter()
                .filter_map(|(key, value)| Some((key.to_string(), value?)))
                .collect();
            Some((name, entries))
        })
        .collect()
}

/// A value as the file writes it; a table is written by [`to_toml`].
fn written(value: &FileValue) -> String {
    match value {
        FileValue::Bool(value) => value.to_string(),
        FileValue::Integer(value) => value.to_string(),
        FileValue::Text(text) => quoted(text),
        FileValue::Slots([first, second]) => format!("[{}, {}]", quoted(first), quoted(second)),
        FileValue::Table(_) => String::new(),
    }
}

/// The text of the settings file for these settings, in the layout of
/// section 12.11: the groups, keys and values of [`to_groups`], each key
/// with its comment. `[controls.bindings]` holds one entry per action that
/// differs from its default.
pub fn to_toml(settings: &Settings) -> String {
    let comment_of = |key: &str| {
        let found = COMMENTS.iter().find(|(name, _)| *name == key);
        found.map_or("", |&(_, comment)| comment)
    };
    let mut text = format!("version = {FILE_VERSION}\n");
    for (group, entries) in to_groups(settings)
        .into_iter()
        .chain(lobby_groups(settings))
    {
        text.push_str(&format!("\n[{group}]\n"));
        for (key, value) in &entries {
            let FileValue::Table(bindings) = value else {
                text.push_str(&setting_line(key, &written(value), comment_of(key)));
                continue;
            };
            text.push_str(&format!(
                "\n{:<COMMENT_COLUMN$}# one entry per action that differs from its default\n",
                format!("[{group}.{key}]")
            ));
            text.push_str("# \"build.rotate\" = [\"KeyR\", \"\"]\n");
            for (action, slots) in bindings {
                text.push_str(&setting_line(&quoted(action), &written(slots), ""));
            }
        }
    }
    text
}

/// Where `settings.toml` lives: the per-user configuration folder for the
/// application name `mech-game`. `None` when the system gives no such folder.
/// The path contains the user's name, so it is never logged, sent or shown
/// (HR7).
pub fn default_path() -> Option<PathBuf> {
    let directories = ProjectDirs::from("", "", APPLICATION_NAME)?;
    Some(directories.config_dir().join(FILE_NAME))
}

/// The defaults after a file that cannot be used was set aside.
fn reset_to_defaults(path: &Path, reason: ResetReason) -> Loaded {
    set_aside(path);
    Loaded {
        settings: Settings::default(),
        first_start: false,
        reset: Some(reason),
        display_name_replaced: false,
    }
}

/// Renames the unusable file to `settings.toml.bad` in its folder, replacing
/// an older one. A failure is only a warning, which names no path (HR7).
fn set_aside(path: &Path) {
    let bad_path = path.with_file_name(BAD_FILE_NAME);
    let _ = fs::remove_file(&bad_path);
    if fs::rename(path, &bad_path).is_err() {
        tracing::warn!("the unusable settings file could not be set aside");
    }
}

/// Loads the settings at start. A missing file gives the defaults and
/// `first_start`. A file that cannot be used is renamed `settings.toml.bad`
/// (replacing an older one) and gives the defaults and the reason. A file
/// whose display name is too long is used, with the default name and
/// `display_name_replaced`.
pub fn load(path: &Path) -> Loaded {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Loaded {
                settings: Settings::default(),
                first_start: true,
                reset: None,
                display_name_replaced: false,
            };
        }
        Err(_) => return reset_to_defaults(path, ResetReason::Unreadable),
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return reset_to_defaults(path, ResetReason::Unreadable);
    };
    match parse_noting(&text) {
        Ok(parsed) => Loaded {
            settings: parsed.settings,
            first_start: false,
            reset: None,
            display_name_replaced: parsed.display_name_replaced,
        },
        Err(FileError::NotToml) => reset_to_defaults(path, ResetReason::Unreadable),
        Err(FileError::NewerVersion) => reset_to_defaults(path, ResetReason::NewerVersion),
    }
}

/// Writes the settings file, creating its folder if needed. The text goes to
/// a temporary file next to it, which then replaces it, so that a crash
/// leaves no half a file.
pub fn save(settings: &Settings, path: &Path) -> std::io::Result<()> {
    if let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        fs::create_dir_all(folder)?;
    }
    let temporary_path = path.with_file_name(TEMPORARY_FILE_NAME);
    fs::write(&temporary_path, to_toml(settings))?;
    let renamed = fs::rename(&temporary_path, path);
    if renamed.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    renamed
}
