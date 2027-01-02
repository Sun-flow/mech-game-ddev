//! The host's side of the star (SPECS.md sections 7.1, 7.3 and 7.6, rules
//! R7.4, R7.6, R7.19 to R7.21): answering `Hello`, checking and relaying
//! what clients say, and telling everyone who is gone.

use net::{CloseReason, ConnectionId};
use protocol::envelope::FROM_HOST;
use protocol::event::{ConnectionLostReason, EventKind};
use protocol::match_file::OutReason;
use protocol::message::{self as wire, GoneReason, RefuseReason, decode_message};
use protocol::{CloseCode, DecodeError, Message, PathKind};
use sim::Slot;

use super::judge::{Verdict, judge};
use super::post;
use crate::match_flow::{self, At, snapshot};
use crate::online::state::{Line, Link, Online, Peer, within_chat_rate};
use crate::session::Session;

/// Why the host lost a connection (section 7.6).
#[derive(Clone, Copy, Debug)]
pub(super) enum Loss {
    /// The transport reported it closed: the peer closed it, or the
    /// transport lost it.
    Closed,
    /// The transport reported it closed after its idle limit (section 7.6).
    TimedOut,
    /// The player said `Leave`.
    Left,
    /// R7.20: a protocol error, with the close code and the check that
    /// failed.
    Offence {
        /// 1, or 2 for another protocol version (R7.3).
        code: CloseCode,
        /// The fixed phrase for the log.
        detail: &'static str,
    },
    /// R7.14: the waiting allowance ran out.
    Overdue,
    /// Section 7.6: nothing arrived for 30 s outside a match.
    Silent,
    /// R7.6: the connection never got a seat: `Hello` was answered with
    /// `Refuse`, or did not come within 10 s.
    TurnedAway,
}

impl Loss {
    /// The `reason` of the `connection_lost` event.
    fn event_reason(self) -> ConnectionLostReason {
        match self {
            // "silent" is "the 30 s limit outside a match" (section 13.2).
            Loss::Silent => ConnectionLostReason::Silent,
            Loss::Closed | Loss::TurnedAway => ConnectionLostReason::Closed,
            // Q297: "the transport gave up after its idle limit".
            Loss::TimedOut => ConnectionLostReason::TimedOut,
            Loss::Left => ConnectionLostReason::Left,
            Loss::Offence {
                code: CloseCode::Version,
                ..
            } => ConnectionLostReason::Version,
            Loss::Offence { .. } => ConnectionLostReason::ProtocolError,
            Loss::Overdue => ConnectionLostReason::Overdue,
        }
    }

    /// Section 7.6: the reason `Gone` gives the other clients: "reason 1
    /// after a Leave, otherwise 2", 3 for an overdue player (R7.14) and 4
    /// for a protocol error (R7.20).
    fn gone_reason(self) -> GoneReason {
        match self {
            Loss::Closed | Loss::TimedOut | Loss::Silent | Loss::TurnedAway => {
                GoneReason::ConnectionLost
            }
            Loss::Left => GoneReason::Left,
            Loss::Offence { .. } => GoneReason::ProtocolError,
            Loss::Overdue => GoneReason::Overdue,
        }
    }

    /// The reason the match file and the `forfeit` event record.
    fn out_reason(self) -> OutReason {
        super::out_reason(self.gone_reason())
    }

    /// The code the host closes the connection with, unless the transport
    /// already reported it closed.
    fn close_code(self) -> Option<CloseCode> {
        match self {
            Loss::Closed | Loss::TimedOut => None,
            Loss::Offence { code, .. } => Some(code),
            Loss::Left | Loss::Overdue | Loss::Silent | Loss::TurnedAway => Some(CloseCode::Normal),
        }
    }

    /// Whether `Gone` goes to the player it names too: "sent to everyone,
    /// the overdue player included" (R7.14), and "Gone (reason 4) to
    /// everyone" (R7.20).
    fn tells_the_player(self) -> bool {
        matches!(self, Loss::Offence { .. } | Loss::Overdue)
    }
}

