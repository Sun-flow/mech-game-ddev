//! The Feedback screen's part of `game` (SPECS.md sections 10.14 and
//! 13.10): how the save and the upload stand, the address of a new issue on
//! the game's GitHub repository, how the browser and the file manager are
//! started, the graphics interface in use, and the settings as the feedback
//! file holds them.
//!
//! The game sends a feedback file only on Send, to its own service (R7.17,
//! R18.19; `upload.rs`). "Send on GitHub" opens no connection of the
//! game's: it hands the address to the system's browser, which sends it
//! only when the player submits the issue there.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use std::fmt::Write as _;

use gamelog::feedback::{FeedbackSource, Offer, OfferedSource, SavedFeedback};
use protocol::MatchId;
use protocol::event::Os;
use protocol::feedback::{
    FeedbackFile, FeedbackForm, GraphicsBackend, Ratings, SettingValue, SettingsTable,
};
use protocol::hash::to_hex;
use settings::{FileValue, Settings};
use sim::UnitKind;
use ui::base::text::TextEntry;
use ui::frame::{FeedbackSave, FeedbackStatus, OfferedFile};
use ui::screens::feedback as text;

use crate::worker::{FeedbackDone, Upload};

#[cfg(test)]
mod tests;

/// The game's public repository: new issues are opened there (section
/// 13.10).
pub const REPOSITORY: &str = "https://github.com/Sun-flow/mech-game-ddev";

/// The longest address of a new issue, in characters, which the shell's
/// `open` action takes (R18.25).
pub const ADDRESS_LIMIT: usize = 2_000;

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

/// How the save of a feedback file, and its upload, stand (section 10.14,
/// "States").
#[derive(Debug, Default)]
pub enum Save {
    /// Neither Send nor "Save only" was pressed since the form opened.
    #[default]
    Idle,
    /// "Save only": the worker gathers and writes the file.
    Saving,
    /// Send: the worker gathers and writes the file, then uploads it; or
    /// "Try again": it uploads the file that was not sent again.
    Sending,
    /// Written by "Save only".
    Saved(Box<SavedFeedback>),
    /// Written and uploaded.
    Sent(Box<SavedFeedback>),
    /// Written; the upload failed.
    NotSent(Box<SavedFeedback>),
    /// Written, but over the upload limit: not uploaded.
    TooLarge(Box<SavedFeedback>),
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

