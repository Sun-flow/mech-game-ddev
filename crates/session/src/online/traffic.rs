//! What arrived from the transport, and what goes out to it (SPECS.md
//! sections 5.4, 7.1 to 7.3 and 7.5 to 7.7).

use net::TransportEvent;
use protocol::event::EventKind;
use protocol::invite::encode_invite;
use protocol::match_file::OutReason;
use protocol::message::{GoneReason, encode_message};

use super::state::{Host, Link, Online, Watch};
use crate::match_flow::{self, MatchSnap, snapshot};
use crate::output::TransportInput;
use crate::session::Session;

pub(super) mod client;
mod confirm;
pub(super) mod host;
mod judge;
pub(super) mod post;
mod timing;

/// Section 7.6: the reason the match file and the `forfeit` event record
/// for a player who is gone for the reason `Gone` gives. The host records
/// it for a player it tells the others is gone ([`host::lose`]), and a
/// client for a player the host tells it is gone ([`client`]), so every
/// client's match file says the same.
fn out_reason(gone: GoneReason) -> OutReason {
    match gone {
        GoneReason::Left => OutReason::Left,
        GoneReason::ConnectionLost => OutReason::ConnectionLost,
        GoneReason::Overdue => OutReason::Overdue,
        GoneReason::ProtocolError => OutReason::ProtocolError,
    }
}

/// Section 5.4, step 2, coming in: takes what arrived from the transport, in
/// order. Bytes from the network are never trusted and never panic (R5.5): a
/// message that fails R7.3, R7.4 or R7.19 closes its connection with the
/// right code and is logged. A message that is due is handed to the match
/// flow; one that is early is kept (R7.19); the host relays (R7.20). Called
/// first by every [`Session::update`].
///
/// Without a network session nothing arrives, and nothing is done.
pub(crate) fn receive(session: &mut Session, arrived: Vec<TransportInput>) {
    if session.online.is_off() && arrived.is_empty() {
        return;
    }
    let mut online = std::mem::take(&mut session.online);
    // What the commands since the last update said goes out first.
    follow_up(&mut online, session);
    for input in arrived {
        take_in(&mut online, session, input);
        follow_up(&mut online, session);
    }
    session.online = online;
}

/// Section 5.4, step 2, going out: turns the messages the match flow wrote
/// into `Session::outgoing` during this update into transport requests, and
/// does what only time brings about on the network side: keep-alives, the
/// waiting allowance of late players, connections that stay silent (section
/// 7.6). Called last by every [`Session::update`], which then empties the
/// list.
///
/// Without a network session nobody listens, and nothing is done.
pub(crate) fn send(session: &mut Session) {
    if session.online.is_off() {
        return;
    }
    let mut online = std::mem::take(&mut session.online);
    follow_up(&mut online, session);
    timing::pass(&mut online, session);
    follow_up(&mut online, session);
    session.online = online;
}

/// Sends the messages the match flow wrote since the last time, in order:
/// as the host to every client, as a client to the host (R7.1). The list is
/// emptied. What the local client says about its own plan and battle is
/// noted for the checks that need it.
pub(super) fn flush(online: &mut Online, session: &mut Session) {
    let said = std::mem::take(&mut session.outgoing);
    let Some(local) = online.local_slot() else {
        return;
    };
    if said.is_empty() {
        return;
    }
    let now_ms = session.now_ms;
    // A match that just started has a watch before its first messages go
    // out, so that what the local client says in it is noted.
    if let Some(match_id) = match_flow::match_id(session)
        && online
            .watch
            .as_ref()
            .is_none_or(|watch| watch.match_id != match_id)
    {
        online.watch = Some(Watch::new(match_id, now_ms));
    }
    for message in &said {
        if let Some(watch) = &mut online.watch {
            watch.said(message, local, now_ms);
        }
        match &online.link {
            Link::Host(_) => host::say(online, session, message),
            Link::Client(client) => {
                if let Some(connection) = client.connection {
                    post::send_bytes(session, connection, encode_message(message));
                }
            }
            Link::Off | Link::StartingHost { .. } | Link::Joining(_) => {}
        }
    }
}

