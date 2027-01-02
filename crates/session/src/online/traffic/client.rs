//! A client's side of the star (SPECS.md sections 7.3, 7.6 and 7.7, rules
//! R7.19 to R7.21): joining, what the host says and relays, and what
//! happens when the host is gone.

use net::{CloseReason, ConnectError, ConnectionId};
use protocol::event::{ConnectionLostReason, EventKind, JoinFailure};
use protocol::match_file::OutReason;
use protocol::message::{
    self as wire, GoneReason, RefuseReason, decode_foreign_refuse, decode_message,
};
use protocol::{CloseCode, DecodeError, Message, PathKind};
use sim::Slot;

use super::judge::{Verdict, judge};
use super::post;
use crate::command::Command;
use crate::match_flow::{self, At, snapshot};
use crate::online::state::{Client, JoinFailed, Line, Link, Online};
use crate::session::Session;

/// The host's slot (R7.4).
const HOST: Slot = Slot(0);

/// R7.19: the check that fails for "a host-only type whose from is not the
/// host's slot 0", as the log names it.
const NOT_FROM_THE_HOST: &str = "a host-only type whose from is not the host's slot";

/// Section 13.2: writes `protocol_error` for a check the host failed
/// (R7.19, R7.20), with the fixed phrase that names the check.
fn log_host_error(session: &mut Session, detail: &'static str) {
    post::log(
        session,
        EventKind::ProtocolError {
            player: Some(HOST),
            detail,
        },
    );
}

/// Section 7.3: the failure the Join panel or the main menu shows for the
/// reason of the host's `Refuse`.
fn refused_as(reason: RefuseReason) -> JoinFailure {
    match reason {
        RefuseReason::VersionDiffers => JoinFailure::Version,
        RefuseReason::MatchFull => JoinFailure::Full,
        RefuseReason::AlreadyStarted => JoinFailure::Started,
        RefuseReason::LobbyClosed => JoinFailure::Closed,
    }
}

/// Section 7.3: the connection attempt failed, in a way that leaves the
/// player on the Join panel.
pub(in crate::online) fn fail_join(
    online: &mut Online,
    session: &mut Session,
    failure: JoinFailure,
    host_version: Option<String>,
) {
    online.go_offline();
    online.join_failure = Some(JoinFailed {
        failure,
        host_version,
    });
    post::log(session, EventKind::JoinFailed { reason: failure });
}

/// Section 7.3: the session ended in a way that brings the player back to
/// the main menu, with its message line: "The host closed the lobby." or
/// "Connection lost.".
fn back_to_menu(online: &mut Online, session: &mut Session, notice: JoinFailure) {
    online.go_offline();
    online.notice = Some(notice);
    post::log(session, EventKind::JoinFailed { reason: notice });
}

/// The transport answered `Connect`.
pub(super) fn connect_started(
    online: &mut Online,
    session: &mut Session,
    answer: Result<ConnectionId, ConnectError>,
) {
    // The answer to an attempt that was cancelled: "a connection nobody
    // asked for is closed".
    let cancelled = online.cancelled_connects > 0;
    online.cancelled_connects = online.cancelled_connects.saturating_sub(1);
    let awaited = match &mut online.link {
        Link::Joining(joining) if !cancelled && joining.connection.is_none() => Some(joining),
        _ => None,
    };
    let Some(joining) = awaited else {
        if let Ok(connection) = answer {
            post::close(session, connection, CloseCode::Normal);
        }
        return;
    };
    match answer {
        Ok(connection) => {
            joining.connection = Some(connection);
            if let Some((early, path)) = joining.early.take()
                && early == connection
            {
                connected(online, session, connection, path);
            }
        }
        // "A relay address the network library then refuses when connecting
        // is shown with the same message as an invalid code" (R7.5).
        // An endpoint ID that is not a valid key gets the same message
        // (R7.5, Q72).
        Err(ConnectError::RelayRefused | ConnectError::InvalidKey) => {
            fail_join(online, session, JoinFailure::InvalidInvite, None);
        }
        Err(_) => fail_join(online, session, JoinFailure::Unreachable, None),
    }
}

