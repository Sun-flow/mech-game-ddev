//! The feedback file (SPECS.md sections 10.14 and 13.10).
//!
//! The type is plain data. `game` collects the answers of the Feedback
//! screen; `gamelog` reads the chosen files, builds the file and writes it
//! as one JSON object whose fields come in the order of section 13.10 (the
//! order of the fields below); `mech-harness feedback` reads one back. A
//! feedback file never holds the display name, chat text, the relay
//! address, the log folder or any full path (HR7, LG6).
//!
//! The game writes format 2, of the three forms (A200). A file of format 1,
//! from a build before 0.7.0, is still read: it has no `form`, `enjoyed`,
//! `frustrated`, `too_strong` or `too_weak`.
//!
//! The `code()` and `ALL` of each enum of codes come from `word_enum!`
//! (`words.rs`).

use std::fmt;

use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sim::UnitKind;

use crate::event::Os;
use crate::hash::{MatchId, from_hex};
use crate::words::word_enum;

/// `format`: the version of the feedback file's layout that the game
/// writes, of the three forms (A200).
pub const FORMAT: u32 = 2;

/// `format` of a file written by a build before 0.7.0, which is still read.
pub const FORMAT_BEFORE_FORMS: u32 = 1;

word_enum! {
    serde
    /// The form a feedback file was saved from, written as `form`, in the
    /// order of the screen (section 10.14).
    #[derive(PartialOrd, Ord)]
    FeedbackForm: code {
        /// "Your experience".
        Experience = "experience",
        /// "Balance and units".
        Balance = "balance",
        /// "Report a problem".
        Problem = "problem",
    }
}

word_enum! {
    serde
    /// `kind` (sections 10.14 and 13.10). The first four are the About
    /// choices of the problem form, in its order; then the experience
    /// form's and the balance form's; the last four are written only by
    /// builds before 0.7.0 (format 1), as `BAL` also was.
    #[derive(PartialOrd, Ord)]
    FeedbackKind: code {
        /// "Bug".
        Bug = "BUG",
        /// "Crash or freeze".
        Crash = "CRASH",
        /// "Connection or results".
        Net = "NET",
        /// "Slow or stuttering".
        Perf = "PERF",
        /// The form "Your experience".
        Experience = "EXP",
        /// The form "Balance and units"; "Balance" in format 1.
        Balance = "BAL",
        /// "Feel": controls, camera, pace.
        Feel = "FEEL",
        /// "Interface".
        Interface = "UX",
        /// "Idea".
        Idea = "IDEA",
        /// "General".
        General = "GEN",
    }
}

word_enum! {
    serde
    /// How bad a problem is, written as `severity`, in the order of the
    /// form; "Not sure" is `null`.
    #[derive(PartialOrd, Ord)]
    Severity: code {
        /// "Can't play".
        Sev1 = "sev1",
        /// "Wrong, but I can play".
        Sev2 = "sev2",
        /// "A problem with a way round".
        Sev3 = "sev3",
        /// "Only looks wrong".
        Sev4 = "sev4",
    }
}

word_enum! {
    serde
    /// Where it happened, written as `screen`, in the order of the form.
    #[derive(PartialOrd, Ord)]
    FeedbackScreen: code {
        /// "Main menu".
        MainMenu = "main_menu",
        /// "Lobby".
        Lobby = "lobby",
        /// "Draft/ban".
        DraftBan = "draft_ban",
        /// "Build".
        Build = "build",
        /// "Battle".
        Battle = "battle",
        /// "Round result".
        Result = "result",
        /// "Game over".
        GameOver = "game_over",
        /// "Settings".
        Settings = "settings",
        /// "Replay".
        Replay = "replay",
        /// "Somewhere else".
        Other = "other",
        /// "The whole game".
        All = "all",
    }
}

word_enum! {
    serde
    /// How often it happens, written as `repeats`, in the order of the form.
    #[derive(PartialOrd, Ord)]
    Repeats: code {
        /// "Every time".
        Always = "always",
        /// "Sometimes".
        Sometimes = "sometimes",
        /// "Once".
        Once = "once",
        /// "Not tried again".
        NotTried = "not_tried",
    }
}

