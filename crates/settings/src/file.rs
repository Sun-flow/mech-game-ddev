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
    AiLevel, DiagLevel, DisplayMode, EventLevel, FILE_VERSION, HealthBars, LobbyMode, LobbyTable,
    LobbyTables, Settings, TeamPatterns, is_display_name,
};

/// The name of the temporary file a save is written to before it replaces the
/// settings file.
const TEMPORARY_FILE_NAME: &str = "settings.toml.tmp";

/// The column the comment of a line starts in, in the layout of section 12.11.
const COMMENT_COLUMN: usize = 29;

/// A type one key of the settings file holds: how a value of it is read from
/// the file and handed on as plain data.
trait Stored: Sized {
    /// The value that a value of the file gives; `None` when that has
    /// another type or names none of the setting's values, and the key then
    /// keeps what it had.
    fn read(value: &Value) -> Option<Self>;

    /// The value as plain data; `None` for a key its table leaves out.
    fn stored(&self) -> Option<FileValue>;
}

/// An integer read as a `u32`: below 0 is 0 and above `u32::MAX` is
/// `u32::MAX`.
impl Stored for u32 {
    fn read(value: &Value) -> Option<u32> {
        let number = value.as_integer()?.clamp(0, i64::from(u32::MAX));
        u32::try_from(number).ok()
    }

    fn stored(&self) -> Option<FileValue> {
        Some(FileValue::Integer(*self))
    }
}

impl Stored for bool {
    fn read(value: &Value) -> Option<bool> {
        value.as_bool()
    }

    fn stored(&self) -> Option<FileValue> {
        Some(FileValue::Bool(*self))
    }
}

impl Stored for String {
    fn read(value: &Value) -> Option<String> {
        value.as_str().map(str::to_string)
    }

    fn stored(&self) -> Option<FileValue> {
        Some(FileValue::Text(self.clone()))
    }
}

/// A key of a `[lobby.*]` table, which the table may lack: a value of the
/// wrong type reads as a missing key, and a missing key is not written.
impl<T: Stored> Stored for Option<T> {
    fn read(value: &Value) -> Option<Option<T>> {
        T::read(value).map(Some)
    }

    fn stored(&self) -> Option<FileValue> {
        self.as_ref().and_then(T::stored)
    }
}

/// An enum setting, written as a string naming one of its values.
trait Choice: Copy + PartialEq + 'static {
    /// The names of the values in the file.
    const NAMES: &'static [(&'static str, Self)];
}

/// A string naming one of the values; any other string is no value.
impl<T: Choice> Stored for T {
    fn read(value: &Value) -> Option<T> {
        let text = value.as_str()?;
        let named = T::NAMES.iter().find(|(name, _)| *name == text);
        named.map(|&(_, choice)| choice)
    }

    fn stored(&self) -> Option<FileValue> {
        let named = T::NAMES.iter().find(|(_, choice)| choice == self);
        let name = named.map_or("", |&(name, _)| name);
        Some(FileValue::Text(name.to_string()))
    }
}

/// Gives each enum setting the names of its values in the file.
macro_rules! choices {
    ($($choice:ident: $($name:literal = $value:ident),+;)+) => {
        $(impl Choice for $choice {
            const NAMES: &'static [(&'static str, $choice)] = &[$(($name, $choice::$value)),+];
        })+
    };
}

choices! {
    DisplayMode: "windowed" = Windowed, "borderless" = Borderless, "exclusive" = Exclusive;
    TeamPatterns: "normal" = Normal, "bold" = Bold;
    HealthBars: "always" = Always, "damaged" = Impaired, "never" = Never;
    EventLevel: "normal" = Normal, "detail" = Detail;
    AiLevel: "easy" = Easy, "medium" = Medium, "hard" = Hard;
    DiagLevel: "error" = Error, "warn" = Warn, "info" = Info, "debug" = Debug;
}

/// `[controls.bindings]`: a table with one entry per action that differs
/// from its default. Anything but a table leaves the defaults.
impl Stored for Bindings {
    fn read(value: &Value) -> Option<Bindings> {
        let mut bindings = Bindings::defaults();
        read_bindings(value.as_table()?, &mut bindings);
        Some(bindings)
    }

    fn stored(&self) -> Option<FileValue> {
        Some(FileValue::Table(changed_bindings(self)))
    }
}

/// One key of a table of the settings file: its name, its comment in the
/// layout of section 12.11 (empty for a key without one), and how its value
/// is read into and taken from the `S` that holds it. Reading, writing and
/// the plain-data form all go through the same row.
struct Key<S> {
    name: &'static str,
    comment: &'static str,
    /// Takes the file's value, if it is one the key allows.
    read: fn(&mut S, &Value),
    /// The value as plain data; `None` for a key the table leaves out.
    stored: fn(&S) -> Option<FileValue>,
}

