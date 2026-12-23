//! SPECS.md section 5.3: one worker thread for the re-run that a mismatch
//! report needs; it hands the finished report to the log. It also gathers
//! and writes a feedback file and, on Send, uploads it (R18.15).

use std::sync::Arc;

use std::time::Duration;

use gamelog::feedback::SavedFeedback;
use protocol::{EventKind, MismatchReport};
use session::ReportRequest;
use sim::Slot;

use super::{FeedbackDone, Sending, Upload, Worker};
use crate::logsink::test_support::{Entry, Recording, match_file, temp_folder};
use crate::logsink::{FileLog, LogSink};
use crate::upload::Service;
use crate::upload::test_support::{Answer, TestServer, refused_address};

fn request(round: u32) -> ReportRequest {
    ReportRequest {
        match_file: match_file(3),
        round,
        attempt: 0,
        board: 0,
        pairs: Vec::new(),
        out: Vec::new(),
        player: Slot(1),
        digests: Vec::new(),
        corrupt_tick: None,
    }
}

/// A re-run for the test: the report says which request it is of.
fn report_of(request: &ReportRequest) -> MismatchReport {
    MismatchReport {
        match_id: request.match_file.match_id,
        round: request.round,
        attempt: request.attempt,
        board: 0,
        player: request.player,
        match_file: Vec::new(),
        first_bad_tick: 0,
        digests: Vec::new(),
        self_consistent: true,
        window: Vec::new(),
    }
}

/// A re-run that fails on round 13.
fn fails_on_round_13(request: &ReportRequest) -> MismatchReport {
    assert_ne!(request.round, 13, "the re-run of round 13 fails");
    report_of(request)
}

#[test]
fn a_finished_report_is_handed_to_the_log() {
    let log = Arc::new(Recording::default());
    let worker = Worker::start(log.clone(), report_of);
    worker.request(request(4));
    worker.finish();
    assert_eq!(log.entries(), vec![Entry::Report(report_of(&request(4)))]);
}

#[test]
fn reports_are_made_one_after_the_other_in_the_order_asked() {
    let log = Arc::new(Recording::default());
    let worker = Worker::start(log.clone(), report_of);
    for round in 1..=5 {
        worker.request(request(round));
    }
    worker.finish();
    let rounds: Vec<u32> = log
        .entries()
        .into_iter()
        .map(|entry| match entry {
            Entry::Report(report) => report.round,
            other => panic!("not a report: {other:?}"),
        })
        .collect();
    assert_eq!(rounds, [1, 2, 3, 4, 5]);
}

#[test]
fn a_re_run_that_panics_takes_down_neither_the_main_thread_nor_the_worker() {
    let log = Arc::new(Recording::default());
    let worker = Worker::start(log.clone(), fails_on_round_13);
    worker.request(request(13));
    worker.request(request(14));
    // The main thread goes on, and so does the worker: the next request is
    // still answered.
    worker.finish();
    assert_eq!(log.entries(), vec![Entry::Report(report_of(&request(14)))]);
}

#[test]
fn the_re_run_happens_on_a_thread_of_its_own() {
    fn on_the_worker(request: &ReportRequest) -> MismatchReport {
        assert_eq!(std::thread::current().name(), Some("report-worker"));
        report_of(request)
    }
    let log = Arc::new(Recording::default());
    let worker = Worker::start(log.clone(), on_the_worker);
    worker.request(request(1));
    worker.finish();
    assert_eq!(log.entries().len(), 1);
}

/// A feedback request with nothing to gather.
fn feedback_request() -> gamelog::feedback::FeedbackRequest {
    use protocol::feedback::{
        FeedbackForm, FeedbackKind, FeedbackScreen, GraphicsBackend, Ratings,
    };
    gamelog::feedback::FeedbackRequest {
        game_version: "0.7.0".to_string(),
        os: protocol::event::Os::Linux,
        graphics_backend: GraphicsBackend::Vulkan,
        instance: "main".to_string(),
        form: FeedbackForm::Experience,
        kind: FeedbackKind::Experience,
        severity: None,
        screen: FeedbackScreen::MainMenu,
        repeats: None,
        ratings: Ratings::default(),
        match_id: None,
        round: None,
        after_crash: false,
        details: "More maps".to_string(),
        wanted: String::new(),
        enjoyed: String::new(),
        frustrated: String::new(),
        too_strong: Vec::new(),
        too_weak: Vec::new(),
        settings: None,
        files: Vec::new(),
    }
}

