//! SPECS.md section 13.2, "A crash" (Q295): the line a panic writes, and
//! the paths it may name.

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread;

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use super::{cause, install, source_path};
use crate::logsink::LogSink;
use crate::logsink::test_support::Recording;

/// "the file given by its path from the folder `crates/` on".
#[test]
fn a_path_in_the_workspace_is_written_from_its_folder_crates_on() {
    assert_eq!(
        source_path("crates/session/src/online.rs"),
        "crates/session/src/online.rs"
    );
    assert_eq!(
        source_path("/home/somebody/work/mech-game/crates/game/src/core.rs"),
        "crates/game/src/core.rs"
    );
    assert_eq!(
        source_path(r"C:\Users\somebody\mech-game\crates\ui\src\lib.rs"),
        "crates/ui/src/lib.rs"
    );
    // The last folder `crates` counts: one higher up is not the workspace's.
    assert_eq!(
        source_path("/srv/crates/checkout/crates/net/src/network.rs"),
        "crates/net/src/network.rs"
    );
}

/// "or by its file name alone when its path holds no folder `crates/`, so
/// that no home folder is written".
#[test]
fn a_path_outside_the_workspace_is_written_as_its_file_name() {
    assert_eq!(
        source_path(
            "/home/somebody/.cargo/registry/src/index.crates.io-0000/wgpu-26.0.0/src/lib.rs"
        ),
        "lib.rs"
    );
    assert_eq!(
        source_path(r"C:\Users\somebody\.rustup\toolchains\stable\library\core\src\option.rs"),
        "option.rs"
    );
    assert_eq!(
        source_path("/rustc/0123abcd/library/std/src/thread/mod.rs"),
        "mod.rs"
    );
    assert_eq!(source_path("main.rs"), "main.rs");
    assert_eq!(source_path(""), "");
}

/// "`cause`, the panic's message as text (or `-` when it is not text)".
#[test]
fn the_cause_is_the_message_when_it_is_text() {
    let fixed: Box<dyn std::any::Any + Send> = Box::new("index out of range");
    assert_eq!(cause(fixed.as_ref()), "index out of range");
    let formatted: Box<dyn std::any::Any + Send> = Box::new(format!("tick {}", 30));
    assert_eq!(cause(formatted.as_ref()), "tick 30");
    let other: Box<dyn std::any::Any + Send> = Box::new(7_u32);
    assert_eq!(cause(other.as_ref()), "-");
}

/// The lines of one thread's `tracing` events, as `LEVEL target: message
/// name=value...`.
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<String>>>);

impl Capture {
    fn lines(&self) -> Vec<String> {
        self.0.lock().expect("the captured lines").clone()
    }
}

/// Collects an event's message and fields.
#[derive(Default)]
struct Fields {
    message: String,
    others: String,
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.message = format!("{value:?}");
        } else {
            self.others
                .push_str(&format!(" {}={value:?}", field.name()));
        }
    }
}

impl Subscriber for Capture {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _span: &Id, _values: &Record<'_>) {}
    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}
    fn event(&self, event: &Event<'_>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        let metadata = event.metadata();
        self.0.lock().expect("the captured lines").push(format!(
            "{} {}: {}{}",
            metadata.level(),
            metadata.target(),
            fields.message,
            fields.others
        ));
    }
    fn enter(&self, _span: &Id) {}
    fn exit(&self, _span: &Id) {}
}

/// "A panic on any thread writes one diagnostics line at level error with
/// the message `panic` and three fields ... The hook then waits until the
/// log has written the line ... and the default behaviour follows."
///
/// The hook is the process's, so it is installed for this test alone and
/// the one before is put back; the panic happens on a thread of the test's
/// own, whose `tracing` events this test captures, and is caught there.
#[test]
fn a_panic_writes_one_error_line_with_its_thread_location_and_cause_then_flushes() {
    let log = Arc::new(Recording::default());
    let capture = Capture::default();
    let before = panic::take_hook();
    install(Arc::clone(&log) as Arc<dyn LogSink>);
    let seen = capture.clone();
    let line = Arc::new(Mutex::new(0_u32));
    let line_of_panic = Arc::clone(&line);
    let caught = thread::Builder::new()
        .name("crash-test".to_string())
        .spawn(move || {
            tracing::subscriber::with_default(seen, || {
                panic::catch_unwind(AssertUnwindSafe(|| {
                    *line_of_panic.lock().expect("the line") = line!() + 1;
                    panic!("the test's own panic: {}", 42);
                }))
                .is_err()
            })
        })
        .expect("a thread for the test")
        .join();
    // The hook goes before anything is asserted, so that a failing assert
    // does not run it.
    drop(panic::take_hook());
    panic::set_hook(before);

    assert_eq!(caught.ok(), Some(true), "the panic was caught");
    let line = *line.lock().expect("the line");
    let expected = format!(
        "ERROR mech_game::crash: panic thread=crash-test \
         location=crates/game/src/crash/tests.rs:{line}:21 \
         cause=\"the test's own panic: 42\""
    );
    assert_eq!(capture.lines(), vec![expected]);
    assert!(log.flushes.load(Ordering::Relaxed) >= 1);
}
