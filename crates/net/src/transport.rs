//! The `Transport` interface (SPECS.md section 5.2).
//!
//! This file is the interface: it has no behaviour, and neither transport's
//! package edits it.

use protocol::{CloseCode, Invite, PathKind};

/// One connection of a transport: to the host, for a joiner; to one client,
/// for the host. A transport never gives the same ID to two connections.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ConnectionId(pub u64);

/// Why a connection closed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CloseReason {
    /// The peer closed it and gave this close code (R7.3: 0 normal, 1
    /// protocol error, 2 version; a number this version does not know is
    /// passed on as it came).
    Peer {
        /// The peer's close code.
        code: u32,
    },
    /// The transport gave up after its idle limit (section 7.6).
    TimedOut,
    /// The transport lost or could not make the connection for any other
    /// reason.
    Failed,
}

/// What a transport reports when polled (section 5.2).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum TransportEvent {
    /// A connection is up: for the host, a client connected; for a joiner,
    /// its own [`Transport::connect`] succeeded.
    Connected {
        /// The connection.
        connection: ConnectionId,
        /// Direct or relayed, for the log.
        path: PathKind,
    },
    /// A whole message arrived. Messages of one connection arrive in the
    /// order they were sent.
    Message {
        /// The connection it arrived on.
        connection: ConnectionId,
        /// The message: at most 65,548 bytes.
        bytes: Vec<u8>,
    },
    /// A connection closed, or could not be made. No event follows it for
    /// that connection. A connection this side closed with
    /// [`Transport::close`] reports nothing.
    Closed {
        /// The connection.
        connection: ConnectionId,
        /// The peer's close code if it gave one, or the transport's reason.
        reason: CloseReason,
    },
    /// The path of a connection changed, for the log.
    PathChanged {
        /// The connection.
        connection: ConnectionId,
        /// Direct or relayed.
        path: PathKind,
    },
}

/// Why hosting could not start (section 7.3: "Could not start a session").
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HostError {
    /// The transport could not open a session.
    Unavailable,
    /// The relay address of the settings is one the network library refuses.
    RelayRefused,
}

/// Why a connection attempt could not begin.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ConnectError {
    /// The invite's relay address is one the network library refuses; the
    /// player sees the message of an invalid code (R7.5).
    RelayRefused,
    /// The invite's endpoint ID is not a valid key, so no host can have it;
    /// the player sees the message of an invalid code (R7.5, Q72).
    InvalidKey,
    /// The transport could not open a session.
    Unavailable,
}

/// Why a message was not sent.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SendError {
    /// The connection is closed or was never open.
    NotConnected,
    /// The message is longer than 65,548 bytes.
    TooLong,
}

/// Section 5.2: reliable, ordered delivery of whole messages (byte strings up
/// to 65,548 bytes) between this client and each peer it is connected to.
///
/// It gives no other guarantee: no timing, and no ordering between different
/// connections. No method waits for the network. Dropping a transport closes
/// its connections and ends its session.
pub trait Transport {
    /// Starts hosting and returns the invite's contents (R7.5). Clients that
    /// connect are reported as [`TransportEvent::Connected`].
    fn start_hosting(&mut self) -> Result<Invite, HostError>;

    /// Starts connecting to an invite and returns the connection's ID. The
    /// outcome arrives as an event for that ID: `Connected`, or `Closed` if
    /// the host cannot be reached.
    fn connect(&mut self, invite: &Invite) -> Result<ConnectionId, ConnectError>;

    /// Sends one whole message on a connection.
    fn send(&mut self, connection: ConnectionId, message: &[u8]) -> Result<(), SendError>;

    /// Closes a connection with a close code (R7.3). Messages sent before the
    /// close are still delivered. Closing a connection that is not open does
    /// nothing.
    fn close(&mut self, connection: ConnectionId, code: CloseCode);

    /// The next event, or `None` when nothing is waiting.
    fn poll(&mut self) -> Option<TransportEvent>;
}