/// A table of [`Key`]s, one row each: `"name" => field;`, or
/// `"name" => field, "# comment";` where the layout has a comment.
macro_rules! keys {
    ($($name:literal => $($field:ident).+ $(, $comment:literal)?;)+) => {
        &[$(Key {
            name: $name,
            comment: concat!($($comment)?),
            read: |holder, value| {
                if let Some(read) = Stored::read(value) {
                    holder.$($field).+ = read;
                }
            },
            stored: |holder| holder.$($field).+.stored(),
        }),+]
    };
}

/// The keys of `[display]`, `[controls]`, `[interface]`, `[network]` and
/// `[logging]`, each in the file's order with the comments of section 12.11.
const DISPLAY: &[Key<Settings>] = keys! {
    "mode" => display.mode, "# \"windowed\", \"borderless\", \"exclusive\"";
    "window_width" => display.window_width;
    "window_height" => display.window_height;
    "monitor" => display.monitor, "# the monitor's name as the system reports it; \"\" is the primary one";
    "exclusive_width" => display.exclusive_width, "# 0 in all three: the monitor's current mode";
    "exclusive_height" => display.exclusive_height;
    "exclusive_refresh_mhz" => display.exclusive_refresh_mhz;
    "vsync" => display.vsync;
    "frame_cap" => display.frame_cap, "# 0 is off; otherwise 30 to 360 (1 to 29 are read as 30)";
    "interface_scale" => display.interface_scale, "# per cent, 75 to 150";
};

const CONTROLS: &[Key<Settings>] = keys! {
    "pan_speed" => controls.pan_speed, "# per cent, 25 to 300";
    "zoom_speed" => controls.zoom_speed, "# per cent, 25 to 300";
    "rotation_speed" => controls.rotation_speed, "# degrees per second, 30 to 180";
    "edge_scrolling" => controls.edge_scrolling;
    "camera_easing_ms" => controls.camera_easing_ms, "# 0 to 300";
    "arrows_move_packs" => controls.arrows_move_packs, "# accessibility: the arrow keys move the selected packs on the Build screen";
    "bindings" => controls.bindings;
};

const INTERFACE: &[Key<Settings>] = keys! {
    "reduced_motion" => interface.reduced_motion;
    "team_patterns" => interface.team_patterns, "# \"normal\", \"bold\"";
    "health_bars" => interface.health_bars, "# \"always\", \"damaged\", \"never\"";
    "damage_numbers" => interface.damage_numbers;
    "pack_names" => interface.pack_names, "# the Build screen writes each pack's name above it";
    "timer_alert" => interface.timer_alert, "# the large countdown for a timer's last 15 seconds";
    "tutorial_seen" => interface.tutorial_seen, "# the main menu no longer offers the tutorial";
};

const NETWORK: &[Key<Settings>] = keys! {
    "display_name" => network.display_name, "# the first start fills in \"Player\" and four digits";
    "relay" => network.relay, "# \"\" is the library's public relays; otherwise a relay URL";
    "share_matches" => network.share_matches, "# send each finished match, without names, to the game's developers";
    "share_asked" => network.share_asked, "# the Game over screen no longer asks about share_matches";
};

const LOGGING: &[Key<Settings>] = keys! {
    "event_level" => logging.event_level, "# \"normal\", \"detail\"";
    "diag_level" => logging.diag_level, "# \"error\", \"warn\", \"info\", \"debug\"";
    "log_dir" => logging.log_dir, "# \"\" is the default folder";
    "network_diagnostics" => logging.network_diagnostics;
};

/// The groups of the settings file in its order (section 12.11), each with
/// its keys in theirs. No two groups share a key.
const GROUPS: [(&str, &[Key<Settings>]); 5] = [
    ("display", DISPLAY),
    ("controls", CONTROLS),
    ("interface", INTERFACE),
    ("network", NETWORK),
    ("logging", LOGGING),
];

/// The keys of `[lobby]` itself (section 12.11, R19.2). The `[lobby.*]`
/// tables under it follow it in the file.
const LOBBY: &[Key<Settings>] = keys! {
    "ai_level" => lobby.ai_level, "# \"easy\", \"medium\", \"hard\": the level a new AI seat starts at";
};

/// The name of the group `[lobby]`.
const LOBBY_GROUP: &str = "lobby";