/// A client connected: it has 10 s to say `Hello` (R7.6).
pub(super) fn connected(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    path: PathKind,
) {
    let now_ms = session.now_ms;
    let Link::Host(host) = &mut online.link else {
        return;
    };
    host.peers.push(Peer {
        connection,
        slot: None,
        opened_ms: now_ms,
        line: Line::open(path, now_ms),
        chat_ms: Vec::new(),
    });
    post::log(session, EventKind::ConnectionOpened { player: None, path });
}

/// The host lost the connection `connection`, or gives it up: it is logged
/// and closed, and if a player sat behind it, that player is gone (section
/// 7.6): "In a match the host tells the others with Gone ...; in the lobby
/// the new Lobby message says it and no Gone is sent."
pub(super) fn lose(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    loss: Loss,
) {
    let Link::Host(host) = &mut online.link else {
        return;
    };
    let Some(index) = host
        .peers
        .iter()
        .position(|peer| peer.connection == connection)
    else {
        return;
    };
    let peer = host.peers.remove(index);
    if let Loss::Offence { detail, .. } = loss {
        post::log(
            session,
            EventKind::ProtocolError {
                player: peer.slot,
                detail,
            },
        );
    }
    post::log(
        session,
        EventKind::ConnectionLost {
            player: peer.slot,
            reason: loss.event_reason(),
        },
    );
    let in_match = matches!(match_flow::at(session), At::Match { .. });
    if let Some(slot) = peer.slot
        && in_match
    {
        let gone = Message::Gone(wire::Gone {
            from: FROM_HOST,
            slot: slot.0,
            reason: loss.gone_reason(),
        });
        if loss.tells_the_player() {
            post::send(session, connection, &gone);
        }
        for (_, other) in host.seated() {
            post::send(session, other.connection, &gone);
        }
    }
    if let Some(code) = loss.close_code() {
        post::close(session, connection, code);
    }
    let Some(slot) = peer.slot else {
        return;
    };
    // "A mute lasts as long as the session with that player."
    online.chat.unmute(slot);
    if let Some(watch) = &mut online.watch {
        watch.gone_banner = Some(slot);
        watch.stop_observing(slot);
    }
    match_flow::player_gone(session, slot, loss.out_reason());
}

/// The transport reported a connection closed, for `reason`.
pub(super) fn closed(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    reason: CloseReason,
) {
    let loss = match reason {
        CloseReason::TimedOut => Loss::TimedOut,
        CloseReason::Peer { .. } | CloseReason::Failed => Loss::Closed,
    };
    lose(online, session, connection, loss);
}

/// A protocol error on `connection` (R7.3, R7.4, R7.19).
fn offence(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    code: CloseCode,
    detail: &'static str,
) {
    lose(online, session, connection, Loss::Offence { code, detail });
}

/// Sends `message` to every client with a seat, except the one behind
/// `except`.
fn send_to_seated(
    online: &Online,
    session: &mut Session,
    message: &Message,
    except: Option<ConnectionId>,
) {
    let Link::Host(host) = &online.link else {
        return;
    };
    let bytes = wire::encode_message(message);
    for (_, peer) in host.seated() {
        if Some(peer.connection) != except {
            post::send_bytes(session, peer.connection, bytes.clone());
        }
    }
}

/// R7.1: a message the host's own client says goes to every client.
pub(super) fn say(online: &Online, session: &mut Session, message: &Message) {
    send_to_seated(online, session, message, None);
}

