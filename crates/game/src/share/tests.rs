//! SPECS.md section 22 without the frame: which match files can be sent
//! (R22.3), the copy that is sent (R22.4), the setting (R22.1), one request
//! on a thread of its own with its event (R22.5, R22.6), to a server of
//! the test's own (AC149 to AC151).

use std::sync::Arc;
use std::time::Duration;

use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FileRound, FileSeat, MatchOutcome, NOBODY,
    decode_match_file,
};
use protocol::message::{AiLevel, SeatKind};
use protocol::situation::FileSituation;
use protocol::{EventKind, MatchFile, MatchId, StateDigest};
use settings::NetworkSettings;
use sim::LayoutId;
use sim::rules::situation::Situation;

use super::{Sharing, THREAD_NAME, can_be_sent, copy_of, send};
use crate::logsink::LogSink;
use crate::logsink::test_support::{Lines, Recording, match_file};
use crate::upload::test_support::{Answer, TestServer, noise, refused_address};
use crate::upload::{MATCH_PATH, Service};
use crate::worker::Sending;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A time limit long enough for a server on this machine.
const SOON: Duration = Duration::from_secs(20);

fn seat(slot: u8, kind: SeatKind, name: &str) -> FileSeat {
    FileSeat {
        slot,
        team: slot,
        kind,
        colour: slot + 1,
        builder: AiLevel::Random,
        name: name.to_string(),
    }
}

fn round(number: u32, status: AttemptStatus) -> FileRound {
    FileRound {
        round: number,
        pairs: Vec::new(),
        plans: Vec::new(),
        attempts: vec![FileAttempt {
            attempt: 0,
            final_tick: 900,
            digest: StateDigest([7; 16]),
            status,
            out: Vec::new(),
        }],
        out_at_build: Vec::new(),
    }
}

/// A finished duel of three rounds whose battles counted, with names and a
/// clock time, its identifier sixteen bytes of `id`.
fn finished(id: u8) -> MatchFile {
    MatchFile {
        game_version: VERSION.to_string(),
        seats: vec![
            seat(0, SeatKind::Person, "Kestrel"),
            seat(1, SeatKind::Person, "Halcyon"),
        ],
        rounds: (1..=3)
            .map(|number| round(number, AttemptStatus::Verified))
            .collect(),
        outcome: MatchOutcome::Won,
        winner_team: 0,
        reason: FileEndReason::LifePoints,
        out_slot: NOBODY,
        started: 1_798_797_000_000,
        ..match_file(id)
    }
}

/// The settings a first start has: nothing shared, nothing answered yet.
fn not_asked() -> NetworkSettings {
    settings::Settings::default().network
}

fn shares() -> NetworkSettings {
    NetworkSettings {
        share_matches: true,
        share_asked: true,
        ..not_asked()
    }
}

fn declined() -> NetworkSettings {
    NetworkSettings {
        share_asked: true,
        ..not_asked()
    }
}

fn to(service: Service) -> Sending {
    Sending {
        service,
        game_version: VERSION.to_string(),
    }
}

fn recording() -> (Arc<Recording>, Arc<dyn LogSink>) {
    let log = Arc::new(Recording::default());
    let sink: Arc<dyn LogSink> = log.clone();
    (log, sink)
}

/// The `match_sent` events a log holds: match, bytes, ok.
fn sent_events(log: &Recording) -> Vec<(Option<MatchId>, u64, bool)> {
    log.events()
        .into_iter()
        .filter_map(|event| match event.kind {
            EventKind::MatchSent { bytes, ok } => Some((event.context.match_id, bytes, ok)),
            _ => None,
        })
        .collect()
}

/// R22.3: a match that finished, with a battle that counted, from round 1.
#[test]
fn r22_3_which_match_files_can_be_sent() {
    assert!(can_be_sent(&finished(1)));

    // Not finished: the file written after a Result screen.
    let mut running = finished(1);
    running.outcome = MatchOutcome::NotFinished;
    assert!(!can_be_sent(&running));

    // No battle of it counted: a match someone left in Build 1, or one
    // whose every battle was not verified.
    let mut empty = finished(1);
    empty.rounds.clear();
    assert!(!can_be_sent(&empty));
    let mut unverified = finished(1);
    unverified.rounds = vec![
        round(1, AttemptStatus::NotVerified),
        round(2, AttemptStatus::NotConfirmed),
    ];
    assert!(!can_be_sent(&unverified));

    // One counted battle is enough.
    let mut one = finished(1);
    one.rounds = vec![
        round(1, AttemptStatus::NotVerified),
        round(2, AttemptStatus::Verified),
    ];
    assert!(can_be_sent(&one));

    // A surrender after counted battles is a finished match.
    let mut surrendered = finished(1);
    surrendered.reason = FileEndReason::Surrender;
    surrendered.out_slot = 1;
    assert!(can_be_sent(&surrendered));

    // Started from a situation (section 13.11): not a match a player
    // played from round 1.
    let mut later = finished(1);
    later.rounds.drain(..2);
    let situation = Situation::new(LayoutId::Duel, &later.settings.rules(), 3);
    later.situation = Some(FileSituation::from(&situation));
    assert!(!can_be_sent(&later));
}

