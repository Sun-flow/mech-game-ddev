//! The feedback form's part of `game` (SPECS.md sections 10.14 and 13.10):
//! the address of a new issue on the game's GitHub repository, how the
//! browser and the file manager are started, the graphics interface in use,
//! and the settings as the feedback file holds them.
//!
//! The game never opens a connection for a feedback file (R7.17): "Send on
//! GitHub" hands the address to the system's browser, which sends it only
//! when the player submits the issue there.

#![expect(unused_variables, reason = "bodies follow the interface commit")]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use protocol::feedback::{FeedbackFile, GraphicsBackend, SettingsTable};
use settings::Settings;

#[cfg(test)]
mod tests;

/// The game's public repository: new issues are opened there (section
/// 13.10).
pub const REPOSITORY: &str = "https://github.com/Sun-flow/mech-game-ddev";

/// The longest address of a new issue, in characters (section 13.10).
pub const ADDRESS_LIMIT: usize = 8_000;

/// The largest file a GitHub issue takes: 25 MB (section 10.14, Q226).
pub const GITHUB_FILE_LIMIT: u64 = 25_000_000;

/// What the system is asked to open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Launch {
    /// The browser, on this address.
    Browser(String),
    /// The file manager, showing this feedback file selected (on Linux: its
    /// folder).
    ShowFile(PathBuf),
}

/// Percent-encodes text as UTF-8: every byte but the unreserved characters
/// of RFC 3986 (letters, digits, `-`, `.`, `_` and `~`) becomes `%XX`.
pub fn percent_encode(text: &str) -> String {
    todo!()
}

/// TITLE: `[KIND] SCREEN, version VERSION`.
pub fn issue_title(file: &FeedbackFile) -> String {
    todo!()
}

/// BODY: the Markdown table of the file's codes, the two texts under their
/// labels on the form, and the line that asks for the file (section 13.10).
/// `details` and `wanted` are the texts as they go into the address,
/// perhaps shortened.
pub fn issue_body(file: &FeedbackFile, file_name: &str, details: &str, wanted: &str) -> String {
    todo!()
}

/// The address of a new issue filled in from a feedback file:
/// `REPOSITORY/issues/new?title=TITLE&body=BODY`. Where it would be longer
/// than 8,000 characters, the two texts are shortened from their ends, the
/// longer first, and each one shortened ends with "(cut: the whole text is
/// in the file)".
pub fn issue_address(file: &FeedbackFile, file_name: &str) -> String {
    todo!()
}

/// The program and its arguments that open `launch` (section 13.10): on
/// Windows `explorer` with the address, or with `/select,PATH` as one
/// argument; on Linux `xdg-open` with the address, or with the file's
/// folder.
pub fn launch_command(launch: &Launch, windows: bool) -> (&'static str, Vec<OsString>) {
    todo!()
}

/// The graphics interface named at the end of the renderer's adapter
/// summary, `NAME (TYPE, BACKEND)`; `none` when there is no adapter.
pub fn graphics_backend_of(adapter_summary: &str) -> GraphicsBackend {
    todo!()
}

/// The settings in effect as the feedback file holds them: by the groups
/// and keys of the settings file, without `display_name`, `relay` and
/// `log_dir` (section 13.10).
pub fn settings_table(settings: &Settings) -> SettingsTable {
    todo!()
}

/// The folder of a feedback file, which `xdg-open` shows.
fn folder_of(path: &Path) -> &Path {
    path.parent().unwrap_or(path)
}