/// Something arrived on `connection`. Bytes from the network are never
/// trusted (R5.5): what fails R7.3, R7.4 or R7.19 closes the connection.
pub(super) fn message(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    bytes: &[u8],
) {
    let now_ms = session.now_ms;
    let Link::Host(host) = &mut online.link else {
        return;
    };
    let Some(peer) = host.peer_mut(connection) else {
        return;
    };
    peer.line.heard_ms = now_ms;
    let decoded = decode_message(bytes);
    let Some(slot) = peer.slot else {
        first_message(online, session, connection, decoded);
        return;
    };
    let message = match decoded {
        Ok(message) => message,
        Err(error) => {
            offence(
                online,
                session,
                connection,
                error.close_code(),
                error.detail(),
            );
            return;
        }
    };
    // R7.4: "from on every message from a client is that client's slot".
    if message.sender() != slot.0 {
        let detail = match message {
            Message::Hello(_) => "Hello a second time",
            _ => "from is not the sender's slot",
        };
        offence(
            online,
            session,
            connection,
            CloseCode::ProtocolError,
            detail,
        );
        return;
    }
    match &message {
        Message::Hello(_) => offence(
            online,
            session,
            connection,
            CloseCode::ProtocolError,
            "Hello a second time",
        ),
        Message::Welcome(_)
        | Message::Refuse(_)
        | Message::Lobby(_)
        | Message::Start(_)
        | Message::Phase(_)
        | Message::Gone(_) => offence(
            online,
            session,
            connection,
            CloseCode::ProtocolError,
            "a host-only type from a client",
        ),
        Message::Ping(ping) => post::pong(session, connection, FROM_HOST, ping.n),
        Message::Pong(pong) => peer.line.answered(pong.n, now_ms),
        Message::Leave(_) => lose(online, session, connection, Loss::Left),
        Message::Chat(chat) => {
            // "The host drops a sender's messages beyond 5 in any 10 s."
            if within_chat_rate(&mut peer.chat_ms, now_ms) {
                send_to_seated(online, session, &message, Some(connection));
                online.chat.show(slot, &chat.text, now_ms);
            }
        }
        Message::SetColour(_) | Message::SetReady(_) | Message::SetName(_) => {
            // "SetColour, SetReady or SetName after Start" is ignored; "SetColour
            // for an entry another seat holds" changes nothing in the flow.
            if match_flow::at(session) == At::Lobby {
                match_flow::receive(session, &message);
            }
        }
        Message::SetShare(_) => {
            // R22.12: "in the lobby the host gives the sender's seat that
            // value and sends Lobby"; "from Start the host relays it, as it
            // relays Speed", at Game over too.
            if match_flow::at(session) == At::Lobby {
                match_flow::receive(session, &message);
            } else {
                relayed(online, session, connection, &message);
            }
        }
        Message::Surrender(_) => surrender(online, session, slot, &message),
        Message::Commit(_)
        | Message::Reveal(_)
        | Message::Digest(_)
        | Message::Continue(_)
        | Message::Rematch(_)
        | Message::Speed(_) => relayed(online, session, connection, &message),
    }
}

/// R7.6: the first message of a connection must be `Hello`, and is answered
/// with `Welcome` or `Refuse`.
fn first_message(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    decoded: Result<Message, DecodeError>,
) {
    let Some(hello) = hello_of(online, session, connection, decoded) else {
        return;
    };
    let refused = refusal_before_seating(session, &hello);
    // What the host said before this `Hello` goes out first, to the clients
    // seated then: after it, the list holds only what seating the joiner
    // says.
    super::flush(online, session);
    let seat = match refused {
        Some(reason) => Err(reason),
        None => match_flow::seat_joiner(session, &hello.name, hello.shares)
            .ok_or(RefuseReason::MatchFull),
    };
    match seat {
        Ok(slot) => welcome(online, session, connection, slot),
        Err(reason) => {
            // "After a Refuse the host closes the connection (code 0)."
            refuse(session, connection, reason);
            lose(online, session, connection, Loss::TurnedAway);
        }
    }
}

/// The `Hello` a connection's first message is. Anything else is a protocol
/// error that closes the connection (R7.3, R7.19), and `None`.
fn hello_of(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    decoded: Result<Message, DecodeError>,
) -> Option<wire::Hello> {
    match decoded {
        Ok(Message::Hello(hello)) => Some(hello),
        Ok(_) => {
            offence(
                online,
                session,
                connection,
                CloseCode::ProtocolError,
                "a first message that is not Hello",
            );
            None
        }
        Err(error) => {
            // "A host whose first message from a joiner has another protocol
            // version in its envelope answers with Refuse 1 and closes with
            // code 2."
            if matches!(error, DecodeError::Version { .. }) {
                refuse(session, connection, RefuseReason::VersionDiffers);
            }
            offence(
                online,
                session,
                connection,
                error.close_code(),
                error.detail(),
            );
            None
        }
    }
}

