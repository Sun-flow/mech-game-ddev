//! The state of the network side of a session (SPECS.md section 7).
//!
//! Owned by package 23, which chooses the private fields of [`Online`].
//!
//! | File | Holds |
//! | --- | --- |
//! | `state.rs` | The session with the network: hosting, joining, connections, chat |
//! | `state/snapshot.rs` | Where the match flow stands, as the network side reads it |
//! | `state/watch.rs` | What is kept about the match in flight: who committed and revealed, the digests, what is kept until it is due, each player's waiting allowance |

use net::ConnectionId;
use protocol::PathKind;
use protocol::event::JoinFailure;
use protocol::message::{LobbyState, PhaseKind, SeatKind};
use sim::Slot;

use crate::constants::FLOW_CONSTANTS;
use crate::view::ChatLine;

mod snapshot;
mod watch;

#[cfg(test)]
pub(super) use snapshot::PlayerSnap;
pub(super) use snapshot::{MatchSnap, Stage, Step, snapshot};
pub(super) use watch::{Battle, BoardDigests, Lateness, Received, Watch};

/// Section 10.11: chat shows the last 50 messages.
const CHAT_LINES_SHOWN: usize = 50;

/// How many keep-alives without an answer are remembered: enough to measure
/// a round trip of many seconds.
const PINGS_REMEMBERED: usize = 16;

/// What the network side keeps: the hosting or joining in progress, the
/// connections and whose they are, what is kept until it is due (R7.19),
/// the digests received, each player's waiting allowance, chat and mutes.
/// Its default is a session with no network: nothing hosted, nothing joined.
#[derive(Debug, Default)]
pub(crate) struct Online {
    /// The session with the network, if there is one.
    pub(super) link: Link,
    /// Whether the last attempt to host could not start (section 7.3).
    pub(super) hosting_failed: bool,
    /// The failure the Join panel shows (section 7.3).
    pub(super) join_failure: Option<JoinFailed>,
    /// The main menu's message line (section 10.2).
    pub(super) notice: Option<JoinFailure>,
    /// How many answers to `Connect` are still on their way for attempts
    /// that were cancelled: each is closed when it arrives.
    pub(super) cancelled_connects: u32,
    /// Chat and mutes (R7.15). They last as long as the session.
    pub(super) chat: Chat,
    /// What is kept about the match in flight; `None` outside a match.
    pub(super) watch: Option<Watch>,
}

impl Online {
    /// Whether there is no network session and none is being made.
    pub(super) fn is_off(&self) -> bool {
        matches!(self.link, Link::Off)
    }

    /// The network session is over: the connections, the chat and the
    /// match in flight are forgotten. What the main menu shows stays.
    pub(super) fn go_offline(&mut self) {
        self.link = Link::Off;
        self.chat = Chat::default();
        self.watch = None;
    }

    /// The local player's slot in the session, if there is one.
    pub(super) fn local_slot(&self) -> Option<Slot> {
        match &self.link {
            Link::Host(_) => Some(Slot(0)),
            Link::Client(client) => Some(client.slot),
            Link::Off | Link::StartingHost { .. } | Link::Joining(_) => None,
        }
    }
}

/// A failure of joining that leaves the player on the Join panel.
#[derive(Debug)]
pub(super) struct JoinFailed {
    /// Which failure.
    pub(super) failure: JoinFailure,
    /// The host's game version, when the host gave one.
    pub(super) host_version: Option<String>,
}

/// The session with the network (section 7.1): none, one being made, the
/// host's side of the star or a client's.
#[derive(Debug, Default)]
pub(super) enum Link {
    /// No session.
    #[default]
    Off,
    /// "Host match" was pressed and the transport has not answered.
    StartingHost {
        /// The host's display name.
        name: String,
    },
    /// This client hosts.
    Host(Host),
    /// This client is joining: connecting, or waiting for `Welcome`.
    Joining(Joining),
    /// This client joined: `Welcome` arrived.
    Client(Client),
}

/// The host's side: one connection per client.
#[derive(Debug)]
pub(super) struct Host {
    /// The invite text (R7.5).
    pub(super) invite: String,
    /// The connections, in the order they came.
    pub(super) peers: Vec<Peer>,
}

impl Host {
    /// The connections that have a seat, with their slots.
    pub(super) fn seated(&self) -> impl Iterator<Item = (Slot, &Peer)> {
        self.peers
            .iter()
            .filter_map(|peer| Some((peer.slot?, peer)))
    }
}

