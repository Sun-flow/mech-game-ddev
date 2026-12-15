//! What only time brings about on the network side (SPECS.md section 7.6):
//! keep-alives, connections that stay silent, the waiting allowance of late
//! players (R7.14), and the waits of joining and leaving that end by
//! themselves (section 7.3, R7.21).

use net::ConnectionId;
use protocol::envelope::FROM_HOST;
use protocol::event::{EventKind, JoinFailure};
use protocol::message as wire;
use protocol::{CloseCode, Message};
use sim::Slot;
use sim::data::rule_constants;

use super::host::Loss;
use super::{client, host, post};
use crate::constants::FLOW_CONSTANTS;
use crate::match_flow::{MatchSnap, snapshot};
use crate::online::state::{Lateness, Link, Online, Watch};
use crate::session::Session;

/// Whether `limit_ms` have passed since `since_ms`.
fn passed(now_ms: u64, since_ms: u64, limit_ms: u32) -> bool {
    now_ms.saturating_sub(since_ms) >= u64::from(limit_ms)
}

/// R7.14, case 4: the longest a battle of the match can last, in
/// milliseconds: "the other may honestly run a whole battle longer".
fn longest_battle_ms(snap: &MatchSnap) -> u64 {
    let ticks_per_second = rule_constants().ticks_per_second.max(1);
    u64::from(snap.longest_battle_ticks) * 1_000 / u64::from(ticks_per_second)
}

/// R7.14: since when the player in `slot` counts as late, if they are late
/// now. `heard_ms` is when something last arrived from them; `owes_phases`
/// says they are the host, observed by a client. Each of the five cases
/// names a moment and holds once that moment is "more than 5 s" ago, not
/// at 5 s exactly; the player is late from the earliest such moment plus
/// the 5 s.
///
/// A player who is out "is never late, and nobody waits for them": the
/// first four cases hold only for a player still in the match. The fifth
/// holds for the host in or out, because a host who is out still starts
/// every phase (R7.7) and every client waits on it for that. This is a
/// reading: the sentence about a player who is out was written for a
/// joiner.
fn late_from(
    watch: &Watch,
    snap: &MatchSnap,
    slot: Slot,
    heard_ms: u64,
    owes_phases: bool,
    now_ms: u64,
) -> Option<u64> {
    let grace_ms = u64::from(FLOW_CONSTANTS.late_grace_ms);
    let mut waiting_since_ms = Vec::new();
    if snap.is_in(slot) {
        // 1: "nothing has arrived from them".
        waiting_since_ms.push(heard_ms);
        let exchange = &watch.exchange;
        if !exchange.over {
            // 2: "their Commit is missing and the phase's timer ended".
            if let Some(ended_ms) = exchange.timer_ended_ms
                && !exchange.has_committed(slot)
            {
                waiting_since_ms.push(ended_ms);
            }
            // 3: "their Reveal is missing and every commitment has been in".
            if let Some(all_in_ms) = exchange.all_in_ms
                && !exchange.has_revealed(slot)
            {
                waiting_since_ms.push(all_in_ms);
            }
        }
        // 4: "their last digest is missing and the observer's own battle
        // ended", with a whole battle more "if one of their digests already
        // differed in this attempt". In a round robin the observer's
        // battle has ended when every board has, and a player owes one
        // `last` digest per board (R16.7).
        let battle = &watch.battle;
        if let Some(end) = battle.ended(&snap.boards)
            && snap.current() == Some((battle.round, battle.attempt))
            && !battle.has_last(slot, &snap.boards)
        {
            let longer_ms = if battle.differed(slot) {
                longest_battle_ms(snap)
            } else {
                0
            };
            waiting_since_ms.push(end.at_ms.saturating_add(longer_ms));
        }
    }
    // 5: "they are the host, and a Phase it owes is missing".
    if owes_phases && let Some(due_ms) = watch.phase_due_ms {
        waiting_since_ms.push(due_ms);
    }
    waiting_since_ms
        .into_iter()
        .map(|since_ms| since_ms.saturating_add(grace_ms))
        .filter(|from_ms| now_ms > *from_ms)
        .min()
}

/// Counts the allowance of one observed player and writes `player_late`
/// when they become late or stop being late (section 13.2). `true` when the
/// allowance ran out: the player is gone.
fn observe(
    watch: &mut Watch,
    snap: &MatchSnap,
    session: &mut Session,
    slot: Slot,
    heard_ms: u64,
    owes_phases: bool,
) -> bool {
    let now_ms = session.now_ms;
    let late_from_ms = late_from(watch, snap, slot, heard_ms, owes_phases, now_ms);
    let (late, allowance_ms) = match watch.count_allowance(slot, late_from_ms, now_ms) {
        Lateness::Unchanged => return false,
        Lateness::Overdue => return true,
        Lateness::Began(left_ms) => (true, left_ms),
        Lateness::Ended(left_ms) => (false, left_ms),
    };
    post::log(
        session,
        EventKind::PlayerLate {
            player: slot,
            late,
            allowance_ms,
        },
    );
    false
}

