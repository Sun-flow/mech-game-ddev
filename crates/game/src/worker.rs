//! The worker thread (SPECS.md section 5.3): the re-run that a mismatch
//! report needs (section 13.4) runs here, on its own copy of the round's
//! inputs, and the finished report is handed to the log.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use protocol::MismatchReport;
use session::ReportRequest;

use crate::logsink::LogSink;

#[cfg(test)]
mod tests;

/// The function that builds a report: `session::report::rerun`.
pub type Rerun = fn(&ReportRequest) -> MismatchReport;

/// The worker thread's name.
const THREAD_NAME: &str = "report-worker";

/// The worker thread and the way to hand it work. Dropping it lets the
/// worker finish what it was handed, and waits for that.
#[derive(Debug)]
pub struct Worker {
    requests: Option<Sender<ReportRequest>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// Starts the thread. If the system gives no thread, requests are
    /// dropped and a diagnostics line says so.
    pub fn start(log: Arc<dyn LogSink>, rerun: Rerun) -> Worker {
        let (requests, received) = mpsc::channel();
        let thread = thread::Builder::new()
            .name(THREAD_NAME.to_string())
            .spawn(move || work(&received, log.as_ref(), rerun));
        if thread.is_err() {
            tracing::error!("the worker thread for mismatch reports could not be started");
        }
        Worker {
            requests: Some(requests),
            thread: thread.ok(),
        }
    }

    /// Hands the worker a request; the call does not wait for the report.
    pub fn request(&self, request: ReportRequest) {
        let sent = self
            .requests
            .as_ref()
            .is_some_and(|requests| requests.send(request).is_ok());
        if !sent {
            tracing::error!("a mismatch report was asked for, but the worker thread is gone");
        }
    }

    /// Lets the worker finish what it was handed and stops it.
    #[cfg(test)]
    pub fn finish(self) {
        drop(self);
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Closing the channel ends the worker's loop after the requests
        // already in it.
        self.requests = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The worker's loop: one re-run after the other. A re-run that panics is
/// caught here, so it takes down neither this thread nor the main one; its
/// report is lost and a diagnostics line says so.
fn work(requests: &Receiver<ReportRequest>, log: &dyn LogSink, rerun: Rerun) {
    for request in requests {
        match panic::catch_unwind(AssertUnwindSafe(|| rerun(&request))) {
            Ok(report) => log.save_report(report),
            Err(_) => tracing::error!(
                round = request.round,
                attempt = request.attempt,
                "the re-run for a mismatch report failed"
            ),
        }
    }
}