/// One connection of the host.
#[derive(Debug)]
pub(super) struct Peer {
    /// The connection.
    pub(super) connection: ConnectionId,
    /// The player's slot, once `Hello` was answered with `Welcome`.
    pub(super) slot: Option<Slot>,
    /// When the connection came up: `Hello` is due 10 s later (R7.6).
    pub(super) opened_ms: u64,
    /// What is known about the connection.
    pub(super) line: Line,
    /// When this player's chat messages of the last 10 s arrived (R7.15).
    pub(super) chat_ms: Vec<u64>,
}

/// A connection attempt (section 7.3).
#[derive(Debug)]
pub(super) struct Joining {
    /// The display name `Hello` carries.
    pub(super) name: String,
    /// When Connect was pressed: the attempt gives up 20 s later.
    pub(super) started_ms: u64,
    /// The connection, once the transport named it.
    pub(super) connection: Option<ConnectionId>,
    /// A connection that came up before the transport's answer named it.
    pub(super) early: Option<(ConnectionId, PathKind)>,
}

/// A client's side: its one connection, to the host.
#[derive(Debug)]
pub(super) struct Client {
    /// The connection; `None` once it closed, which leaves the client alone
    /// in its match.
    pub(super) connection: Option<ConnectionId>,
    /// The local player's slot, from `Welcome`.
    pub(super) slot: Slot,
    /// What is known about the connection.
    pub(super) line: Line,
    /// The first `Phase` that follows the `Start` that arrived (R7.7),
    /// until it arrives.
    pub(super) starting: Option<(u32, u8, PhaseKind)>,
    /// Whether the host said this client is gone: the close that follows
    /// is expected (section 7.6).
    pub(super) told_gone: bool,
    /// R7.21: while "Leave match" waits for its surrender to come back, the
    /// time at which it stops waiting.
    pub(super) leaving_at_ms: Option<u64>,
}

/// What both ends keep about a connection: when it was last heard, and the
/// keep-alive (section 7.6).
#[derive(Debug)]
pub(super) struct Line {
    /// Direct or relayed.
    pub(super) path: PathKind,
    /// When something last arrived on it.
    pub(super) heard_ms: u64,
    /// When the next `Ping` is due.
    next_ping_ms: u64,
    /// The `n` of the next `Ping`.
    next_n: u32,
    /// The pings not answered yet, with the time each was sent.
    unanswered: Vec<(u32, u64)>,
    /// The round trip of the last `Ping` that was answered.
    pub(super) round_trip_ms: Option<u32>,
}

impl Line {
    /// A connection on which `Welcome` travels at `now_ms`: "from Welcome
    /// on, each side of a connection sends Ping every 2 s".
    pub(super) fn open(path: PathKind, now_ms: u64) -> Line {
        Line {
            path,
            heard_ms: now_ms,
            next_ping_ms: now_ms.saturating_add(u64::from(FLOW_CONSTANTS.keep_alive_ms)),
            next_n: 0,
            unanswered: Vec::new(),
            round_trip_ms: None,
        }
    }

    /// The `n` of the `Ping` to send now, if one is due.
    pub(super) fn ping_due(&mut self, now_ms: u64) -> Option<u32> {
        if now_ms < self.next_ping_ms {
            return None;
        }
        let interval = u64::from(FLOW_CONSTANTS.keep_alive_ms);
        self.next_ping_ms = self.next_ping_ms.saturating_add(interval);
        if self.next_ping_ms <= now_ms {
            // The clock jumped: one keep-alive, not one per interval missed.
            self.next_ping_ms = now_ms.saturating_add(interval);
        }
        let n = self.next_n;
        self.next_n = self.next_n.wrapping_add(1);
        if self.unanswered.len() >= PINGS_REMEMBERED {
            self.unanswered.remove(0);
        }
        self.unanswered.push((n, now_ms));
        Some(n)
    }

    /// A `Pong` with this `n` arrived: the round trip of that `Ping`.
    pub(super) fn answered(&mut self, n: u32, now_ms: u64) {
        let Some(index) = self.unanswered.iter().position(|(sent, _)| *sent == n) else {
            return;
        };
        let (_, sent_ms) = self.unanswered.remove(index);
        self.round_trip_ms =
            Some(u32::try_from(now_ms.saturating_sub(sent_ms)).unwrap_or(u32::MAX));
        // An older one that was never answered will not be.
        self.unanswered.retain(|(_, at_ms)| *at_ms > sent_ms);
    }
}

