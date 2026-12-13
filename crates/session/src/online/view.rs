//! The online part of the view (SPECS.md sections 7.3, 7.5, 7.6, 10.1 and
//! 10.11).

use sim::Slot;

use super::state::{Link, Online, Watch};
use crate::match_flow::{self, At, MatchSnap, Step, snapshot};
use crate::session::Session;
use crate::view::{
    Banner, BuildStage, ChatView, ConnectionStatus, HostingState, JoinState, OnlineView, SyncLine,
};

/// R7.14: "after a player has been late for 2 s, every client that observes
/// it shows the banner". Section 12.4 has no row for it.
const LATE_BANNER_AFTER_MS: u64 = 2_000;

/// Section 7.5: the sync line says "Waiting for the other player's check"
/// when another player's digests are more than this many ticks behind.
const CHECK_BEHIND_TICKS: u32 = 90;

/// What only an online session shows: hosting and joining in progress, the
/// invite, chat, the banner, the sync line and the connections. Called by
/// every [`Session::view`].
///
/// Without a network session it is the default, in which nothing is shown.
pub(crate) fn view(session: &Session) -> OnlineView<'_> {
    let online = &session.online;
    let hosting = match &online.link {
        Link::StartingHost { .. } => HostingState::Starting,
        _ if online.hosting_failed => HostingState::Failed,
        _ => HostingState::Idle,
    };
    let joining = match (&online.link, &online.join_failure) {
        (Link::Joining(_), _) => JoinState::Connecting,
        (_, Some(failed)) => JoinState::Failed {
            failure: failed.failure,
            host_version: failed.host_version.as_deref(),
        },
        (_, None) => JoinState::Idle,
    };
    let mut shown = OnlineView {
        hosting,
        joining,
        notice: online.notice,
        ..OnlineView::default()
    };
    // Everything else belongs to a session that exists.
    if online.local_slot().is_none() {
        return shown;
    }
    shown.invite = match &online.link {
        Link::Host(host) if match_flow::at(session) == At::Lobby => Some(host.invite.as_str()),
        _ => None,
    };
    shown.chat = Some(ChatView {
        lines: &online.chat.lines,
        muted: online.chat.muted,
    });
    shown.connections = connections(online);
    if let Some(watch) = &online.watch
        && let Some(snap) = snapshot(session)
    {
        shown.banner = banner(watch, &snap, session.now_ms);
        if shown.banner == Some(Banner::WaitingForOthers) {
            shown.waiting_for = waiting_for(watch, &snap);
        }
        if matches!(snap.step, Step::Build { .. }) && !watch.exchange.over {
            shown.locked_in = locked_in(watch, &snap);
        }
        shown.sync = sync_line(watch, &snap);
    }
    shown
}

/// This client's connections, in slot order (section 13.7): "a joiner has
/// one, to the host; the host has one per client".
fn connections(online: &Online) -> Vec<ConnectionStatus> {
    match &online.link {
        Link::Host(host) => {
            let mut statuses: Vec<ConnectionStatus> = host
                .seated()
                .map(|(slot, peer)| ConnectionStatus {
                    slot,
                    path: peer.line.path,
                    round_trip_ms: peer.line.round_trip_ms,
                })
                .collect();
            statuses.sort_by_key(|status| status.slot);
            statuses
        }
        Link::Client(client) if client.connection.is_some() => vec![ConnectionStatus {
            slot: Slot(0),
            path: client.line.path,
            round_trip_ms: client.line.round_trip_ms,
        }],
        _ => Vec::new(),
    }
}