/// The keys of a `[lobby.*]` table in the file's order (section 12.11,
/// A142).
const LOBBY_KEYS: &[Key<LobbyTable>] = keys! {
    "walls" => walls, "# the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows";
    "draft_ban" => draft_ban;
    "build_timer_s" => build_timer_s, "# 30, 60, 90, 120, 180, or 0 for No limit";
    "last_player_timer" => last_player_timer;
    "starting_lp" => starting_lp, "# 1 to 10,000";
    "points_to_win" => points_to_win, "# 2000, 3000, 5000";
    "bans_per_player" => bans_per_player, "# 1 to 3";
    "gold_per_round" => gold_per_round, "# 150, 200, 300";
    "packs_per_round" => packs_per_round, "# 2 to 5";
    "longest_battle_s" => longest_battle_s, "# 180, 240, 360";
    "starting_gold" => starting_gold, "# 0, 100, 200";
    "cards" => cards, "# reinforcement cards (R20.1)";
};

/// One `[lobby.*]` table (section 12.11, A142): its name under `[lobby]`,
/// its name as a group, whether it is a lobby against the AI, and its mode.
struct LobbyKind {
    name: &'static str,
    group: &'static str,
    against_ai: bool,
    mode: LobbyMode,
}

/// A [`LobbyKind`], whose group name is `lobby.` and its name.
macro_rules! lobby_kind {
    ($name:literal, $against_ai:literal, $mode:ident) => {
        LobbyKind {
            name: $name,
            group: concat!("lobby.", $name),
            against_ai: $against_ai,
            mode: LobbyMode::$mode,
        }
    };
}

/// The `[lobby.*]` tables in the file's order.
const LOBBY_KINDS: [LobbyKind; 6] = [
    lobby_kind!("online_duel", false, Duel),
    lobby_kind!("online_ffa", false, Ffa),
    lobby_kind!("online_rr", false, Rr),
    lobby_kind!("ai_duel", true, Duel),
    lobby_kind!("ai_ffa", true, Ffa),
    lobby_kind!("ai_rr", true, Rr),
];

impl LobbyKind {
    /// Where the settings hold this table.
    fn of<'a>(&self, tables: &'a LobbyTables) -> &'a Option<LobbyTable> {
        let slots = if self.against_ai {
            &tables.against_ai
        } else {
            &tables.online
        };
        &slots[self.mode as usize]
    }

    /// [`LobbyKind::of`], to write the table.
    fn of_mut<'a>(&self, tables: &'a mut LobbyTables) -> &'a mut Option<LobbyTable> {
        let slots = if self.against_ai {
            &mut tables.against_ai
        } else {
            &mut tables.online
        };
        &mut slots[self.mode as usize]
    }
}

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
    /// Its `version` is higher than [`FILE_VERSION`].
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
    for (name, keys) in &GROUPS {
        read_keys(&group(&root, name), keys, &mut settings);
    }
    // A display name over the limit is not cut: `clamp` puts the default in
    // its place (Q74).
    let display_name_replaced = !is_display_name(&settings.network.display_name);
    let lobby = group(&root, LOBBY_GROUP);
    read_keys(&lobby, LOBBY, &mut settings);
    read_lobby(&lobby, &mut settings.lobby);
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

/// Reads the keys of one table of the file into what holds them: a value
/// of the wrong type, or a missing key, leaves what the key had.
fn read_keys<S>(table: &Table, keys: &[Key<S>], holder: &mut S) {
    for key in keys {
        if let Some(value) = table.get(key.name) {
            (key.read)(holder, value);
        }
    }
}