/// Declares the ratings from one list, in the order of section 13.10: the
/// struct's fields, which are their keys in the file, and the ways to go
/// through them in that order.
macro_rules! ratings {
    ($($(#[$meta:meta])* $name:ident,)+) => {
        /// The six ratings, each 1 to 5 or `None` for "Skip" (B0.5), in the
        /// order of section 13.10.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
        pub struct Ratings {
            $($(#[$meta])* pub $name: Option<u8>,)+
        }

        impl Ratings {
            /// The names of the six ratings, in the order of section 13.10.
            pub const NAMES: [&'static str; 6] = [$(stringify!($name)),+];

            /// The six ratings in the order of [`Ratings::NAMES`].
            pub fn values(&self) -> [Option<u8>; 6] {
                [$(self.$name),+]
            }

            /// The rating of row `index` of [`Ratings::NAMES`]; nothing for
            /// another index.
            pub fn set(&mut self, index: usize, value: Option<u8>) {
                if let Some(slot) = [$(&mut self.$name),+].into_iter().nth(index) {
                    *slot = value;
                }
            }
        }
    };
}

ratings! {
    /// "Balance".
    balance,
    /// "Feel".
    feel,
    /// "Interface".
    interface,
    /// "Look".
    look,
    /// "Performance".
    performance,
    /// "Fun".
    fun,
}

word_enum! {
    serde
    /// The graphics interface in use, written as `graphics_backend`.
    GraphicsBackend: code {
        /// Vulkan.
        Vulkan = "vulkan",
        /// Direct3D 12.
        Dx12 = "dx12",
        /// OpenGL.
        Gl = "gl",
        /// No graphics device was made.
        None = "none",
    }
}

word_enum! {
    serde
    /// The kind of an attached file, written as its `type`, and named on the
    /// form by its kind ("Event log", and so on).
    #[derive(PartialOrd, Ord)]
    AttachmentType: code {
        /// An event log, `events-YYYYMMDD-INSTANCE.jsonl`.
        Events = "events",
        /// A diagnostics log, `diag-YYYYMMDD-INSTANCE.log`.
        Diagnostics = "diagnostics",
        /// A match file, `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm`.
        Match = "match",
        /// A mismatch report, `mismatch-XXXXXXXX-rN-aM.json`.
        Report = "report",
    }
}

/// How an attached file's content is written.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Encoding {
    /// As text.
    Text,
    /// As hexadecimal digits: a match file.
    Hex,
}

/// One attached file.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Attachment {
    /// The file name only.
    pub name: String,
    /// What kind of file it is.
    #[serde(rename = "type")]
    pub kind: AttachmentType,
    /// Its size on disk.
    pub bytes: u64,
    /// Whether it was cut to its last 4 MiB.
    pub truncated: bool,
    /// How `content` is written.
    pub encoding: Encoding,
    /// The file's content: text, or hexadecimal digits for a match file.
    pub content: String,
}

/// A value of the settings file, as plain data.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SettingValue {
    /// `true` or `false`.
    Bool(bool),
    /// A whole number.
    Integer(i64),
    /// Text.
    Text(String),
    /// A list, such as the two slots of a binding.
    List(Vec<SettingValue>),
    /// A table, such as `[controls.bindings]`.
    Table(SettingsTable),
}

/// Keys and their values, in the order of the settings file. Written as a
/// JSON object whose keys keep that order.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct SettingsTable(pub Vec<(String, SettingValue)>);

/// Section 13.10: the feedback file. Its fields are written in this order.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FeedbackFile {
    /// `format`: 2, or 1 for a file of a build before 0.7.0.
    pub format: u32,
    /// `game_version`.
    pub game_version: String,
    /// `form`: the form it was saved from; `None`, and not written, in
    /// format 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<FeedbackForm>,
    /// `created`: the UTC time of the save, RFC 3339 with milliseconds.
    pub created: String,
    /// `os`.
    pub os: Os,
    /// `graphics_backend`.
    pub graphics_backend: GraphicsBackend,
    /// `instance`: the instance name.
    pub instance: String,
    /// `kind`: `EXP`, `BAL`, or the About choice of a problem.
    pub kind: FeedbackKind,
    /// `severity`: `None` unless `kind` is a problem.
    pub severity: Option<Severity>,
    /// `screen`.
    pub screen: FeedbackScreen,
    /// `repeats`: `None` unless `kind` is a problem.
    pub repeats: Option<Repeats>,
    /// `ratings`.
    pub ratings: Ratings,
    /// `match`: the match of the offered files, as 32 hexadecimal digits.
    #[serde(rename = "match", with = "optional_match_id")]
    pub match_id: Option<MatchId>,
    /// `round`: the round in progress, or the last one played, in that
    /// match.
    pub round: Option<u32>,
    /// `after_crash`: saved from the crash offer.
    pub after_crash: bool,
    /// `details`: the text section 10.14 writes under this name for the
    /// form.
    pub details: String,
    /// `wanted`: likewise.
    pub wanted: String,
    /// `enjoyed`: the experience form's first text; `""` on the other
    /// forms and in format 1.
    #[serde(default)]
    pub enjoyed: String,
    /// `frustrated`: the experience form's second text; `""` on the other
    /// forms and in format 1.
    #[serde(default)]
    pub frustrated: String,
    /// `too_strong`: the balance form's ticked kinds, as kind identifiers
    /// in the order of section 12.1; empty on the other forms and in
    /// format 1.
    #[serde(default, with = "kind_list")]
    pub too_strong: Vec<UnitKind>,
    /// `too_weak`: likewise.
    #[serde(default, with = "kind_list")]
    pub too_weak: Vec<UnitKind>,
    /// `settings`: the settings in effect, by group and key, without
    /// `display_name`, `relay` and `log_dir`; `None` when not ticked.
    pub settings: Option<SettingsTable>,
    /// `files`: the ticked files, in the order shown on the form.
    pub files: Vec<Attachment>,
}

impl FeedbackKind {
    /// Whether this is one of the four problems, for which How bad and How
    /// often apply.
    pub fn is_problem(self) -> bool {
        matches!(
            self,
            FeedbackKind::Bug | FeedbackKind::Crash | FeedbackKind::Net | FeedbackKind::Perf
        )
    }
}

impl SettingsTable {
    /// The value of a key, if the table has it.
    pub fn get(&self, key: &str) -> Option<&SettingValue> {
        self.0
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }
}

impl FeedbackFile {
    /// Whether the file keeps the rules of section 13.10 that its type does
    /// not hold by itself: ratings 1 to 5, an attached match file in
    /// hexadecimal, and the rules of its format ([`FeedbackFile::fits_its_form`]).
    /// A file read back that breaks one is unreadable.
    pub fn is_sound(&self) -> bool {
        let ratings_in_range = self
            .ratings
            .values()
            .into_iter()
            .flatten()
            .all(|rating| (1..=5).contains(&rating));
        let encodings_fit = self.files.iter().all(|file| {
            let hex = file.encoding == Encoding::Hex;
            hex == (file.kind == AttachmentType::Match)
                && (!hex || from_hex(&file.content).is_some())
        });
        ratings_in_range && encodings_fit && self.fits_its_form()
    }

    /// The rules of the file's format. Format 2: `form` is there and
    /// `kind` is its kind; `severity` and `repeats` are `null` unless the
    /// form is `problem`; the ratings are all `null`, and `enjoyed` and
    /// `frustrated` empty, unless it is `experience`; `too_strong` and
    /// `too_weak` are empty unless it is `balance`, and hold each kind once
    /// in the order of section 12.1. Format 1: no `form`, none of the four
    /// new fields, a `kind` of that format, and `severity` and `repeats`
    /// `null` for what is not a problem.
    fn fits_its_form(&self) -> bool {
        let problem_fields_null = self.severity.is_none() && self.repeats.is_none();
        let no_ratings = self.ratings == Ratings::default();
        let no_experience_texts = self.enjoyed.is_empty() && self.frustrated.is_empty();
        let no_kinds = self.too_strong.is_empty() && self.too_weak.is_empty();
        let in_order = |kinds: &[UnitKind]| kinds.windows(2).all(|pair| pair[0] < pair[1]);
        match (self.format, self.form) {
            (FORMAT, Some(FeedbackForm::Experience)) => {
                self.kind == FeedbackKind::Experience && problem_fields_null && no_kinds
            }
            (FORMAT, Some(FeedbackForm::Balance)) => {
                self.kind == FeedbackKind::Balance
                    && problem_fields_null
                    && no_ratings
                    && no_experience_texts
                    && in_order(&self.too_strong)
                    && in_order(&self.too_weak)
            }
            (FORMAT, Some(FeedbackForm::Problem)) => {
                self.kind.is_problem() && no_ratings && no_experience_texts && no_kinds
            }
            (FORMAT_BEFORE_FORMS, None) => {
                self.kind != FeedbackKind::Experience
                    && (self.kind.is_problem() || problem_fields_null)
                    && no_experience_texts
                    && no_kinds
            }
            _ => false,
        }
    }
}

impl Serialize for SettingValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            SettingValue::Bool(value) => serializer.serialize_bool(*value),
            SettingValue::Integer(value) => serializer.serialize_i64(*value),
            SettingValue::Text(value) => serializer.serialize_str(value),
            SettingValue::List(values) => {
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    sequence.serialize_element(value)?;
                }
                sequence.end()
            }
            SettingValue::Table(table) => table.serialize(serializer),
        }
    }
}