/// A connection is up that the host's side does not know. The joiner's own
/// says `Hello`; `false` for any other.
pub(super) fn connected(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    path: PathKind,
) -> bool {
    let Link::Joining(joining) = &mut online.link else {
        return false;
    };
    match joining.connection {
        Some(own) if own == connection => {}
        Some(_) => return false,
        None => {
            // The transport's answer has not named the connection yet.
            joining.early = Some((connection, path));
            return true;
        }
    }
    joining.early = Some((connection, path));
    let hello = Message::Hello(wire::Hello {
        from: protocol::envelope::FROM_NOBODY,
        game_version: session.config.game_version.clone(),
        name: joining.name.clone(),
        // R22.12: the joiner's choice on Share matches travels with it.
        shares: match_flow::shares(session),
    });
    post::log(
        session,
        EventKind::ConnectionOpened {
            player: Some(HOST),
            path,
        },
    );
    post::send(session, connection, &hello);
    true
}

/// Whether `connection` is this client's connection to the host, joining or
/// joined.
pub(super) fn owns(online: &Online, connection: ConnectionId) -> bool {
    match &online.link {
        Link::Joining(joining) => joining.connection == Some(connection),
        Link::Client(client) => client.connection == Some(connection),
        Link::Off | Link::StartingHost { .. } | Link::Host(_) => false,
    }
}

/// Something arrived on the connection to the host.
pub(super) fn message(online: &mut Online, session: &mut Session, bytes: &[u8]) {
    match &online.link {
        Link::Joining(_) => answered(online, session, bytes),
        Link::Client(_) => heard(online, session, bytes),
        Link::Off | Link::StartingHost { .. } | Link::Host(_) => {}
    }
}

/// The connection to the host closed.
pub(super) fn closed(online: &mut Online, session: &mut Session, reason: CloseReason) {
    // "silent" is the 30 s limit outside a match; the transport's own idle
    // limit is "timed_out" (section 13.2, Q297), any other close "closed".
    let lost = match reason {
        CloseReason::TimedOut => ConnectionLostReason::TimedOut,
        CloseReason::Peer { .. } | CloseReason::Failed => ConnectionLostReason::Closed,
    };
    match &mut online.link {
        Link::Joining(_) => {
            // "When it sees the connection closed with code 2, it shows the
            // version message".
            let version = CloseCode::Version.number();
            let failure = if reason == (CloseReason::Peer { code: version }) {
                JoinFailure::Version
            } else {
                JoinFailure::Unreachable
            };
            fail_join(online, session, failure, None);
        }
        Link::Client(client) => {
            client.connection = None;
            // "Unless it was just told why": the close that follows `Gone`
            // naming this client is expected.
            if !client.told_gone {
                host_is_gone(online, session, lost, OutReason::ConnectionLost, None);
            }
        }
        Link::Off | Link::StartingHost { .. } | Link::Host(_) => {}
    }
}

/// What the host answers a joiner before `Welcome` (section 7.3).
fn answered(online: &mut Online, session: &mut Session, bytes: &[u8]) {
    let Link::Joining(joining) = &mut online.link else {
        return;
    };
    let Some(connection) = joining.connection else {
        return;
    };
    let (failure, host_version, code) = match decode_message(bytes) {
        Ok(Message::Welcome(welcome)) => {
            welcomed(online, session, connection, &welcome);
            return;
        }
        // A `Refuse` from any other slot is not the host's (R7.19): below.
        Ok(Message::Refuse(refuse)) if refuse.from == HOST.0 => {
            let failure = refused_as(refuse.reason);
            let host_version = (failure == JoinFailure::Version).then_some(refuse.host_version);
            (failure, host_version, CloseCode::Normal)
        }
        // Keep-alives start with `Welcome` (section 7.6); one before it
        // asks nothing of a joiner, who has no slot to answer from.
        Ok(Message::Ping(_) | Message::Pong(_)) => return,
        // "A joiner that receives a message with another protocol version
        // reads it as a Refuse if its type is 3 (that layout never changes)
        // and closes with code 2 otherwise."
        Err(DecodeError::Version { .. }) => match decode_foreign_refuse(bytes) {
            Some(refuse) => (
                JoinFailure::Version,
                Some(refuse.host_version),
                CloseCode::Normal,
            ),
            None => (JoinFailure::Version, None, CloseCode::Version),
        },
        // "Lobby before Welcome", and whatever else is no answer to
        // `Hello` (R7.19, R7.20): the host cannot be joined.
        other => {
            let detail = match other {
                Err(error) => error.detail(),
                Ok(Message::Refuse(_)) => NOT_FROM_THE_HOST,
                Ok(_) => "a message before Welcome that is no answer to Hello",
            };
            log_host_error(session, detail);
            (JoinFailure::Unreachable, None, CloseCode::ProtocolError)
        }
    };
    post::close(session, connection, code);
    if failure == JoinFailure::Closed {
        // "Refuse 4 ...: 'The host closed the lobby.' Main menu".
        back_to_menu(online, session, failure);
    } else {
        fail_join(online, session, failure, host_version);
    }
}

