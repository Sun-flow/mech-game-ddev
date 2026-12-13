//! The network transport in the frame (SPECS.md sections 5.2, 5.4 step 2,
//! 7.1, 7.3 and 7.11).
//!
//! [`Online`] owns the transport. There is none until the player hosts or
//! joins (R7.17): each request to start hosting or to connect makes a fresh
//! one, with the relay setting in effect at that moment (section 10.9). The
//! answers of those requests are handed to the session at the start of a
//! poll, in the order of the requests and before the transport's events:
//! the next poll, except that the network transport starts hosting on a
//! thread of its own, because it waits there for its sockets (sections 5.2
//! and 5.3, Q298); that answer, and those behind it, wait for the first poll
//! after the thread is done, and the session shows hosting as starting
//! meanwhile. Once the session has had no network session for 6 s, so that
//! the closes it asked for have had their 5 s (section 5.2), the transport
//! is dropped; a transport that is dropped or replaced is dropped on a
//! thread of its own, because dropping one waits up to 3 s for its
//! connections to close.
//!
//! Connection IDs are only unique within one transport, so the session is
//! given IDs of this module's own, unique across every transport it makes:
//! a request about a connection of a transport that is gone reaches no
//! other.
//!
//! What this module writes to the diagnostics log is fixed phrases, error
//! kinds and codes: never an invite, an address, a name or a message
//! (section 13.2, HR7). Every close it hands on is one warn line with its
//! reason and close code (Q297).

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use net::{
    CloseReason, ConnectError, ConnectionId, HostError, NetworkConfig, SendError, Transport,
    TransportEvent,
};
use protocol::{CloseCode, Invite};
use session::view::{HostingState, JoinState, OnlineView};
use session::{TransportInput, TransportRequest};

#[cfg(test)]
mod tests;

/// How long the session must have had no network session before its
/// transport is dropped: longer than the 5 s a close may take (section
/// 5.2), so the closes the session asked for finish first.
pub const IDLE_DROP_MS: u64 = 6_000;

/// A transport `game` can own: dropped on a thread of its own.
pub type BoxedTransport = Box<dyn Transport + Send>;

/// The signature of what makes a transport.
type MakeTransport = dyn Fn(&NetworkConfig) -> std::io::Result<BoxedTransport> + Send + Sync;

/// Makes a fresh transport from the network settings in effect: the network
/// transport in the game, an in-memory one in tests.
#[derive(Clone)]
pub struct TransportFactory {
    make: Arc<MakeTransport>,
    /// Whether hosting is started on a thread of its own: making the
    /// transport and starting to host wait there (Q298).
    hosts_on_a_thread: bool,
}

impl TransportFactory {
    /// A factory that makes transports with `make`, and starts hosting on
    /// the calling thread.
    pub fn new(
        make: impl Fn(&NetworkConfig) -> std::io::Result<BoxedTransport> + Send + Sync + 'static,
    ) -> TransportFactory {
        TransportFactory {
            make: Arc::new(make),
            hosts_on_a_thread: false,
        }
    }

    /// The same factory, starting hosting on a thread of its own.
    pub fn hosting_on_a_thread(self) -> TransportFactory {
        TransportFactory {
            hosts_on_a_thread: true,
            ..self
        }
    }

    /// The network transport (section 7.1), which waits for its sockets
    /// when it starts hosting (section 5.2).
    pub fn network() -> TransportFactory {
        TransportFactory::new(|config| {
            let transport = net::NetworkTransport::new(config.clone())?;
            Ok(Box::new(transport) as BoxedTransport)
        })
        .hosting_on_a_thread()
    }

    fn make(&self, relay: &str) -> std::io::Result<BoxedTransport> {
        (self.make)(&NetworkConfig {
            relay: relay.to_string(),
        })
    }

    /// Makes a transport and starts hosting on it: the transport, if one
    /// could be made, and the answer.
    fn start_hosting(&self, relay: &str) -> (Option<BoxedTransport>, Result<Invite, HostError>) {
        match self.make(relay) {
            Ok(mut transport) => {
                let answer = transport.start_hosting();
                (Some(transport), answer)
            }
            Err(error) => {
                tracing::warn!(kind = ?error.kind(), "no network transport could be started");
                (None, Err(HostError::Unavailable))
            }
        }
    }
}

