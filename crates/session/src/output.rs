//! What an update takes from the transport and what it returns (SPECS.md
//! sections 5.2 and 5.4).
//!
//! Plain data: this file has no behaviour.

use net::{ConnectError, ConnectionId, HostError, TransportEvent};
use protocol::{CloseCode, GameEvent, Invite, MatchFile};
use sim::BattleEvent;

use crate::report::ReportRequest;

/// Section 5.4, step 2: one thing the session asks of the transport. The
/// session never calls the transport itself: `game` passes each request to
/// `net`, in order, and a test does the same with the in-memory transport.
/// These are the operations of section 5.2 other than polling.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TransportRequest {
    /// Start hosting. The answer comes back as
    /// [`TransportInput::HostingStarted`].
    StartHosting,
    /// Connect to an invite. The answer comes back as
    /// [`TransportInput::ConnectStarted`].
    Connect {
        /// The invite's contents (R7.5).
        invite: Invite,
    },
    /// Send one whole message on a connection.
    Send {
        /// The connection.
        connection: ConnectionId,
        /// The message as it travels: header and payload (R7.2).
        bytes: Vec<u8>,
    },
    /// Close a connection with a close code (R7.3).
    Close {
        /// The connection.
        connection: ConnectionId,
        /// The close code.
        code: CloseCode,
    },
}

/// Section 5.4, step 2: one thing `game` passes in with an update: an event
/// it polled from the transport, or the answer of an operation that answers
/// at once (section 5.2). Answers arrive in the order of their requests.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TransportInput {
    /// The answer to [`TransportRequest::StartHosting`]: the invite's
    /// contents, or why hosting could not start (section 7.3: "Could not
    /// start a session").
    HostingStarted(Result<Invite, HostError>),
    /// The answer to [`TransportRequest::Connect`]: the connection the
    /// attempt got, or why it could not begin. Its outcome then arrives as
    /// an event for that connection.
    ConnectStarted(Result<ConnectionId, ConnectError>),
    /// An event polled from the transport: connected, message received,
    /// closed, path changed.
    Event(TransportEvent),
}

/// Something that happened and is shown or heard, but is not part of the
/// view because it does not last: the interface, the renderer and, later,
/// sound read these. None feeds back into the session.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PresentationEvent {
    /// R6.6: a presentation event of a battle tick, passed on unchanged and
    /// in the order the tick returned it (section 15.6, "Events of the
    /// tick").
    Battle(BattleEvent),
    /// A match started: `Start` was handled. The camera is placed for the
    /// local player's seat at this moment and not again between rounds
    /// (section 10.12, "Start").
    MatchStarted,
}

/// Section 5.4, step 2: what an update returns. Everything a command caused
/// since the previous update is in the next one's output too, so there is
/// one place to collect from.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Output {
    /// Transport requests, in order: `game` passes them to `net`.
    pub transport: Vec<TransportRequest>,
    /// Game events (section 13.2), in order: handed to `gamelog`, which adds
    /// the time and the instance.
    pub game_events: Vec<GameEvent>,
    /// The match file's contents (section 13.3), each time the whole file is
    /// to be written again: after every Result screen and at Game over.
    /// Handed to `gamelog`.
    pub match_files: Vec<MatchFile>,
    /// R22.4: for each entry of `match_files`, in the same order, the slots
    /// whose person's name stays in a copy of that file that is shared: the
    /// people whose games last said that they share (R22.12), the local
    /// player among them, as the match holds them at the moment it writes
    /// the file. Empty for a match with nobody to name, as a replay.
    pub shared_names: Vec<Vec<u8>>,
    /// A request for a mismatch report when one is due (section 13.4):
    /// handed to the worker thread, which calls [`crate::report::rerun`].
    pub report_requests: Vec<ReportRequest>,
    /// Presentation events, in order.
    pub presentation: Vec<PresentationEvent>,
    /// How many battle ticks this update ran: at most 8 (section 5.4, step
    /// 3). `game` times the update around it for the debug overlay (section
    /// 13.7), because the session reads no clock.
    pub ticks_run: u32,
}
