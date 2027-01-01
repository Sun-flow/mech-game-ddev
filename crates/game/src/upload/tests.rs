//! Tests of the feedback upload's client against SPECS.md section 13.10,
//! R18.15 and R18.16, with a plain-HTTP server on this machine (AC114). The
//! game's own address is `https://`; the client takes whatever address its
//! caller gives it, which is what lets these tests run.

use std::time::{Duration, Instant};

use super::test_support::{Answer, TestServer, noise, refused_address};
use super::{
    FEEDBACK_PATH, Failure, MATCH_LIMIT_BYTES, MATCH_PATH, PACKED_TYPE, SERVICE_ADDRESS, Service,
    TIME_LIMIT, UPLOAD_LIMIT_BYTES, VERSION_HEADER, post_feedback, post_match,
};

/// A time limit long enough for a server on this machine.
const SOON: Duration = Duration::from_secs(20);

fn file() -> Vec<u8> {
    br#"{"format":2,"game_version":"0.7.0","form":"experience"}"#.to_vec()
}

/// R18.16: the address is a constant of the form `https://HOST`, or empty
/// in a build with no service, which then has none.
#[test]
fn r18_16_the_address_is_empty_or_https_with_a_host_only() {
    if SERVICE_ADDRESS.is_empty() {
        assert!(!Service::of_the_game().exists());
    } else {
        let host = SERVICE_ADDRESS
            .strip_prefix("https://")
            .expect("the service address is https");
        assert!(!host.is_empty());
        assert!(
            !host.contains(['/', '?', '#', '@', ' ']),
            "a host only: no path, query or user"
        );
        assert!(Service::of_the_game().exists());
    }
    assert_eq!(Service::of_the_game().address, SERVICE_ADDRESS);
}

/// No test reaches the game's own service: a game made in a test build
/// starts with no service, and the client itself refuses, in a test build,
/// any address that is not on this machine.
#[test]
fn a_test_build_starts_with_no_service() {
    assert!(!Service::of_this_build().exists());
    assert_eq!(Service::none().address, "");
    assert_eq!(Service::none().time_limit, TIME_LIMIT);
}

#[test]
#[should_panic(expected = "a test posts to a server on this machine only")]
fn a_test_cannot_post_to_the_games_own_service() {
    let service = Service {
        address: "https://service.invalid".to_string(),
        time_limit: Duration::from_millis(1),
    };
    let _ = post_feedback(&service, &file(), "0.7.0");
}

/// R18.15: the limits and names of the request.
#[test]
fn r18_15_the_limits_of_the_request() {
    assert_eq!(UPLOAD_LIMIT_BYTES, 8 * 1024 * 1024);
    assert_eq!(TIME_LIMIT, Duration::from_secs(30));
    assert_eq!(Service::of_the_game().time_limit, TIME_LIMIT);
    assert_eq!(FEEDBACK_PATH, "/v1/feedback");
    assert_eq!(VERSION_HEADER, "X-Game-Version");
    assert_eq!(PACKED_TYPE, "application/gzip");
}

/// R18.15: one `POST` to the address plus `/v1/feedback`, the body a gzip
/// file that unpacks to exactly the bytes given, `Content-Type:
/// application/gzip`, no `Content-Encoding`, and the game version
/// in `X-Game-Version`; status 201 is success.
#[test]
fn r18_15_one_post_with_the_file_as_its_body() {
    let server = TestServer::start(vec![Answer::Status(201)]);
    let sent = post_feedback(&server.service(SOON), &file(), "0.7.0");
    assert_eq!(sent, Ok(()));
    let requests = server.requests();
    assert_eq!(requests.len(), 1, "one request");
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/v1/feedback");
    assert_eq!(request.header("content-type"), Some("application/gzip"));
    assert_eq!(request.header("content-encoding"), None);
    assert_eq!(request.header("x-game-version"), Some("0.7.0"));
    assert_eq!(
        request.header("content-length"),
        Some(request.body.len().to_string().as_str())
    );
    assert_eq!(
        request.body[..2],
        [0x1f, 0x8b],
        "what the service knows it by"
    );
    assert_eq!(request.file(), file());
    // Nothing that names the player or the machine travels with it.
    for name in ["cookie", "authorization", "referer", "from"] {
        assert_eq!(request.header(name), None, "{name}");
    }
}