/// The `[lobby.*]` tables: a table that is missing, or is not a table,
/// stays `None`; within one, a key that is missing or of the wrong type is
/// `None`.
fn read_lobby(table: &Table, tables: &mut LobbyTables) {
    for kind in &LOBBY_KINDS {
        let Some(entries) = table.get(kind.name).and_then(Value::as_table) else {
            continue;
        };
        let mut read = LobbyTable::default();
        read_keys(entries, LOBBY_KEYS, &mut read);
        *kind.of_mut(tables) = Some(read);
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
        // Section 12.10: `build.refund` was called `build.sell` until
        // package 71, and a file with the old name is read as naming it.
        let name = match name.as_str() {
            "build.sell" if !table.contains_key("build.refund") => "build.refund",
            name => name,
        };
        let (Some(action), Some(pair)) = (Action::from_name(name), read_slot_pair(value)) else {
            continue;
        };
        bindings.slots[action as usize] = pair;
    }
    // `build.sell_pack` is newer than files players have: its default gives
    // way to a key such a file gives another action (section 12.10).
    let sell = Action::BuildSellPack;
    if !table.contains_key(sell.name())
        && let Some(chord) = bindings.of(sell)[0].clone()
        && bindings
            .find_conflict(sell, &chord, false, |_| true)
            .is_some()
    {
        bindings.slots[sell as usize][0] = None;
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

/// One line of a table as it is written: the key, its value and its
/// comment.
type Line = (&'static str, FileValue, &'static str);

/// The lines of a table: every key that `holder` has a value for.
fn lines_of<S>(keys: &[Key<S>], holder: &S) -> Vec<Line> {
    keys.iter()
        .filter_map(|key| Some((key.name, (key.stored)(holder)?, key.comment)))
        .collect()
}

/// The groups of the settings file with their lines, in the file's order.
fn group_lines(settings: &Settings) -> Vec<(&'static str, Vec<Line>)> {
    GROUPS
        .iter()
        .map(|(name, keys)| (*name, lines_of(keys, settings)))
        .collect()
}

/// `[lobby]` and the `[lobby.*]` tables the settings hold with their lines,
/// in the file's order.
fn lobby_lines(settings: &Settings) -> Vec<(&'static str, Vec<Line>)> {
    let tables = LOBBY_KINDS.iter().filter_map(|kind| {
        let table = kind.of(&settings.lobby).as_ref()?;
        Some((kind.group, lines_of(LOBBY_KEYS, table)))
    });
    std::iter::once((LOBBY_GROUP, lines_of(LOBBY, settings)))
        .chain(tables)
        .collect()
}

/// Tables as plain data: their keys and values, without the comments.
fn without_comments(
    tables: Vec<(&'static str, Vec<Line>)>,
) -> Vec<(&'static str, Vec<(String, FileValue)>)> {
    let plain = |lines: Vec<Line>| {
        lines
            .into_iter()
            .map(|(key, value, _)| (key.to_string(), value))
            .collect()
    };
    tables
        .into_iter()
        .map(|(name, lines)| (name, plain(lines)))
        .collect()
}

/// The entries of `[controls.bindings]`: one per action that differs from
/// its default, in table order, each with its two slots.
fn changed_bindings(bindings: &Bindings) -> Vec<(String, FileValue)> {
    let defaults = Bindings::defaults();
    Action::ALL
        .into_iter()
        .filter(|&action| bindings.of(action) != defaults.of(action))
        .map(|action| {
            let [first, second] = bindings
                .of(action)
                .clone()
                .map(|slot| slot.as_ref().map(KeyChord::to_text).unwrap_or_default());
            (action.name().to_string(), FileValue::Slots([first, second]))
        })
        .collect()
}

/// The groups of the settings file and their keys and values, in the order
/// and with the names and values of [`to_toml`]; `[controls.bindings]` is a
/// table under the key `bindings` of `controls`, with one entry per action
/// that differs from its default. `version` is not a group and is left out.
pub fn to_groups(settings: &Settings) -> Vec<(&'static str, Vec<(String, FileValue)>)> {
    without_comments(group_lines(settings))
}

/// `[lobby]` and the `[lobby.*]` tables the settings hold, as groups named
/// `lobby`, `lobby.online_duel` and so on, in the order of section 12.11,
/// each with the keys it has. [`to_groups`] leaves them out: they are not settings of
/// the settings screen.
pub fn lobby_groups(settings: &Settings) -> Vec<(&'static str, Vec<(String, FileValue)>)> {
    without_comments(lobby_lines(settings))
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
/// section 12.11: the groups, keys and values of [`to_groups`], then those
/// of [`lobby_groups`], each key with its comment. `[controls.bindings]`
/// holds one entry per action that differs from its default.
pub fn to_toml(settings: &Settings) -> String {
    let mut text = format!("version = {FILE_VERSION}\n");
    for (group, lines) in group_lines(settings)
        .into_iter()
        .chain(lobby_lines(settings))
    {
        text.push_str(&format!("\n[{group}]\n"));
        for (key, value, comment) in &lines {
            let FileValue::Table(bindings) = value else {
                text.push_str(&setting_line(key, &written(value), comment));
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
/// leaves no half a file. When the write or the replacing fails, the
/// temporary file is removed and the settings file stays as it was (Q391).
pub fn save(settings: &Settings, path: &Path) -> std::io::Result<()> {
    if let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        fs::create_dir_all(folder)?;
    }
    let temporary_path = path.with_file_name(TEMPORARY_FILE_NAME);
    // Section 13.1 (Q391): a write or a rename that fails leaves no
    // temporary file behind. `gamelog` writes its files the same way, but
    // `settings` may depend on no crate of ours (section 5.1), so the rule
    // is written here too.
    let written = fs::write(&temporary_path, to_toml(settings))
        .and_then(|()| fs::rename(&temporary_path, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    written
}
