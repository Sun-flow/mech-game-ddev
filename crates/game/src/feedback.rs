//! The feedback form's part of `game` (SPECS.md sections 10.14 and 13.10):
//! the address of a new issue on the game's GitHub repository, how the
//! browser and the file manager are started, the graphics interface in use,
//! and the settings as the feedback file holds them.
//!
//! The game never opens a connection for a feedback file (R7.17): "Send on
//! GitHub" hands the address to the system's browser, which sends it only
//! when the player submits the issue there.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use std::fmt::Write as _;

use gamelog::feedback::{FeedbackSource, Offer, OfferedSource, SavedFeedback};
use protocol::MatchId;
use protocol::event::Os;
use protocol::feedback::{FeedbackFile, GraphicsBackend, Ratings, SettingValue, SettingsTable};
use protocol::hash::to_hex;
use settings::{FileValue, Settings};
use ui::frame::{FeedbackSave, FeedbackStatus, OfferedFile};
use ui::screens::feedback as text;

#[cfg(test)]
mod tests;

/// The game's public repository: new issues are opened there (section
/// 13.10).
pub const REPOSITORY: &str = "https://github.com/Sun-flow/mech-game-ddev";

/// The longest address of a new issue, in characters (section 13.10).
pub const ADDRESS_LIMIT: usize = 8_000;

/// The Feedback screen's part that only `game` holds (section 10.14): the
/// files offered with their paths, the match and round they are of, and how
/// the save stands.
#[derive(Debug, Default)]
pub struct Form {
    /// The files offered, with their paths, which are never shown.
    pub offered: Vec<OfferedSource>,
    /// The same files as the screen lists them: names and sizes only.
    pub listed: Vec<OfferedFile>,
    /// The match of the offered files.
    pub match_id: Option<MatchId>,
    /// The round in progress, or the last one played, in that match.
    pub round: Option<u32>,
    /// Opened from the crash offer.
    pub after_crash: bool,
    /// How the save stands.
    pub save: Save,
    /// "Send on GitHub" could not start the browser.
    pub browser_failed: bool,
}

/// How the save of a feedback file stands.
#[derive(Debug, Default)]
pub enum Save {
    /// Save was not pressed since the form opened.
    #[default]
    Idle,
    /// The worker gathers and writes the file.
    Saving,
    /// Written.
    Saved(Box<SavedFeedback>),
    /// It could not be written.
    NotSaved,
}

impl Form {
    /// The form as it opens with what `offer` found.
    pub fn opened(offer: Offer, round: Option<u32>, after_crash: bool) -> Form {
        let listed = offer
            .files
            .iter()
            .map(|file| OfferedFile {
                kind: file.kind,
                name: file.name.clone(),
                bytes: file.bytes,
                holds_addresses: file.holds_addresses,
            })
            .collect();
        Form {
            listed,
            match_id: offer.match_id,
            round: round.or(offer.last_round),
            after_crash,
            offered: offer.files,
            save: Save::Idle,
            browser_failed: false,
        }
    }

    /// What the screen is told this frame.
    pub fn status(&self) -> FeedbackStatus<'_> {
        FeedbackStatus {
            offered: &self.listed,
            save: match &self.save {
                Save::Idle => FeedbackSave::Idle,
                Save::Saving => FeedbackSave::Saving,
                Save::Saved(saved) => FeedbackSave::Saved {
                    file: &saved.name,
                    bytes: saved.bytes,
                },
                Save::NotSaved => FeedbackSave::NotSaved,
            },
            browser_failed: self.browser_failed,
        }
    }

    /// The ticked files of `attach`, one box per offered file, in order.
    pub fn chosen(&self, attach: &[bool]) -> Vec<FeedbackSource> {
        self.offered
            .iter()
            .zip(attach)
            .filter(|(_, ticked)| **ticked)
            .map(|(file, _)| FeedbackSource {
                kind: file.kind,
                path: file.path.clone(),
            })
            .collect()
    }

    /// The saved file, once there is one.
    pub fn saved(&self) -> Option<&SavedFeedback> {
        match &self.save {
            Save::Saved(saved) => Some(saved.as_ref()),
            _ => None,
        }
    }
}

