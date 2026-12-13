//! The worker thread (SPECS.md section 5.3): the re-run that a mismatch
//! report needs (section 13.4) runs here, on its own copy of the round's
//! inputs, and the finished report is handed to the log. A feedback file
//! (section 13.10) is gathered and written here too, and the match files of
//! the Replays screen are read (section 10.16); the outcomes come back to
//! the main thread.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use gamelog::feedback::{FeedbackRequest, SavedFeedback};
use protocol::MismatchReport;
use session::ReportRequest;

use crate::logsink::LogSink;
use crate::replays;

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
    requests: Option<Sender<Job>>,
    /// The outcomes of feedback saves, in the order they finished.
    feedback: Receiver<Option<SavedFeedback>>,
    /// Where an outcome is put when no thread can give one.
    no_thread: Sender<Option<SavedFeedback>>,
    /// The readings of the Replays screen, in the order they finished.
    replays: Receiver<replays::Read>,
    thread: Option<JoinHandle<()>>,
}

/// One piece of work for the worker.
enum Job {
    /// A mismatch report's re-run.
    Report(Box<ReportRequest>),
    /// A feedback file to gather and write.
    Feedback(Box<FeedbackRequest>),
    /// The Replays screen's Save, if any, then its reading.
    Replays(replays::Job),
}

/// Where the worker sends its outcomes.
struct Outcomes {
    saved: Sender<Option<SavedFeedback>>,
    replays: Sender<replays::Read>,
}

impl Worker {
    /// Starts the thread. If the system gives no thread, requests are
    /// dropped and a diagnostics line says so.
    pub fn start(log: Arc<dyn LogSink>, rerun: Rerun) -> Worker {
        let (requests, received) = mpsc::channel();
        let (saved, feedback) = mpsc::channel();
        let (read, replays) = mpsc::channel();
        let no_thread = saved.clone();
        let outcomes = Outcomes {
            saved,
            replays: read,
        };
        let thread = thread::Builder::new()
            .name(THREAD_NAME.to_string())
            .spawn(move || work(&received, &outcomes, log.as_ref(), rerun));
        if thread.is_err() {
            tracing::error!("the worker thread for mismatch reports could not be started");
        }
        Worker {
            requests: Some(requests),
            feedback,
            no_thread,
            replays,
            thread: thread.ok(),
        }
    }

    /// Hands the worker a request; the call does not wait for the report.
    pub fn request(&self, request: ReportRequest) {
        if !self.send(Job::Report(Box::new(request))) {
            tracing::error!("a mismatch report was asked for, but the worker thread is gone");
        }
    }

    /// Hands the worker a job; false when the thread is gone.
    fn send(&self, job: Job) -> bool {
        self.thread.is_some()
            && self
                .requests
                .as_ref()
                .is_some_and(|requests| requests.send(job).is_ok())
    }

    /// Section 10.14, Save: hands the worker a feedback file to gather and
    /// write; the call does not wait. The outcome comes back through
    /// [`Worker::take_feedback`].
    pub fn save_feedback(&self, request: FeedbackRequest) {
        if !self.send(Job::Feedback(Box::new(request))) {
            tracing::warn!("a feedback file was to be saved, but the worker thread is gone");
            // The screen says "The file could not be saved." at once.
            let _ = self.no_thread.send(None);
        }
    }

    /// The outcome of a feedback save the worker has finished since this was
    /// last asked: the file written, or `None` inside when it could not be
    /// written.
    pub fn take_feedback(&self) -> Option<Option<SavedFeedback>> {
        self.feedback.try_recv().ok()
    }

    /// Section 10.16: hands the worker the Replays screen's Save, if any,
    /// and a reading of the match files; the call does not wait. Returns
    /// false when the thread is gone, and nothing will come back.
    pub fn read_replays(&self, job: replays::Job) -> bool {
        let sent = self.send(Job::Replays(job));
        if !sent {
            tracing::warn!("the match files were to be read, but the worker thread is gone");
        }
        sent
    }

    /// A reading of the match files the worker has finished since this was
    /// last asked.
    pub fn take_replays(&self) -> Option<replays::Read> {
        self.replays.try_recv().ok()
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

/// The worker's loop: one job after the other. A re-run that panics is
/// caught here, so it takes down neither this thread nor the main one; its
/// report is lost and a diagnostics line says so. A feedback save's outcome
/// goes back on `saved`: the file, or `None` when it could not be written
/// (the log has written the warn line). A reading of the match files goes
/// back on its own channel; one that panics comes back empty.
fn work(requests: &Receiver<Job>, outcomes: &Outcomes, log: &dyn LogSink, rerun: Rerun) {
    for job in requests {
        match job {
            Job::Report(request) => {
                match panic::catch_unwind(AssertUnwindSafe(|| rerun(&request))) {
                    Ok(report) => log.save_report(report),
                    Err(_) => tracing::error!(
                        round = request.round,
                        attempt = request.attempt,
                        "the re-run for a mismatch report failed"
                    ),
                }
            }
            Job::Feedback(request) => {
                let outcome = panic::catch_unwind(AssertUnwindSafe(|| log.save_feedback(&request)));
                let written = match outcome {
                    Ok(Ok(written)) => Some(written),
                    Ok(Err(_)) => None,
                    Err(_) => {
                        tracing::error!("gathering a feedback file failed");
                        None
                    }
                };
                // The main thread may be gone at close: nothing waits then.
                let _ = outcomes.saved.send(written);
            }
            Job::Replays(job) => {
                let read = panic::catch_unwind(AssertUnwindSafe(|| replays::work(&job, log)))
                    .unwrap_or_else(|_| {
                        tracing::error!("reading the match files failed");
                        replays::Read {
                            rows: Vec::new(),
                            saved: job.save.as_ref().map(|_| false),
                        }
                    });
                let _ = outcomes.replays.send(read);
            }
        }
    }
}
