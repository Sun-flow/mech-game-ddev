//! What the two transports do in the same way (SPECS.md section 5.2), so
//! that each rule of the interface is written once.

use protocol::envelope::MAX_MESSAGE_LEN;

use crate::transport::{ConnectionId, SendError, TransportEvent};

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