/// What the system is asked to open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Launch {
    /// The browser, on this address.
    Browser(String),
    /// The file manager, showing this feedback file selected (on Linux: its
    /// folder).
    ShowFile(PathBuf),
    /// The file manager, showing this folder: "Open data folder" (section
    /// 13.1).
    Folder(PathBuf),
}

/// Percent-encodes text as UTF-8: every byte but the unreserved characters
/// of RFC 3986 (letters, digits, `-`, `.`, `_` and `~`) becomes `%XX`.
pub fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for &byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// TITLE: `[KIND] SCREEN, version VERSION`.
pub fn issue_title(file: &FeedbackFile) -> String {
    format!(
        "[{}] {}, version {}",
        file.kind.code(),
        file.screen.code(),
        file.game_version
    )
}

/// BODY: the Markdown table of the file's codes, the two texts under their
/// labels on the form, and the line that asks for the file (section 13.10).
/// `details` and `wanted` are the texts as they go into the address,
/// perhaps shortened.
pub fn issue_body(file: &FeedbackFile, file_name: &str, details: &str, wanted: &str) -> String {
    let or_dash = |value: Option<String>| value.unwrap_or_else(|| "-".to_string());
    let os = match file.os {
        Os::Windows => "windows",
        Os::Linux => "linux",
    };
    let mut rows: Vec<(String, String)> = vec![
        ("kind".into(), file.kind.code().into()),
        (
            "severity".into(),
            or_dash(file.severity.map(|code| code.code().into())),
        ),
        ("screen".into(), file.screen.code().into()),
        (
            "repeats".into(),
            or_dash(file.repeats.map(|code| code.code().into())),
        ),
    ];
    for (name, value) in Ratings::NAMES.iter().zip(file.ratings.values()) {
        rows.push((
            format!("rating {name}"),
            or_dash(value.map(|value| value.to_string())),
        ));
    }
    rows.extend([
        ("game_version".into(), file.game_version.clone()),
        ("os".into(), os.into()),
        (
            "graphics_backend".into(),
            file.graphics_backend.code().into(),
        ),
        (
            "match".into(),
            or_dash(file.match_id.map(|id| to_hex(&id.0[..4]))),
        ),
        (
            "round".into(),
            or_dash(file.round.map(|round| round.to_string())),
        ),
        ("after_crash".into(), file.after_crash.to_string()),
        ("file".into(), file_name.to_string()),
    ]);
    let (first, second) = if file.kind.is_problem() {
        (text::WHAT_HAPPENED, text::WHAT_EXPECTED)
    } else {
        (text::WHAT_DO_YOU_THINK, text::WHAT_BETTER)
    };
    let or_dash_text = |text: &str| {
        if text.is_empty() {
            "-".to_string()
        } else {
            text.to_string()
        }
    };
    let mut body = String::from("| Field | Value |\n| --- | --- |\n");
    for (name, value) in rows {
        let _ = writeln!(body, "| {name} | {value} |");
    }
    let _ = write!(
        body,
        "\n### {}\n\n{}\n\n### {}\n\n{}\n\n{}\n",
        first.english,
        or_dash_text(details),
        second.english,
        or_dash_text(wanted),
        text::ATTACH_HERE.english.replace("FILE", file_name),
    );
    body
}

