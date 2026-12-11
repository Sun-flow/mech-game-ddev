//! SPECS.md section 5.3: one worker thread for the re-run that a mismatch
//! report needs; it hands the finished report to the log.

use std::sync::Arc;

use protocol::match_file::{FileEndReason, MatchOutcome, OutReason};
use protocol::message::{AiBuilder, MatchSettings};
use protocol::{MatchFile, MatchId, MismatchReport};
use session::ReportRequest;
use sim::Slot;

use super::Worker;
use crate::logsink::test_support::{Entry, Recording};

fn request(round: u32) -> ReportRequest {
    ReportRequest {
        match_file: MatchFile {
            game_version: "0.2.0".to_string(),
            match_id: MatchId([3; 16]),
            layout: 0,
            settings: MatchSettings {
                walls: 0,
                draft_ban: false,
                ai_builder: AiBuilder::Random,
            },
            walls_in_use: 0,
            seats: Vec::new(),
            bans: Vec::new(),
            rounds: Vec::new(),
            outcome: MatchOutcome::NotFinished,
            winner_team: 255,
            reason: FileEndReason::None,
            out_slot: 255,
            out_reason: OutReason::None,
        },
        round,
        attempt: 0,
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
