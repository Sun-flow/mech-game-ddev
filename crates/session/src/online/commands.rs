//! The commands of hosting, joining and chat, and the first look at a
//! command of the match (SPECS.md sections 7.3, 7.9 and R7.21).
//!
//! Owned by package 23, which fills in every body in this file.

use protocol::envelope::FROM_HOST;
use protocol::event::{EventKind, JoinFailure};
use protocol::invite::parse_invite;
use protocol::message::{self as wire, GoneReason, RefuseReason};
use protocol::{CloseCode, Message};
use sim::Slot;

use super::state::{
    JoinFailed, Joining, Link, Online, Stage, Step, clean_chat, snapshot, within_chat_rate,
};
use super::traffic::{client, flush, post};
use crate::command::{Command, Refusal};
use crate::constants::{FLOW_CONSTANTS, clean_name};
use crate::match_flow::{self, At};
use crate::output::TransportRequest;
use crate::session::Session;

/// Carries out one command whose owner is the network side
/// ([`crate::CommandOwner::Online`]): Host, Join, Cancel, dismissing the
/// main menu's notice, sending a chat message, and muting. Called by [`Session::command`].
pub(crate) fn command(session: &mut Session, command: Command) -> Result<(), Refusal> {
    let mut online = std::mem::take(&mut session.online);
    let answer = match command {
        Command::Host { name } => host(&mut online, session, name),
        Command::Join { invite, name } => join(&mut online, session, &invite, &name),
        Command::CancelJoin => {
            cancel_join(&mut online, session);
            Ok(())
        }
        Command::DismissNotice => {
            online.notice = None;
            Ok(())
        }
        Command::SendChat(text) => send_chat(&mut online, session, &text),
        Command::SetMuted { slot, muted } => set_muted(&mut online, slot, muted),
        _ => Err(Refusal::NotNow),
    };
    session.online = online;
    answer
}

/// Whether a session can be hosted or joined now: from the main menu, with
/// no network session and none being made.
fn at_the_main_menu(online: &Online, session: &Session) -> bool {
    online.is_off() && match_flow::at(session) == At::Menu
}

/// Section 7.3, "Host match": asks the transport to start a session. The
/// lobby opens when it answers.
fn host(online: &mut Online, session: &mut Session, name: String) -> Result<(), Refusal> {
    if !at_the_main_menu(online, session) {
        return Err(Refusal::NotNow);
    }
    online.link = Link::StartingHost { name };
    online.hosting_failed = false;
    online.join_failure = None;
    online.notice = None;
    session
        .pending
        .transport
        .push(TransportRequest::StartHosting);
    Ok(())
}

/// Section 7.3, "Connect": reads the text as an invite and asks the
/// transport to connect to it. "The text is not a valid invite" is the
/// first failure of the table, and leaves the player on the Join panel.
fn join(
    online: &mut Online,
    session: &mut Session,
    invite: &str,
    name: &str,
) -> Result<(), Refusal> {
    if !at_the_main_menu(online, session) {
        return Err(Refusal::NotNow);
    }
    online.hosting_failed = false;
    online.join_failure = None;
    online.notice = None;
    post::log(session, EventKind::JoinAttempt);
    let Ok(invite) = parse_invite(invite) else {
        online.join_failure = Some(JoinFailed {
            failure: JoinFailure::InvalidInvite,
            host_version: None,
        });
        post::log(
            session,
            EventKind::JoinFailed {
                reason: JoinFailure::InvalidInvite,
            },
        );
        return Ok(());
    };
    online.link = Link::Joining(Joining {
        name: clean_name(name),
        started_ms: session.now_ms,
        connection: None,
        early: None,
    });
    session
        .pending
        .transport
        .push(TransportRequest::Connect { invite });
    Ok(())
}

/// Section 10.2, Join panel, Cancel: "cancels a connection attempt", and
/// clears the panel's failure.
fn cancel_join(online: &mut Online, session: &mut Session) {
    online.join_failure = None;
    let Link::Joining(joining) = &online.link else {
        return;
    };
    match joining.connection {
        Some(connection) => post::close(session, connection, CloseCode::Normal),
        // The transport has not named the connection yet: it is closed
        // when it does.
        None => online.cancelled_connects = online.cancelled_connects.saturating_add(1),
    }
    online.go_offline();
}

/// R7.15: sends a chat message: trimmed, without control characters, cut to
/// the limit, a shortcut typed alone as its text; "an empty message is not
/// sent".
///
/// A reading of R7.15: the host drops a sender's messages beyond 5 in any
/// 10 s, so the sending client refuses such a message itself: the player is
/// never shown a line that nobody else gets.
fn send_chat(online: &mut Online, session: &mut Session, text: &str) -> Result<(), Refusal> {
    let Some(local) = online.local_slot() else {
        return Err(Refusal::NotNow);
    };
    // "No chat" without a connection: the host of a session always has one.
    if matches!(&online.link, Link::Client(client) if client.connection.is_none()) {
        return Err(Refusal::NotNow);
    }
    let text = clean_chat(text);
    if text.is_empty() {
        return Ok(());
    }
    let now_ms = session.now_ms;
    if !within_chat_rate(&mut online.chat.sent_ms, now_ms) {
        return Err(Refusal::NotNow);
    }
    // The local player's own line is never muted.
    online.chat.show(local, &text, now_ms);
    session.outgoing.push(Message::Chat(wire::Chat {
        from: local.0,
        text,
    }));
    flush(online, session);
    Ok(())
}