/// `Welcome` arrived: "on Welcome opens the lobby" (section 7.3).
fn welcomed(
    online: &mut Online,
    session: &mut Session,
    connection: ConnectionId,
    welcome: &wire::Welcome,
) {
    let slot = Slot(welcome.your_slot);
    let seated = welcome
        .lobby
        .seats
        .iter()
        .any(|seat| seat.slot == slot.0 && seat.kind == wire::SeatKind::Person);
    if welcome.from != HOST.0 || slot == HOST || !seated {
        log_host_error(session, "a Welcome that seats nobody");
        post::close(session, connection, CloseCode::ProtocolError);
        fail_join(online, session, JoinFailure::Unreachable, None);
        return;
    }
    let path = match &online.link {
        Link::Joining(joining) => joining.early.map_or(PathKind::Direct, |(_, path)| path),
        _ => PathKind::Direct,
    };
    match_flow::receive(session, &Message::Welcome(welcome.clone()));
    online.link = Link::Client(Client {
        connection: Some(connection),
        slot,
        line: Line::open(path, session.now_ms),
        told_gone: false,
        leaving_at_ms: None,
    });
    online.join_failure = None;
    online.notice = None;
}

/// A protocol error of the host (R7.20): "a client that receives a
/// malformed message from the host treats it as a protocol error by the
/// host and closes the connection, which makes the host gone for it".
fn offence(online: &mut Online, session: &mut Session, code: CloseCode, detail: &'static str) {
    log_host_error(session, detail);
    let lost = if code == CloseCode::Version {
        ConnectionLostReason::Version
    } else {
        ConnectionLostReason::ProtocolError
    };
    host_is_gone(online, session, lost, OutReason::ProtocolError, Some(code));
}

/// Section 7.6: the host is gone for this client: its connection closed,
/// it said so, it committed a protocol error, or its allowance ran out.
/// The connection is closed with `close` if it is still open. In the lobby
/// "the joiner returns to the main menu"; in a match "a client whose
/// connection to the host closes treats every other player as gone".
fn host_is_gone(
    online: &mut Online,
    session: &mut Session,
    lost: ConnectionLostReason,
    out: OutReason,
    close: Option<CloseCode>,
) {
    let Link::Client(client) = &mut online.link else {
        return;
    };
    let local = client.slot;
    let leaving = client.leaving_at_ms.is_some();
    if let Some(connection) = client.connection.take()
        && let Some(code) = close
    {
        post::close(session, connection, code);
    }
    post::log(
        session,
        EventKind::ConnectionLost {
            player: Some(HOST),
            reason: lost,
        },
    );
    match match_flow::at(session) {
        At::Menu => online.go_offline(),
        At::Lobby => {
            match_flow::player_gone(session, HOST, out);
            // "Gone naming the host with reason 1 while in the lobby: 'The
            // host closed the lobby.'"; any other way: "Connection lost.".
            let notice = if lost == ConnectionLostReason::Left {
                JoinFailure::Closed
            } else {
                JoinFailure::Lost
            };
            back_to_menu(online, session, notice);
        }
        At::Match { .. } => {
            every_other_player_is_gone(online, session, local, out);
            if leaving {
                finish_leaving(online, session);
            }
        }
    }
}

/// Section 7.6, in a match: "a client whose connection to the host closes
/// treats every other player as gone": the host for the reason `out`, and
/// every other player but the one in `local` as a lost connection.
fn every_other_player_is_gone(
    online: &mut Online,
    session: &mut Session,
    local: Slot,
    out: OutReason,
) {
    // The players of the match, before anybody is told gone.
    let players = snapshot(session).map_or_else(Vec::new, |snap| snap.players);
    if let Some(watch) = &mut online.watch {
        watch.host_lost = true;
        watch.stop_observing(HOST);
    }
    match_flow::player_gone(session, HOST, out);
    // "A mute lasts as long as the session with that player" (section
    // 10.11), and for this client every session is over.
    online.chat.unmute(HOST);
    // "Every other player": an AI seat too (R16.9). Its plans are still
    // worked out here, but the match it played in was the host's, and
    // nobody is left to start its phases.
    for player in &players {
        if player.slot != HOST && player.slot != local {
            match_flow::player_gone(session, player.slot, OutReason::ConnectionLost);
            online.chat.unmute(player.slot);
        }
    }
}

