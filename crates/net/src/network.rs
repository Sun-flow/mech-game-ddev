//! The network transport, on the pinned network library (SPECS.md section
//! 7.1).
//!
//! Owned by package 10, which fills in every body in this file and chooses
//! the private fields of its types. Only this file names the network library
//! and the async runtime (R5.2); before writing code against the library,
//! read the source of the pinned version, because its interface changes
//! between releases (section 2.2).
//!
//! Clients connect by the host's public endpoint ID, directly where the
//! networks allow and through a relay otherwise, encrypted end to end. The
//! application protocol name is `protocol::envelope::APPLICATION_PROTOCOL`.
//! The joiner opens one two-way stream and every message travels on it. The
//! runtime's threads belong to this transport and exchange messages with the
//! caller's thread through channels (section 5.3).
//!
//! # How this transport reads the interface
//!
//! - **Sessions.** Hosting binds one endpoint for the session; each
//!   connection a joiner starts binds an endpoint of its own, set up from the
//!   invite alone (R7.5). `start_hosting` waits only for the library to bind
//!   local sockets, which sends nothing, because the invite comes from the
//!   bound endpoint; `game` calls it on a thread of its own (Q298).
//!   `connect` waits for nothing: the joiner's endpoint is bound on the
//!   runtime's threads, and a bind that fails, or takes longer than
//!   [`BIND_DEADLINE`], is reported as the connection closed with the
//!   reason failed. The rest happens on the runtime's threads and arrives as
//!   events.
//! - **Framing.** Envelopes follow each other on the stream (R7.2), so the
//!   receiver cuts it by each header's length. A header it cannot cut by (a
//!   wrong first four bytes, a reserved byte that is not zero, or a length
//!   over the limit) is reported alone as a message, so that `session`
//!   rejects it and closes with code 1 (R7.3); the rest of that stream is read
//!   and discarded.
//! - **Closing.** A side that closes finishes its stream after the messages
//!   sent so far. The peer, on reading the end of the stream, finishes its own
//!   in reply; on reading that, the closing side closes the connection with
//!   its code. So messages sent before a close arrive before the peer's
//!   `Closed`. If the peer does not answer within a grace period, the
//!   connection is closed anyway.
//! - **The host's view.** The joiner's stream reaches the host with the
//!   joiner's first message, so the host reports `Connected` just before it.

use std::collections::BTreeMap;
use std::future::Future;
use std::net::SocketAddr;
use std::pin::pin;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc as std_mpsc;
use std::task::Poll;
use std::time::Duration;

use iroh::endpoint::{
    Builder, ConnectError as DialError, ConnectingError, Connection, ConnectionError, IdleTimeout,
    Incoming, Path, PortmapperConfig, QuicTransportConfig, ReadExactError, RecvStream, SendStream,
    VarInt, presets,
};
use iroh::{Endpoint, EndpointAddr, PublicKey, RelayMode, RelayUrl, TransportAddr};
use protocol::envelope::{
    APPLICATION_PROTOCOL, HEADER_LEN, MAX_MESSAGE_LEN, MAX_PAYLOAD_LEN, decode_header,
};
use protocol::invite::MAX_RELAY_BYTES;
use protocol::{CloseCode, Invite, PathKind};
use tokio::runtime::Runtime;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinSet;
use tracing::{debug, warn};

use crate::transport::{
    CloseReason, ConnectError, ConnectionId, HostError, SendError, Transport, TransportEvent,
};

/// Section 7.6: the transport gives up on a silent connection after 90 s.
const IDLE_LIMIT_MS: u32 = 90_000;

/// The library's own keep-alive interval, kept unless the idle limit is
/// shorter than four of them.
const KEEP_ALIVE: Duration = Duration::from_secs(5);

/// How long a side that closes waits for its peer to read what was sent
/// before the close.
const CLOSE_GRACE: Duration = Duration::from_secs(5);

/// How long each step of ending a session may take when the transport is
/// dropped.
const WIND_DOWN: Duration = Duration::from_secs(1);

/// The longest a dropped transport waits for its sessions to end.
const DROP_DEADLINE: Duration = Duration::from_secs(3);

/// The longest the library may take to bind local sockets: `start_hosting`
/// waits this long at most, and a joiner's bind that takes longer fails.
const BIND_DEADLINE: Duration = Duration::from_secs(5);

/// Reports waiting for `poll`. A full queue makes the readers wait, so a peer
/// that floods can make this side hold at most this many messages.
const REPORT_QUEUE: usize = 256;

/// The runtime's worker threads.
const RUNTIME_THREADS: usize = 2;

/// What the network transport takes from the client settings.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct NetworkConfig {
    /// The relay address setting (section 12.11): empty means the library's
    /// public relays and address lookup; otherwise the given relay server is
    /// used and its address is included in the invite. A joiner uses the
    /// invite's relay for that connection whatever this is (R7.5).
    pub relay: String,
}

/// The transport that reaches other machines.
#[derive(Debug)]
pub struct NetworkTransport {
    config: NetworkConfig,
    options: EndpointOptions,
    /// `None` once the runtime has been stopped.
    runtime: Option<Runtime>,
    /// Reports from the runtime's tasks, read by `poll`.
    reports: mpsc::Receiver<Report>,
    /// Cloned into each session task.
    report_sender: mpsc::Sender<Report>,
    /// Every connection the caller may still hear of.
    links: BTreeMap<ConnectionId, Link>,
    /// Shared with the host's session, so that no ID is given twice.
    next_connection: Arc<AtomicU64>,
    /// The invite of the session this transport hosts.
    invite: Option<Invite>,
    /// Each session task holds a clone; `sessions_ended` disconnects when the
    /// last one has ended and this one is gone.
    session_token: Option<std_mpsc::Sender<()>>,
    sessions_ended: std_mpsc::Receiver<()>,
    #[cfg(test)]
    host_endpoint: Option<Endpoint>,
}

/// How endpoints are set up.
#[derive(Clone, Copy, Debug)]
struct EndpointOptions {
    /// Tests only: bind to 127.0.0.1 alone, with no address lookup, no public
    /// relays and no port mapping, so that nothing leaves the machine.
    loopback_only: bool,
    /// The idle limit of every connection, in milliseconds.
    idle_limit_ms: u32,
    /// Tests only, with `loopback_only`: the port a joiner's endpoint binds
    /// to on 127.0.0.1; 0 for any free one.
    joiner_port: u16,
    /// Tests only: how long a joiner's bind waits before it starts, to stand
    /// for a library that is slow to bind.
    bind_delay: Duration,
}

/// Which relays and address lookup an endpoint uses (R7.5).
#[derive(Clone, Debug)]
enum Reach {
    /// The library's public relays and address lookup.
    Public,
    /// This relay alone, and no address lookup.
    OwnRelay(RelayUrl),
}

impl From<Option<RelayUrl>> for Reach {
    fn from(relay: Option<RelayUrl>) -> Reach {
        relay.map_or(Reach::Public, Reach::OwnRelay)
    }
}

/// Which side of a connection an endpoint is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Host,
    Joiner,
}

/// What the runtime's tasks tell the caller's thread.
#[derive(Debug)]
enum Report {
    /// A connection is up, with the handles that send on it and close it.
    Connected {
        connection: ConnectionId,
        path: PathKind,
        link: OpenLink,
    },
    /// Any other event.
    Event(TransportEvent),
}