/// R7.15: "each player can mute any other player", on this client only.
fn set_muted(online: &mut Online, slot: Slot, muted: bool) -> Result<(), Refusal> {
    let Some(local) = online.local_slot() else {
        return Err(Refusal::NotNow);
    };
    if slot == local {
        return Err(Refusal::NotNow);
    }
    let Some(flag) = online.chat.muted.get_mut(usize::from(slot.0)) else {
        return Err(Refusal::NotNow);
    };
    *flag = muted;
    Ok(())
}

/// The first look at a command of the match. `Some` when the network side
/// handles it in place of the match flow, with its answer: leaving an
/// online session, which the other clients must be told (section 7.3,
/// R7.21), and "Play against the AI" while a session with the network
/// exists or is being made. `None` leaves the command to the match flow,
/// which is every command when there is no network session.
///
/// A joiner's colour, ready and surrender need no handling here: the match
/// flow writes them as messages for the host and applies them when the
/// host's answer comes back (sections 7.3 and R7.21).
pub(crate) fn intercept(session: &mut Session, command: &Command) -> Option<Result<(), Refusal>> {
    if session.online.is_off() {
        return None;
    }
    match command {
        Command::PlayAgainstAi { .. } => Some(Err(Refusal::NotNow)),
        Command::Leave => {
            let mut online = std::mem::take(&mut session.online);
            let answer = leave(&mut online, session);
            session.online = online;
            answer
        }
        _ => None,
    }
}

/// `Leave` in an online session (sections 7.3 and R7.21). `None` where the
/// match flow has no lobby or match to leave and answers itself.
fn leave(online: &mut Online, session: &mut Session) -> Option<Result<(), Refusal>> {
    match &mut online.link {
        Link::Off | Link::StartingHost { .. } | Link::Joining(_) => None,
        Link::Host(_) => {
            host_leaves(online, session);
            Some(Ok(()))
        }
        Link::Client(client) => {
            // The wait for the surrender is already running.
            if client.leaving_at_ms.is_some() {
                return Some(Err(Refusal::NotNow));
            }
            let connected = client.connection.is_some();
            if connected && costs_a_surrender(session) {
                // "'Leave match' ... is otherwise a surrender followed by
                // leaving: the client sends Surrender, waits for it to come
                // back (at most 2 s), then sends Leave and closes."
                flush(online, session);
                if match_flow::command(session, Command::Surrender).is_ok() {
                    flush(online, session);
                    if let Link::Client(client) = &mut online.link {
                        let wait_ms = u64::from(FLOW_CONSTANTS.leave_surrender_wait_ms);
                        client.leaving_at_ms = Some(session.now_ms.saturating_add(wait_ms));
                    }
                    return Some(Ok(()));
                }
            }
            flush(online, session);
            client::finish_leaving(online, session);
            Some(Ok(()))
        }
    }
}

/// R7.21: whether "Leave match" is "a surrender followed by leaving" now:
/// in a match that is not over, unless the local player is out already, the
/// Result screen is up ("where there is no surrender, it sends Leave
/// only"), or every other player is gone ("the match is settled").
fn costs_a_surrender(session: &Session) -> bool {
    let Stage::Match(snap) = snapshot(session) else {
        return false;
    };
    let in_a_phase_with_surrender = !matches!(snap.step, Step::Result { .. } | Step::Over);
    in_a_phase_with_surrender && snap.is_in(snap.local) && !match_flow::others_are_gone(session)
}

/// Section 7.3: "A host that leaves, in the lobby or in a match, first
/// sends Gone naming its own slot with reason 1 to every client, then
/// closes. In a match, see R7.21": its surrender goes out first. A
/// connection that has not been answered yet is told "the host closed the
/// lobby" (R7.6, `Refuse` 4).
fn host_leaves(online: &mut Online, session: &mut Session) {
    flush(online, session);
    // Leaving is never refused in a lobby or a match.
    let _left = match_flow::command(session, Command::Leave);
    flush(online, session);
    let Link::Host(host) = &online.link else {
        return;
    };
    let gone = Message::Gone(wire::Gone {
        from: FROM_HOST,
        slot: 0,
        reason: GoneReason::Left,
    });
    let refuse = Message::Refuse(wire::Refuse {
        from: FROM_HOST,
        reason: RefuseReason::LobbyClosed,
        host_version: session.config.game_version.clone(),
    });
    for peer in &host.peers {
        let farewell = if peer.slot.is_some() { &gone } else { &refuse };
        post::send(session, peer.connection, farewell);
        post::close(session, peer.connection, CloseCode::Normal);
    }
    online.go_offline();
}