/// R22.5: a match's copy goes the same way to `/v1/match`: one packed
/// `POST` with the same headers, 201 is success, and any other status is a
/// failure that is not tried again.
#[test]
fn r22_5_a_match_is_posted_to_its_own_path() {
    assert_eq!(MATCH_PATH, "/v1/match");
    let copy = [b"MGD1".as_slice(), &noise(2_000)].concat();
    let server = TestServer::start(vec![Answer::Status(201), Answer::Status(429)]);
    assert_eq!(post_match(&server.service(SOON), &copy, "0.7.0"), Ok(()));
    assert_eq!(
        post_match(&server.service(SOON), &copy, "0.7.0"),
        Err(Failure::Status(429))
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 2, "one request for each call");
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/v1/match");
    assert_eq!(request.header("content-type"), Some("application/gzip"));
    assert_eq!(request.header("content-encoding"), None);
    assert_eq!(request.header("x-game-version"), Some("0.7.0"));
    assert_eq!(request.body[..2], [0x1f, 0x8b]);
    assert_eq!(request.file(), copy);
    for name in ["cookie", "authorization", "referer", "from"] {
        assert_eq!(request.header(name), None, "{name}");
    }
    // R22.5: a copy that packs to more than 256 KiB is not sent; feedback
    // of that size is (R18.15).
    assert_eq!(MATCH_LIMIT_BYTES, 256 * 1024);
    let large = noise(400 * 1024);
    assert_eq!(
        post_match(&server.service(SOON), &large, "0.7.0"),
        Err(Failure::TooLarge)
    );
    assert_eq!(server.requests().len(), 2);
    let taken = TestServer::start(vec![Answer::Status(201)]);
    assert_eq!(post_feedback(&taken.service(SOON), &large, "0.7.0"), Ok(()));
    // A match as large as any played goes.
    assert_eq!(
        post_match(&taken.service(SOON), &noise(100 * 1024), "0.7.0"),
        Ok(())
    );
}

/// R18.15: anything but 201 is "Not sent", with the status as the kind of
/// failure; nothing is tried again.
#[test]
fn r18_15_any_other_status_is_not_sent() {
    for status in [200, 204, 400, 404, 413, 429, 500, 503] {
        let server = TestServer::start(vec![Answer::Status(status), Answer::Status(201)]);
        let sent = post_feedback(&server.service(SOON), &file(), "0.7.0");
        assert_eq!(sent, Err(Failure::Status(status)));
        assert_eq!(server.requests().len(), 1, "{status}: no second request");
    }
}

/// R18.15: the request follows no redirect: the answer's status is the
/// failure, and the place it names gets no request.
#[test]
fn r18_15_a_redirect_is_not_followed() {
    let elsewhere = TestServer::start(vec![Answer::Status(201)]);
    let server = TestServer::start(vec![
        Answer::Redirect(format!("{}/v1/feedback", elsewhere.address)),
        Answer::Status(201),
    ]);
    let sent = post_feedback(&server.service(SOON), &file(), "0.7.0");
    assert_eq!(sent, Err(Failure::Status(302)));
    assert_eq!(server.requests().len(), 1);
    assert!(elsewhere.requests().is_empty(), "the redirect was followed");

    // Nor one to the same server.
    let server = TestServer::start(vec![
        Answer::Redirect("/v1/feedback".to_string()),
        Answer::Status(201),
    ]);
    let sent = post_feedback(&server.service(SOON), &file(), "0.7.0");
    assert_eq!(sent, Err(Failure::Status(302)));
    assert_eq!(server.requests().len(), 1);
}

/// R18.15: a failure to connect is "Not sent".
#[test]
fn r18_15_no_connection_is_not_sent() {
    let service = Service {
        address: refused_address(),
        time_limit: SOON,
    };
    assert_eq!(
        post_feedback(&service, &file(), "0.7.0"),
        Err(Failure::Connect)
    );
}

/// R18.15: the limit is for the whole exchange: a server that takes the
/// request and never answers is given up on when the time is over.
#[test]
fn r18_15_no_answer_within_the_time_limit_is_not_sent() {
    let server = TestServer::start(vec![Answer::Silent]);
    let started = Instant::now();
    let sent = post_feedback(
        &server.service(Duration::from_millis(400)),
        &file(),
        "0.7.0",
    );
    assert_eq!(sent, Err(Failure::TimedOut));
    assert!(started.elapsed() < Duration::from_secs(15));
    assert_eq!(server.requests().len(), 1);
}

/// R18.15: the limit counts the packed body. A file over 8 MiB that packs to
/// less is sent, whole; one that packs to more is not.
#[test]
fn r18_15_the_limit_is_of_the_packed_file() {
    let limit = usize::try_from(UPLOAD_LIMIT_BYTES).unwrap();
    let server = TestServer::start(vec![Answer::Status(201)]);
    // 6 bits in each byte: 12 MiB pack to a little over 9.
    let sent = post_feedback(&server.service(SOON), &noise(12 * 1024 * 1024), "0.7.0");
    assert_eq!(sent, Err(Failure::TooLarge));
    assert!(server.requests().is_empty(), "nothing reached the server");

    // 10 MiB pack to about 7.5.
    let large = noise(10 * 1024 * 1024);
    let sent = post_feedback(&server.service(SOON), &large, "0.7.0");
    assert_eq!(sent, Ok(()));
    let requests = server.requests();
    assert!(requests[0].body.len() <= limit);
    assert!(requests[0].file() == large, "the whole file");
}

/// R18.15: the diagnostics line holds the status or the kind of failure,
/// and nothing else: no address, no path.
#[test]
fn r18_15_a_failure_is_named_by_its_kind_only() {
    let codes = [
        (Failure::TooLarge, "too_large"),
        (Failure::Status(500), "status 500"),
        (Failure::Status(429), "status 429"),
        (Failure::TimedOut, "timed_out"),
        (Failure::Connect, "connect_failed"),
        (Failure::Broken, "request_failed"),
        (Failure::Client, "no_client"),
    ];
    for (failure, code) in codes {
        assert_eq!(failure.code(), code);
    }
}
