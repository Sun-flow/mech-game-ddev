//! What a crash leaves behind (SPECS.md section 13.2, "A crash"; Q295).
//!
//! Once the log runs, a panic hook writes one diagnostics line at level
//! error for a panic on any thread: the thread's name, where in the source
//! it happened and the panic's message. The game is a window program on
//! Windows (section 13.1), so the default hook's message reaches no console
//! there; this line is what a crash report carries.
//!
//! A panic's location is a path of the build tree, which can hold a home
//! folder: only its part from the folder `crates/` on is written, or its
//! file name alone (HR7).

use std::any::Any;
use std::panic::{self, PanicHookInfo};
use std::sync::Arc;

use crate::logsink::LogSink;

#[cfg(test)]
mod tests;

/// The name of `gamelog`'s writing thread, which cannot wait for itself.
const LOG_WRITER_THREAD: &str = "gamelog";

/// What a field holds when there is nothing to write.
const NONE: &str = "-";

/// Installs the panic hook: it writes the line, waits until `log` has
/// written it, then hands the panic to the hook that was there before
/// (the default one, which prints it and lets the thread unwind).
pub fn install(log: Arc<dyn LogSink>) {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        write(info, log.as_ref());
        previous(info);
    }));
}

/// Writes the line of one panic and waits for the log, except on the log's
/// own writing thread.
fn write(info: &PanicHookInfo<'_>, log: &dyn LogSink) {
    let current = std::thread::current();
    let thread = current.name().unwrap_or(NONE);
    let location = info.location().map_or_else(
        || NONE.to_string(),
        |at| format!("{}:{}:{}", source_path(at.file()), at.line(), at.column()),
    );
    let cause = cause(info.payload());
    tracing::error!(thread = %thread, location = %location, cause, "panic");
    if thread != LOG_WRITER_THREAD {
        log.flush();
    }
}

/// The panic's message, when it is text.
fn cause(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or(NONE)
}

/// A source file's path from its last folder `crates` on, with `/`
/// between its parts, or its file name alone when it has no such folder:
/// never the folders above the workspace, which can name the user.
pub(crate) fn source_path(file: &str) -> String {
    let parts: Vec<&str> = file.split(['/', '\\']).collect();
    match parts.iter().rposition(|part| *part == "crates") {
        Some(start) => parts.get(start..).unwrap_or_default().join("/"),
        None => parts.last().copied().unwrap_or_default().to_string(),
    }
}