/// The caller's handles to an open connection's task.
#[derive(Debug)]
struct OpenLink {
    writes: mpsc::UnboundedSender<Outgoing>,
    /// Takes the close code. Dropped without one, it closes with code 0.
    close: oneshot::Sender<u32>,
}

/// A connection as the caller knows it.
#[derive(Debug)]
enum Link {
    /// Started by `connect` and not up yet.
    Connecting,
    Open(OpenLink),
    /// Closed by the caller while connecting, with this code: closed as soon
    /// as it is up, and nothing more is reported.
    Cancelled(u32),
}

/// What the writer of a connection takes.
#[derive(Debug)]
enum Outgoing {
    Message(Vec<u8>),
    /// Finish the stream after the messages before this.
    Finish,
}

/// Why a relay address is refused.
#[derive(Clone, Copy, Debug)]
struct RelayRefused;

impl NetworkTransport {
    /// Starts the runtime and its threads. Nothing is sent or listened for
    /// until a session is hosted or joined (R7.17).
    pub fn new(config: NetworkConfig) -> std::io::Result<NetworkTransport> {
        let options = EndpointOptions {
            loopback_only: false,
            idle_limit_ms: IDLE_LIMIT_MS,
            joiner_port: 0,
            bind_delay: Duration::ZERO,
        };
        NetworkTransport::with_options(config, options)
    }

    fn with_options(
        config: NetworkConfig,
        options: EndpointOptions,
    ) -> std::io::Result<NetworkTransport> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(RUNTIME_THREADS)
            .thread_name("net")
            .enable_all()
            .build()?;
        let (report_sender, reports) = mpsc::channel(REPORT_QUEUE);
        let (session_token, sessions_ended) = std_mpsc::channel();
        Ok(NetworkTransport {
            config,
            options,
            runtime: Some(runtime),
            reports,
            report_sender,
            links: BTreeMap::new(),
            next_connection: Arc::new(AtomicU64::new(0)),
            invite: None,
            session_token: Some(session_token),
            sessions_ended,
            #[cfg(test)]
            host_endpoint: None,
        })
    }

    /// Binds the hosted session's endpoint on the runtime and waits for it on
    /// this thread.
    fn bind(&self, builder: Builder) -> Option<Endpoint> {
        let runtime = self.runtime.as_ref()?;
        let (sender, receiver) = std_mpsc::sync_channel(1);
        runtime.spawn(async move {
            let _ = sender.send(builder.bind().await.ok());
        });
        let endpoint = receiver.recv_timeout(BIND_DEADLINE).ok().flatten();
        if endpoint.is_none() {
            // Section 13.2 (Q297): a code, never the library's error, which
            // can hold an address.
            warn!("could not bind");
        }
        endpoint
    }

    /// Runs a session task, which holds a session token until it ends.
    fn spawn_session(&self, session: impl Future<Output = ()> + Send + 'static) {
        let (Some(runtime), Some(token)) = (&self.runtime, &self.session_token) else {
            return;
        };
        let token = token.clone();
        runtime.spawn(async move {
            session.await;
            drop(token);
        });
    }

    /// Starts connecting to the host of `invite` at `addresses`, through the
    /// invite's relay if it has one. Returns at once: the endpoint is bound
    /// on the runtime (Q298).
    fn start_joining(
        &mut self,
        invite: &Invite,
        relay: Option<RelayUrl>,
        addresses: Vec<TransportAddr>,
    ) -> Result<ConnectionId, ConnectError> {
        // No host can have an ID that is not a key (Q72): the invite is
        // refused before anything is created.
        let host =
            PublicKey::from_bytes(&invite.endpoint_id).map_err(|_| ConnectError::InvalidKey)?;
        let connection = next_connection_id(&self.next_connection);
        let builder = endpoint_builder(&Reach::from(relay), Role::Joiner, self.options)
            .ok_or(ConnectError::Unavailable)?;
        if self.runtime.is_none() {
            return Err(ConnectError::Unavailable);
        }
        self.links.insert(connection, Link::Connecting);
        let host = EndpointAddr::from_parts(host, addresses);
        let reports = self.report_sender.clone();
        let delay = self.options.bind_delay;
        self.spawn_session(async move {
            if let Some(endpoint) = bind_joiner(builder, delay, connection, &reports).await {
                join_host(endpoint, host, connection, reports).await;
            }
        });
        Ok(connection)
    }

    /// Closes a connection with any close number, also one that `CloseCode`
    /// does not name.
    fn close_with_number(&mut self, connection: ConnectionId, number: u32) {
        match self.links.remove(&connection) {
            Some(Link::Open(link)) => {
                let _ = link.close.send(number);
            }
            Some(Link::Connecting) => {
                self.links.insert(connection, Link::Cancelled(number));
            }
            Some(cancelled @ Link::Cancelled(_)) => {
                self.links.insert(connection, cancelled);
            }
            None => {}
        }
    }

    /// The event a report gives the caller, if any: nothing is reported for
    /// a connection the caller closed, or after its `Closed`.
    fn admit(&mut self, report: Report) -> Option<TransportEvent> {
        match report {
            Report::Connected {
                connection,
                path,
                link,
            } => self.admit_connected(connection, path, link),
            Report::Event(event) => self.admit_event(event),
        }
    }

    fn admit_connected(
        &mut self,
        connection: ConnectionId,
        path: PathKind,
        link: OpenLink,
    ) -> Option<TransportEvent> {
        if let Some(Link::Cancelled(number)) = self.links.get(&connection) {
            let _ = link.close.send(*number);
            self.links.remove(&connection);
            return None;
        }
        self.links.insert(connection, Link::Open(link));
        Some(TransportEvent::Connected { connection, path })
    }

    fn admit_event(&mut self, event: TransportEvent) -> Option<TransportEvent> {
        let connection = event_connection(&event);
        let cancelled = matches!(self.links.get(&connection)?, Link::Cancelled(_));
        if matches!(event, TransportEvent::Closed { .. }) {
            self.links.remove(&connection);
        }
        (!cancelled).then_some(event)
    }
}

impl Transport for NetworkTransport {
    fn start_hosting(&mut self) -> Result<Invite, HostError> {
        if let Some(invite) = &self.invite {
            return Ok(invite.clone());
        }
        let relay = hosting_relay(&self.config.relay)?;
        let builder = endpoint_builder(&Reach::from(relay.clone()), Role::Host, self.options)
            .ok_or(HostError::Unavailable)?;
        let endpoint = self.bind(builder).ok_or(HostError::Unavailable)?;
        let invite = Invite {
            endpoint_id: *endpoint.id().as_bytes(),
            relay: relay.map(|relay| relay.as_str().to_owned()),
        };
        #[cfg(test)]
        {
            self.host_endpoint = Some(endpoint.clone());
        }
        self.spawn_session(accept_clients(
            endpoint,
            self.report_sender.clone(),
            Arc::clone(&self.next_connection),
        ));
        self.invite = Some(invite.clone());
        Ok(invite)
    }

    fn connect(&mut self, invite: &Invite) -> Result<ConnectionId, ConnectError> {
        let relay = invite_relay(invite)?;
        let addresses = relay.iter().cloned().map(TransportAddr::Relay).collect();
        self.start_joining(invite, relay, addresses)
    }

