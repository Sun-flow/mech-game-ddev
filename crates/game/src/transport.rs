//! The seam where the network transport is wired in (SPECS.md sections 5.2
//! and 5.4, step 2). Package 30 fills it: it owns the `net` transport here,
//! passes the session's requests to it and polls its events.
//!
//! Until then there is no transport. The commands that exist only with a
//! network session (hosting, joining, chat) are held back here, so nothing
//! of an online session is ever started; a match against the AI needs none
//! of this (section 4.3).

use session::{Command, CommandOwner, TransportInput, TransportRequest};

/// The place of the transport in the frame.
#[derive(Debug, Default)]
pub struct Online;

impl Online {
    /// Whether a command may go on to the session. Package 30 lets every
    /// command through; until the transport is wired in, a command of an
    /// online session is held back with a diagnostics line.
    pub fn lets_through(&self, command: &Command) -> bool {
        let online = command.owner() == CommandOwner::Online;
        if online {
            tracing::warn!("online play is not wired in yet: a command was dropped");
        }
        !online
    }

    /// Section 5.4, step 2: what arrived from the transport since the last
    /// update, in order. Package 30 polls the transport here.
    pub fn poll(&mut self) -> Vec<TransportInput> {
        Vec::new()
    }

    /// Section 5.4, step 2: passes the session's requests to the transport,
    /// in order. Package 30 does that here; until then a request is dropped
    /// with a diagnostics line, which says nothing of what it carried.
    pub fn carry_out(&mut self, requests: Vec<TransportRequest>) {
        for request in requests {
            let kind = match request {
                TransportRequest::StartHosting => "start hosting",
                TransportRequest::Connect { .. } => "connect",
                TransportRequest::Send { .. } => "send",
                TransportRequest::Close { .. } => "close",
            };
            tracing::warn!(
                kind,
                "online play is not wired in yet: a request was dropped"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use session::{Command, DraftEdit, TransportRequest};

    use super::Online;

    #[test]
    fn the_commands_of_a_match_against_the_ai_go_through() {
        let online = Online;
        for command in [
            Command::PlayAgainstAi {
                name: "Player 1".to_string(),
            },
            Command::SetReady(true),
            Command::StartMatch,
            Command::Draft(DraftEdit::Undo),
            Command::LockIn,
            Command::Continue,
            Command::SetPaused(true),
            Command::Surrender,
            Command::Leave,
        ] {
            assert!(online.lets_through(&command), "{command:?}");
        }
    }

    #[test]
    fn the_commands_of_an_online_session_wait_for_the_transport() {
        let online = Online;
        for command in [
            Command::Host {
                name: "Player 1".to_string(),
            },
            Command::Join {
                invite: String::new(),
                name: "Player 1".to_string(),
            },
            Command::CancelJoin,
            Command::DismissNotice,
            Command::SendChat("gg".to_string()),
        ] {
            assert!(!online.lets_through(&command), "{command:?}");
        }
    }

    #[test]
    fn nothing_arrives_and_requests_go_nowhere() {
        let mut online = Online;
        online.carry_out(vec![TransportRequest::StartHosting]);
        assert_eq!(online.poll(), Vec::new());
    }
}
