//! The worker thread (SPECS.md section 5.3): the re-run that a mismatch
//! report needs (section 13.4) runs here, on its own copy of the round's
//! inputs, and the finished report is handed to the log.

use std::sync::Arc;

use protocol::MismatchReport;
use session::ReportRequest;

use crate::logsink::LogSink;

#[cfg(test)]
mod tests;

/// The function that builds a report: `session::report::rerun`.
pub type Rerun = fn(&ReportRequest) -> MismatchReport;

/// The worker thread and the way to hand it work.
#[derive(Debug)]
pub struct Worker {}

impl Worker {
    /// Starts the thread.
    pub fn start(log: Arc<dyn LogSink>, rerun: Rerun) -> Worker {
        let _ = (log, rerun);
        todo!()
    }

    /// Hands the worker a request; the call does not wait for the report.
    pub fn request(&self, request: ReportRequest) {
        let _ = request;
        todo!()
    }

    /// Lets the worker finish what it was handed and stops it.
    pub fn finish(self) {
        todo!()
    }
}