/// Waits for the worker's answer to a feedback save or upload.
fn feedback_outcome(worker: &Worker) -> FeedbackDone {
    for _ in 0..3_000 {
        if let Some(outcome) = worker.take_feedback() {
            return outcome;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the worker gave no answer");
}

/// Where a test's upload goes: `server`, as game version 0.7.0.
fn sending_to(server: &TestServer) -> Sending {
    Sending {
        service: server.service(Duration::from_secs(20)),
        game_version: "0.7.0".to_string(),
    }
}

/// The `feedback_sent` events a recording log was handed, as (file, bytes,
/// ok).
fn sent_events(log: &Recording) -> Vec<(String, u64, bool)> {
    log.events()
        .into_iter()
        .filter_map(|event| match event.kind {
            EventKind::FeedbackSent { file, bytes, ok } => Some((file, bytes, ok)),
            _ => None,
        })
        .collect()
}

/// Section 10.14, Saving: "Save only" gathers and writes the files on the
/// worker thread and sends nothing; the outcome comes back once.
#[test]
fn section_10_14_a_feedback_file_is_saved_on_the_worker() {
    let log = Arc::new(Recording::default());
    let worker = Worker::start(log.clone(), report_of);
    assert_eq!(worker.take_feedback(), None);
    worker.save_feedback(feedback_request(), None);
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, None, "nothing was to be sent");
    let saved = done.saved.expect("written");
    assert_eq!(saved.name, "feedback-20261211-101500.json");
    assert_eq!(saved.file.details, "More maps");
    assert_eq!(worker.take_feedback(), None, "once");
    worker.finish();
    assert_eq!(
        log.entries(),
        vec![Entry::Feedback(Box::new(feedback_request()))]
    );
}

/// Section 10.14, Not saved: a file that cannot be written comes back as
/// `None`, and nothing is uploaded, with Send as with "Save only".
#[test]
fn section_10_14_a_feedback_file_that_cannot_be_written() {
    let log = Arc::new(Recording {
        feedback_fails: true,
        ..Recording::default()
    });
    let server = TestServer::start(vec![Answer::Status(201)]);
    let worker = Worker::start(log.clone(), report_of);
    worker.save_feedback(feedback_request(), None);
    let done = feedback_outcome(&worker);
    assert_eq!((done.saved, done.upload), (None, None));
    worker.save_feedback(feedback_request(), Some(sending_to(&server)));
    let done = feedback_outcome(&worker);
    assert_eq!((done.saved, done.upload), (None, None));
    worker.finish();
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
}

/// A real log in a fresh data folder: its feedback files are on disk.
fn log_on_disk(name: &str) -> (Arc<FileLog>, std::path::PathBuf) {
    let data = temp_folder(name);
    let log = Arc::new(FileLog::start_in(&data, "main").expect("a log in the test folder"));
    (log, data)
}

/// The lines of the data folder's event log that are of event `name`.
fn event_lines(data: &std::path::Path, name: &str) -> Vec<String> {
    let logs = data.join("logs");
    let events = std::fs::read_dir(&logs)
        .expect("the logs folder")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("events-"))
        })
        .expect("the event log");
    std::fs::read_to_string(events)
        .expect("the event log's text")
        .lines()
        .filter(|line| line.contains(&format!("\"ev\":\"{name}\"")))
        .map(str::to_string)
        .collect()
}

