//! `settings.toml`: reading, writing and where it lives (SPECS.md sections
//! 12.11 and 13.1).
//!
//! A settings file is input from a file: nothing here may panic on its
//! contents (R5.5).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 6 fills them"
)]

use std::path::{Path, PathBuf};

use crate::values::Settings;

/// The settings file's name.
pub const FILE_NAME: &str = "settings.toml";

/// The name a file that cannot be used is renamed to.
pub const BAD_FILE_NAME: &str = "settings.toml.bad";

/// The application name the per-user folders are found by, with no
/// organisation name (section 13.1).
pub const APPLICATION_NAME: &str = "mech-game";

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
}

/// Section 12.11, loading: reads the text of a settings file. A value outside
/// its range is clamped; a value of the wrong type, or a missing key, takes
/// its default; unknown keys are ignored.
pub fn parse(text: &str) -> Result<Settings, FileError> {
    todo!()
}

/// The text of the settings file for these settings, in the layout of
/// section 12.11. `[controls.bindings]` holds one entry per action that
/// differs from its default.
pub fn to_toml(settings: &Settings) -> String {
    todo!()
}

/// Where `settings.toml` lives: the per-user configuration folder for the
/// application name `mech-game`. `None` when the system gives no such folder.
/// The path contains the user's name, so it is never logged, sent or shown
/// (HR7).
pub fn default_path() -> Option<PathBuf> {
    todo!()
}

/// Loads the settings at start. A missing file gives the defaults and
/// `first_start`. A file that cannot be used is renamed `settings.toml.bad`
/// (replacing an older one) and gives the defaults and the reason.
pub fn load(path: &Path) -> Loaded {
    todo!()
}

/// Writes the settings file, creating its folder if needed.
pub fn save(settings: &Settings, path: &Path) -> std::io::Result<()> {
    todo!()
}