/// The address of a new issue filled in from a feedback file:
/// `REPOSITORY/issues/new?title=TITLE&body=BODY`. Where it would be longer
/// than 8,000 characters, the two texts are shortened from their ends, the
/// longer first, and each one shortened ends with "(cut: the whole text is
/// in the file)".
pub fn issue_address(file: &FeedbackFile, file_name: &str) -> String {
    let address_with = |details: &str, wanted: &str| {
        format!(
            "{REPOSITORY}/issues/new?title={}&body={}",
            percent_encode(&issue_title(file)),
            percent_encode(&issue_body(file, file_name, details, wanted))
        )
    };
    let whole = address_with(&file.details, &file.wanted);
    if whole.len() <= ADDRESS_LIMIT {
        return whole;
    }
    // Every text is cut to at most `kept` characters, so the longer one is
    // cut first and, once both are cut, they keep the same length. The
    // largest `kept` that fits is taken. The address grows with `kept`
    // while the same texts are cut, so each of the two stretches is
    // searched by bisection: the longer text cut alone, from the shorter
    // one's length up; then both.
    let details: Vec<char> = file.details.chars().collect();
    let wanted: Vec<char> = file.wanted.chars().collect();
    let cut = |text: &[char], kept: usize| -> String {
        if text.len() <= kept {
            return text.iter().collect();
        }
        let start: String = text[..kept].iter().collect();
        let start = start.trim_end();
        if start.is_empty() {
            text::CUT.english.to_string()
        } else {
            format!("{start} {}", text::CUT.english)
        }
    };
    let at = |kept: usize| address_with(&cut(&details, kept), &cut(&wanted, kept));
    let fits = |kept: usize| at(kept).len() <= ADDRESS_LIMIT;
    let shorter = details.len().min(wanted.len());
    let longer = details.len().max(wanted.len());
    let (mut low, mut high) = if shorter < longer && fits(shorter) {
        (shorter, longer)
    } else {
        (0, shorter)
    };
    // `low` fits, or is 0; `high` does not fit.
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    at(low)
}

/// The program and its arguments that open `launch` (sections 13.1 and
/// 13.10): on Windows `explorer` with the address, with `/select,PATH` as
/// one argument, or with the folder; on Linux `xdg-open` with the address,
/// with the file's folder, or with the folder.
pub fn launch_command(launch: &Launch, windows: bool) -> (&'static str, Vec<OsString>) {
    let program = if windows { "explorer" } else { "xdg-open" };
    let argument = match launch {
        Launch::Browser(address) => OsString::from(address),
        Launch::ShowFile(path) if windows => {
            let mut select = OsString::from("/select,");
            select.push(path.as_os_str());
            select
        }
        Launch::ShowFile(path) => folder_of(path).as_os_str().to_owned(),
        Launch::Folder(folder) => folder.as_os_str().to_owned(),
    };
    (program, vec![argument])
}

/// The graphics interface named at the end of the renderer's adapter
/// summary, `NAME (TYPE, BACKEND)`; `none` when there is no adapter.
pub fn graphics_backend_of(adapter_summary: &str) -> GraphicsBackend {
    let Some(inside) = adapter_summary.strip_suffix(')') else {
        return GraphicsBackend::None;
    };
    match inside.rsplit(", ").next() {
        Some("Vulkan") => GraphicsBackend::Vulkan,
        Some("Dx12") => GraphicsBackend::Dx12,
        Some("Gl") => GraphicsBackend::Gl,
        _ => GraphicsBackend::None,
    }
}

/// The keys left out of the feedback file's settings (section 13.10).
const LEFT_OUT: [&str; 3] = ["display_name", "relay", "log_dir"];

/// The settings in effect as the feedback file holds them: by the groups
/// and keys of the settings file, without `display_name`, `relay` and
/// `log_dir` (section 13.10).
pub fn settings_table(settings: &Settings) -> SettingsTable {
    SettingsTable(
        settings::file::to_groups(settings)
            .into_iter()
            .map(|(group, keys)| {
                let keys = keys
                    .into_iter()
                    .filter(|(key, _)| !LEFT_OUT.contains(&key.as_str()))
                    .map(|(key, value)| (key, setting_value(value)))
                    .collect();
                (group.to_string(), SettingValue::Table(SettingsTable(keys)))
            })
            .collect(),
    )
}

/// One value of the settings file as the feedback file holds it.
fn setting_value(value: FileValue) -> SettingValue {
    match value {
        FileValue::Bool(value) => SettingValue::Bool(value),
        FileValue::Integer(value) => SettingValue::Integer(i64::from(value)),
        FileValue::Text(value) => SettingValue::Text(value),
        FileValue::Slots(slots) => {
            SettingValue::List(slots.into_iter().map(SettingValue::Text).collect())
        }
        FileValue::Table(keys) => SettingValue::Table(SettingsTable(
            keys.into_iter()
                .map(|(key, value)| (key, setting_value(value)))
                .collect(),
        )),
    }
}

/// The folder of a feedback file, which `xdg-open` shows.
fn folder_of(path: &Path) -> &Path {
    path.parent().unwrap_or(path)
}