    fn send(&mut self, connection: ConnectionId, message: &[u8]) -> Result<(), SendError> {
        if message.len() > MAX_MESSAGE_LEN {
            return Err(SendError::TooLong);
        }
        let Some(Link::Open(link)) = self.links.get(&connection) else {
            return Err(SendError::NotConnected);
        };
        link.writes
            .send(Outgoing::Message(message.to_vec()))
            .map_err(|_| SendError::NotConnected)
    }

    fn close(&mut self, connection: ConnectionId, code: CloseCode) {
        self.close_with_number(connection, code.number());
    }

    fn poll(&mut self) -> Option<TransportEvent> {
        loop {
            let report = self.reports.try_recv().ok()?;
            if let Some(event) = self.admit(report) {
                return Some(event);
            }
        }
    }
}

impl Drop for NetworkTransport {
    fn drop(&mut self) {
        let Some(runtime) = self.runtime.take() else {
            return;
        };
        // Dropping the links closes every open connection with code 0.
        self.links.clear();
        // Closing the queue tells every session task to end.
        self.reports.close();
        while self.reports.try_recv().is_ok() {}
        self.session_token = None;
        // Returns when the last session task has ended, or at the deadline.
        let _ = self.sessions_ended.recv_timeout(DROP_DEADLINE);
        runtime.shutdown_background();
    }
}

/// The relay of the hosting setting: `None` when it is empty.
fn hosting_relay(setting: &str) -> Result<Option<RelayUrl>, HostError> {
    if setting.trim().is_empty() {
        return Ok(None);
    }
    let relay = relay_url(setting).map_err(|_| HostError::RelayRefused)?;
    // R7.5: an invite holds at most 255 bytes of relay address.
    if relay.as_str().len() > MAX_RELAY_BYTES {
        return Err(HostError::RelayRefused);
    }
    Ok(Some(relay))
}

/// The relay of an invite, if it has one.
fn invite_relay(invite: &Invite) -> Result<Option<RelayUrl>, ConnectError> {
    invite
        .relay
        .as_deref()
        .map(relay_url)
        .transpose()
        .map_err(|_| ConnectError::RelayRefused)
}

/// A relay address as the library reads it. The library refuses a text that
/// is not a URL, and cannot dial one without an http or https scheme and a
/// host: its canonical form of a relay address exists only for those.
fn relay_url(text: &str) -> Result<RelayUrl, RelayRefused> {
    let relay = RelayUrl::from_str(text.trim()).map_err(|_| RelayRefused)?;
    if relay.signature_canonical().is_none() {
        return Err(RelayRefused);
    }
    Ok(relay)
}

/// An endpoint builder for one session. Only a host accepts connections.
fn endpoint_builder(reach: &Reach, role: Role, options: EndpointOptions) -> Option<Builder> {
    let builder = match reach {
        Reach::Public => Endpoint::builder(presets::N0),
        Reach::OwnRelay(relay) => {
            Endpoint::builder(presets::Minimal).relay_mode(RelayMode::custom([relay.clone()]))
        }
    };
    let alpns = match role {
        Role::Host => vec![APPLICATION_PROTOCOL.to_vec()],
        Role::Joiner => Vec::new(),
    };
    let builder = builder
        .alpns(alpns)
        .transport_config(quic_config(options.idle_limit_ms));
    if !options.loopback_only {
        return Some(builder);
    }
    let port = match role {
        Role::Host => 0,
        Role::Joiner => options.joiner_port,
    };
    let builder = builder
        .clear_address_lookup()
        .portmapper_config(PortmapperConfig::Disabled)
        .clear_ip_transports()
        .bind_addr(SocketAddr::from(([127, 0, 0, 1], port)))
        .ok()?;
    Some(match reach {
        Reach::Public => builder.relay_mode(RelayMode::Disabled),
        Reach::OwnRelay(_) => builder,
    })
}

/// The connection settings: the idle limit, a keep-alive well within it, and
/// room for the one stream a joiner opens and nothing else.
fn quic_config(idle_limit_ms: u32) -> QuicTransportConfig {
    let idle_limit = Duration::from_millis(u64::from(idle_limit_ms));
    QuicTransportConfig::builder()
        .max_idle_timeout(Some(IdleTimeout::from(VarInt::from_u32(idle_limit_ms))))
        .keep_alive_interval(KEEP_ALIVE.min(idle_limit / 4))
        .max_concurrent_bidi_streams(VarInt::from_u32(1))
        .max_concurrent_uni_streams(VarInt::from_u32(0))
        .build()
}

fn next_connection_id(counter: &AtomicU64) -> ConnectionId {
    ConnectionId(counter.fetch_add(1, Ordering::Relaxed))
}

/// The host's session: accepts clients until the transport is dropped.
async fn accept_clients(
    endpoint: Endpoint,
    reports: mpsc::Sender<Report>,
    next_connection: Arc<AtomicU64>,
) {
    let mut clients = JoinSet::new();
    loop {
        while clients.try_join_next().is_some() {}
        let incoming = match first_of(reports.closed(), endpoint.accept()).await {
            Either::First(()) | Either::Second(None) => break,
            Either::Second(Some(incoming)) => incoming,
        };
        clients.spawn(serve_client(
            incoming,
            reports.clone(),
            Arc::clone(&next_connection),
        ));
    }
    let _ = tokio::time::timeout(WIND_DOWN, clients.join_all()).await;
    end_session(&endpoint).await;
}

/// One client of the host, from its handshake until its connection closes.
async fn serve_client(
    incoming: Incoming,
    reports: mpsc::Sender<Report>,
    next_connection: Arc<AtomicU64>,
) {
    let Ok(accepting) = incoming.accept() else {
        return;
    };
    let Ok(conn) = accepting.await else {
        return;
    };
    let streams = match first_of(reports.closed(), conn.accept_bi()).await {
        Either::First(()) => None,
        Either::Second(streams) => streams.ok(),
    };
    let Some((send, recv)) = streams else {
        conn.close(VarInt::from_u32(CloseCode::Normal.number()), b"");
        return;
    };
    let connection = next_connection_id(&next_connection);
    run_connection(conn, send, recv, connection, reports).await;
}

/// Binds a joiner's endpoint, after `delay` (tests only). A bind that fails
/// or takes longer than [`BIND_DEADLINE`] is reported as the connection
/// closed, failed; nothing is reported once the transport is dropped.
async fn bind_joiner(
    builder: Builder,
    delay: Duration,
    connection: ConnectionId,
    reports: &mpsc::Sender<Report>,
) -> Option<Endpoint> {
    let bind = async {
        tokio::time::sleep(delay).await;
        tokio::time::timeout(BIND_DEADLINE, builder.bind())
            .await
            .ok()?
            .ok()
    };
    match first_of(reports.closed(), bind).await {
        Either::First(()) => None,
        Either::Second(Some(endpoint)) => Some(endpoint),
        Either::Second(None) => {
            // Section 13.2 (Q297): a code, never the library's error, which
            // can hold an address.
            warn!(connection = connection.0, "could not bind");
            let _ = reports
                .send(closed_report(connection, CloseReason::Failed))
                .await;
            None
        }
    }
}