/// R18.15 and AC114: Send saves the file and posts exactly its bytes to
/// `/v1/feedback`, on the worker thread, with the game version; 201 is
/// "Sent", and the attempt ends with `feedback_sent`.
#[test]
fn r18_15_send_posts_exactly_the_saved_file() {
    let (log, data) = log_on_disk("worker-send");
    let server = TestServer::start(vec![Answer::Status(201)]);
    let worker = Worker::start(log.clone(), report_of);
    worker.save_feedback(feedback_request(), Some(sending_to(&server)));
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, Some(Upload::Sent));
    let saved = done.saved.expect("written");
    let on_disk = std::fs::read(&saved.path).expect("the saved file");
    assert_eq!(u64::try_from(on_disk.len()).unwrap(), saved.bytes);

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/v1/feedback");
    assert_eq!(requests[0].file(), on_disk, "the saved file's bytes");
    assert_eq!(requests[0].header("content-type"), Some("application/gzip"));
    assert_eq!(requests[0].header("x-game-version"), Some("0.7.0"));
    // What was posted is what the service takes: a format 2 object.
    let posted = gamelog::feedback::feedback_from_json(&String::from_utf8_lossy(&on_disk))
        .expect("a sound feedback file");
    assert_eq!(posted.format, 2);

    worker.finish();
    log.flush();
    let sent = event_lines(&data, "feedback_sent");
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(
        sent[0].contains(&format!("\"file\":\"{}\"", saved.name)),
        "{}",
        sent[0]
    );
    assert!(
        sent[0].contains(&format!("\"bytes\":{}", saved.bytes)),
        "{}",
        sent[0]
    );
    assert!(sent[0].contains("\"ok\":true"), "{}", sent[0]);
    assert_eq!(event_lines(&data, "feedback_saved").len(), 1);
    let _ = std::fs::remove_dir_all(&data);
}

/// R18.15 and AC114: a 500, a 429 and no connection are "Not sent", the
/// file being saved in each case; "Try again" posts the same file again,
/// and each attempt ends with its own `feedback_sent`.
#[test]
fn r18_15_not_sent_keeps_the_file_and_try_again_sends_it_again() {
    let (log, data) = log_on_disk("worker-not-sent");
    let server = TestServer::start(vec![
        Answer::Status(500),
        Answer::Status(429),
        Answer::Status(201),
    ]);
    let worker = Worker::start(log.clone(), report_of);
    worker.save_feedback(feedback_request(), Some(sending_to(&server)));
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, Some(Upload::NotSent));
    let saved = done.saved.expect("the file is saved all the same");
    let on_disk = std::fs::read(&saved.path).expect("the saved file");

    // "Try again": the limit of the service's address, then success.
    worker.send_feedback(saved.clone(), sending_to(&server));
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, Some(Upload::NotSent));
    assert_eq!(done.saved.as_ref(), Some(&saved), "the same file");
    worker.send_feedback(saved.clone(), sending_to(&server));
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, Some(Upload::Sent));
    let requests = server.requests();
    assert_eq!(requests.len(), 3);
    assert!(requests.iter().all(|request| request.file() == on_disk));

    // No connection at all.
    let nowhere = Sending {
        service: Service {
            address: refused_address(),
            time_limit: Duration::from_secs(20),
        },
        game_version: "0.7.0".to_string(),
    };
    worker.send_feedback(saved.clone(), nowhere);
    assert_eq!(feedback_outcome(&worker).upload, Some(Upload::NotSent));

    worker.finish();
    log.flush();
    let oks: Vec<bool> = event_lines(&data, "feedback_sent")
        .iter()
        .map(|line| line.contains("\"ok\":true"))
        .collect();
    assert_eq!(oks, [false, false, true, false], "one event an attempt");
    // One file was written, whatever the uploads did.
    assert_eq!(event_lines(&data, "feedback_saved").len(), 1);
    let files = std::fs::read_dir(data.join("feedback")).unwrap().count();
    assert_eq!(files, 1);
    let _ = std::fs::remove_dir_all(&data);
}

/// The diagnostics lines this crate writes on this thread while a test
/// runs: each line's level and its message. The libraries' own lines, which
/// reach the subscriber when another test has started the log's bridge, are
/// the log's to judge by its level rules (section 13.2), not this test's.
#[derive(Clone, Default)]
struct Lines(Arc<std::sync::Mutex<Vec<(tracing::Level, String)>>>);

/// Keeps a line's message.
struct Message<'a>(&'a mut String);

impl tracing::field::Visit for Message<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            *self.0 = format!("{value:?}");
        } else {
            // A field would be part of the line too: keep it in sight.
            self.0.push_str(&format!(" {}={value:?}", field.name()));
        }
    }
}

impl tracing::Subscriber for Lines {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        let own = module_path!().split("::").next();
        metadata.target().split("::").next() == own
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut message = String::new();
        event.record(&mut Message(&mut message));
        let line = (*event.metadata().level(), message);
        self.0.lock().expect("the lines").push(line);
    }

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

