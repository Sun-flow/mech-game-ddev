//! Where the files live (SPECS.md section 13.1).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 8 fills them"
)]

use std::path::{Path, PathBuf};

/// The application name the per-user folders are found by, with no
/// organisation name.
pub const APPLICATION_NAME: &str = "mech-game";

/// The folders of the data folder. They contain the operating system's user
/// name, so a full path is never written to a log, sent over the network or
/// shown on a screen (HR7).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct DataFolders {
    /// The per-user data folder itself, which "Open data folder" shows.
    pub data: PathBuf,
    /// `logs/`, or the folder it was moved to.
    pub logs: PathBuf,
    /// `matches/`.
    pub matches: PathBuf,
    /// `matches/kept/`: files here are never deleted automatically.
    pub kept: PathBuf,
    /// `reports/`.
    pub reports: PathBuf,
}

/// The folders for this user. The log folder alone can be moved: `log_dir`
/// is the folder from the `log_dir` setting or from `--log-dir`, which wins;
/// `None` is the default. Returns `None` when the system gives no per-user
/// data folder.
pub fn data_folders(log_dir: Option<&Path>) -> Option<DataFolders> {
    todo!()
}