impl fmt::Debug for TransportFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TransportFactory")
    }
}

/// Whether the session has a network session, or is making one: hosting is
/// starting, a join is connecting, or a lobby or match of the network has a
/// chat (the view gives an online session's lobby and match one, and only
/// those). A failed attempt and a match against the AI have none.
pub fn has_network_session(online: &OnlineView<'_>) -> bool {
    online.hosting == HostingState::Starting
        || online.joining == JoinState::Connecting
        || online.chat.is_some()
}

/// The transport in the frame, and what it answered.
#[derive(Debug)]
pub struct Online {
    factory: TransportFactory,
    /// The transport of the current or last network session.
    current: Option<Current>,
    /// The answers to start hosting and connect, in the order of the
    /// requests, until a poll hands them on.
    answers: VecDeque<Answer>,
    /// How many starts of hosting and connects were asked for: a transport
    /// whose hosting started on a thread becomes the current one only if
    /// nothing was asked for after it.
    starts: u64,
    /// The next connection ID handed to the session.
    next_id: u64,
    /// Since when the session has had no network session, while it has a
    /// transport.
    idle_since_ms: Option<u64>,
}

/// An answer to start hosting or connect.
#[derive(Debug)]
enum Answer {
    /// Ready to hand on.
    Ready(TransportInput),
    /// Hosting is starting on a thread of its own; `start` is the number of
    /// the request among all starts.
    Hosting {
        start: u64,
        started: Receiver<Started>,
    },
}

/// What the thread that starts hosting hands back: the transport, if one
/// could be made, and the answer.
type Started = (Option<BoxedTransport>, Result<Invite, HostError>);

/// One transport, with its connections under the IDs the session knows.
struct Current {
    transport: BoxedTransport,
    /// The session's ID of each of this transport's connections.
    outer: BTreeMap<ConnectionId, ConnectionId>,
    /// This transport's ID of each connection the session knows.
    inner: BTreeMap<ConnectionId, ConnectionId>,
}

impl fmt::Debug for Current {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Current")
            .field("connections", &self.inner.len())
            .finish_non_exhaustive()
    }
}

impl Online {
    /// No transport yet: one is made when the player hosts or joins.
    pub fn new(factory: TransportFactory) -> Online {
        Online {
            factory,
            current: None,
            answers: VecDeque::new(),
            starts: 0,
            next_id: 0,
            idle_since_ms: None,
        }
    }

    /// Section 5.4, step 2: what arrived since the last update, in order:
    /// first the answers to the requests made before, in the order of those
    /// requests, then the transport's events. An answer still to come from
    /// the thread that starts hosting holds back those behind it and the
    /// events, so that the session hears of a transport before its events.
    pub fn poll(&mut self) -> Vec<TransportInput> {
        let mut arrived = Vec::new();
        while let Some(answer) = self.answers.pop_front() {
            match answer {
                Answer::Ready(input) => arrived.push(input),
                Answer::Hosting { start, started } => match started.try_recv() {
                    Ok((transport, answer)) => {
                        self.adopt(start, transport);
                        arrived.push(TransportInput::HostingStarted(answer));
                    }
                    Err(TryRecvError::Empty) => {
                        self.answers.push_front(Answer::Hosting { start, started });
                        return arrived;
                    }
                    Err(TryRecvError::Disconnected) => {
                        // The thread ended without an answer: it panicked,
                        // and the panic hook wrote why (section 13.2).
                        arrived.push(TransportInput::HostingStarted(Err(HostError::Unavailable)));
                    }
                },
            }
        }
        if let Some(current) = self.current.as_mut() {
            while let Some(event) = current.transport.poll() {
                let event = current.outward(event, &mut self.next_id);
                arrived.push(TransportInput::Event(event));
            }
        }
        arrived
    }