/// R7.14: the host's waiting allowance ran out: "every client observes the
/// host in the same way, decides by itself, and closes its connection".
pub(super) fn host_overdue(online: &mut Online, session: &mut Session) {
    host_is_gone(
        online,
        session,
        ConnectionLostReason::Overdue,
        OutReason::Overdue,
        Some(CloseCode::Normal),
    );
}

/// Section 7.6: nothing arrived from the host for 30 s outside a match:
/// the connection "is closed, and counts as a lost connection".
pub(super) fn host_silent(online: &mut Online, session: &mut Session) {
    host_is_gone(
        online,
        session,
        ConnectionLostReason::Silent,
        OutReason::ConnectionLost,
        Some(CloseCode::Normal),
    );
}

/// R7.21: "then sends Leave and closes": the local player leaves the match
/// for the main menu. The match flow records the match as it ends for this
/// client; the surrender it would say was already sent, or is not due.
pub(in crate::online) fn finish_leaving(online: &mut Online, session: &mut Session) {
    let said = session.outgoing.len();
    // Leaving is never refused in a lobby or a match.
    let _left = match_flow::command(session, Command::Leave);
    let mut index = 0;
    session.outgoing.retain(|message| {
        index += 1;
        index <= said || !matches!(message, Message::Surrender(_))
    });
    super::flush(online, session);
    if let Link::Client(client) = &online.link
        && let Some(connection) = client.connection
    {
        let leave = Message::Leave(wire::Leave {
            from: client.slot.0,
        });
        post::send(session, connection, &leave);
        post::close(session, connection, CloseCode::Normal);
    }
    online.go_offline();
}

/// Something the host said or relayed arrived, after `Welcome`.
fn heard(online: &mut Online, session: &mut Session, bytes: &[u8]) {
    let now_ms = session.now_ms;
    let Link::Client(client) = &mut online.link else {
        return;
    };
    let Some(connection) = client.connection else {
        return;
    };
    client.line.heard_ms = now_ms;
    let local = client.slot;
    let message = match decode_message(bytes) {
        Ok(message) => message,
        Err(error) => {
            offence(online, session, error.close_code(), error.detail());
            return;
        }
    };
    let from_host = message.sender() == HOST.0;
    match &message {
        Message::Hello(_)
        | Message::SetColour(_)
        | Message::SetReady(_)
        | Message::SetName(_)
        | Message::Leave(_) => {
            offence(
                online,
                session,
                CloseCode::ProtocolError,
                "a client-only type from the host",
            );
        }
        Message::Welcome(_) => {
            offence(
                online,
                session,
                CloseCode::ProtocolError,
                "a second Welcome",
            );
        }
        Message::Refuse(_) => offence(
            online,
            session,
            CloseCode::ProtocolError,
            "Refuse after Welcome",
        ),
        Message::Lobby(_) | Message::Start(_) | Message::Phase(_) | Message::Gone(_)
            if !from_host =>
        {
            offence(online, session, CloseCode::ProtocolError, NOT_FROM_THE_HOST);
        }
        Message::Lobby(lobby) => lobby_said(online, session, lobby, &message),
        Message::Start(_) => start_said(online, session, &message),
        Message::Phase(phase) => phase_said(online, session, phase, &message),
        Message::Gone(gone) => gone_said(online, session, gone),
        Message::Ping(ping) => post::pong(session, connection, local.0, ping.n),
        Message::Pong(pong) => client.line.answered(pong.n, now_ms),
        Message::Chat(chat) => chat_said(online, session, local, chat),
        Message::Surrender(surrender) => {
            let leaving = client.leaving_at_ms.is_some();
            surrender_said(session, &message);
            if leaving && surrender.from == local.0 {
                finish_leaving(online, session);
            }
        }
        Message::Commit(_)
        | Message::Reveal(_)
        | Message::Digest(_)
        | Message::Continue(_)
        | Message::Rematch(_)
        | Message::Speed(_)
        | Message::SetShare(_) => {
            // The host relays to "every other client": what names the local
            // player was handled when it was said. A `SetShare` is relayed
            // from `Start` only (R22.12); one in the lobby is ignored.
            if message.sender() != local.0 {
                relayed(online, session, &message);
            }
        }
    }
}

