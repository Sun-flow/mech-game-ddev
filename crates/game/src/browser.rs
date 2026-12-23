//! Opening the issue page in the system's browser (SPECS.md section 13.10,
//! R18.25; A240), for "Send on GitHub" on the Feedback screen.

use std::io;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// R18.25: how long the main thread waits for the browser's start. A text
/// browser named in `BROWSER` holds its caller until it is closed, so an
/// answer that has not come by then counts as started.
const START_LIMIT: Duration = Duration::from_secs(2);

/// Opens `address` in the system's browser, through the crate `webbrowser`,
/// which refuses anything but a web address (its feature `hardened`). The
/// address holds the player's texts, so neither it nor the crate's own
/// message, which can hold a path, is ever logged: the caller logs the kind
/// of the error.
pub fn open(address: String) -> io::Result<()> {
    start_within(START_LIMIT, move || {
        let opened = webbrowser::open(&address);
        match &opened {
            // An address the crate refuses goes to no other program.
            Err(error) if error.kind() != io::ErrorKind::InvalidInput => {
                if cfg!(windows) {
                    opened
                } else {
                    last_resort(&address)
                }
            }
            _ => opened,
        }
    })
}

/// On Linux, when the crate finds no browser: `xdg-open`, which the crate
/// does not try. It returns once it has handed the address on, and its exit
/// status says whether it could.
fn last_resort(address: &str) -> io::Result<()> {
    let status = Command::new("xdg-open")
        .arg(address)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::from(io::ErrorKind::Other))
    }
}

/// Runs `start` on a thread of its own and gives its answer, or success when
/// none has come within `limit`.
fn start_within(
    limit: Duration,
    start: impl FnOnce() -> io::Result<()> + Send + 'static,
) -> io::Result<()> {
    let (sender, answer) = mpsc::channel();
    thread::Builder::new()
        .name("open-browser".to_string())
        .spawn(move || {
            // Past the limit nobody listens any more, which is fine.
            let _ = sender.send(start());
        })?;
    match answer.recv_timeout(limit) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Ok(()),
        // The thread ended without an answer: it panicked.
        Err(RecvTimeoutError::Disconnected) => Err(io::Error::from(io::ErrorKind::Other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(30);

    /// R18.25: a start that works or fails within the limit is told as such.
    #[test]
    fn r18_25_the_starts_own_answer_is_given() {
        assert!(start_within(LONG, || Ok(())).is_ok());
        let failed = start_within(LONG, || Err(io::ErrorKind::NotFound.into()));
        assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    /// R18.25: a browser that holds its caller, as a text browser does,
    /// counts as started, and the caller goes on.
    #[test]
    fn r18_25_a_start_that_does_not_return_counts_as_started() {
        let (release, held) = mpsc::channel::<()>();
        let result = start_within(Duration::from_millis(20), move || {
            // Holds until the test lets go, then fails: only the limit can
            // make this a success.
            let _ = held.recv();
            Err(io::ErrorKind::NotFound.into())
        });
        assert!(result.is_ok());
        drop(release);
    }

    /// R18.25: only a web address is opened, so the crate is built with its
    /// feature `hardened`. Nothing is started here: the address is refused
    /// before any browser is looked for.
    #[test]
    fn r18_25_an_address_that_is_not_a_web_address_is_refused() {
        let refused = open("file:///feedback.json".to_string());
        assert_eq!(refused.unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
}