    /// Section 5.4, step 2: passes the session's requests to the transport,
    /// in order. `relay` is the relay setting in effect: a fresh transport
    /// is made with it for each start of hosting and each connect.
    pub fn carry_out(&mut self, requests: Vec<TransportRequest>, relay: &str) {
        for request in requests {
            match request {
                TransportRequest::StartHosting => self.start_hosting(relay),
                TransportRequest::Connect { invite } => {
                    self.renew(relay);
                    let answer = match self.current.as_mut() {
                        Some(current) => current
                            .transport
                            .connect(&invite)
                            .map(|connection| current.outer_id(connection, &mut self.next_id)),
                        None => Err(ConnectError::Unavailable),
                    };
                    self.answers
                        .push_back(Answer::Ready(TransportInput::ConnectStarted(answer)));
                }
                TransportRequest::Send { connection, bytes } => {
                    let sent = match self.current.as_mut() {
                        Some(current) => current.send(connection, &bytes),
                        None => Err(SendError::NotConnected),
                    };
                    if let Err(error) = sent {
                        tracing::debug!(?error, "a message could not be sent");
                    }
                }
                TransportRequest::Close { connection, code } => {
                    if let Some(current) = self.current.as_mut() {
                        current.close(connection, code);
                    }
                }
            }
        }
    }

    /// Drops the transport once the session has had no network session for
    /// [`IDLE_DROP_MS`], on the clock of the frame. A transport whose answer
    /// the session has not heard yet belongs to a session being made.
    pub fn tend(&mut self, now_ms: u64, network_session: bool) {
        if self.current.is_none() || network_session || !self.answers.is_empty() {
            self.idle_since_ms = None;
            return;
        }
        let since = *self.idle_since_ms.get_or_insert(now_ms);
        if now_ms.saturating_sub(since) >= IDLE_DROP_MS {
            self.retire();
        }
    }

    /// Replaces the transport with a fresh one, made with the relay setting
    /// in effect; leaves none when none could be made.
    fn renew(&mut self, relay: &str) {
        self.retire();
        self.starts = self.starts.wrapping_add(1);
        match self.factory.make(relay) {
            Ok(transport) => self.current = Some(Current::new(transport)),
            Err(error) => {
                tracing::warn!(kind = ?error.kind(), "no network transport could be started");
            }
        }
    }

    /// Replaces the transport with a fresh one that hosts: made, and started
    /// on, a thread of its own when the factory says so (Q298), else here.
    fn start_hosting(&mut self, relay: &str) {
        self.retire();
        self.starts = self.starts.wrapping_add(1);
        if self.factory.hosts_on_a_thread {
            let (hand_back, started) = mpsc::channel();
            let factory = self.factory.clone();
            let relay_setting = relay.to_string();
            let spawned = std::thread::Builder::new()
                .name("net-host".to_string())
                .spawn(move || {
                    // Nobody waits any more if the game closed meanwhile:
                    // the transport is then dropped here.
                    let _ = hand_back.send(factory.start_hosting(&relay_setting));
                });
            if spawned.is_ok() {
                self.answers.push_back(Answer::Hosting {
                    start: self.starts,
                    started,
                });
                return;
            }
            tracing::warn!("no thread could be started to start hosting");
        }
        let (transport, answer) = self.factory.start_hosting(relay);
        self.current = transport.map(Current::new);
        self.answers
            .push_back(Answer::Ready(TransportInput::HostingStarted(answer)));
    }

    /// Takes the transport a thread started hosting on: it becomes the
    /// current one if nothing was asked for after it; otherwise it is
    /// dropped.
    fn adopt(&mut self, start: u64, transport: Option<BoxedTransport>) {
        let Some(transport) = transport else {
            return;
        };
        if start == self.starts && self.current.is_none() {
            self.current = Some(Current::new(transport));
        } else {
            drop_elsewhere(Current::new(transport));
        }
    }

    /// Drops the transport, if there is one, on a thread of its own: the
    /// network transport waits up to 3 s for its connections to close
    /// (section 5.2), and the main thread never waits for the network.
    fn retire(&mut self) {
        self.idle_since_ms = None;
        if let Some(current) = self.current.take() {
            drop_elsewhere(current);
        }
    }

