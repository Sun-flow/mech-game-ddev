//! What the network side hands to an update's output: transport requests
//! and game events (SPECS.md sections 5.4 and 13.2).

use net::ConnectionId;
use protocol::message::encode_message;
use protocol::{CloseCode, EventContext, EventKind, GameEvent, Message};

use crate::online::state::{Stage, Step, snapshot};
use crate::output::TransportRequest;
use crate::session::Session;

/// Asks the transport to send one message on a connection.
pub(in crate::online) fn send(session: &mut Session, connection: ConnectionId, message: &Message) {
    send_bytes(session, connection, encode_message(message));
}

/// Asks the transport to send a message that is already encoded.
pub(in crate::online) fn send_bytes(
    session: &mut Session,
    connection: ConnectionId,
    bytes: Vec<u8>,
) {
    session
        .pending
        .transport
        .push(TransportRequest::Send { connection, bytes });
}

/// Asks the transport to close a connection with a close code (R7.3).
pub(in crate::online) fn close(session: &mut Session, connection: ConnectionId, code: CloseCode) {
    session
        .pending
        .transport
        .push(TransportRequest::Close { connection, code });
}

/// Section 13.2: the context of an event written now: inside a match, the
/// match; inside a round, also the round and the attempt.
pub(in crate::online) fn context(session: &Session) -> EventContext {
    let Stage::Match(snap) = snapshot(session) else {
        return EventContext::default();
    };
    let (round, attempt) = match snap.step {
        Step::Build { round, .. } => (Some(round), Some(0)),
        Step::Battle { round, attempt, .. } | Step::Result { round, attempt, .. } => {
            (Some(round), Some(attempt))
        }
        Step::Ban { .. } | Step::Over => (None, None),
    };
    EventContext {
        match_id: Some(snap.match_id),
        round,
        attempt,
        tick: None,
    }
}

/// Writes a game event with the context of the present state.
pub(in crate::online) fn log(session: &mut Session, kind: EventKind) {
    let context = context(session);
    log_at(session, context, kind);
}

/// Writes a game event with a context of its own.
pub(in crate::online) fn log_at(session: &mut Session, context: EventContext, kind: EventKind) {
    session
        .pending
        .game_events
        .push(GameEvent { context, kind });
}