impl Serialize for SettingsTable {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Reads a settings value of any JSON kind but a fraction or `null`.
struct SettingValueVisitor;

impl<'de> Visitor<'de> for SettingValueVisitor {
    type Value = SettingValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a settings value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<SettingValue, E> {
        Ok(SettingValue::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<SettingValue, E> {
        Ok(SettingValue::Integer(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<SettingValue, E> {
        i64::try_from(value)
            .map(SettingValue::Integer)
            .map_err(|_| E::custom("a number too large for a setting"))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<SettingValue, E> {
        Ok(SettingValue::Text(value.to_string()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<SettingValue, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = sequence.next_element()? {
            values.push(value);
        }
        Ok(SettingValue::List(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<SettingValue, A::Error> {
        SettingsTableVisitor.visit_map(map).map(SettingValue::Table)
    }
}

impl<'de> Deserialize<'de> for SettingValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<SettingValue, D::Error> {
        deserializer.deserialize_any(SettingValueVisitor)
    }
}

/// Reads a JSON object into a table, keeping the order of its keys.
struct SettingsTableVisitor;

impl<'de> Visitor<'de> for SettingsTableVisitor {
    type Value = SettingsTable;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a table of settings")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<SettingsTable, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry::<String, SettingValue>()? {
            entries.push(entry);
        }
        Ok(SettingsTable(entries))
    }
}

impl<'de> Deserialize<'de> for SettingsTable {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<SettingsTable, D::Error> {
        deserializer.deserialize_map(SettingsTableVisitor)
    }
}

/// `match` as 32 hexadecimal digits, or `null`. Upper-case digits are read
/// too.
mod optional_match_id {
    use serde::{Deserialize, Deserializer, Serializer, de};

    use crate::hash::{MatchId, from_hex, to_hex};

    pub(crate) fn serialize<S: Serializer>(
        match_id: &Option<MatchId>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match match_id {
            Some(match_id) => serializer.serialize_str(&to_hex(&match_id.0)),
            None => serializer.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<MatchId>, D::Error> {
        let Some(text) = Option::<String>::deserialize(deserializer)? else {
            return Ok(None);
        };
        from_hex(&text)
            .and_then(|bytes| <[u8; 16]>::try_from(bytes).ok())
            .map(|bytes| Some(MatchId(bytes)))
            .ok_or_else(|| de::Error::custom("a match ID is 32 hexadecimal digits"))
    }
}

/// A list of kinds as their identifiers of section 12.1 (`echo`). A name
/// that is no kind makes the file unreadable.
mod kind_list {
    use serde::ser::SerializeSeq;
    use serde::{Deserialize, Deserializer, Serializer, de};
    use sim::UnitKind;

    pub(crate) fn serialize<S: Serializer>(
        kinds: &[UnitKind],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let mut sequence = serializer.serialize_seq(Some(kinds.len()))?;
        for kind in kinds {
            sequence.serialize_element(kind.name())?;
        }
        sequence.end()
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<UnitKind>, D::Error> {
        Vec::<String>::deserialize(deserializer)?
            .iter()
            .map(|name| {
                UnitKind::ALL
                    .into_iter()
                    .find(|kind| kind.name() == name)
                    .ok_or_else(|| de::Error::custom("a kind identifier of section 12.1"))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