    /// Whether a transport exists.
    #[cfg(test)]
    pub fn has_transport(&self) -> bool {
        self.current.is_some()
    }
}

/// Drops a transport on a thread of its own.
fn drop_elsewhere(current: Current) {
    let spawned = std::thread::Builder::new()
        .name("net-drop".to_string())
        .spawn(move || drop(current));
    if spawned.is_err() {
        // The transport went with the closure that could not run.
        tracing::warn!("no thread could be started to close the network transport");
    }
}

impl Current {
    /// A transport the session knows no connection of yet.
    fn new(transport: BoxedTransport) -> Current {
        Current {
            transport,
            outer: BTreeMap::new(),
            inner: BTreeMap::new(),
        }
    }

    /// The session's ID of one of this transport's connections, given now
    /// if the session has not heard of it.
    fn outer_id(&mut self, connection: ConnectionId, next_id: &mut u64) -> ConnectionId {
        if let Some(outer) = self.outer.get(&connection) {
            return *outer;
        }
        let outer = ConnectionId(*next_id);
        *next_id = next_id.wrapping_add(1);
        self.outer.insert(connection, outer);
        self.inner.insert(outer, connection);
        outer
    }

    /// Forgets a connection: no event follows its close.
    fn forget(&mut self, outer: ConnectionId) {
        if let Some(connection) = self.inner.remove(&outer) {
            self.outer.remove(&connection);
        }
    }

    /// An event of the transport, under the session's IDs.
    fn outward(&mut self, event: TransportEvent, next_id: &mut u64) -> TransportEvent {
        match event {
            TransportEvent::Connected { connection, path } => TransportEvent::Connected {
                connection: self.outer_id(connection, next_id),
                path,
            },
            TransportEvent::Message { connection, bytes } => TransportEvent::Message {
                connection: self.outer_id(connection, next_id),
                bytes,
            },
            TransportEvent::Closed { connection, reason } => {
                let connection = self.outer_id(connection, next_id);
                self.forget(connection);
                // Section 13.2 (Q297): why, as codes, for every close.
                let (word, code) = close_fields(reason);
                tracing::warn!(
                    connection = connection.0,
                    reason = %word,
                    code = %code,
                    "connection closed"
                );
                TransportEvent::Closed { connection, reason }
            }
            TransportEvent::PathChanged { connection, path } => TransportEvent::PathChanged {
                connection: self.outer_id(connection, next_id),
                path,
            },
        }
    }

    fn send(&mut self, outer: ConnectionId, bytes: &[u8]) -> Result<(), SendError> {
        match self.inner.get(&outer) {
            Some(connection) => self.transport.send(*connection, bytes),
            None => Err(SendError::NotConnected),
        }
    }

    /// Closes a connection; a connection this transport does not have (one
    /// of a transport that is gone) is left alone.
    fn close(&mut self, outer: ConnectionId, code: CloseCode) {
        if let Some(connection) = self.inner.get(&outer).copied() {
            self.transport.close(connection, code);
            self.forget(outer);
        }
    }
}

/// The `reason` and `code` of the diagnostics line about a closed
/// connection (section 13.2, Q297): `peer` with the peer's close code, or
/// `timed_out` or `failed` with `-`.
fn close_fields(reason: CloseReason) -> (&'static str, String) {
    match reason {
        CloseReason::Peer { code } => ("peer", code.to_string()),
        CloseReason::TimedOut => ("timed_out", "-".to_string()),
        CloseReason::Failed => ("failed", "-".to_string()),
    }
}

#[cfg(test)]
pub mod test_support {
    use net::MemoryNetwork;

    use super::{BoxedTransport, TransportFactory};

    /// A factory of in-memory transports, all on `network`.
    pub fn memory_transports(network: &MemoryNetwork) -> TransportFactory {
        let network = network.clone();
        TransportFactory::new(move |_| Ok(Box::new(network.transport()) as BoxedTransport))
    }

    /// A factory that can make no transport.
    pub fn no_transports() -> TransportFactory {
        TransportFactory::new(|_| Err(std::io::Error::other("no transport")))
    }
}