/// A chat line the host relayed (R7.15). What the local player said is
/// shown when it is sent.
fn chat_said(online: &mut Online, session: &Session, local: Slot, chat: &wire::Chat) {
    // "The host relays it to the players of that match and nobody else": a
    // line that names no other player is not shown.
    let from = Slot(chat.from);
    if from != local && match_flow::has_person(session, from) {
        online.chat.show(from, &chat.text, session.now_ms);
    }
}

/// R7.21: "a surrender takes effect on a client when the message arrives
/// from the host", the local player's own included. Outside a match it is
/// a match message that is ignored (R7.19).
fn surrender_said(session: &mut Session, message: &Message) {
    if matches!(match_flow::at(session), At::Match { .. }) {
        match_flow::receive(session, message);
    }
}

/// R7.19 for what the host relays.
fn relayed(online: &mut Online, session: &mut Session, message: &Message) {
    let snap = snapshot(session);
    match judge(online.watch.as_mut(), snap.as_ref(), message) {
        Verdict::Offence(detail) => offence(online, session, CloseCode::ProtocolError, detail),
        Verdict::Handle => match_flow::receive(session, message),
        Verdict::Kept | Verdict::Ignore => {}
    }
}

/// The host's `Lobby` (section 7.3, R7.16): the lobby as it stands, or, on
/// Game over, the return to the lobby after a rematch. "Lobby ... arriving
/// during a match before Game over" is a protocol error.
fn lobby_said(online: &mut Online, session: &mut Session, lobby: &wire::Lobby, message: &Message) {
    let starting = match_flow::first_phase_awaited(session).is_some();
    let expected = match match_flow::at(session) {
        At::Menu => return,
        // Between `Start` and its first `Phase` the match has begun.
        At::Lobby => !starting,
        At::Match { over } => over,
    };
    if expected {
        online
            .chat
            .end_mutes_of_players_who_left(session, &lobby.lobby);
        match_flow::receive(session, message);
    } else {
        offence(
            online,
            session,
            CloseCode::ProtocolError,
            "Lobby during a match before Game over",
        );
    }
}

/// The host's `Start` (section 7.3): "Start arriving anywhere but in the
/// lobby" is a protocol error.
fn start_said(online: &mut Online, session: &mut Session, message: &Message) {
    if !matches!(online.link, Link::Client(_)) {
        return;
    }
    if match_flow::at(session) != At::Lobby || match_flow::first_phase_awaited(session).is_some() {
        offence(
            online,
            session,
            CloseCode::ProtocolError,
            "Start anywhere but in the lobby",
        );
        return;
    }
    // "Followed at once by the first Phase: (0, 0, ban) with draft/ban on,
    // otherwise (1, 0, build)": the lobby of the match flow awaits it from
    // here on.
    match_flow::receive(session, message);
}

/// The detail of the protocol error of R7.7 and R7.19: "a `Phase` that
/// does not follow from the receiver's match state".
const PHASE_DOES_NOT_FOLLOW: &str = "a Phase that does not follow from the match state";

/// The host's `Phase` (R7.7): only the one that follows from this client's
/// match state; "any other is a protocol error". In the lobby, with no
/// `Start` before it, and after Game over it is a match message that is
/// ignored (R7.19). The client of a player who is out also follows a later
/// phase ([`follow_as_out`]).
fn phase_said(online: &mut Online, session: &mut Session, phase: &wire::Phase, message: &Message) {
    if !matches!(online.link, Link::Client(_)) {
        return;
    }
    let asked = (phase.round, phase.attempt, phase.phase);
    let follows = match match_flow::at(session) {
        At::Menu => return,
        At::Lobby => match match_flow::first_phase_awaited(session) {
            Some(first) => first == asked,
            None => return,
        },
        At::Match { over: true } => return,
        At::Match { over: false } if match_flow::phase_that_follows(session) == Some(asked) => true,
        At::Match { over: false } if match_flow::out_player_may_follow(session, asked) => {
            follow_as_out(online, session, phase, message);
            return;
        }
        At::Match { over: false } => false,
    };
    if follows {
        match_flow::receive(session, message);
    } else {
        offence(
            online,
            session,
            CloseCode::ProtocolError,
            PHASE_DOES_NOT_FOLLOW,
        );
    }
}