/// R7.6: why a joiner is refused whatever seats are empty: another game
/// version, or a match that has started.
fn refusal_before_seating(session: &Session, hello: &wire::Hello) -> Option<RefuseReason> {
    if hello.game_version != session.config.game_version {
        Some(RefuseReason::VersionDiffers)
    } else if matches!(match_flow::at(session), At::Match { .. }) {
        // "Refuse 3 from Start until the players are back in the lobby
        // (Game over included)".
        Some(RefuseReason::AlreadyStarted)
    } else {
        None
    }
}

/// R7.6: the joiner the match flow just seated in `slot` is sent `Welcome`,
/// every other client the `Lobby` that seating it said, and its connection
/// becomes that seat's.
fn welcome(online: &mut Online, session: &mut Session, connection: ConnectionId, slot: Slot) {
    // The match flow seated the joiner and said the `Lobby` that follows,
    // to nobody in particular. It is taken from the list here, so that it
    // goes out once, after `Welcome`, and never to the joiner: a `Lobby`
    // before `Welcome` is a protocol error there (R7.19).
    let said = std::mem::take(&mut session.outgoing);
    let Some(lobby) = match_flow::lobby_state(session).cloned() else {
        return;
    };
    // "Welcome with the lowest empty slot and the lowest free colour entry,
    // then Lobby to every other client." The joiner has no seat on the
    // host's side of the star yet, so "every client with a seat" is every
    // other client.
    let welcome = Message::Welcome(wire::Welcome {
        from: FROM_HOST,
        your_slot: slot.0,
        lobby,
    });
    post::send(session, connection, &welcome);
    for message in &said {
        send_to_seated(online, session, message, None);
    }
    let Link::Host(host) = &mut online.link else {
        return;
    };
    if let Some(peer) = host.peer_mut(connection) {
        peer.slot = Some(slot);
        // "From Welcome on, each side of a connection sends Ping every 2 s".
        peer.line = Line::open(peer.line.path, session.now_ms);
    }
    // A new player in that seat was muted by nobody.
    online.chat.unmute(slot);
}

/// Answers `Hello` with `Refuse` (R7.6).
fn refuse(session: &mut Session, connection: ConnectionId, reason: RefuseReason) {
    let refuse = Message::Refuse(wire::Refuse {
        from: FROM_HOST,
        reason,
        host_version: session.config.game_version.clone(),
    });
    post::send(session, connection, &refuse);
}

/// Section 7.3: answers a connection that arrives while this client hosts
/// no lobby any more with `Refuse` 4, "the host closed the lobby", and
/// closes it.
pub(in crate::online) fn turn_away(session: &mut Session, connection: ConnectionId) {
    refuse(session, connection, RefuseReason::LobbyClosed);
    post::close(session, connection, CloseCode::Normal);
}

/// R7.21: "The host takes Surrender messages one at a time, in the order it
/// receives or makes them, and sends each to every client (the sender
/// included), unless the match is already over or that player is already
/// out: those it ignores."
fn surrender(online: &mut Online, session: &mut Session, slot: Slot, message: &Message) {
    let Some(snap) = snapshot(session) else {
        return;
    };
    if snap.is_over() || !snap.is_in(slot) {
        return;
    }
    send_to_seated(online, session, message, None);
    match_flow::receive(session, message);
}

/// R7.20: a message of a match from a client is checked (R7.19), relayed
/// "at once, whatever the host's own state then does with it (handles it,
/// keeps it or ignores it)", and then handled, kept or ignored here. In the
/// lobby nobody is in a match, and it is ignored.
fn relayed(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    message: &Message,
) {
    let Some(snap) = snapshot(session) else {
        return;
    };
    match judge(online.watch.as_mut(), Some(&snap), message) {
        Verdict::Offence(detail) => {
            offence(
                online,
                session,
                connection,
                CloseCode::ProtocolError,
                detail,
            );
        }
        verdict => {
            send_to_seated(online, session, message, Some(connection));
            if verdict == Verdict::Handle {
                match_flow::receive(session, message);
            }
        }
    }
}