/// A joiner's session: one connection to the host.
async fn join_host(
    endpoint: Endpoint,
    host: EndpointAddr,
    connection: ConnectionId,
    reports: mpsc::Sender<Report>,
) {
    match first_of(reports.closed(), open_stream(&endpoint, host)).await {
        Either::First(()) => {}
        Either::Second(Err(reason)) => {
            let (word, code) = reason_fields(reason);
            warn!(connection = connection.0, reason = %word, code = %code, "could not connect");
            let _ = reports.send(closed_report(connection, reason)).await;
        }
        Either::Second(Ok((conn, send, recv))) => {
            run_connection(conn, send, recv, connection, reports).await;
        }
    }
    end_session(&endpoint).await;
}

/// Closes a session's endpoint, giving the library time to tell the peers.
async fn end_session(endpoint: &Endpoint) {
    let _ = tokio::time::timeout(WIND_DOWN, endpoint.close()).await;
}

/// Connects to the host and opens the stream every message travels on.
async fn open_stream(
    endpoint: &Endpoint,
    host: EndpointAddr,
) -> Result<(Connection, SendStream, RecvStream), CloseReason> {
    let conn = endpoint
        .connect(host, APPLICATION_PROTOCOL)
        .await
        .map_err(|error| dial_failure(&error))?;
    let (send, recv) = conn
        .open_bi()
        .await
        .map_err(|error| close_reason(&error).unwrap_or(CloseReason::Failed))?;
    Ok((conn, send, recv))
}

/// Runs an open connection: reports it, starts its reader, writer and path
/// watcher, and reports how it ended unless this side closed it.
async fn run_connection(
    conn: Connection,
    send: SendStream,
    recv: RecvStream,
    connection: ConnectionId,
    reports: mpsc::Sender<Report>,
) {
    let (writes, queue) = mpsc::unbounded_channel();
    let (close, close_request) = oneshot::channel();
    let path = current_path(&conn);
    let link = OpenLink {
        writes: writes.clone(),
        close,
    };
    let connected = Report::Connected {
        connection,
        path,
        link,
    };
    if reports.send(connected).await.is_err() {
        conn.close(VarInt::from_u32(CloseCode::Normal.number()), b"");
        return;
    }
    let (finished, peer_finished) = mpsc::channel(1);
    let reader = tokio::spawn(read_messages(recv, connection, reports.clone(), finished));
    tokio::spawn(write_messages(send, queue));
    let path_watcher = tokio::spawn(watch_path(conn.clone(), connection, path, reports.clone()));
    let ending = await_ending(&conn, close_request, peer_finished, &writes).await;
    path_watcher.abort();
    if let Some(reason) = ending {
        // The reader ends with the connection; its messages come first.
        let _ = reader.await;
        let (word, code) = reason_fields(reason);
        warn!(connection = connection.0, reason = %word, code = %code, "connection closed");
        let _ = reports.send(closed_report(connection, reason)).await;
    }
}

/// Waits until the connection ends: the reason to report, or `None` when
/// this side closed it.
async fn await_ending(
    conn: &Connection,
    mut close_request: oneshot::Receiver<u32>,
    mut peer_finished: mpsc::Receiver<()>,
    writes: &mpsc::UnboundedSender<Outgoing>,
) -> Option<CloseReason> {
    let peer_closing = finished_reading(&mut peer_finished);
    match first_of(&mut close_request, first_of(peer_closing, conn.closed())).await {
        Either::First(request) => {
            // A dropped transport closes with code 0, and without waiting long.
            let (number, grace) = match request {
                Ok(number) => (number, CLOSE_GRACE),
                Err(_) => (CloseCode::Normal.number(), WIND_DOWN),
            };
            close_when_read(conn, number, grace, peer_finished, writes).await;
            None
        }
        Either::Second(Either::First(())) => {
            // The peer is closing: finish too, after what was sent here, so
            // that it closes once it has read all of it.
            let _ = writes.send(Outgoing::Finish);
            match first_of(close_request, conn.closed()).await {
                Either::First(request) => {
                    let number = request.unwrap_or(CloseCode::Normal.number());
                    conn.close(VarInt::from_u32(number), b"");
                    None
                }
                Either::Second(error) => close_reason(&error),
            }
        }
        Either::Second(Either::Second(error)) => close_reason(&error),
    }
}

/// Finishes when the reader has seen the end of the peer's stream; never, if
/// the reader stopped without seeing it.
async fn finished_reading(peer_finished: &mut mpsc::Receiver<()>) {
    if peer_finished.recv().await.is_none() {
        std::future::pending::<()>().await;
    }
}

/// Closes from this side: finishes the stream after the messages sent so far,
/// waits until the peer finishes its own in reply, having read everything,
/// or for `grace`, then closes the connection with `number`.
async fn close_when_read(
    conn: &Connection,
    number: u32,
    grace: Duration,
    mut peer_finished: mpsc::Receiver<()>,
    writes: &mpsc::UnboundedSender<Outgoing>,
) {
    let _ = writes.send(Outgoing::Finish);
    let _ = tokio::time::timeout(grace, first_of(peer_finished.recv(), conn.closed())).await;
    conn.close(VarInt::from_u32(number), b"");
}

/// How the reader stopped delivering messages.
enum Reading {
    /// The peer finished its stream.
    Finished,
    /// The rest of the stream is read and thrown away.
    Discarding,
    /// The connection was lost.
    Lost,
}

/// Reads the peer's stream. Tells `finished` when it has read to its end.
async fn read_messages(
    mut recv: RecvStream,
    connection: ConnectionId,
    reports: mpsc::Sender<Report>,
    finished: mpsc::Sender<()>,
) {
    let read_to_end = match deliver_messages(&mut recv, connection, &reports).await {
        Reading::Finished => true,
        Reading::Discarding => discard_until_finished(&mut recv).await,
        Reading::Lost => false,
    };
    if read_to_end {
        let _ = finished.try_send(());
    }
}

/// Cuts the stream into messages by their headers (R7.2) and reports each.
/// Nothing longer than a whole message of 65,548 bytes is held.
async fn deliver_messages(
    recv: &mut RecvStream,
    connection: ConnectionId,
    reports: &mpsc::Sender<Report>,
) -> Reading {
    loop {
        let mut header = [0; HEADER_LEN];
        match recv.read_exact(&mut header).await {
            Ok(()) => {}
            Err(ReadExactError::FinishedEarly(0)) => return Reading::Finished,
            Err(ReadExactError::FinishedEarly(read)) => {
                let partial = header.get(..read).unwrap_or_default().to_vec();
                deliver(reports, connection, partial).await;
                return Reading::Finished;
            }
            Err(ReadExactError::ReadError(_)) => return Reading::Lost,
        }
        let Some(payload_len) = framed_payload_len(&header) else {
            debug!(
                connection = connection.0,
                "a header this transport cannot frame"
            );
            deliver(reports, connection, header.to_vec()).await;
            return Reading::Discarding;
        };
        let mut message = header.to_vec();
        message.resize(HEADER_LEN + payload_len, 0);
        let Some(payload) = message.get_mut(HEADER_LEN..) else {
            return Reading::Lost;
        };
        match recv.read_exact(payload).await {
            Ok(()) => {}
            Err(ReadExactError::FinishedEarly(read)) => {
                message.truncate(HEADER_LEN + read);
                deliver(reports, connection, message).await;
                return Reading::Finished;
            }
            Err(ReadExactError::ReadError(_)) => return Reading::Lost,
        }
        if !deliver(reports, connection, message).await {
            return Reading::Discarding;
        }
    }
}

