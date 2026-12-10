//! The in-memory transport, with the delay model of the tests (SPECS.md
//! section 7.8).
//!
//! Owned by package 9, which fills in every body in this file and chooses
//! the private fields of its types.
//!
//! Every transport made from one [`MemoryNetwork`] lives in one process and
//! reaches the others through it. Time is a fake clock that the test moves,
//! and delays come from a seeded generator, so a run is the same every time
//! (CQ5).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 9 fills them"
)]

use protocol::{CloseCode, Invite};

use crate::transport::{
    ConnectError, ConnectionId, HostError, SendError, Transport, TransportEvent,
};

/// The delay of each message, one way (section 7.8). Order is kept: a
/// delayed message delays those behind it on its connection. All zero means
/// no delay.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct DelayModel {
    /// The shortest delay of a message, in milliseconds.
    pub min_ms: u32,
    /// The longest delay of a message; each delay is drawn evenly from
    /// `min_ms` to `max_ms`. Equal to `min_ms` for a fixed delay.
    pub max_ms: u32,
    /// How many messages in a hundred are delayed further: a lost and resent
    /// packet.
    pub extra_percent: u32,
    /// The shortest further delay.
    pub extra_min_ms: u32,
    /// The longest further delay.
    pub extra_max_ms: u32,
}

/// The network that in-memory transports share: its fake clock, its delay
/// model and its seeded generator. A handle: clones share the one network.
#[derive(Clone, Debug)]
pub struct MemoryNetwork {
    _private: (),
}

impl MemoryNetwork {
    /// A network at time 0 with no delay, whose delays will be drawn from a
    /// generator seeded with `seed`.
    pub fn new(seed: u64) -> MemoryNetwork {
        todo!()
    }

    /// Sets the delay of every message sent from now on.
    pub fn set_delay(&self, delay: DelayModel) {
        todo!()
    }

    /// Moves the fake clock to `now_ms`, the time since the test started, in
    /// milliseconds. Messages whose delay has passed become events of their
    /// receiver. The clock never goes back.
    pub fn advance_to(&self, now_ms: u64) {
        todo!()
    }

    /// A new transport on this network: one client.
    pub fn transport(&self) -> MemoryTransport {
        todo!()
    }
}

/// One client's transport on a [`MemoryNetwork`].
#[derive(Debug)]
pub struct MemoryTransport {
    _private: (),
}

impl MemoryTransport {
    /// The bytes this transport has sent so far, whole messages counted in
    /// full: the counter of budget 8 (section 9.3).
    pub fn bytes_sent(&self) -> u64 {
        todo!()
    }
}

impl Transport for MemoryTransport {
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
