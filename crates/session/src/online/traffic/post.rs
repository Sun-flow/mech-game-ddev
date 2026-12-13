//! What the network side hands to an update's output: transport requests
//! and game events (SPECS.md sections 5.4 and 13.2).

use net::ConnectionId;
use protocol::message::encode_message;
use protocol::{CloseCode, EventContext, EventKind, GameEvent, Message};

use crate::match_flow;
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

/// Writes a game event with the context of the present state (section
/// 13.2), which is the match flow's to say: inside a match, the match;
/// inside a round, also the round and the attempt.
pub(in crate::online) fn log(session: &mut Session, kind: EventKind) {
    let context = match_flow::context(session);
    log_at(session, context, kind);
}

/// Writes a game event with a context of its own.
pub(in crate::online) fn log_at(session: &mut Session, context: EventContext, kind: EventKind) {
    session
        .pending
        .game_events
        .push(GameEvent { context, kind });
}
