//! SPECS.md section 22 without the frame: which match files can be sent
//! (R22.3), the copy that is sent (R22.4), the question and the setting
//! (R22.1, R22.2), one request on a thread of its own with its event
//! (R22.5, R22.6), to a server of the test's own (AC149 to AC151).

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
use ui::frame::MatchShare;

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

/// The settings a first start has: nothing shared, nothing asked yet.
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

/// R22.4: the copy has every name empty and no clock time, and is the file
/// otherwise; it still reads as a match file.
#[test]
fn r22_4_the_copy_has_no_names_and_no_clock_time() {
    let file = finished(2);
    let copy = copy_of(&file);
    assert!(copy.seats.iter().all(|seat| seat.name.is_empty()));
    assert_eq!(copy.started, 0);
    let mut expected = file.clone();
    for seat in &mut expected.seats {
        seat.name.clear();
    }
    expected.started = 0;
    assert_eq!(copy, expected);
    let bytes = protocol::match_file::encode_match_file(&copy);
    assert_eq!(decode_match_file(&bytes), Ok(copy));
    // The file on disk is not touched.
    assert_eq!(file.seats[0].name, "Kestrel");
}

/// AC149: with `share_matches` off and the question answered "No thanks"
/// before, a finished match is not sent and nothing is asked.
#[test]
fn ac149_off_sends_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let mut sharing = Sharing::default();
    let file = finished(3);
    sharing.match_file_written(
        &file,
        true,
        &declined(),
        Some(&to(server.service(SOON))),
        &sink,
    );
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Nothing);
    assert_eq!(sharing.started(), 0, "no upload was started");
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
    let file = finished(4);
    let service = to(server.service(SOON));
    sharing.match_file_written(&file, true, &shares(), Some(&service), &sink);
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sending);
    sharing.wait();
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sent);
    // Another match's Game over screen shows nothing of this one.
    assert_eq!(sharing.status(Some(MatchId([9; 16]))), MatchShare::Nothing);
    assert_eq!(sharing.status(None), MatchShare::Nothing);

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
    assert_eq!(read, copy_of(&file));
    assert!(read.seats.iter().all(|seat| seat.name.is_empty()));
    assert_eq!(read.started, 0);
    assert!(
        !sent.windows(7).any(|window| window == b"Kestrel"),
        "no name is in the bytes"
    );
    assert_eq!(
        sent_events(&log),
        vec![(Some(file.match_id), sent.len() as u64, true)]
    );

    // The file is written again (kept, or a later frame): not sent again.
    sharing.match_file_written(&file, true, &shares(), Some(&service), &sink);
    assert_eq!(sharing.started(), 1, "one upload for the match");
    assert_eq!(server.requests().len(), 1);
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sent);
}

/// R22.3: nothing is sent or asked for a match that may not be (the
/// tutorial's, or with the debug tools on), for one that cannot be, or in
/// a build with no service.
#[test]
fn r22_3_nothing_for_a_match_that_may_not_be_sent() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    for network in [shares(), not_asked()] {
        let mut sharing = Sharing::default();
        let file = finished(5);
        // May not.
        sharing.match_file_written(&file, false, &network, Some(&service), &sink);
        assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Nothing);
        // Cannot: not finished.
        let mut running = finished(6);
        running.outcome = MatchOutcome::NotFinished;
        sharing.match_file_written(&running, true, &network, Some(&service), &sink);
        assert_eq!(sharing.status(Some(running.match_id)), MatchShare::Nothing);
        // No service in this build.
        sharing.match_file_written(&file, true, &network, None, &sink);
        assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Nothing);
        assert!(!sharing.answer(true, Some(&service), &sink));
        assert_eq!(sharing.started(), 0, "no upload was started");
    }
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
}

/// R22.2: while neither key is on, the Game over screen asks; nothing is
/// sent before the answer. "Share matches" sends the match that waited;
/// a second answer is an answer to nothing.
#[test]
fn r22_2_the_question_and_share_matches() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    let mut sharing = Sharing::default();
    let file = finished(7);
    sharing.match_file_written(&file, true, &not_asked(), Some(&service), &sink);
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Ask);
    assert_eq!(sharing.started(), 0, "nothing before the answer");
    assert!(server.requests().is_empty());

    assert!(sharing.answer(true, Some(&service), &sink));
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sending);
    sharing.wait();
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sent);
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(decode_match_file(&requests[0].file()), Ok(copy_of(&file)));
    assert_eq!(sent_events(&log).len(), 1);

    assert!(!sharing.answer(true, Some(&service), &sink));
    assert_eq!(sharing.started(), 1);
    assert_eq!(server.requests().len(), 1);
}

