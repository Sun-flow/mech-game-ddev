//! What the two transports do in the same way (SPECS.md section 5.2), so
//! that each rule of the interface is written once.

use protocol::envelope::MAX_MESSAGE_LEN;

use crate::transport::{CloseReason, ConnectionId, SendError, TransportEvent};

/// Section 5.2: a whole message is at most 65,548 bytes. Each transport's
/// `send` asks this first, so a longer message is refused before anything
/// is sent.
pub(crate) fn check_length(message: &[u8]) -> Result<(), SendError> {
    if message.len() > MAX_MESSAGE_LEN {
        return Err(SendError::TooLong);
    }
    Ok(())
}

/// The connection an event is about: each transport drops the events of a
/// connection its caller has closed.
pub(crate) fn event_connection(event: &TransportEvent) -> ConnectionId {
    match event {
        TransportEvent::Connected { connection, .. }
        | TransportEvent::Message { connection, .. }
        | TransportEvent::Closed { connection, .. }
        | TransportEvent::PathChanged { connection, .. } => *connection,
    }
}

/// The `reason` and `code` of a diagnostics line about a closed connection
/// (section 13.2, Q297): `peer` with the peer's close code, or `timed_out`
/// or `failed` with `-`. The network transport writes its line with them,
/// and so does `game` for the connection under the session's ID.
pub fn close_reason_fields(reason: CloseReason) -> (&'static str, String) {
    match reason {
        CloseReason::Peer { code } => ("peer", code.to_string()),
        CloseReason::TimedOut => ("timed_out", "-".to_string()),
        CloseReason::Failed => ("failed", "-".to_string()),
    }
}
