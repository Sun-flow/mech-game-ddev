//! SPECS.md section 13.1, "When the game cannot start (Q296)".

use std::ffi::OsString;
use std::path::Path;

use super::{Failure, Notice, linux_programs, logged_error, message, shown_folder};
use crate::cli::{Options, parse};

const WHOLE: &str = "The game could not start: the window or the graphics could not be opened. \
                     Updating the graphics driver may help. The log is in FOLDER.";

fn options(words: &[&str]) -> Options {
    parse(words.iter().map(OsString::from).collect(), false).expect("a valid command line")
}

/// "The box ... reads "The game could not start: the window or the graphics
/// could not be opened. Updating the graphics driver may help. The log is in
/// FOLDER.""
#[test]
fn the_text_names_the_log_folder() {
    assert_eq!(
        message(Some("~/.local/share/mech-game/logs")),
        WHOLE.replace("FOLDER", "~/.local/share/mech-game/logs")
    );
}

/// "When the log could not be started, the last sentence is left out."
#[test]
fn without_a_log_the_last_sentence_is_left_out() {
    assert_eq!(
        message(None),
        "The game could not start: the window or the graphics could not be opened. \
         Updating the graphics driver may help."
    );
}

/// "The same text is written to standard error as one line."
#[test]
fn the_text_is_one_line() {
    for text in [message(None), message(Some("~/logs"))] {
        assert!(!text.contains('\n') && !text.contains('\r'), "{text}");
    }
}

/// A folder's name is put in as it is: it is not searched for the
/// placeholder again.
#[test]
fn a_folder_named_like_the_placeholder_is_written_as_it_is() {
    assert!(message(Some("/srv/FOLDER")).ends_with("The log is in /srv/FOLDER."));
}

/// "FOLDER is the folder of the diagnostics file, with the home folder at
/// its start written `~` on Linux, so that the box shows no user name."
#[test]
fn on_linux_the_home_folder_is_written_as_a_tilde() {
    let home = Path::new("/home/NAME");
    let folder = Path::new("/home/NAME/.local/share/mech-game/logs");
    assert_eq!(
        shown_folder(folder, Some(home), false),
        "~/.local/share/mech-game/logs"
    );
    assert_eq!(shown_folder(home, Some(home), false), "~");
}

/// "... written `%USERPROFILE%` on Windows". The system's folders differ
/// from each other only in case at most; the comparison ignores it there.
#[test]
fn on_windows_the_home_folder_is_written_as_the_user_profile() {
    let home = Path::new("/users/name");
    let folder = Path::new("/Users/NAME/AppData/Roaming/mech-game/data/logs");
    assert_eq!(
        shown_folder(folder, Some(home), true),
        "%USERPROFILE%\\AppData\\Roaming\\mech-game\\data\\logs"
    );
}

/// "A log folder outside the home folder, moved there with `log_dir` or
/// `--log-dir`, is written as it is." On Linux the case counts.
#[test]
fn a_folder_outside_the_home_folder_is_written_as_it_is() {
    let home = Path::new("/home/NAME");
    assert_eq!(
        shown_folder(Path::new("/srv/mech-logs"), Some(home), false),
        "/srv/mech-logs"
    );
    assert_eq!(
        shown_folder(Path::new("/home/NAMES/logs"), Some(home), false),
        "/home/NAMES/logs"
    );
    assert_eq!(
        shown_folder(Path::new("/HOME/NAME/logs"), Some(home), false),
        "/HOME/NAME/logs"
    );
    assert_eq!(
        shown_folder(Path::new("/srv/mech-logs"), None, false),
        "/srv/mech-logs"
    );
}

/// "On Linux `game` starts `zenity --error --no-markup --title=TITLE
/// --text=TEXT` and, if that program cannot be started, `kdialog --error
/// TEXT --title TITLE`, TITLE and TEXT each one argument with no shell
/// between."
#[test]
fn on_linux_zenity_comes_first_then_kdialog() {
    let text = "It failed; $HOME & <b>`x`</b> 'y'";
    let [first, second] = linux_programs("Mech Game Dev", text);
    let words = |words: &[&str]| words.iter().map(OsString::from).collect::<Vec<_>>();
    assert_eq!(first.0, "zenity");
    assert_eq!(
        first.1,
        words(&[
            "--error",
            "--no-markup",
            "--title=Mech Game Dev",
            "--text=It failed; $HOME & <b>`x`</b> 'y'",
        ])
    );
    assert_eq!(second.0, "kdialog");
    assert_eq!(
        second.1,
        words(&["--error", text, "--title", "Mech Game Dev"])
    );
}

/// "If the window system cannot be reached, the window cannot be opened or
/// no graphics device can be made for it, `game` ... shows a message box."
#[test]
fn a_box_is_shown_when_the_window_or_the_graphics_cannot_be_opened() {
    let notice = Notice::new(&options(&[]), None, None);
    for failure in [Failure::WindowSystem, Failure::Window, Failure::Graphics] {
        assert!(notice.shows_box(failure), "{failure:?}");
    }
    // A replay is a game window like any other.
    let replay = Notice::new(&options(&["--replay", "match.mgm"]), None, None);
    assert!(replay.shows_box(Failure::Graphics));
}

/// "A failure to draw after the window was opened, and an event loop that
/// stops with an error, show no box either."
#[test]
fn no_box_is_shown_for_a_failure_after_the_start() {
    let notice = Notice::new(&options(&[]), None, None);
    assert!(!notice.shows_box(Failure::Drawing));
    assert!(!notice.shows_box(Failure::EventLoop));
}

/// "The bench scene shows no box, so that a script that runs it is never
/// held up."
#[test]
fn the_bench_scene_shows_no_box() {
    for words in [
        &["--bench-scene", "duel-2000"][..],
        &["--bench-scene", "duel-2000", "--bench-camera"][..],
    ] {
        let notice = Notice::new(&options(words), None, None);
        for failure in [
            Failure::WindowSystem,
            Failure::Window,
            Failure::Graphics,
            Failure::Drawing,
            Failure::EventLoop,
        ] {
            assert!(!notice.shows_box(failure), "{words:?} {failure:?}");
        }
    }
}

/// The notice holds the text made from the log's folder as section 13.1
/// writes it.
#[test]
fn the_notice_holds_the_text_with_the_folder_as_shown() {
    let home = Path::new("/home/NAME");
    let folder = Path::new("/home/NAME/.local/share/mech-game/logs");
    let notice = Notice::new(&options(&[]), Some(folder), Some(home));
    assert_eq!(
        notice.text(),
        message(Some(&shown_folder(folder, Some(home), cfg!(windows))))
    );
    assert!(!notice.text().contains("NAME"));
    assert_eq!(
        Notice::new(&options(&[]), None, Some(home)).text(),
        message(None)
    );
}

#[test]
fn hr7_a_system_error_is_logged_with_its_source_file_name_not_the_build_path() {
    // winit writes "os error at FILE:LINE: ...", FILE being a full path on
    // the machine that built the game.
    assert_eq!(
        logged_error(
            &"os error at /build/registry/src/winit/src/platform_impl/linux/mod.rs:765: no display"
        ),
        "os error at mod.rs:765: no display"
    );
    assert_eq!(
        logged_error(
            &r"os error at D:\build\registry\winit\src\window.rs:12: Access is denied. (os error 5)"
        ),
        "os error at window.rs:12: Access is denied. (os error 5)"
    );
}

#[test]
fn hr7_an_error_without_a_source_path_is_logged_as_it_is() {
    assert_eq!(
        logged_error(&"the requested operation is not supported"),
        "the requested operation is not supported"
    );
}