/// The payload length of a header this transport can cut the stream by: its
/// fixed bytes are right and its length is within the limit.
fn framed_payload_len(header: &[u8; HEADER_LEN]) -> Option<usize> {
    let header = decode_header(header).ok()?;
    usize::try_from(header.payload_len)
        .ok()
        .filter(|&len| len <= MAX_PAYLOAD_LEN)
}

/// Reports a message; `false` once nobody polls any more.
async fn deliver(reports: &mpsc::Sender<Report>, connection: ConnectionId, bytes: Vec<u8>) -> bool {
    let event = TransportEvent::Message { connection, bytes };
    reports.send(Report::Event(event)).await.is_ok()
}

/// Reads and throws away the rest of a stream; `true` if it reached its end.
async fn discard_until_finished(recv: &mut RecvStream) -> bool {
    let mut scratch = vec![0; 4_096];
    loop {
        match recv.read(&mut scratch).await {
            Ok(Some(_)) => {}
            Ok(None) => return true,
            Err(_) => return false,
        }
    }
}

/// Writes the queued messages in order, then finishes the stream.
async fn write_messages(mut send: SendStream, mut queue: mpsc::UnboundedReceiver<Outgoing>) {
    while let Some(Outgoing::Message(bytes)) = queue.recv().await {
        if send.write_all(&bytes).await.is_err() {
            return;
        }
    }
    let _ = send.finish();
}

/// Reports each change between a direct and a relayed path.
async fn watch_path(
    conn: Connection,
    connection: ConnectionId,
    mut path: PathKind,
    reports: mpsc::Sender<Report>,
) {
    let mut paths = conn.paths_stream();
    loop {
        let current = path;
        let changed = paths
            .wait_any(|candidate| candidate.is_selected() && path_kind(candidate) != current)
            .await
            .map(|selected| path_kind(&selected));
        let Some(changed) = changed else {
            return;
        };
        path = changed;
        let event = TransportEvent::PathChanged { connection, path };
        if reports.send(Report::Event(event)).await.is_err() {
            return;
        }
    }
}

/// The kind of the path in use: the selected one, else the first open one.
fn current_path(conn: &Connection) -> PathKind {
    let paths = conn.paths();
    let in_use = paths
        .iter()
        .find(|path| path.is_selected())
        .or_else(|| paths.iter().next());
    in_use.map_or(PathKind::Relay, |path| path_kind(&path))
}

fn path_kind(path: &Path<'_>) -> PathKind {
    if path.is_relay() {
        PathKind::Relay
    } else {
        PathKind::Direct
    }
}

/// What to report for a connection the library closed, or `None` when this
/// side closed it.
fn close_reason(error: &ConnectionError) -> Option<CloseReason> {
    match error {
        ConnectionError::LocallyClosed => None,
        // A code wider than 32 bits is not a close code any version sends.
        ConnectionError::ApplicationClosed(close) => Some(
            u32::try_from(close.error_code.into_inner())
                .map_or(CloseReason::Failed, |code| CloseReason::Peer { code }),
        ),
        ConnectionError::TimedOut => Some(CloseReason::TimedOut),
        _ => Some(CloseReason::Failed),
    }
}

/// What to report for a connection that could not be made.
fn dial_failure(error: &DialError) -> CloseReason {
    let connection_error = match error {
        DialError::Connection { source, .. } => Some(source),
        DialError::Connecting {
            source: ConnectingError::ConnectionError { source, .. },
            ..
        } => Some(source),
        _ => None,
    };
    connection_error
        .and_then(close_reason)
        .unwrap_or(CloseReason::Failed)
}

/// The `reason` and `code` of a diagnostics line about a closed connection
/// (section 13.2, Q297): `peer` with the peer's close code, or `timed_out`
/// or `failed` with `-`.
fn reason_fields(reason: CloseReason) -> (&'static str, String) {
    match reason {
        CloseReason::Peer { code } => ("peer", code.to_string()),
        CloseReason::TimedOut => ("timed_out", "-".to_string()),
        CloseReason::Failed => ("failed", "-".to_string()),
    }
}

fn closed_report(connection: ConnectionId, reason: CloseReason) -> Report {
    Report::Event(TransportEvent::Closed { connection, reason })
}

fn event_connection(event: &TransportEvent) -> ConnectionId {
    match event {
        TransportEvent::Connected { connection, .. }
        | TransportEvent::Message { connection, .. }
        | TransportEvent::Closed { connection, .. }
        | TransportEvent::PathChanged { connection, .. } => *connection,
    }
}

/// The output of whichever of two futures finished first.
enum Either<A, B> {
    First(A),
    Second(B),
}

/// Runs two futures together until one finishes; the other is dropped.
async fn first_of<A: Future, B: Future>(first: A, second: B) -> Either<A::Output, B::Output> {
    let mut first = pin!(first);
    let mut second = pin!(second);
    std::future::poll_fn(|context| {
        if let Poll::Ready(output) = first.as_mut().poll(context) {
            return Poll::Ready(Either::First(output));
        }
        second.as_mut().poll(context).map(Either::Second)
    })
    .await
}

#[cfg(test)]
impl NetworkTransport {
    /// A transport whose endpoints stay on 127.0.0.1, with this idle limit.
    fn on_loopback(config: NetworkConfig, idle_limit_ms: u32) -> std::io::Result<NetworkTransport> {
        NetworkTransport::joiner_on_loopback(config, idle_limit_ms, 0, Duration::ZERO)
    }

    /// [`NetworkTransport::on_loopback`], whose joiners bind to
    /// `joiner_port` (0 for any free port) after `bind_delay`.
    fn joiner_on_loopback(
        config: NetworkConfig,
        idle_limit_ms: u32,
        joiner_port: u16,
        bind_delay: Duration,
    ) -> std::io::Result<NetworkTransport> {
        let options = EndpointOptions {
            loopback_only: true,
            idle_limit_ms,
            joiner_port,
            bind_delay,
        };
        NetworkTransport::with_options(config, options)
    }

    /// The socket address the hosted session is bound to.
    fn host_address(&self) -> Option<SocketAddr> {
        self.host_endpoint
            .as_ref()?
            .bound_sockets()
            .into_iter()
            .next()
    }

    /// `connect`, telling the library the host's socket address.
    fn connect_to_address(
        &mut self,
        invite: &Invite,
        address: SocketAddr,
    ) -> Result<ConnectionId, ConnectError> {
        let relay = invite_relay(invite)?;
        self.start_joining(invite, relay, vec![TransportAddr::Ip(address)])
    }