/// R7.7 for a player who is out (treemom, 2026-12-11): the local player is
/// out, and the host's `Phase` is a later one than this client's own match
/// has reached. It is no protocol error: nobody waits for such a client,
/// and it follows the host.
///
/// The match flow is handed the `Phase` twice. The first time it finishes a
/// battle that still runs, at once, or enters the phase if it can already;
/// what that battle said is then sent and compared, and its round settled
/// (section 7.5, HR3). The second time the phase follows in the ordinary
/// way, or changes nothing where the first already entered it.
///
/// A later `Phase` the flow cannot follow from where this client stands (it
/// skips a round, replays a round that was not played or an attempt this
/// client verified, or comes while plans are awaited or after the match was
/// settled here) leaves the match where it stands. No honest host sends one
/// to a client whose game agrees with the others'. So the two hand-ins are
/// judged by what they did: unless the match is now in the round and
/// attempt the `Phase` names, or over, it is the host's protocol error
/// (R7.19, R7.20).
fn follow_as_out(
    online: &mut Online,
    session: &mut Session,
    phase: &wire::Phase,
    message: &Message,
) {
    match_flow::receive(session, message);
    super::follow_up(online, session);
    match_flow::receive(session, message);
    let followed = snapshot(session).is_none_or(|snap| {
        snap.is_over()
            || snap
                .current()
                .is_some_and(|reached| reached >= (phase.round, phase.attempt))
    });
    if !followed {
        offence(
            online,
            session,
            CloseCode::ProtocolError,
            PHASE_DOES_NOT_FOLLOW,
        );
    }
}

/// The host's `Gone` (section 7.6): a player is gone, and why.
fn gone_said(online: &mut Online, session: &mut Session, gone: &wire::Gone) {
    let Link::Client(client) = &online.link else {
        return;
    };
    let local = client.slot;
    let slot = Slot(gone.slot);
    let lost = match gone.reason {
        GoneReason::Left => ConnectionLostReason::Left,
        GoneReason::ConnectionLost => ConnectionLostReason::Closed,
        GoneReason::Overdue => ConnectionLostReason::Overdue,
        GoneReason::ProtocolError => ConnectionLostReason::ProtocolError,
    };
    let out = super::out_reason(gone.reason);
    let in_match = matches!(match_flow::at(session), At::Match { .. });
    if slot == HOST {
        // "A host that leaves ... first sends Gone naming its own slot ...
        // to every client, then closes."
        host_is_gone(online, session, lost, out, Some(CloseCode::Normal));
        // It said why: "NAME disconnected", not "Connection lost".
        if let Some(watch) = &mut online.watch {
            watch.host_lost = false;
            watch.gone_banner = Some(HOST);
        }
    } else if slot == local && in_match {
        told_gone(online, session, lost, out);
    } else if slot == local {
        // In the lobby no `Gone` names a client: the host has no seat
        // for this one any more.
        host_is_gone(online, session, lost, out, Some(CloseCode::Normal));
    } else if in_match {
        other_player_is_gone(online, session, slot, lost, out);
    }
    // In the lobby the host's `Lobby` says who left.
}

/// Section 7.6: "A client that receives Gone naming itself goes to Game
/// over as the player who forfeited, with that reason, and expects the
/// close that follows." The event names the local player and that reason,
/// as the host's and every other client's does, and is written here, once:
/// the close that follows writes nothing (section 7.6, Outcome).
fn told_gone(
    online: &mut Online,
    session: &mut Session,
    lost: ConnectionLostReason,
    out: OutReason,
) {
    let Link::Client(client) = &mut online.link else {
        return;
    };
    let local = client.slot;
    let told_before = std::mem::replace(&mut client.told_gone, true);
    if !told_before {
        post::log(
            session,
            EventKind::ConnectionLost {
                player: Some(local),
                reason: lost,
            },
        );
    }
    match_flow::player_gone(session, local, out);
}

/// Section 7.6: the host says another player of the match is gone.
fn other_player_is_gone(
    online: &mut Online,
    session: &mut Session,
    slot: Slot,
    lost: ConnectionLostReason,
    out: OutReason,
) {
    post::log(
        session,
        EventKind::ConnectionLost {
            player: Some(slot),
            reason: lost,
        },
    );
    if let Some(watch) = &mut online.watch {
        watch.gone_banner = Some(slot);
    }
    // "A mute lasts as long as the session with that player" (section
    // 10.11).
    online.chat.unmute(slot);
    match_flow::player_gone(session, slot, out);
}