/// Chat (R7.15): the lines shown, the mutes, and the local sender's rate.
#[derive(Debug, Default)]
pub(super) struct Chat {
    /// The last 50 messages, oldest first.
    pub(super) lines: Vec<ChatLine>,
    /// Per slot, whether the local player muted that player.
    pub(super) muted: [bool; Slot::COUNT],
    /// When the local player's messages of the last 10 s were sent.
    pub(super) sent_ms: Vec<u64>,
}

impl Chat {
    /// Shows a message, unless its sender is muted or nothing of it is
    /// left: "a muted player's messages are dropped on arrival".
    pub(super) fn show(&mut self, from: Slot, text: &str, now_ms: u64) {
        let muted = self
            .muted
            .get(usize::from(from.0))
            .copied()
            .unwrap_or(false);
        let text = clean_chat(text);
        if muted || text.is_empty() {
            return;
        }
        if self.lines.len() >= CHAT_LINES_SHOWN {
            self.lines.remove(0);
        }
        self.lines.push(ChatLine {
            from,
            text,
            at_ms: now_ms,
        });
    }

    /// Section 10.11: "A mute lasts as long as the session with that
    /// player": the session with the player in `slot` is over, so nobody in
    /// that seat is muted.
    pub(super) fn unmute(&mut self, slot: Slot) {
        if let Some(muted) = self.muted.get_mut(usize::from(slot.0)) {
            *muted = false;
        }
    }

    /// Section 10.11 on a client, where the host's `Lobby` says who left
    /// (section 7.6): ends the mute of every seat that no longer holds the
    /// player it held `before`, because `lobby` shows it empty or shows
    /// another player in it. A player is the same while the name the host
    /// gave the seat is; on the way back from a match (R7.16) the seats are
    /// the same, and whoever was gone was named by `Gone`.
    pub(super) fn end_mutes_of_players_who_left(&mut self, before: &Stage, lobby: &LobbyState) {
        let stays = |slot: u8| {
            lobby.seats.iter().any(|seat| {
                seat.slot == slot
                    && seat.kind == SeatKind::Person
                    && match before {
                        Stage::Menu => false,
                        Stage::Lobby(old) => old.seats.iter().any(|held| {
                            held.slot == slot
                                && held.kind == SeatKind::Person
                                && held.name == seat.name
                        }),
                        Stage::Match(_) => before.has_person(Slot(slot)),
                    }
            })
        };
        for (slot, muted) in (0u8..).zip(&mut self.muted) {
            if *muted && !stays(slot) {
                *muted = false;
            }
        }
    }
}

/// R7.15: a chat message as it is sent and shown: control characters
/// removed, trimmed, the four shortcuts "typed alone" turned into their
/// texts, and cut to 200 characters. Empty when nothing is left: "an empty
/// message is not sent".
pub(super) fn clean_chat(text: &str) -> String {
    let stripped: String = text.chars().filter(|c| !c.is_control()).collect();
    let trimmed = match stripped.trim() {
        "/gg" => "GG",
        "/gl" => "Good Luck!",
        "/nice" => "Nice!",
        "/wow" => "Wow!",
        other => other,
    };
    let most = usize::try_from(FLOW_CONSTANTS.chat_max_chars).unwrap_or(usize::MAX);
    let cut: String = trimmed.chars().take(most).collect();
    cut.trim_end().to_string()
}

/// R7.15: "5 in any 10 s". Whether one more message at `now_ms` is within
/// the limit of the sender whose earlier messages were at `times_ms`; if so
/// it is counted.
pub(super) fn within_chat_rate(times_ms: &mut Vec<u64>, now_ms: u64) -> bool {
    let window = u64::from(FLOW_CONSTANTS.chat_rate_window_ms);
    times_ms.retain(|at_ms| now_ms.saturating_sub(*at_ms) < window);
    let most = usize::try_from(FLOW_CONSTANTS.chat_rate_messages).unwrap_or(usize::MAX);
    if times_ms.len() >= most {
        return false;
    }
    times_ms.push(now_ms);
    true
}

/// R7.6 and section 7.2: a display name as its sender sends it: control
/// characters removed, trimmed, at most 24 characters.
pub(super) fn clean_name(text: &str) -> String {
    let most = usize::try_from(FLOW_CONSTANTS.display_name_max_chars).unwrap_or(usize::MAX);
    let stripped: String = text.chars().filter(|c| !c.is_control()).collect();
    let cut: String = stripped.trim().chars().take(most).collect();
    cut.trim_end().to_string()
}
