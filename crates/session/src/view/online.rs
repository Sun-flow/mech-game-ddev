//! What only an online session shows (SPECS.md sections 7.3, 7.5, 7.6, 10.1,
//! 10.2, 10.11 and 13.7).

use protocol::PathKind;
use protocol::event::JoinFailure;
use sim::Slot;

/// What an online session adds to the view. The default is a session with no
/// network: against the AI, and at the main menu before hosting or joining.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OnlineView<'a> {
    /// Hosting from the main menu (section 7.3).
    pub hosting: HostingState,
    /// Joining from the Join panel (section 7.3).
    pub joining: JoinState<'a>,
    /// The main menu's message line when the player was just brought back
    /// there (section 10.2): [`JoinFailure::Closed`] is "The host closed the
    /// lobby." and [`JoinFailure::Lost`] is "Connection lost.". Cleared by
    /// [`crate::Command::DismissNotice`].
    pub notice: Option<JoinFailure>,
    /// The invite text, on the host of an online lobby (R7.5). The lobby
    /// draws it as the Join panel draws its field: in the monospace font, in
    /// the accent colour, at heading size, on an underline, wrapped onto a
    /// second line where it does not fit (sections 10.2 and 10.3).
    pub invite: Option<&'a str>,
    /// Chat, in the lobby and in every state of an online match (NE7).
    pub chat: Option<ChatView<'a>>,
    /// The one line of waiting and connection news at the top centre of
    /// every match screen (section 10.1).
    pub banner: Option<Banner>,
    /// While the banner waits for the others' plans: the people it waits
    /// for, by slot, so that a larger match's banner can name them
    /// (section 10.1, Q321). Every other player still in the match whose
    /// `Commit`, or once every commitment is in whose `Reveal`, has not
    /// arrived; never the local player, an AI or a player who is out.
    pub waiting_for: [bool; Slot::COUNT],
    /// In an online build phase, the people whose `Commit` is held, by slot,
    /// the local player's included: the Build screen's standings mark them
    /// "locked in" (section 16.8, Q321).
    pub locked_in: [bool; Slot::COUNT],
    /// The sync line of the Battle screen (section 7.5).
    pub sync: Option<SyncLine>,
    /// This client's connections, for the debug overlay (section 13.7): a
    /// joiner has one, to the host; the host has one per client.
    pub connections: Vec<ConnectionStatus>,
}

/// Hosting from the main menu (sections 7.3 and 10.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum HostingState {
    /// Not hosting, or the lobby is open.
    #[default]
    Idle,
    /// The session is being started.
    Starting,
    /// "Could not start a session. Check your connection.", with Retry.
    Failed,
}

/// Joining from the Join panel (sections 7.3 and 10.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum JoinState<'a> {
    /// No attempt, or the lobby is open.
    #[default]
    Idle,
    /// "Connecting...", with Cancel.
    Connecting,
    /// A failure that leaves the player on the Join panel, with its message
    /// (the table of section 7.3): an invalid invite, an unreachable host, a
    /// version difference, a full match, a match that already started.
    Failed {
        /// Which failure.
        failure: JoinFailure,
        /// The host's game version, for the version message; `None` when the
        /// host gave none ("another version").
        host_version: Option<&'a str>,
    },
}

/// The banner line of the match screens (section 10.1, section 7.6).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Banner {
    /// "Waiting for the other player".
    WaitingForOthers,
    /// "Waiting for NAME (0:43)": a player has been late for 2 s (R7.14).
    /// It replaces the former while a player is late.
    WaitingFor {
        /// The late player.
        slot: Slot,
        /// What is left of their waiting allowance, in milliseconds.
        allowance_left_ms: u32,
    },
    /// "NAME disconnected".
    Disconnected {
        /// The player who is gone.
        slot: Slot,
    },
    /// "Connection lost": this client's connection to the host closed.
    ConnectionLost,
}

/// The sync line of the Battle screen (section 7.5). The battle never pauses
/// for any of these.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SyncLine {
    /// "In sync (tick N)".
    InSync {
        /// The latest tick at which every player's digest matched.
        tick: u32,
    },
    /// "Waiting for the other player's check": another player's digests are
    /// more than 90 ticks behind the local battle.
    WaitingForCheck,
    /// "Results differ": from the first mismatch on.
    ResultsDiffer,
}

/// Chat (section 10.11).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChatView<'a> {
    /// The last 50 messages, oldest first. A muted player's messages are not
    /// among them (R7.15).
    pub lines: &'a [ChatLine],
    /// Per slot, whether the local player has muted that player. A mute
    /// lasts as long as the session with that player and is not saved. The
    /// Mute button of a muted player is drawn pressed in, with its speaker
    /// slashed and in the warning colour, and its tooltip reads "Unmute
    /// NAME"; the player's name is marked "muted".
    pub muted: [bool; Slot::COUNT],
}

/// One chat message. Chat text is never written to a log, a match file or a
/// report (R7.15).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ChatLine {
    /// The sender.
    pub from: Slot,
    /// The text as it is shown.
    pub text: String,
    /// When it arrived (or was sent), on the clock of
    /// [`crate::Session::update`]: a closed chat shows it for 8 s.
    pub at_ms: u64,
}

/// One connection of this client, for the debug overlay (section 13.7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ConnectionStatus {
    /// The player at the other end.
    pub slot: Slot,
    /// Direct or relayed.
    pub path: PathKind,
    /// The round trip of the last `Ping` that was answered (section 7.6), in
    /// milliseconds.
    pub round_trip_ms: Option<u32>,
}