/// Keeps the watch of the match in step with the match flow: one per match,
/// none outside a match.
fn follow(online: &mut Online, snap: Option<&MatchSnap>, now_ms: u64) {
    let Some(snap) = snap else {
        online.watch = None;
        return;
    };
    let watch = match &mut online.watch {
        Some(watch) if watch.match_id == snap.match_id => watch,
        other => other.insert(Watch::new(snap.match_id, now_ms)),
    };
    watch.follow(snap, now_ms);
}

/// Does everything that follows on the network side once something was
/// handled: what the match flow said goes out; a message that was kept and
/// is due now is handed over (R7.19); digests are compared, and the match
/// flow is told when a round's confirmation is final (section 7.5). Each of
/// these can make the next one due, so it goes round until nothing moves.
fn follow_up(online: &mut Online, session: &mut Session) {
    if online.is_off() {
        return;
    }
    loop {
        let now_ms = session.now_ms;
        flush(online, session);
        let snap = snapshot(session);
        follow(online, snap.as_ref(), now_ms);
        let due = match (&snap, &mut online.watch) {
            (Some(snap), Some(watch)) => watch.take_due(snap),
            _ => Vec::new(),
        };
        if !due.is_empty() {
            for message in &due {
                match_flow::receive(session, message);
            }
            continue;
        }
        if !confirm::step(online, session) {
            break;
        }
    }
}

/// Takes in one thing that arrived from the transport.
fn take_in(online: &mut Online, session: &mut Session, input: TransportInput) {
    match input {
        TransportInput::HostingStarted(answer) => {
            let Link::StartingHost { name } = &online.link else {
                return;
            };
            let name = name.clone();
            match answer {
                Ok(invite) => {
                    // Section 7.3: "opens the lobby with the host in seat 0,
                    // shows the invite".
                    match_flow::open_online_lobby(session, &name);
                    online.link = Link::Host(Host {
                        invite: encode_invite(&invite),
                        peers: Vec::new(),
                    });
                    post::log(session, EventKind::SessionHosted);
                }
                // "Could not start a session. Check your connection."
                Err(_) => {
                    online.link = Link::Off;
                    online.hosting_failed = true;
                }
            }
        }
        TransportInput::ConnectStarted(answer) => client::connect_started(online, session, answer),
        TransportInput::Event(event) => transport_event(online, session, event),
    }
}

/// Takes in one event the transport reported.
fn transport_event(online: &mut Online, session: &mut Session, event: TransportEvent) {
    match event {
        TransportEvent::Connected { connection, path } => {
            if matches!(online.link, Link::Host(_)) {
                host::connected(online, session, connection, path);
            } else if !client::connected(online, session, connection, path) {
                // Somebody connected to an invite of a lobby that is no
                // longer open.
                host::turn_away(session, connection);
            }
        }
        TransportEvent::Message { connection, bytes } => {
            if matches!(online.link, Link::Host(_)) {
                host::message(online, session, connection, &bytes);
            } else if client::owns(online, connection) {
                client::message(online, session, &bytes);
            }
        }
        TransportEvent::Closed { connection, reason } => {
            if matches!(online.link, Link::Host(_)) {
                host::closed(online, session, connection, reason);
            } else if client::owns(online, connection) {
                client::closed(online, session, reason);
            }
        }
        TransportEvent::PathChanged { connection, path } => {
            let player = match &mut online.link {
                Link::Host(host) => host.peer_mut(connection).map(|peer| {
                    peer.line.path = path;
                    peer.slot
                }),
                Link::Client(client) if client.connection == Some(connection) => {
                    client.line.path = path;
                    Some(Some(sim::Slot(0)))
                }
                _ => None,
            };
            if let Some(player) = player {
                post::log(session, EventKind::ConnectionPathChanged { player, path });
            }
        }
    }
}

#[cfg(test)]
mod tests;