    /// What the screen is told this frame. `can_send` is whether the build
    /// has a service address (R18.16).
    pub fn status(&self, can_send: bool) -> FeedbackStatus<'_> {
        fn named(saved: &SavedFeedback) -> (u64, &str) {
            (saved.bytes, saved.name.as_str())
        }
        FeedbackStatus {
            offered: &self.listed,
            save: match &self.save {
                Save::Idle => FeedbackSave::Idle,
                Save::Saving => FeedbackSave::Saving,
                Save::Sending => FeedbackSave::Sending,
                Save::Saved(saved) => {
                    let (bytes, file) = named(saved);
                    FeedbackSave::Saved { file, bytes }
                }
                Save::Sent(saved) => FeedbackSave::Sent { file: &saved.name },
                Save::NotSent(saved) => {
                    let (bytes, file) = named(saved);
                    FeedbackSave::NotSent { file, bytes }
                }
                Save::TooLarge(saved) => {
                    let (bytes, file) = named(saved);
                    FeedbackSave::TooLarge { file, bytes }
                }
                Save::NotSaved => FeedbackSave::NotSaved,
            },
            browser_failed: self.browser_failed,
            can_send,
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

    /// The saved file that "Send on GitHub", "Send it myself" and "Try
    /// again" are about: one written and not uploaded.
    pub fn saved(&self) -> Option<&SavedFeedback> {
        match &self.save {
            Save::Saved(saved) | Save::NotSent(saved) | Save::TooLarge(saved) => {
                Some(saved.as_ref())
            }
            _ => None,
        }
    }

    /// Whether the worker is at this form's save or upload.
    pub fn is_working(&self) -> bool {
        matches!(self.save, Save::Saving | Save::Sending)
    }

    /// Takes the worker's answer, when this form waits for one: an answer
    /// for a form that has since closed is not this form's.
    pub fn take(&mut self, done: FeedbackDone) {
        if !self.is_working() {
            return;
        }
        self.save = match (done.saved.map(Box::new), done.upload) {
            (None, _) => Save::NotSaved,
            (Some(saved), None) => Save::Saved(saved),
            (Some(saved), Some(Upload::Sent)) => Save::Sent(saved),
            (Some(saved), Some(Upload::NotSent)) => Save::NotSent(saved),
            (Some(saved), Some(Upload::TooLarge)) => Save::TooLarge(saved),
        };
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

/// The texts of the form a file was saved from, in the form's order, each
/// with its label on the form (section 13.10). A file of format 1 has the
/// problem form's two.
fn form_texts(file: &FeedbackFile) -> Vec<(&'static TextEntry, &str)> {
    match file.form {
        Some(FeedbackForm::Experience) => vec![
            (&text::ENJOYED, &file.enjoyed),
            (&text::FRUSTRATED, &file.frustrated),
            (&text::EXPERIENCE_DETAILS, &file.details),
            (&text::EXPERIENCE_WANTED, &file.wanted),
        ],
        Some(FeedbackForm::Balance) => vec![
            (&text::BALANCE_DETAILS, &file.details),
            (&text::BALANCE_WANTED, &file.wanted),
        ],
        Some(FeedbackForm::Problem) | None => vec![
            (&text::WHAT_HAPPENED, &file.details),
            (&text::WHAT_EXPECTED, &file.wanted),
        ],
    }
}

/// BODY: the Markdown table of the file's codes, the form's texts under
/// their labels on the form, and the line that asks for the file (section
/// 13.10). `texts` are the form's texts in its order as they go into the
/// address, perhaps shortened.
pub fn issue_body(file: &FeedbackFile, file_name: &str, texts: &[String]) -> String {
    let or_dash = |value: Option<String>| value.unwrap_or_else(|| "-".to_string());
    let os = match file.os {
        Os::Windows => "windows",
        Os::Linux => "linux",
    };
    // The kinds' names, separated by a comma and a space; `-` for none.
    let kinds = |kinds: &[UnitKind]| {
        let names: Vec<&str> = kinds.iter().map(|kind| text::kind_label(*kind)).collect();
        or_dash((!names.is_empty()).then(|| names.join(", ")))
    };
    let mut rows: Vec<(String, String)> = vec![
        (
            "form".into(),
            or_dash(file.form.map(|form| form.code().into())),
        ),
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
    if file.form == Some(FeedbackForm::Balance) {
        rows.push(("too_strong".into(), kinds(&file.too_strong)));
        rows.push(("too_weak".into(), kinds(&file.too_weak)));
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
    let mut body = String::from("| Field | Value |\n| --- | --- |\n");
    for (name, value) in rows {
        let _ = writeln!(body, "| {name} | {value} |");
    }
    for ((label, _), words) in form_texts(file).iter().zip(texts) {
        let words = if words.is_empty() { "-" } else { words };
        let _ = write!(body, "\n### {}\n\n{words}\n", label.english);
    }
    let _ = writeln!(
        body,
        "\n{}",
        text::ATTACH_HERE.english.replace("FILE", file_name)
    );
    body
}

/// The address of a new issue filled in from a feedback file:
/// `REPOSITORY/issues/new?title=TITLE&body=BODY`. Where it would be longer
/// than 2,000 characters, the form's texts are shortened from their ends,
/// the longest first, and each one shortened ends with "(cut: the whole
/// text is in the file)" (P60.6).
pub fn issue_address(file: &FeedbackFile, file_name: &str) -> String {
    let texts: Vec<Vec<char>> = form_texts(file)
        .iter()
        .map(|(_, words)| words.chars().collect())
        .collect();
    let address_with = |texts: &[String]| {
        format!(
            "{REPOSITORY}/issues/new?title={}&body={}",
            percent_encode(&issue_title(file)),
            percent_encode(&issue_body(file, file_name, texts))
        )
    };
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
    // Every text is cut to at most `kept` characters, so the longest is
    // cut first and texts that are cut keep the same length. The largest
    // `kept` that fits is taken.
    let at = |kept: usize| {
        let cut_texts: Vec<String> = texts.iter().map(|text| cut(text, kept)).collect();
        address_with(&cut_texts)
    };
    let fits = |kept: usize| at(kept).len() <= ADDRESS_LIMIT;
    let mut lengths: Vec<usize> = texts.iter().map(Vec::len).collect();
    lengths.push(0);
    lengths.sort_unstable();
    lengths.dedup();
    let longest = lengths.last().copied().unwrap_or(0);
    if fits(longest) {
        return at(longest);
    }
    // The address grows with `kept` while the same texts are cut, so
    // between two of the texts' lengths it is searched by bisection, the
    // stretches taken from the longest down: the first whose start fits
    // holds the answer.
    for stretch in lengths.windows(2).rev() {
        let (mut low, mut high) = (stretch[0], stretch[1]);
        if !fits(low) {
            continue;
        }
        // `low` fits; `high` does not.
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if fits(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        return at(low);
    }
    at(0)
}

/// The program and its arguments that open `launch` (sections 13.1 and
/// 13.10). On Windows an address goes to the shell's `open` action through
/// `rundll32` with the two arguments `url.dll,FileProtocolHandler` and the
/// address (R18.25, P60.2), never to `explorer`, which opens a folder
/// window for an address that holds a query; `explorer` gets `/select,PATH`
/// as one argument, or the folder. On Linux `xdg-open` gets the address,
/// the file's folder, or the folder.
pub fn launch_command(launch: &Launch, windows: bool) -> (&'static str, Vec<OsString>) {
    let program = if windows { "explorer" } else { "xdg-open" };
    let argument = match launch {
        Launch::Browser(address) if windows => {
            return (
                "rundll32",
                vec![
                    OsString::from("url.dll,FileProtocolHandler"),
                    OsString::from(address),
                ],
            );
        }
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
