//! The feedback upload (SPECS.md section 13.10, R18.15 and R18.16): one
//! HTTPS `POST` of a saved feedback file to the game's own service, made on
//! the worker thread (section 5.3) for a press of Send or "Try again" and
//! never otherwise (R18.19). The file travels packed with gzip (A248).
//!
//! The same client sends a finished match's copy to `/v1/match` (R22.5),
//! on a thread of its own and only while the player shares their matches
//! (`crate::share`).
//!
//! The client is given its address by its caller, so a test hands it a
//! server on the test's own machine; the game's own address is
//! [`SERVICE_ADDRESS`], which no setting changes.

use std::io::Write as _;
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;
use reqwest::blocking::Client;
use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::Policy;

#[cfg(test)]
pub mod test_support;
#[cfg(test)]
mod tests;

/// R18.16: the address of the game's feedback service, of the form
/// `https://HOST` with no path and no slash at its end.
///
/// It is the address of the service deployed from `server/`
/// (`server/README.md`). The Worker's `name` in `server/wrangler.toml` and
/// this address change together, in one pull request:
/// `server/test_address.py` fails when they disagree, and
/// `.github/workflows/deploy-server.yml` deploys the service on a merge
/// and checks that this address answers as it. Builds already given to
/// players keep the address they were built with, so it changes only
/// together with a release.
///
/// An empty address still means a build with no service: it offers no
/// Send, and its Feedback screen saves a file (section 10.14, "No
/// service"). The address is public and may be committed. Nothing else
/// reads an address for the upload: no setting, no option and no
/// environment variable.
pub const SERVICE_ADDRESS: &str = "https://mech-game-uploads.botmech.workers.dev";

/// R18.15: the path the feedback file is posted to.
pub const FEEDBACK_PATH: &str = "/v1/feedback";

/// R22.5: the path a finished match's copy is posted to.
pub const MATCH_PATH: &str = "/v1/match";

/// R18.15: the upload limit, 8 MiB, the size of the packed body. A file that
/// packs to more is not sent.
pub const UPLOAD_LIMIT_BYTES: u64 = 8 * 1024 * 1024;

/// R22.5: the limit of a match's copy, 256 KiB packed, which the service
/// holds to as well (R22.8). No match comes near it.
pub const MATCH_LIMIT_BYTES: u64 = 256 * 1024;

/// R18.15: the limit for the whole exchange, from the start of connecting
/// to the end of the answer.
pub const TIME_LIMIT: Duration = Duration::from_secs(30);

/// R18.15: the header that holds the game version.
pub const VERSION_HEADER: &str = "X-Game-Version";

/// R18.15: the type of the body, a packed file.
pub const PACKED_TYPE: &str = "application/gzip";

/// The status that means the service stored the file.
const STORED: u16 = 201;

/// Where an upload goes and how long it may take.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Service {
    /// `https://HOST`; empty when the build has no service.
    pub address: String,
    /// The limit for the whole exchange.
    pub time_limit: Duration,
}

impl Service {
    /// The game's own service: [`SERVICE_ADDRESS`] within [`TIME_LIMIT`].
    pub fn of_the_game() -> Service {
        Service {
            address: SERVICE_ADDRESS.to_string(),
            time_limit: TIME_LIMIT,
        }
    }

    /// A build with no service: the empty address (R18.16).
    pub fn none() -> Service {
        Service {
            address: String::new(),
            time_limit: TIME_LIMIT,
        }
    }

    /// The service a new game starts with: the game's own. In a test build
    /// it is none, so that no test sends to the real service; a test that
    /// wants a service gives the game its own server on this machine.
    pub fn of_this_build() -> Service {
        if cfg!(test) {
            Service::none()
        } else {
            Service::of_the_game()
        }
    }

    /// Whether there is a service to send to: a build whose address is
    /// empty offers no Send (R18.16).
    pub fn exists(&self) -> bool {
        !self.address.is_empty()
    }
}

/// Why a feedback file was not sent. [`Failure::code`] is all of it that
/// the diagnostics file gets: the status or the kind of failure, never an
/// address (R18.15).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    /// The packed file is over [`UPLOAD_LIMIT_BYTES`]: nothing was sent.
    TooLarge,
    /// The file could not be packed: nothing was sent.
    Pack,
    /// The service answered with this status, which is not 201. A redirect
    /// is not followed, so its status is here too.
    Status(u16),
    /// No answer within the time limit.
    TimedOut,
    /// No connection: the name was not found, the connection was refused,
    /// or the server's certificate did not pass.
    Connect,
    /// The request or its answer broke off on the way.
    Broken,
    /// The client could not be made.
    Client,
}