/// R18.15: an upload that failed writes one diagnostics line, at warn, that
/// holds the status or the kind of failure and nothing else: not the file's
/// path or folder, and no address. The attempt is made on the test's own
/// thread, where the lines are caught.
#[test]
fn r18_15_a_failed_upload_writes_one_line_with_no_path_and_no_address() {
    let log = Recording::default();
    let folder = temp_folder("worker-not-sent-line");
    let path = folder.join("feedback-20261211-101500.json");
    std::fs::write(&path, b"{}").unwrap();
    let saved = SavedFeedback {
        name: "feedback-20261211-101500.json".to_string(),
        path,
        bytes: 2,
        file: gamelog::feedback::build_feedback(
            &feedback_request(),
            std::time::SystemTime::UNIX_EPOCH,
        ),
    };
    let server = TestServer::start(vec![Answer::Status(500)]);
    let refused = refused_address();
    let nowhere = Sending {
        service: Service {
            address: refused.clone(),
            time_limit: Duration::from_secs(20),
        },
        game_version: "0.7.0".to_string(),
    };
    let gone = SavedFeedback {
        path: folder.join("feedback-gone.json"),
        ..saved.clone()
    };

    let lines = Lines::default();
    let uploads = tracing::subscriber::with_default(lines.clone(), || {
        [
            super::upload_saved(&saved, &sending_to(&server), &log),
            super::upload_saved(&saved, &nowhere, &log),
            super::upload_saved(&gone, &sending_to(&server), &log),
        ]
    });
    assert_eq!(uploads, [Upload::NotSent; 3]);
    assert_eq!(server.requests().len(), 1);

    let written = lines.0.lock().expect("the lines").clone();
    let warn = tracing::Level::WARN;
    assert_eq!(
        written,
        [
            (warn, "a feedback file was not sent: status 500".to_string()),
            (
                warn,
                "a feedback file was not sent: connect_failed".to_string()
            ),
            (
                warn,
                "a feedback file was not sent: it could not be read".to_string()
            ),
        ]
    );
    let server_address = server.service(Duration::from_secs(20)).address;
    let folder_text = folder.to_string_lossy().into_owned();
    for (_, line) in &written {
        for secret in [
            folder_text.as_str(),
            "feedback-20261211-101500.json",
            "feedback-gone.json",
            server_address.as_str(),
            refused.as_str(),
            "127.0.0.1",
            "localhost",
            "http",
        ] {
            assert!(!line.contains(secret), "{line:?} holds {secret:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// R18.15 and AC114: a saved file that packs to more than 8 MiB is not posted, and no event is
/// written for it.
#[test]
fn r18_15_a_saved_file_over_the_limit_is_not_posted() {
    let log = Arc::new(Recording::default());
    let server = TestServer::start(vec![Answer::Status(201)]);
    let worker = Worker::start(log.clone(), report_of);
    let folder = temp_folder("worker-too-large");
    let path = folder.join("feedback-20261211-101500.json");
    let bytes = crate::upload::test_support::noise(12 * 1024 * 1024);
    std::fs::write(&path, &bytes).unwrap();
    let saved = SavedFeedback {
        name: "feedback-20261211-101500.json".to_string(),
        path,
        bytes: u64::try_from(bytes.len()).unwrap(),
        file: gamelog::feedback::build_feedback(
            &feedback_request(),
            std::time::SystemTime::UNIX_EPOCH,
        ),
    };
    worker.send_feedback(saved.clone(), sending_to(&server));
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, Some(Upload::TooLarge));
    assert_eq!(done.saved, Some(saved));
    worker.finish();
    assert!(server.requests().is_empty(), "nothing was posted");
    assert!(sent_events(&log).is_empty(), "no event for a file not sent");
    let _ = std::fs::remove_dir_all(&folder);
}

/// R18.15: a saved file that is gone when it is to be sent is "Not sent",
/// with its event; nothing is posted.
#[test]
fn r18_15_a_file_that_cannot_be_read_is_not_sent() {
    let log = Arc::new(Recording::default());
    let server = TestServer::start(vec![Answer::Status(201)]);
    let worker = Worker::start(log.clone(), report_of);
    // The recording log names a file it does not write.
    worker.save_feedback(feedback_request(), Some(sending_to(&server)));
    let done = feedback_outcome(&worker);
    assert_eq!(done.upload, Some(Upload::NotSent));
    let saved = done.saved.expect("named");
    worker.finish();
    assert!(server.requests().is_empty());
    assert_eq!(sent_events(&log), [(saved.name, saved.bytes, false)]);
}
