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

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 10 fills them"
)]

use protocol::{CloseCode, Invite};

use crate::transport::{
    ConnectError, ConnectionId, HostError, SendError, Transport, TransportEvent,
};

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
    _private: (),
}

impl NetworkTransport {
    /// Starts the runtime and its threads. Nothing is sent or listened for
    /// until a session is hosted or joined (R7.17).
    pub fn new(config: NetworkConfig) -> std::io::Result<NetworkTransport> {
        todo!()
    }
}

impl Transport for NetworkTransport {
    fn start_hosting(&mut self) -> Result<Invite, HostError> {
        todo!()
    }

    fn connect(&mut self, invite: &Invite) -> Result<ConnectionId, ConnectError> {
        todo!()
    }

    fn send(&mut self, connection: ConnectionId, message: &[u8]) -> Result<(), SendError> {
        todo!()
    }

    fn close(&mut self, connection: ConnectionId, code: CloseCode) {
        todo!()
    }

    fn poll(&mut self) -> Option<TransportEvent> {
        todo!()
    }
}