/// R22.4 (A269, A273, A274): the copy keeps the display names of the seats
/// it is given, the sender's own and those of the players who agreed, and
/// no other person's, and has no clock time; it is the file otherwise and
/// still reads as a match file. With no seat known, no name stays.
#[test]
fn r22_4_the_copy_keeps_the_names_of_the_players_who_agreed_alone() {
    let file = finished(2);
    let names = |named: &[u8]| -> Vec<String> {
        let copy = copy_of(&file, named);
        assert_eq!(copy.started, 0);
        let mut expected = file.clone();
        expected.started = 0;
        for (seat, copied) in expected.seats.iter_mut().zip(&copy.seats) {
            seat.name.clone_from(&copied.name);
        }
        assert_eq!(copy, expected, "nothing else changes");
        let bytes = protocol::match_file::encode_match_file(&copy);
        assert_eq!(decode_match_file(&bytes), Ok(copy.clone()));
        copy.seats.into_iter().map(|seat| seat.name).collect()
    };
    assert_eq!(names(&[0]), ["Kestrel", ""]);
    assert_eq!(names(&[1]), ["", "Halcyon"]);
    assert_eq!(names(&[0, 1]), ["Kestrel", "Halcyon"]);
    assert_eq!(names(&[]), ["", ""]);
    // The file on disk is not touched.
    assert_eq!(file.seats[1].name, "Halcyon");
    assert_eq!(file.started, 1_798_797_000_000);
}

/// AC149: with `share_matches` off, a finished match is not sent, whether
/// the player answered "No thanks" or has not answered yet.
#[test]
fn ac149_off_sends_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    for (number, network) in [declined(), not_asked()].into_iter().enumerate() {
        let mut sharing = Sharing::default();
        let file = finished(3 + number as u8);
        sharing.match_file_written(&file, &[0], true, &network, Some(&service), &sink);
        assert_eq!(sharing.started(), 0, "no upload was started");
    }
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
}

/// AC149: with `share_matches` on, a finished match goes once to
/// `/v1/match` as the copy of R22.4, packed, with the game version in its
/// header; `match_sent` says its size and `ok`; writing the file again
/// sends nothing more.
#[test]
fn ac149_on_sends_the_copy_once() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let mut sharing = Sharing::default();
    let file = finished(5);
    let service = to(server.service(SOON));
    sharing.match_file_written(&file, &[0], true, &shares(), Some(&service), &sink);
    sharing.wait();

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, MATCH_PATH);
    assert_eq!(request.path, "/v1/match");
    assert_eq!(request.header("content-type"), Some("application/gzip"));
    assert_eq!(request.header("x-game-version"), Some(VERSION));
    let sent = request.file();
    let read = decode_match_file(&sent).expect("a match file");
    assert_eq!(read, copy_of(&file, &[0]));
    assert_eq!(read.seats[0].name, "Kestrel");
    assert_eq!(
        read.seats[1].name, "",
        "the other player's name is not sent"
    );
    assert!(
        !sent.windows(7).any(|window| window == b"Halcyon"),
        "the other player's name is not in the bytes"
    );
    assert_eq!(read.started, 0);
    assert_eq!(
        sent_events(&log),
        vec![(Some(file.match_id), sent.len() as u64, true)]
    );

    // The file is written again (kept, or a later frame): not sent again.
    sharing.match_file_written(&file, &[0], true, &shares(), Some(&service), &sink);
    sharing.wait();
    assert_eq!(sharing.started(), 1, "one upload for the match");
    assert_eq!(server.requests().len(), 1);
}

/// R22.3: "Turning the setting on sends no earlier match": a match whose
/// Game over came with the setting off is not sent when its file is
/// written again with the setting on; the next match is.
#[test]
fn r22_3_turning_the_setting_on_sends_no_earlier_match() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    let mut sharing = Sharing::default();
    let earlier = finished(6);
    sharing.match_file_written(&earlier, &[0], true, &not_asked(), Some(&service), &sink);
    sharing.match_file_written(&earlier, &[0], true, &shares(), Some(&service), &sink);
    assert_eq!(sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());

    let next = finished(7);
    sharing.match_file_written(&next, &[0], true, &shares(), Some(&service), &sink);
    sharing.wait();
    assert_eq!(sharing.started(), 1);
    assert_eq!(
        sent_events(&log)
            .into_iter()
            .map(|(id, _, ok)| (id, ok))
            .collect::<Vec<_>>(),
        [(Some(next.match_id), true)]
    );
}

/// R22.3: nothing is sent for a match that may not be (the tutorial's, or
/// with the debug tools on), for one that cannot be, or in a build with no
/// service.
#[test]
fn r22_3_nothing_for_a_match_that_may_not_be_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    let mut sharing = Sharing::default();
    let file = finished(8);
    // May not.
    sharing.match_file_written(&file, &[0], false, &shares(), Some(&service), &sink);
    // Cannot: not finished.
    let mut running = finished(9);
    running.outcome = MatchOutcome::NotFinished;
    sharing.match_file_written(&running, &[0], true, &shares(), Some(&service), &sink);
    // No service in this build.
    sharing.match_file_written(&file, &[0], true, &shares(), None, &sink);
    assert_eq!(sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
}