    /// Stops the runtime at once, so that the peers hear nothing more.
    fn vanish(mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

#[cfg(test)]
mod tests {
    //! The network transport on loopback: two transports in one process,
    //! with relays and address lookup off, the joiner told the host's socket
    //! address by a test-only hook. Expected values come from SPECS.md
    //! sections 5.2, 7.1, R7.3, R7.5 and the `Transport` documentation.

    use std::net::{SocketAddr, UdpSocket};
    use std::thread;
    use std::time::{Duration, Instant};

    use iroh::PublicKey;
    use protocol::envelope::{Header, MAX_MESSAGE_LEN, MAX_PAYLOAD_LEN, encode_header};
    use protocol::{CloseCode, Invite, PathKind};

    use super::{NetworkConfig, NetworkTransport, reason_fields};
    use crate::transport::{
        CloseReason, ConnectError, ConnectionId, HostError, SendError, Transport, TransportEvent,
    };

    /// A short idle limit, so that a lost peer is noticed within a test.
    const TEST_IDLE_LIMIT_MS: u32 = 2_000;

    /// The longest a test waits for one event.
    const EVENT_DEADLINE: Duration = Duration::from_secs(10);

    fn loopback(relay: &str) -> NetworkTransport {
        let config = NetworkConfig {
            relay: relay.to_owned(),
        };
        NetworkTransport::on_loopback(config, TEST_IDLE_LIMIT_MS).expect("the runtime starts")
    }

    /// A well-formed envelope (R7.2) with this type and payload.
    fn envelope(message_type: u8, payload: &[u8]) -> Vec<u8> {
        let header = encode_header(Header {
            version: 1,
            message_type,
            payload_len: u32::try_from(payload.len()).expect("a short payload"),
        });
        [header.as_slice(), payload].concat()
    }

    /// A payload of `len` bytes that differs from message to message.
    fn payload(seed: usize, len: usize) -> Vec<u8> {
        (0..len)
            .map(|i| u8::try_from((seed * 31 + i) % 251).expect("below 256"))
            .collect()
    }

    fn next_event(transport: &mut NetworkTransport) -> TransportEvent {
        let deadline = Instant::now() + EVENT_DEADLINE;
        loop {
            if let Some(event) = transport.poll() {
                return event;
            }
            assert!(
                Instant::now() < deadline,
                "no event within {EVENT_DEADLINE:?}"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }

    fn assert_quiet_for(transport: &mut NetworkTransport, duration: Duration) {
        let end = Instant::now() + duration;
        while Instant::now() < end {
            assert_eq!(transport.poll(), None);
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn closed(connection: ConnectionId, reason: CloseReason) -> TransportEvent {
        TransportEvent::Closed { connection, reason }
    }

    fn message(connection: ConnectionId, bytes: Vec<u8>) -> TransportEvent {
        TransportEvent::Message { connection, bytes }
    }

    /// A host and a joiner connected on loopback, after the joiner's first
    /// message: the joiner opens the stream, and the host learns of it with
    /// that message.
    struct Pair {
        host: NetworkTransport,
        joiner: NetworkTransport,
        host_side: ConnectionId,
        joiner_side: ConnectionId,
    }

    fn connected_pair() -> Pair {
        let mut host = loopback("");
        let invite = host.start_hosting().expect("hosting starts");
        let address = host.host_address().expect("the host is bound");
        let mut joiner = loopback("");
        let joiner_side = joiner
            .connect_to_address(&invite, address)
            .expect("connecting starts");
        assert_eq!(
            next_event(&mut joiner),
            TransportEvent::Connected {
                connection: joiner_side,
                path: PathKind::Direct
            }
        );
        let hello = envelope(1, b"hello");
        joiner
            .send(joiner_side, &hello)
            .expect("the joiner can send");
        let host_side = match next_event(&mut host) {
            TransportEvent::Connected { connection, path } => {
                assert_eq!(path, PathKind::Direct);
                connection
            }
            other => panic!("expected Connected, got {other:?}"),
        };
        assert_eq!(next_event(&mut host), message(host_side, hello));
        Pair {
            host,
            joiner,
            host_side,
            joiner_side,
        }
    }

    /// A UDP socket on loopback that never answers: a host that is not there.
    fn silent_address() -> (UdpSocket, SocketAddr) {
        let socket = UdpSocket::bind("127.0.0.1:0").expect("a loopback socket");
        let address = socket.local_addr().expect("its address");
        (socket, address)
    }

    fn invite_to_nobody() -> Invite {
        Invite {
            endpoint_id: *iroh::SecretKey::generate().public().as_bytes(),
            relay: None,
        }
    }

    #[test]
    fn hosting_and_connecting_report_connected_with_a_direct_path_on_loopback() {
        let pair = connected_pair();
        assert_ne!(pair.host_side, ConnectionId(u64::MAX));
    }

    #[test]
    fn messages_arrive_whole_and_in_order_both_ways() {
        let mut pair = connected_pair();
        let sizes = [0, 1, 11, 12, 13, 500, 1_200, 4_000, 20_000, MAX_PAYLOAD_LEN];
        let from_joiner: Vec<Vec<u8>> = (0..60)
            .map(|i| envelope(2, &payload(i, sizes[i % sizes.len()])))
            .collect();
        let from_host: Vec<Vec<u8>> = (0..60)
            .map(|i| envelope(3, &payload(i + 7, sizes[(i + 3) % sizes.len()])))
            .collect();
        for (to_host, to_joiner) in from_joiner.iter().zip(&from_host) {
            pair.joiner.send(pair.joiner_side, to_host).expect("sent");
            pair.host.send(pair.host_side, to_joiner).expect("sent");
        }
        for expected in from_joiner {
            assert_eq!(
                next_event(&mut pair.host),
                message(pair.host_side, expected)
            );
        }
        for expected in from_host {
            assert_eq!(
                next_event(&mut pair.joiner),
                message(pair.joiner_side, expected)
            );
        }
    }

    #[test]
    fn a_message_of_65548_bytes_arrives_and_a_longer_one_is_refused() {
        let mut pair = connected_pair();
        let longest = envelope(4, &payload(1, MAX_PAYLOAD_LEN));
        assert_eq!(longest.len(), 65_548);
        assert_eq!(MAX_MESSAGE_LEN, 65_548);
        pair.joiner.send(pair.joiner_side, &longest).expect("sent");
        assert_eq!(next_event(&mut pair.host), message(pair.host_side, longest));
        let too_long = vec![0x4D; 65_549];
        assert_eq!(
            pair.host.send(pair.host_side, &too_long),
            Err(SendError::TooLong)
        );
        assert_eq!(
            pair.joiner.send(pair.joiner_side, &too_long),
            Err(SendError::TooLong)
        );
    }

    #[test]
    fn each_close_code_reaches_the_peer_when_the_joiner_closes() {
        for code in [
            CloseCode::Normal,
            CloseCode::ProtocolError,
            CloseCode::Version,
        ] {
            let mut pair = connected_pair();
            pair.joiner.close(pair.joiner_side, code);
            assert_eq!(
                next_event(&mut pair.host),
                closed(
                    pair.host_side,
                    CloseReason::Peer {
                        code: code.number()
                    }
                )
            );
        }
    }

    #[test]
    fn each_close_code_reaches_the_peer_when_the_host_closes() {
        for code in [
            CloseCode::Normal,
            CloseCode::ProtocolError,
            CloseCode::Version,
        ] {
            let mut pair = connected_pair();
            pair.host.close(pair.host_side, code);
            assert_eq!(
                next_event(&mut pair.joiner),
                closed(
                    pair.joiner_side,
                    CloseReason::Peer {
                        code: code.number()
                    }
                )
            );
        }
    }

    #[test]
    fn an_unknown_close_number_is_passed_on_as_it_came() {
        let mut pair = connected_pair();
        pair.host.close_with_number(pair.host_side, 77);
        assert_eq!(
            next_event(&mut pair.joiner),
            closed(pair.joiner_side, CloseReason::Peer { code: 77 })
        );
        let mut pair = connected_pair();
        pair.joiner.close_with_number(pair.joiner_side, u32::MAX);
        assert_eq!(
            next_event(&mut pair.host),
            closed(pair.host_side, CloseReason::Peer { code: u32::MAX })
        );
    }

    #[test]
    fn messages_sent_just_before_a_close_still_arrive() {
        let mut pair = connected_pair();
        let last_words: Vec<Vec<u8>> = (0..40).map(|i| envelope(5, &payload(i, 3_000))).collect();
        for bytes in &last_words {
            pair.joiner.send(pair.joiner_side, bytes).expect("sent");
        }
        pair.joiner
            .close(pair.joiner_side, CloseCode::ProtocolError);
        for expected in last_words {
            assert_eq!(
                next_event(&mut pair.host),
                message(pair.host_side, expected)
            );
        }
        assert_eq!(
            next_event(&mut pair.host),
            closed(pair.host_side, CloseReason::Peer { code: 1 })
        );

        let mut pair = connected_pair();
        let goodbye = envelope(6, &payload(9, MAX_PAYLOAD_LEN));
        pair.host.send(pair.host_side, &goodbye).expect("sent");
        pair.host.close(pair.host_side, CloseCode::Normal);
        assert_eq!(
            next_event(&mut pair.joiner),
            message(pair.joiner_side, goodbye)
        );
        assert_eq!(
            next_event(&mut pair.joiner),
            closed(pair.joiner_side, CloseReason::Peer { code: 0 })
        );
    }

    #[test]
    fn the_side_that_closes_reports_nothing_and_cannot_send() {
        let mut pair = connected_pair();
        pair.host
            .send(pair.host_side, &envelope(7, b"in flight"))
            .expect("sent");
        pair.joiner.close(pair.joiner_side, CloseCode::Normal);
        assert_eq!(
            pair.joiner.send(pair.joiner_side, &envelope(7, b"late")),
            Err(SendError::NotConnected)
        );
        pair.joiner
            .close(pair.joiner_side, CloseCode::ProtocolError);
        assert_eq!(
            next_event(&mut pair.host),
            closed(pair.host_side, CloseReason::Peer { code: 0 })
        );
        assert_quiet_for(&mut pair.joiner, Duration::from_millis(500));
    }

    #[test]
    fn no_event_follows_closed_and_sends_then_give_not_connected() {
        let mut pair = connected_pair();
        pair.joiner.close(pair.joiner_side, CloseCode::Version);
        assert_eq!(
            next_event(&mut pair.host),
            closed(pair.host_side, CloseReason::Peer { code: 2 })
        );
        assert_eq!(
            pair.host.send(pair.host_side, &envelope(8, b"after")),
            Err(SendError::NotConnected)
        );
        pair.host.close(pair.host_side, CloseCode::Normal);
        assert_quiet_for(&mut pair.host, Duration::from_millis(500));
    }

    #[test]
    fn connecting_to_a_host_that_is_not_there_ends_in_closed() {
        let (_silent, address) = silent_address();
        let mut joiner = loopback("");
        let connection = joiner
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        match next_event(&mut joiner) {
            TransportEvent::Closed {
                connection: closed_connection,
                ..
            } => assert_eq!(closed_connection, connection),
            other => panic!("expected Closed, got {other:?}"),
        }
        assert_quiet_for(&mut joiner, Duration::from_millis(300));
    }

    /// The first 32 bytes, counting up in the first byte, that the library
    /// does not read as a key.
    fn not_a_key() -> [u8; 32] {
        (0..=u8::MAX)
            .map(|first| {
                let mut bytes = [0; 32];
                bytes[0] = first;
                bytes
            })
            .find(|bytes| PublicKey::from_bytes(bytes).is_err())
            .expect("some 32 bytes are not a key")
    }

    /// Q72: an invite whose endpoint ID is not a valid key is refused when
    /// connecting, before anything is created: no connection, no event.
    #[test]
    fn an_endpoint_id_that_is_not_a_key_gives_invalid_key() {
        let mut joiner = loopback("");
        let invite = Invite {
            endpoint_id: not_a_key(),
            relay: None,
        };
        assert_eq!(joiner.connect(&invite), Err(ConnectError::InvalidKey));
        assert_quiet_for(&mut joiner, Duration::from_millis(50));
        let (_silent, address) = silent_address();
        assert_eq!(
            joiner.connect_to_address(&invite, address),
            Err(ConnectError::InvalidKey)
        );
        assert_quiet_for(&mut joiner, Duration::from_millis(50));
    }

    /// The refused invite used no connection ID: the next connection gets
    /// the ID it would have got without it.
    #[test]
    fn an_invalid_key_creates_no_connection() {
        let (_silent, address) = silent_address();
        let mut untouched = loopback("");
        let expected = untouched
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        let mut joiner = loopback("");
        let invite = Invite {
            endpoint_id: not_a_key(),
            relay: None,
        };
        assert_eq!(joiner.connect(&invite), Err(ConnectError::InvalidKey));
        let connection = joiner
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        assert_eq!(connection, expected);
    }

    /// The public-interface test of this rule names its bytes outright,
    /// because only this file may name the library; this keeps them honest.
    #[test]
    fn the_bytes_the_public_interface_test_uses_are_not_a_key() {
        let mut bytes = [0; 32];
        bytes[0] = 2;
        assert!(PublicKey::from_bytes(&bytes).is_err());
    }

    #[test]
    fn a_connection_closed_while_connecting_reports_nothing() {
        let (_silent, address) = silent_address();
        let mut joiner = loopback("");
        let connection = joiner
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        joiner.close(connection, CloseCode::Normal);
        assert_eq!(
            joiner.send(connection, &envelope(1, b"hello")),
            Err(SendError::NotConnected)
        );
        let idle_limit = Duration::from_millis(u64::from(TEST_IDLE_LIMIT_MS));
        assert_quiet_for(&mut joiner, idle_limit + Duration::from_secs(1));
    }

    #[test]
    fn dropping_the_joiner_closes_its_connection() {
        let mut pair = connected_pair();
        drop(pair.joiner);
        assert_eq!(
            next_event(&mut pair.host),
            closed(pair.host_side, CloseReason::Peer { code: 0 })
        );
    }

    #[test]
    fn dropping_the_host_closes_its_connections() {
        let mut pair = connected_pair();
        drop(pair.host);
        assert_eq!(
            next_event(&mut pair.joiner),
            closed(pair.joiner_side, CloseReason::Peer { code: 0 })
        );
    }

    #[test]
    fn a_peer_that_vanishes_is_closed_after_the_idle_limit() {
        let mut pair = connected_pair();
        let vanished_at = Instant::now();
        pair.joiner.vanish();
        assert_eq!(
            next_event(&mut pair.host),
            closed(pair.host_side, CloseReason::TimedOut)
        );
        let idle_limit = Duration::from_millis(u64::from(TEST_IDLE_LIMIT_MS));
        assert!(vanished_at.elapsed() >= idle_limit - Duration::from_millis(100));
    }

    #[test]
    fn a_wrong_first_four_bytes_is_passed_on_alone_and_a_close_still_works() {
        let mut pair = connected_pair();
        let mut garbage = b"XXXX\x01\x00\x01\x00\x05\x00\x00\x00".to_vec();
        garbage.extend_from_slice(&envelope(1, b"never framed"));
        pair.joiner.send(pair.joiner_side, &garbage).expect("sent");
        pair.joiner
            .send(pair.joiner_side, &envelope(1, b"after the garbage"))
            .expect("sent");
        assert_eq!(
            next_event(&mut pair.host),
            message(pair.host_side, garbage[..12].to_vec())
        );
        let closed_at = Instant::now();
        pair.host.close(pair.host_side, CloseCode::ProtocolError);
        assert_eq!(
            next_event(&mut pair.joiner),
            closed(pair.joiner_side, CloseReason::Peer { code: 1 })
        );
        assert!(closed_at.elapsed() < Duration::from_secs(3));
        assert_quiet_for(&mut pair.host, Duration::from_millis(300));
    }

    #[test]
    fn a_length_over_the_limit_is_passed_on_alone() {
        let mut pair = connected_pair();
        let over_limit = encode_header(Header {
            version: 1,
            message_type: 1,
            payload_len: 65_537,
        });
        let mut bytes = over_limit.to_vec();
        bytes.extend_from_slice(&payload(3, 2_000));
        pair.joiner.send(pair.joiner_side, &bytes).expect("sent");
        assert_eq!(
            next_event(&mut pair.host),
            message(pair.host_side, over_limit.to_vec())
        );
        pair.host.close(pair.host_side, CloseCode::ProtocolError);
        assert_eq!(
            next_event(&mut pair.joiner),
            closed(pair.joiner_side, CloseReason::Peer { code: 1 })
        );
    }

    #[test]
    fn the_invite_holds_the_relay_only_when_the_setting_is_not_empty() {
        let mut without_relay = loopback("");
        let invite = without_relay.start_hosting().expect("hosting starts");
        assert_eq!(invite.relay, None);
        assert!(PublicKey::from_bytes(&invite.endpoint_id).is_ok());

        let mut with_relay = loopback("http://127.0.0.1:9");
        let invite = with_relay.start_hosting().expect("hosting starts");
        assert_eq!(invite.relay.as_deref(), Some("http://127.0.0.1:9/"));
        assert!(PublicKey::from_bytes(&invite.endpoint_id).is_ok());
    }

    /// A joiner whose binds wait `bind_delay` first, or bind to `port`.
    fn slow_or_fixed_joiner(port: u16, bind_delay: Duration) -> NetworkTransport {
        NetworkTransport::joiner_on_loopback(
            NetworkConfig::default(),
            TEST_IDLE_LIMIT_MS,
            port,
            bind_delay,
        )
        .expect("the runtime starts")
    }

    /// Q298: `connect` waits for nothing. Its endpoint is bound on the
    /// runtime: the call returns long before a slow bind is done, and the
    /// connection comes up as an event afterwards, as before.
    #[test]
    fn connecting_returns_at_once_and_binds_on_the_runtime() {
        let mut host = loopback("");
        let invite = host.start_hosting().expect("hosting starts");
        let address = host.host_address().expect("the host is bound");
        let slow_bind = Duration::from_millis(1_500);
        let mut joiner = slow_or_fixed_joiner(0, slow_bind);
        let called_at = Instant::now();
        let connection = joiner
            .connect_to_address(&invite, address)
            .expect("connecting starts");
        assert!(called_at.elapsed() < Duration::from_millis(500));
        assert_eq!(joiner.poll(), None);
        assert_eq!(
            next_event(&mut joiner),
            TransportEvent::Connected {
                connection,
                path: PathKind::Direct
            }
        );
        assert!(called_at.elapsed() >= slow_bind);
    }

    /// Q298 and section 5.2: "a bind that fails ... is reported as the
    /// connection closed with the reason failed". The joiner is made to bind
    /// to a port that a socket of the test holds.
    #[test]
    fn a_joiner_bind_that_fails_arrives_as_closed_failed() {
        let (held, held_address) = silent_address();
        let mut joiner = slow_or_fixed_joiner(held_address.port(), Duration::ZERO);
        let (_silent, address) = silent_address();
        let called_at = Instant::now();
        let connection = joiner
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        assert!(called_at.elapsed() < Duration::from_millis(500));
        assert_eq!(
            next_event(&mut joiner),
            closed(connection, CloseReason::Failed)
        );
        assert_quiet_for(&mut joiner, Duration::from_millis(300));
        drop(held);
    }

    /// A connect cancelled while its endpoint fails to bind reports nothing.
    #[test]
    fn a_cancelled_connect_whose_bind_fails_reports_nothing() {
        let (held, held_address) = silent_address();
        let mut joiner = slow_or_fixed_joiner(held_address.port(), Duration::from_millis(200));
        let (_silent, address) = silent_address();
        let connection = joiner
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        joiner.close(connection, CloseCode::Normal);
        assert_quiet_for(&mut joiner, Duration::from_millis(800));
        drop(held);
    }

    /// Q298: dropping the transport while a joiner's endpoint is still being
    /// bound neither waits for the bind nor panics.
    #[test]
    fn dropping_the_transport_during_a_bind_returns_at_once() {
        let mut joiner = slow_or_fixed_joiner(0, Duration::from_secs(30));
        let (_silent, address) = silent_address();
        joiner
            .connect_to_address(&invite_to_nobody(), address)
            .expect("connecting starts");
        let dropped_at = Instant::now();
        drop(joiner);
        assert!(dropped_at.elapsed() < Duration::from_secs(2));
    }

    /// Section 13.2 (Q297): the `reason` and `code` of the lines about a
    /// connection that could not be made or closed.
    #[test]
    fn a_close_is_logged_as_a_reason_code_and_a_close_code() {
        assert_eq!(
            reason_fields(CloseReason::Peer { code: 1 }),
            ("peer", "1".to_string())
        );
        assert_eq!(
            reason_fields(CloseReason::TimedOut),
            ("timed_out", "-".to_string())
        );
        assert_eq!(
            reason_fields(CloseReason::Failed),
            ("failed", "-".to_string())
        );
    }

    #[test]
    fn hosting_twice_gives_the_same_invite() {
        let mut host = loopback("");
        let first = host.start_hosting().expect("hosting starts");
        assert_eq!(host.start_hosting(), Ok(first));
    }

    #[test]
    fn a_relay_address_the_library_refuses_gives_relay_refused() {
        for refused in ["not a relay address", "ftp://127.0.0.1/", "http://"] {
            let mut host = loopback(refused);
            assert_eq!(host.start_hosting(), Err(HostError::RelayRefused));
            let mut joiner = loopback("");
            let invite = Invite {
                relay: Some(refused.to_owned()),
                ..invite_to_nobody()
            };
            assert_eq!(joiner.connect(&invite), Err(ConnectError::RelayRefused));
            assert_quiet_for(&mut joiner, Duration::from_millis(50));
        }
    }
}
