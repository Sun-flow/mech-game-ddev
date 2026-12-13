//! The message box when the game cannot start (SPECS.md section 13.1, "When
//! the game cannot start", Q296): when the window or the graphics device
//! cannot be made, the player is told so, and where the log is.
//!
//! Everything here is worked out without a window and tested, except
//! [`show`], which writes the text to standard error and shows the box: the
//! system's message box on Windows, `zenity` or else `kdialog` on Linux.

#[cfg(any(not(windows), test))]
use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Component, Path};

use ui::base::{CANNOT_START, CANNOT_START_LOG};

use crate::cli::Options;

#[cfg(test)]
mod tests;

/// The placeholder of the log's folder in [`CANNOT_START_LOG`].
const FOLDER: &str = "FOLDER";

/// How the home folder at the start of the log's folder is written: by the
/// name the system's file manager also understands.
const HOME_ON_WINDOWS: &str = "%USERPROFILE%";
const HOME_ON_LINUX: &str = "~";

/// Why the game stops with a failure.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Failure {
    /// The window system cannot be reached.
    WindowSystem,
    /// The window cannot be opened.
    Window,
    /// No graphics device can be made for the window.
    Graphics,
    /// The game could draw and can no longer.
    Drawing,
    /// The event loop stopped with an error.
    EventLoop,
}

/// What the game shows should it not start, made once the log runs.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Notice {
    text: String,
    bench_scene: bool,
}

impl Notice {
    /// The notice for this command line. `log_folder` is the folder of the
    /// diagnostics file, `None` when the log could not be started; `home`
    /// is the user's home folder, where the system gives one.
    pub fn new(options: &Options, log_folder: Option<&Path>, home: Option<&Path>) -> Notice {
        let folder = log_folder.map(|folder| shown_folder(folder, home, cfg!(windows)));
        Notice {
            text: message(folder.as_deref()),
            bench_scene: options.bench_scene.is_some(),
        }
    }

    /// The text of the box.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether `failure` shows the box: a window or a graphics device that
    /// cannot be made at start, except in the bench scene, which a script
    /// runs and must not hold up.
    pub fn shows_box(&self, failure: Failure) -> bool {
        let at_start = matches!(
            failure,
            Failure::WindowSystem | Failure::Window | Failure::Graphics
        );
        at_start && !self.bench_scene
    }
}

/// The text of the box, with the log's folder as it is shown, or without
/// its last sentence when there is no log.
pub fn message(log_folder: Option<&str>) -> String {
    match log_folder {
        Some(folder) => format!(
            "{} {}",
            CANNOT_START.english,
            CANNOT_START_LOG.english.replacen(FOLDER, folder, 1)
        ),
        None => CANNOT_START.english.to_string(),
    }
}

/// The log's folder as the box writes it: the home folder at its start is
/// `%USERPROFILE%` on Windows and `~` on Linux, so that no user name shows
/// (HR7); a folder outside the home folder is written as it is. Windows
/// does not tell names apart by case, so neither does the comparison there.
pub fn shown_folder(folder: &Path, home: Option<&Path>, windows: bool) -> String {
    let same = |a: &Component<'_>, b: &Component<'_>| {
        let (a, b) = (
            a.as_os_str().to_string_lossy(),
            b.as_os_str().to_string_lossy(),
        );
        if windows {
            a.to_lowercase() == b.to_lowercase()
        } else {
            a == b
        }
    };
    let Some(home) = home.filter(|home| home.components().next().is_some()) else {
        return folder.display().to_string();
    };
    let mut rest = folder.components();
    for part in home.components() {
        match rest.next() {
            Some(other) if same(&part, &other) => {}
            _ => return folder.display().to_string(),
        }
    }
    let (placeholder, separator) = if windows {
        (HOME_ON_WINDOWS, "\\")
    } else {
        (HOME_ON_LINUX, "/")
    };
    rest.fold(placeholder.to_string(), |mut shown, part| {
        shown.push_str(separator);
        shown.push_str(&part.as_os_str().to_string_lossy());
        shown
    })
}

/// An error of the window library as the log writes it. It words a system
/// error "os error at FILE:LINE: ...", FILE being the full path of its own
/// source file on the machine that built the game: only that file's name
/// is written (HR7).
pub fn logged_error(error: &impl std::fmt::Display) -> String {
    const AT: &str = "os error at ";
    let text = error.to_string();
    let trimmed = text.split_once(AT).and_then(|(before, rest)| {
        let (place, after) = rest.split_once(": ")?;
        let (file, line) = place.rsplit_once(':')?;
        let file = crate::crash::source_path(file);
        Some(format!("{before}{AT}{file}:{line}: {after}"))
    });
    trimmed.unwrap_or(text)
}

/// The programs that show the box on Linux, in the order they are tried,
/// each with its arguments. `--no-markup`: zenity reads its text as markup
/// otherwise, and a folder's name can hold `&` or `<`.
#[cfg(any(not(windows), test))]
pub fn linux_programs(title: &str, text: &str) -> [(&'static str, Vec<OsString>); 2] {
    [
        (
            "zenity",
            vec![
                OsString::from("--error"),
                OsString::from("--no-markup"),
                OsString::from(format!("--title={title}")),
                OsString::from(format!("--text={text}")),
            ],
        ),
        (
            "kdialog",
            vec![
                OsString::from("--error"),
                OsString::from(text),
                OsString::from("--title"),
                OsString::from(title),
            ],
        ),
    ]
}

/// Writes `text` to standard error as one line and shows it in a message
/// box with the window's title, waiting until the player closes it. The text
/// names the log's folder: it is never written to the log.
pub fn show(text: &str) {
    // A window program on Windows may have no standard error: nothing is
    // lost then, as the box follows.
    let _ = writeln!(std::io::stderr(), "{text}");
    show_box(crate::shell::TITLE, text);
}

/// The system's message box, with an error icon and one button, OK.
#[cfg(windows)]
fn show_box(title: &str, text: &str) {
    // A box that cannot be shown leaves the line on standard error.
    let _ = win_msgbox::error::<win_msgbox::Okay>(text)
        .title(title)
        .show();
}

/// `zenity`, or `kdialog` if zenity cannot be started; nothing more if
/// neither can. The program is waited for, whatever it answers.
#[cfg(not(windows))]
fn show_box(title: &str, text: &str) {
    use std::process::{Command, Stdio};

    for (program, arguments) in linux_programs(title, text) {
        let shown = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if shown.is_ok() {
            return;
        }
    }
}