/// The one line of waiting and connection news of a match screen (sections
/// 7.6 and 10.1). What costs the player most comes first: the own
/// connection, then a player the match waits on, then a player who is gone,
/// then the ordinary wait for the others' plans.
fn banner(watch: &Watch, snap: &MatchSnap, now_ms: u64) -> Option<Banner> {
    if watch.host_lost {
        return Some(Banner::ConnectionLost);
    }
    if !snap.is_over()
        && let Some((slot, allowance_left_ms)) = watch.waiting_for(now_ms, LATE_BANNER_AFTER_MS)
    {
        return Some(Banner::WaitingFor {
            slot,
            allowance_left_ms,
        });
    }
    if let Some(slot) = watch.gone_banner {
        return Some(Banner::Disconnected { slot });
    }
    // Section 4.1: "a banner says 'Waiting for the other player' until the
    // plans arrive".
    let waiting = match snap.step {
        Step::Ban {
            confirmed, shown, ..
        } => confirmed && !shown,
        Step::Build { stage, .. } => stage != BuildStage::Planning,
        Step::Battle { .. } | Step::Result { .. } | Step::Over => false,
    };
    waiting.then_some(Banner::WaitingForOthers)
}

/// Section 10.1 (Q321): whom the waiting line waits for: every other
/// person still in the match whose `Commit` has not arrived, or once every
/// commitment is in, whose `Reveal` has not. An AI sends neither (R16.9)
/// and a player who is out is never waited for (Q180).
fn waiting_for(watch: &Watch, snap: &MatchSnap) -> [bool; Slot::COUNT] {
    let exchange = &watch.exchange;
    let all_committed = exchange.all_committed(snap);
    let mut waiting = [false; Slot::COUNT];
    for player in &snap.players {
        let awaited = player.person
            && !player.out
            && player.slot != snap.local
            && if all_committed {
                !exchange.has_revealed(player.slot)
            } else {
                !exchange.has_committed(player.slot)
            };
        if let Some(flag) = waiting.get_mut(usize::from(player.slot.0)) {
            *flag = awaited;
        }
    }
    waiting
}

/// Section 16.8 (Q321): the people whose `Commit` of this build phase is
/// held, the local player's included once they have locked in.
fn locked_in(watch: &Watch, snap: &MatchSnap) -> [bool; Slot::COUNT] {
    let mut locked = [false; Slot::COUNT];
    for player in &snap.players {
        let held = player.person
            && !player.out
            && (watch.exchange.has_committed(player.slot)
                || (player.slot == snap.local && local_locked_in(snap)));
        if let Some(flag) = locked.get_mut(usize::from(player.slot.0)) {
            *flag = held;
        }
    }
    locked
}

/// Whether the local player has locked in the plan of this build phase.
fn local_locked_in(snap: &MatchSnap) -> bool {
    matches!(snap.step, Step::Build { stage, .. } if stage != BuildStage::Planning)
}

/// The sync line of the Battle screen, which stays up on the Result screen
/// (section 7.5).
fn sync_line(watch: &Watch, snap: &MatchSnap) -> Option<SyncLine> {
    let local_tick = match snap.step {
        Step::Battle { tick, .. } => Some(tick),
        Step::Result { .. } => None,
        Step::Ban { .. } | Step::Build { .. } | Step::Over => return None,
    };
    let battle = &watch.battle;
    if snap.current() != Some((battle.round, battle.attempt)) {
        return None;
    }
    // "'Results differ' from the first mismatch on."
    if snap.others_in().any(|player| battle.differed(player.slot)) {
        return Some(SyncLine::ResultsDiffer);
    }
    // "N being the latest tick at which every player's digest matched".
    let mut in_sync_tick: Option<u32> = None;
    for player in snap.others_in() {
        let digests = || {
            battle
                .from(player.slot)
                .map(|received| received.digest.tick)
        };
        // "More than 90 ticks behind the local battle", while it runs.
        if let Some(local_tick) = local_tick
            && !player.gone
            && local_tick.saturating_sub(digests().max().unwrap_or(0)) > CHECK_BEHIND_TICKS
        {
            return Some(SyncLine::WaitingForCheck);
        }
        let matched = battle
            .from(player.slot)
            .filter(|received| received.same == Some(true))
            .map(|received| received.digest.tick)
            .max();
        // A player who is gone sends no more: the line stays where it was.
        match matched {
            Some(tick) => in_sync_tick = Some(in_sync_tick.map_or(tick, |least| least.min(tick))),
            None if player.gone => {}
            None => return None,
        }
    }
    in_sync_tick.map(|tick| SyncLine::InSync { tick })
}