/// R7.14 for a player who is out (treemom, 2026-12-11), on the host: a
/// player who is out has no bearing on the match, so it does not matter
/// whether they time out. Such a player is not observed: never late, their
/// allowance not spent, no "Waiting for", never overdue. One who was late
/// when they went out stops being late, which `player_late` records
/// (section 13.2).
///
/// What is left for their connection is the limit of a connection without
/// an allowance (section 7.6): 30 s of silence, which the caller applies.
fn rest(watch: &mut Watch, session: &mut Session, slot: Slot) {
    if let Some(allowance_ms) = watch.stop_waiting_for(slot) {
        post::log(
            session,
            EventKind::PlayerLate {
                player: slot,
                late: false,
                allowance_ms,
            },
        );
    }
}

/// Does what is due at `Session::now_ms` on the network side.
pub(super) fn pass(online: &mut Online, session: &mut Session) {
    match &online.link {
        Link::Off | Link::StartingHost { .. } => {}
        Link::Joining(joining) => {
            // "No connection or no Welcome within 20 s".
            let (started_ms, connection) = (joining.started_ms, joining.connection);
            if passed(session.now_ms, started_ms, FLOW_CONSTANTS.join_timeout_ms) {
                if let Some(connection) = connection {
                    post::close(session, connection, CloseCode::Normal);
                }
                client::fail_join(online, session, JoinFailure::Unreachable, None);
            }
        }
        Link::Host(_) => host_pass(online, session),
        Link::Client(_) => client_pass(online, session),
    }
}

/// The host's side: `Hello` that does not come (R7.6), keep-alives, and
/// every other player's silence or lateness.
fn host_pass(online: &mut Online, session: &mut Session) {
    let now_ms = session.now_ms;
    let snap = snapshot(session);
    let Link::Host(host) = &mut online.link else {
        return;
    };
    let mut lost: Vec<(ConnectionId, Loss)> = Vec::new();
    for peer in &mut host.peers {
        let Some(slot) = peer.slot else {
            // "A connection that has not sent Hello within 10 s is closed."
            if passed(now_ms, peer.opened_ms, FLOW_CONSTANTS.hello_timeout_ms) {
                lost.push((peer.connection, Loss::TurnedAway));
            }
            continue;
        };
        if let Some(n) = peer.line.ping_due(now_ms) {
            post::send(
                session,
                peer.connection,
                &Message::Ping(wire::Ping { from: FROM_HOST, n }),
            );
        }
        let has_allowance = match (&snap, &mut online.watch) {
            // "From Start until Game over": the allowance, of a player who
            // is in the match.
            (Some(snap), Some(watch)) if !snap.is_over() && snap.is_in(slot) => {
                if !snap.is_gone(slot)
                    && observe(watch, snap, session, slot, peer.line.heard_ms, false)
                {
                    lost.push((peer.connection, Loss::Overdue));
                }
                true
            }
            // A player who is out is not waited for.
            (Some(snap), Some(watch)) if !snap.is_over() => {
                rest(watch, session, slot);
                false
            }
            _ => false,
        };
        // "Outside a match (in the lobby and on Game over) there is no
        // allowance: a connection on which nothing has arrived for 30 s is
        // closed, and counts as a lost connection." The connection of a
        // player who is out has no allowance either: closing it changes
        // nothing in the match.
        if !has_allowance
            && passed(
                now_ms,
                peer.line.heard_ms,
                FLOW_CONSTANTS.silence_timeout_ms,
            )
        {
            lost.push((peer.connection, Loss::Silent));
        }
    }
    if let Some(watch) = &mut online.watch {
        watch.counted(now_ms);
    }
    for (connection, loss) in lost {
        host::lose(online, session, connection, loss);
    }
}

/// A client's side: the surrender that does not come back (R7.21),
/// keep-alives, and the host's silence or lateness.
fn client_pass(online: &mut Online, session: &mut Session) {
    let now_ms = session.now_ms;
    let Link::Client(link) = &mut online.link else {
        return;
    };
    // "Waits for it to come back (at most 2 s), then sends Leave and
    // closes."
    if link.leaving_at_ms.is_some_and(|at_ms| now_ms >= at_ms) {
        client::finish_leaving(online, session);
        return;
    }
    let Some(connection) = link.connection else {
        return;
    };
    if let Some(n) = link.line.ping_due(now_ms) {
        let from = link.slot.0;
        post::send(session, connection, &Message::Ping(wire::Ping { from, n }));
    }
    let heard_ms = link.line.heard_ms;
    let host_slot = Slot(0);
    let waited_for = match (snapshot(session), &mut online.watch) {
        (Some(snap), Some(watch)) if !snap.is_over() => {
            // "Every client observes the host in the same way, decides by
            // itself, and closes its connection." A host who is out is
            // observed too, for the one thing the match still waits on it
            // for: a `Phase` it owes (case 5; see `late_from`).
            let overdue = !snap.is_gone(host_slot)
                && observe(watch, &snap, session, host_slot, heard_ms, true);
            watch.counted(now_ms);
            if overdue {
                client::host_overdue(online, session);
                return;
            }
            snap.is_in(host_slot)
        }
        _ => false,
    };
    // Outside a match, and for a host who is out, the connection has the
    // limit of one without an allowance for anything else: 30 s of silence
    // close it (section 7.6). The connection to a host who is out is still
    // this client's one connection: when it closes, every other player is
    // gone for it.
    if !waited_for && passed(now_ms, heard_ms, FLOW_CONSTANTS.silence_timeout_ms) {
        client::host_silent(online, session);
    }
}