impl Failure {
    /// The words of the diagnostics line for this failure.
    pub fn code(self) -> String {
        match self {
            Failure::TooLarge => "too_large".to_string(),
            Failure::Pack => "pack_failed".to_string(),
            Failure::Status(status) => format!("status {status}"),
            Failure::TimedOut => "timed_out".to_string(),
            Failure::Connect => "connect_failed".to_string(),
            Failure::Broken => "request_failed".to_string(),
            Failure::Client => "no_client".to_string(),
        }
    }
}

/// R18.15: the bytes of a file, packed with gzip.
fn pack(file: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut packer = GzEncoder::new(Vec::new(), Compression::default());
    packer.write_all(file)?;
    packer.finish()
}

/// R18.15: packs `file`, a saved feedback file's bytes, and posts it to the
/// service's `/v1/feedback` with `Content-Type: application/gzip` and the
/// game version in `X-Game-Version`. One request: no redirect is followed and
/// nothing is tried again. Status 201 is success. A file that packs to more
/// than the upload limit is not sent.
///
/// The server's certificate is checked by the client's own verifier
/// against the system's roots (section 2.2); the client reads no proxy.
/// It blocks for the packing and then at most the service's time limit: call
/// it on the worker thread.
pub fn post_feedback(service: &Service, file: &[u8], game_version: &str) -> Result<(), Failure> {
    post(
        service,
        FEEDBACK_PATH,
        UPLOAD_LIMIT_BYTES,
        file,
        game_version,
    )
}

/// R22.5: packs `file`, the bytes of a finished match's copy, and posts it
/// to the service's `/v1/match`, with the headers and the time limit of
/// [`post_feedback`] and the size limit [`MATCH_LIMIT_BYTES`]. One request,
/// never tried again. It blocks as that does: call it on the match's own
/// upload thread (R22.6).
pub fn post_match(service: &Service, file: &[u8], game_version: &str) -> Result<(), Failure> {
    post(service, MATCH_PATH, MATCH_LIMIT_BYTES, file, game_version)
}

/// One packed `POST` of `file` to `path` of the service (R18.15), unless it
/// packs to more than `limit` bytes.
fn post(
    service: &Service,
    path: &str,
    limit: u64,
    file: &[u8],
    game_version: &str,
) -> Result<(), Failure> {
    let body = pack(file).map_err(|_| Failure::Pack)?;
    if u64::try_from(body.len()).unwrap_or(u64::MAX) > limit {
        return Err(Failure::TooLarge);
    }
    // No test posts anywhere but to this machine, whatever it was handed:
    // the game's own service is never reached from a test.
    #[cfg(test)]
    assert!(
        service.address.starts_with("http://127.0.0.1:"),
        "a test posts to a server on this machine only"
    );
    install_crypto_provider();
    let client = Client::builder()
        .timeout(service.time_limit)
        .redirect(Policy::none())
        .no_proxy()
        .build()
        .map_err(|_| Failure::Client)?;
    let answer = client
        .post(format!("{}{path}", service.address))
        .header(CONTENT_TYPE, PACKED_TYPE)
        .header(VERSION_HEADER, game_version)
        .body(body)
        .send();
    // The answer is taken apart here, so that nothing of it outlives this
    // statement: a response keeps the client's thread alive too.
    let result = match answer {
        Ok(response) if response.status().as_u16() == STORED => Ok(()),
        Ok(response) => Err(Failure::Status(response.status().as_u16())),
        Err(error) if error.is_timeout() => Err(Failure::TimedOut),
        Err(error) if error.is_connect() => Err(Failure::Connect),
        Err(error) if error.is_builder() => Err(Failure::Client),
        Err(_) => Err(Failure::Broken),
    };
    // Dropping the blocking client joins its runtime thread, which waits for
    // a system name lookup that has not finished, however long that takes.
    // The client is therefore dropped on a thread nobody waits for, so that
    // this function returns within the time limit. If the system gives no
    // thread, the client is dropped here, as before.
    let _ = std::thread::Builder::new()
        .name("upload-client-drop".to_string())
        .spawn(move || drop(client));
    result
}

/// Section 2.2 (P60.3): the TLS feature in use leaves the crypto provider to
/// `game`, which gives the client the `ring` provider, the one the network
/// library uses. Another part of the process may have installed one
/// already; that is as good, so the answer is not looked at.
fn install_crypto_provider() {
    #[expect(
        deprecated,
        reason = "rustls 0.23.48 marks its ring provider deprecated for having no \
                  post-quantum key exchange; section 2.2 names this provider, and the \
                  other one would add a C library to the build (P60.3)"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let _ = provider.install_default();
}
