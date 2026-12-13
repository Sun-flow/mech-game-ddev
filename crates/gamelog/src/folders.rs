//! Where the files live (SPECS.md section 13.1).

use std::path::{Path, PathBuf};

use directories::ProjectDirs;

/// The application name the per-user folders are found by, with no
/// organisation name.
pub(crate) const APPLICATION_NAME: &str = "mech-game";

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
    /// `feedback/`: the feedback files (section 13.10).
    pub feedback: PathBuf,
}

impl DataFolders {
    /// The layout of section 13.1 inside the data folder `data`, with the
    /// log folder moved to `log_dir` when one is given.
    fn inside(data: PathBuf, log_dir: Option<&Path>) -> DataFolders {
        let matches = data.join("matches");
        DataFolders {
            logs: log_dir.map_or_else(|| data.join("logs"), Path::to_path_buf),
            kept: matches.join("kept"),
            matches,
            reports: data.join("reports"),
            feedback: data.join("feedback"),
            data,
        }
    }
}

/// The folders for this user. The log folder alone can be moved: `log_dir`
/// is the folder from the `log_dir` setting or from `--log-dir`, which wins;
/// `None` is the default. Returns `None` when the system gives no per-user
/// data folder.
pub fn data_folders(log_dir: Option<&Path>) -> Option<DataFolders> {
    let project = ProjectDirs::from("", "", APPLICATION_NAME)?;
    Some(DataFolders::inside(
        project.data_dir().to_path_buf(),
        log_dir,
    ))
}