/// AC151: a service that answers 500, one that never answers and one that
/// is not there each end with one request at most, `match_sent` with `ok`
/// false, and no second try.
#[test]
fn ac151_a_failed_upload_is_dropped() {
    let failing = TestServer::start(vec![Answer::Status(500)]);
    let silent = TestServer::start(vec![Answer::Silent]);
    let cases = [
        (failing.service(SOON), Some(&failing)),
        (silent.service(Duration::from_millis(300)), Some(&silent)),
        (
            Service {
                address: refused_address(),
                time_limit: SOON,
            },
            None,
        ),
    ];
    for (number, (service, server)) in cases.into_iter().enumerate() {
        let (log, sink) = recording();
        let service = to(service);
        let mut sharing = Sharing::default();
        let file = finished(0x10 + number as u8);
        sharing.match_file_written(&file, &[0], true, &shares(), Some(&service), &sink);
        sharing.wait();
        let events = sent_events(&log);
        assert_eq!(events.len(), 1, "case {number}");
        assert_eq!(events[0].0, Some(file.match_id));
        assert!(!events[0].2, "case {number}");
        // Not tried again, whatever is written of the match later.
        sharing.match_file_written(&file, &[0], true, &shares(), Some(&service), &sink);
        sharing.wait();
        assert_eq!(sharing.started(), 1, "case {number}: one attempt");
        if let Some(server) = server {
            assert_eq!(server.requests().len(), 1, "case {number}");
        }
        assert_eq!(sent_events(&log).len(), 1, "case {number}");
    }
}

/// AC151 (R22.5): each failed attempt writes one diagnostics line, at warn,
/// that holds the status or the kind of failure and no address, and one
/// `match_sent` event with `ok` false; a sent match writes no line. The
/// attempts are made on the test's own thread, where the lines are caught.
#[test]
fn ac151_a_failed_upload_writes_one_line_with_no_address() {
    let log = Recording::default();
    let failing = TestServer::start(vec![Answer::Status(500), Answer::Status(201)]);
    let silent = TestServer::start(vec![Answer::Silent]);
    let refused = refused_address();
    let nowhere = Service {
        address: refused.clone(),
        time_limit: SOON,
    };
    let bytes = protocol::match_file::encode_match_file(&copy_of(&finished(0x40), &[0]));
    let id = MatchId([0x40; 16]);
    let lines = Lines::default();
    tracing::subscriber::with_default(lines.clone(), || {
        send(&bytes, id, &to(failing.service(SOON)), &log);
        send(
            &bytes,
            id,
            &to(silent.service(Duration::from_millis(300))),
            &log,
        );
        send(&bytes, id, &to(nowhere), &log);
        // Over the limit of R22.5: not sent, with its event and line.
        send(&noise(400 * 1024), id, &to(failing.service(SOON)), &log);
        send(&bytes, id, &to(failing.service(SOON)), &log);
    });
    assert_eq!(failing.requests().len(), 2);
    let warn = tracing::Level::WARN;
    let written = lines.written();
    assert_eq!(
        written,
        [
            (warn, "a match was not sent: status 500".to_string()),
            (warn, "a match was not sent: timed_out".to_string()),
            (warn, "a match was not sent: connect_failed".to_string()),
            (warn, "a match was not sent: too_large".to_string()),
        ]
    );
    for (_, line) in &written {
        assert!(
            !line.contains("127.0.0.1") && !line.contains("http"),
            "{line}"
        );
        assert!(
            !line.contains(refused.trim_start_matches("http://")),
            "{line}"
        );
    }
    let size = bytes.len() as u64;
    assert_eq!(
        sent_events(&log),
        [
            (Some(id), size, false),
            (Some(id), size, false),
            (Some(id), size, false),
            (Some(id), 400 * 1024, false),
            (Some(id), size, true),
        ]
    );
}

/// R22.6: the caller does not wait for the request: with a service that
/// never answers, the call returns at once, and the attempt ends on its
/// own thread with its event. The thread's name is `match-upload`.
#[test]
fn r22_6_nothing_waits_for_the_upload() {
    assert_eq!(THREAD_NAME, "match-upload");
    let silent = TestServer::start(vec![Answer::Silent]);
    let (log, sink) = recording();
    let service = to(silent.service(Duration::from_millis(1_500)));
    let mut sharing = Sharing::default();
    let file = finished(0x20);
    let before = std::time::Instant::now();
    sharing.match_file_written(&file, &[0], true, &shares(), Some(&service), &sink);
    assert!(before.elapsed() < Duration::from_secs(1));
    assert!(sent_events(&log).is_empty(), "the attempt is still going");
    sharing.wait();
    assert_eq!(
        sent_events(&log)
            .into_iter()
            .map(|(id, _, ok)| (id, ok))
            .collect::<Vec<_>>(),
        [(Some(file.match_id), false)]
    );
}
