//! The worker thread (SPECS.md section 5.3): the re-run that a mismatch
//! report needs (section 13.4) runs here, on its own copy of the round's
//! inputs, and the finished report is handed to the log. A feedback file
//! (section 13.10) is gathered and written here too, and uploaded on Send
//! (R18.15), and the match files of the Replays screen are read (section
//! 10.16); the outcomes come back to the main thread. The jobs are done one
//! at a time, so one that arrives during an upload waits for it, at most
//! the upload's 30 seconds.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use gamelog::feedback::{FeedbackRequest, SavedFeedback};
use protocol::{EventContext, EventKind, GameEvent, MismatchReport};
use session::ReportRequest;

use crate::logsink::LogSink;
use crate::replays;
use crate::upload::{self, Failure, Service};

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
    /// The outcomes of feedback saves and uploads, in the order they
    /// finished.
    feedback: Receiver<FeedbackDone>,
    /// Where an outcome is put when no thread can give one.
    no_thread: Sender<FeedbackDone>,
    /// The readings of the Replays screen, in the order they finished.
    replays: Receiver<replays::Read>,
    thread: Option<JoinHandle<()>>,
}

/// Where a feedback file is sent, and the game version its request names
/// (R18.15).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sending {
    /// The service.
    pub service: Service,
    /// The game version, for the header `X-Game-Version`.
    pub game_version: String,
}

/// How an upload ended (section 10.14, "States").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Upload {
    /// The service answered 201.
    Sent,
    /// Anything else: another status, or no connection or answer.
    NotSent,
    /// The saved file is over the upload limit: nothing was sent.
    TooLarge,
}

/// The worker's answer to a save, a save with its upload, or an upload
/// alone.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FeedbackDone {
    /// The file written, or the one "Try again" sent; `None` when it could
    /// not be written.
    pub saved: Option<SavedFeedback>,
    /// How the upload ended, when one was asked for and the file was
    /// written.
    pub upload: Option<Upload>,
}

/// One piece of work for the worker.
enum Job {
    /// A mismatch report's re-run.
    Report(Box<ReportRequest>),
    /// A feedback file to gather and write, and with `send` to upload.
    Feedback {
        request: Box<FeedbackRequest>,
        send: Option<Sending>,
    },
    /// "Try again": a saved feedback file to upload again.
    Upload {
        saved: Box<SavedFeedback>,
        sending: Sending,
    },
    /// The Replays screen's Save, if any, then its reading.
    Replays(replays::Job),
}

/// Where the worker sends its outcomes.
struct Outcomes {
    saved: Sender<FeedbackDone>,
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

    /// Section 10.14, Send and "Save only": hands the worker a feedback
    /// file to gather and write, and with `send` to upload once written
    /// (R18.15); the call does not wait. The outcome comes back through
    /// [`Worker::take_feedback`].
    pub fn save_feedback(&self, request: FeedbackRequest, send: Option<Sending>) {
        let job = Job::Feedback {
            request: Box::new(request),
            send,
        };
        if !self.send(job) {
            tracing::warn!("a feedback file was to be saved, but the worker thread is gone");
            // The screen says "The file could not be saved." at once.
            let _ = self.no_thread.send(FeedbackDone {
                saved: None,
                upload: None,
            });
        }
    }

    /// Section 10.14, "Try again": hands the worker a saved feedback file
    /// to upload again; the call does not wait. The outcome comes back
    /// through [`Worker::take_feedback`], with the same file.
    pub fn send_feedback(&self, saved: SavedFeedback, sending: Sending) {
        let job = Job::Upload {
            saved: Box::new(saved.clone()),
            sending,
        };
        if !self.send(job) {
            tracing::warn!("a feedback file was to be sent, but the worker thread is gone");
            let _ = self.no_thread.send(FeedbackDone {
                saved: Some(saved),
                upload: Some(Upload::NotSent),
            });
        }
    }

    /// The outcome of a feedback save or upload the worker has finished
    /// since this was last asked.
    pub fn take_feedback(&self) -> Option<FeedbackDone> {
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
/// (the log has written the warn line), and how its upload ended when one
/// was asked for. A reading of the match files goes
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
            Job::Feedback { request, send } => {
                let outcome = panic::catch_unwind(AssertUnwindSafe(|| log.save_feedback(&request)));
                let saved = match outcome {
                    Ok(Ok(written)) => Some(written),
                    Ok(Err(_)) => None,
                    Err(_) => {
                        tracing::error!("gathering a feedback file failed");
                        None
                    }
                };
                let upload = saved
                    .as_ref()
                    .zip(send.as_ref())
                    .map(|(saved, sending)| upload_guarded(saved, sending, log));
                // The main thread may be gone at close: nothing waits then.
                let _ = outcomes.saved.send(FeedbackDone { saved, upload });
            }
            Job::Upload { saved, sending } => {
                let upload = upload_guarded(&saved, &sending, log);
                let _ = outcomes.saved.send(FeedbackDone {
                    saved: Some(*saved),
                    upload: Some(upload),
                });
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

/// [`upload_saved`], with a panic inside it caught: the file then counts as
/// not sent.
fn upload_guarded(saved: &SavedFeedback, sending: &Sending, log: &dyn LogSink) -> Upload {
    panic::catch_unwind(AssertUnwindSafe(|| upload_saved(saved, sending, log))).unwrap_or_else(
        |_| {
            tracing::error!("sending a feedback file failed");
            Upload::NotSent
        },
    )
}

/// R18.15: one attempt to upload a saved feedback file: its bytes as they
/// are on disk go to the service. A file over the upload limit is not sent,
/// and no event is written for it. Every other attempt ends with a
/// `feedback_sent` event, and one that failed with one diagnostics line
/// that holds the status or the kind of failure and no address or path.
fn upload_saved(saved: &SavedFeedback, sending: &Sending, log: &dyn LogSink) -> Upload {
    if saved.bytes > upload::UPLOAD_LIMIT_BYTES {
        return Upload::TooLarge;
    }
    let result = match std::fs::read(&saved.path) {
        Ok(body) => upload::post_feedback(&sending.service, body, &sending.game_version),
        Err(_) => {
            tracing::warn!("a feedback file was not sent: it could not be read");
            log.event(sent_event(saved, false));
            return Upload::NotSent;
        }
    };
    match result {
        Ok(()) => {
            log.event(sent_event(saved, true));
            Upload::Sent
        }
        // The file grew past the limit since it was saved.
        Err(Failure::TooLarge) => Upload::TooLarge,
        Err(failure) => {
            tracing::warn!("a feedback file was not sent: {}", failure.code());
            log.event(sent_event(saved, false));
            Upload::NotSent
        }
    }
}

/// `feedback_sent` for one attempt (section 13.2).
fn sent_event(saved: &SavedFeedback, ok: bool) -> GameEvent {
    GameEvent {
        context: EventContext::default(),
        kind: EventKind::FeedbackSent {
            file: saved.name.clone(),
            bytes: saved.bytes,
            ok,
        },
    }
}