/// R22.2: "No thanks" sends nothing, and the question is gone.
#[test]
fn r22_2_no_thanks_sends_nothing() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    let mut sharing = Sharing::default();
    let file = finished(8);
    sharing.match_file_written(&file, true, &not_asked(), Some(&service), &sink);
    assert!(sharing.answer(false, Some(&service), &sink));
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Nothing);
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());
    // An answer with nothing asked, and one before any match.
    assert!(!sharing.answer(true, Some(&service), &sink));
    assert!(!Sharing::default().answer(true, Some(&service), &sink));
    assert_eq!(sharing.started(), 0, "no upload was started");
}

/// R22.1: a choice on the Settings screen takes the question back, and the
/// match that waited is not sent; it changes nothing of a match on its way.
#[test]
fn r22_1_a_choice_in_settings_takes_the_question_back() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let (log, sink) = recording();
    let service = to(server.service(SOON));
    let mut sharing = Sharing::default();
    sharing.chosen_in_settings();
    let file = finished(0x30);
    sharing.match_file_written(&file, true, &not_asked(), Some(&service), &sink);
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Ask);
    sharing.chosen_in_settings();
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Nothing);
    assert!(!sharing.answer(true, Some(&service), &sink));
    assert_eq!(sharing.started(), 0, "no upload was started");
    assert!(server.requests().is_empty());
    assert!(sent_events(&log).is_empty());

    let mut sharing = Sharing::default();
    let file = finished(0x31);
    sharing.match_file_written(&file, true, &shares(), Some(&service), &sink);
    sharing.chosen_in_settings();
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sending);
    sharing.wait();
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sent);
}

/// AC151: a service that answers 500, one that never answers and one that
/// is not there each end in "could not be shared", one request at most,
/// `match_sent` with `ok` false, and no second try.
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
        sharing.match_file_written(&file, true, &shares(), Some(&service), &sink);
        sharing.wait();
        assert_eq!(sharing.status(Some(file.match_id)), MatchShare::NotSent);
        let events = sent_events(&log);
        assert_eq!(events.len(), 1, "case {number}");
        assert_eq!(events[0].0, Some(file.match_id));
        assert!(!events[0].2, "case {number}");
        // Not tried again, whatever is written of the match later.
        sharing.match_file_written(&file, true, &shares(), Some(&service), &sink);
        sharing.take_answers();
        assert_eq!(sharing.status(Some(file.match_id)), MatchShare::NotSent);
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
    let bytes = protocol::match_file::encode_match_file(&copy_of(&finished(0x40)));
    let id = MatchId([0x40; 16]);
    let lines = Lines::default();
    let sent = tracing::subscriber::with_default(lines.clone(), || {
        [
            send(&bytes, id, &to(failing.service(SOON)), &log),
            send(
                &bytes,
                id,
                &to(silent.service(Duration::from_millis(300))),
                &log,
            ),
            send(&bytes, id, &to(nowhere), &log),
            // Over the limit of R22.5: not sent, with its event and line.
            send(&noise(400 * 1024), id, &to(failing.service(SOON)), &log),
            send(&bytes, id, &to(failing.service(SOON)), &log),
        ]
    });
    assert_eq!(sent, [false, false, false, false, true]);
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
/// never answers, the call returns at once and the stage stays "sending"
/// until the answer is taken. The thread's name is `match-upload`.
#[test]
fn r22_6_nothing_waits_for_the_upload() {
    assert_eq!(THREAD_NAME, "match-upload");
    let silent = TestServer::start(vec![Answer::Silent]);
    let (_log, sink) = recording();
    let service = to(silent.service(Duration::from_secs(2)));
    let mut sharing = Sharing::default();
    let file = finished(0x20);
    let before = std::time::Instant::now();
    sharing.match_file_written(&file, true, &shares(), Some(&service), &sink);
    sharing.take_answers();
    assert!(before.elapsed() < Duration::from_secs(1));
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Sending);
    // A new match takes its place on the next Game over screen; the old
    // answer changes nothing of the new one.
    let next = finished(0x21);
    sharing.match_file_written(&next, true, &declined(), Some(&service), &sink);
    std::thread::sleep(Duration::from_millis(2_300));
    sharing.take_answers();
    assert_eq!(sharing.status(Some(next.match_id)), MatchShare::Nothing);
    assert_eq!(sharing.status(Some(file.match_id)), MatchShare::Nothing);
}
