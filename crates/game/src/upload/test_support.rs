//! A small plain-HTTP server on this machine for the tests of the feedback
//! upload (R18.15, AC114): it keeps every request it reads and answers each
//! connection as the test says.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use flate2::read::GzDecoder;

use super::Service;

/// How the server answers one connection.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Answer {
    /// This status, with an empty body, as the service answers.
    Status(u16),
    /// Status 302 with this `Location`.
    Redirect(String),
    /// The request is read and never answered: the connection stays open
    /// until the server is dropped.
    Silent,
}

/// One request the server read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Request {
    /// `POST`.
    pub method: String,
    /// `/v1/feedback`.
    pub path: String,
    /// The headers, their names in lower case.
    pub headers: Vec<(String, String)>,
    /// The body, whole.
    pub body: Vec<u8>,
}

impl Request {
    /// The value of a header, by its name in lower case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, value)| value.as_str())
    }

    /// The file the body holds, unpacked.
    pub fn file(&self) -> Vec<u8> {
        let mut file = Vec::new();
        GzDecoder::new(self.body.as_slice())
            .read_to_end(&mut file)
            .expect("the body is packed with gzip");
        file
    }
}

/// Letters and digits in no order, which pack to no less than three
/// quarters of their size: each holds 6 bits.
pub fn noise(len: usize) -> Vec<u8> {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-";
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    std::iter::repeat_with(|| {
        // Xorshift, by its usual three shifts.
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        SIGNS[usize::try_from(state >> 58).expect("6 bits")]
    })
    .take(len)
    .collect()
}

/// The server: one thread that takes one connection after the other.
#[derive(Debug)]
pub struct TestServer {
    /// `http://127.0.0.1:PORT`.
    pub address: String,
    requests: Arc<Mutex<Vec<Request>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl TestServer {
    /// Starts a server that answers its connections with `answers` in
    /// order, and the last of them from then on.
    pub fn start(answers: Vec<Answer>) -> TestServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port on this machine");
        let port = listener.local_addr().expect("the port").port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (seen, stopped) = (Arc::clone(&requests), Arc::clone(&stop));
        let thread = thread::spawn(move || serve(&listener, &answers, &seen, &stopped));
        TestServer {
            address: format!("http://127.0.0.1:{port}"),
            requests,
            stop,
            thread: Some(thread),
        }
    }

    /// The server as an upload's service, with a time limit short enough
    /// for a test.
    pub fn service(&self, time_limit: Duration) -> Service {
        Service {
            address: self.address.clone(),
            time_limit,
        }
    }

    /// The requests read so far, in order.
    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().expect("the requests").clone()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // A connection of its own wakes the thread from `accept`.
        let _ = TcpStream::connect(self.address.trim_start_matches("http://"));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// An address on this machine that nothing listens on: a port that was
/// bound and given back.
pub fn refused_address() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port on this machine");
    let port = listener.local_addr().expect("the port").port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}

/// The server's loop. Connections left unanswered are kept open until it
/// ends.
fn serve(
    listener: &TcpListener,
    answers: &[Answer],
    requests: &Mutex<Vec<Request>>,
    stop: &AtomicBool,
) {
    let mut held_open = Vec::new();
    let mut served = 0;
    for stream in listener.incoming() {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let Ok(mut stream) = stream else { continue };
        let Some(request) = read_request(&mut stream) else {
            continue;
        };
        requests.lock().expect("the requests").push(request);
        let answer = answers
            .get(served)
            .or(answers.last())
            .cloned()
            .unwrap_or(Answer::Status(500));
        served += 1;
        let head = match answer {
            Answer::Status(status) => format!("HTTP/1.1 {status} Answer\r\n"),
            Answer::Redirect(location) => {
                format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\n")
            }
            Answer::Silent => {
                held_open.push(stream);
                continue;
            }
        };
        let _ = stream
            .write_all(format!("{head}Content-Length: 0\r\nConnection: close\r\n\r\n").as_bytes());
        let _ = stream.flush();
    }
}

/// Reads one request: the head up to its empty line, then as many bytes of
/// body as `Content-Length` says.
fn read_request(stream: &mut TcpStream) -> Option<Request> {
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .ok()?;
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 65_536];
    let head_end = loop {
        if let Some(at) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            break at;
        }
        let read = stream.read(&mut chunk).ok().filter(|read| *read > 0)?;
        bytes.extend_from_slice(&chunk[..read]);
    };
    let head = String::from_utf8_lossy(&bytes[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, path) = (first.next()?.to_string(), first.next()?.to_string());
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_ascii_lowercase(), value.trim().to_string()))
        })
        .collect();
    let length: usize = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(0);
    let mut body = bytes[head_end + 4..].to_vec();
    while body.len() < length {
        let read = stream.read(&mut chunk).ok().filter(|read| *read > 0)?;
        body.extend_from_slice(&chunk[..read]);
    }
    Some(Request {
        method,
        path,
        headers,
        body,
    })
}
