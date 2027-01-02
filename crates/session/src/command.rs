//! The commands a session accepts and the reasons it refuses them (SPECS.md
//! sections 4.1 and 10).
//!
//! Plain data: this file has no behaviour but [`Command::owner`], which says
//! which module of the crate handles a command.

use protocol::message::{AiLevel, BattleSpeed, MatchSettings};
use sim::{LayoutId, Slot, UnitKind};

use crate::draft::{DraftEdit, EditRefusal};

/// Something the local player does that changes the lobby or the match: the
/// "What a player can do" column of section 4.1, as the controls of section
/// 10 ask for it.
///
/// A command is about the local player only; none names a slot to act for
/// (section 5.4, "The local player"). Moving the camera, inspecting a unit
/// and changing a client setting are not commands: they never reach the
/// session (CA4, ST5). Text in a command comes from a text field or the
/// clipboard and is not trusted (R5.5).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Command {
    /// Main menu, Host match (section 7.3): starts a session and opens the
    /// lobby with the local player in seat 0.
    Host {
        /// The display name, as the settings hold it at this moment (section
        /// 10.9: a changed name takes effect at the next hosting or joining).
        name: String,
    },
    /// Join panel, Connect (section 7.3): connects to an invite and, on
    /// `Welcome`, opens the lobby.
    Join {
        /// The text of the panel's field. The session reads it as an invite
        /// (R7.5); text that is not one is the first failure of section 7.3.
        invite: String,
        /// The display name, as for [`Command::Host`].
        name: String,
    },
    /// Join panel, Cancel (section 10.2): cancels a connection attempt.
    CancelJoin,
    /// Main menu, Play against the AI (section 4.3): opens the lobby with
    /// the AI in the second seat and no network session.
    PlayAgainstAi {
        /// The display name, shown in the local player's seat.
        name: String,
    },
    /// Section 10.2: the next key press or click clears the main menu's
    /// message line.
    DismissNotice,
    /// Section 12.11 (A142): the host's remembered match settings, as the
    /// settings file holds them. A lobby this client opens, and a lobby
    /// whose Mode changes, starts from them (section 4.4), and its new AI
    /// seats start at the remembered level (R19.2). The interface gives
    /// them before Host and Play against the AI.
    Remember(Box<RememberedSettings>),
    /// R22.12: whether the local player shares their matches, as the
    /// settings hold it (`share_matches`). The interface gives it when the
    /// program starts and whenever it changes. A lobby the local player
    /// hosts or joins from then on holds it in their seat, and in a lobby or
    /// a match the other players' games are told of a change (`SetShare`).
    /// Never refused.
    SetShares(bool),

    /// Lobby, Team entry (section 10.3): picks the entry 1 to 8 of section
    /// 12.6. Refused when another seat holds it.
    SetColour(u8),
    /// Lobby, Ready (section 10.3).
    SetReady(bool),
    /// Lobby, Own name (section 10.3, A190): the local player's new display
    /// name, as the field holds it. The owner of the lobby cleans it as it
    /// does a joiner's (R7.6).
    SetName(String),
    /// Lobby, Match settings (section 10.3): the host's edit. Changing a
    /// setting clears every ready (section 7.3).
    SetMatchSettings(MatchSettings),
    /// Lobby, Mode (sections 16.5 and 16.8): the host's choice of layout,
    /// which clears every ready like any setting. The lobby then has the
    /// seats of that layout: new seats are empty, AI seats beyond its seat
    /// count are removed, and a walls setting it does not allow becomes off.
    /// Refused for a layout the lobby does not offer and while a person
    /// sits in a seat the layout does not have:
    /// [`crate::view::LobbyView::can_choose_layout`] says so beforehand.
    /// Against the AI with no network every other seat is an AI again
    /// (section 16.4).
    SetLayout(LayoutId),
    /// Lobby, Start match (section 10.3): the host's, possible when every
    /// seat is filled and ready.
    StartMatch,
    /// Lobby, an empty seat (R16.9): the host of an online lobby puts an AI
    /// in it. Refused for a seat that is not empty, by a joiner, and in a
    /// lobby against the AI with no network (section 4.3).
    AddAi {
        /// The seat.
        slot: Slot,
    },
    /// Lobby, an AI's seat (R16.9): the host of an online lobby takes the
    /// AI out again, which leaves the seat empty.
    RemoveAi {
        /// The seat.
        slot: Slot,
    },
    /// Lobby, an AI seat's level (R19.2, section 10.3): whoever owns the
    /// lobby, the host or the player against the AI, gives the AI in
    /// `slot` the level Easy, Medium or Hard. Nobody's ready changes. A
    /// seat an AI is added to later starts at this level. Refused for a
    /// seat that holds no AI, for a level no lobby offers (the random
    /// builder, R19.1), and by a joiner.
    SetAiLevel {
        /// The seat.
        slot: Slot,
        /// The level.
        level: AiLevel,
    },

    /// Draft/ban (section 10.4): toggles a kind between normal and banned.
    /// A third pick is refused.
    ToggleBan(UnitKind),
    /// Draft/ban, Confirm bans (section 10.4).
    ConfirmBans,

    /// Build (section 10.5): one edit of the local player's draft plan
    /// (R8.25).
    Draft(DraftEdit),
    /// Build, Lock in (R8.28). After this the plan cannot change (R7.8).
    LockIn,

    /// Battle, the speed control (R7.18): the local player's chosen speed.
    SetSpeed(BattleSpeed),

    /// Round result, Continue (R7.22).
    Continue,

    /// Game over, Rematch (R7.16): asks for a rematch, or takes it back.
    SetRematch(bool),

    /// Section 4.1: in a match against the AI, opening the escape menu
    /// pauses the timers and the battle, and closing it resumes them. In an
    /// online match time keeps running, and this is refused.
    SetPaused(bool),
    /// Escape menu, Surrender (R7.21), after its confirmation.
    Surrender,
    /// Leaves the session for the main menu, doing what the state asks:
    /// "Leave" in the lobby (section 7.3; the host closes it for everyone);
    /// "Leave match" in a match, which is a surrender followed by leaving,
    /// or leaving only where R7.21 says so; "Main menu" on Game over.
    Leave,

    /// Chat (R7.15): sends a message. The session trims it, removes control
    /// characters, cuts it to the limit, turns the four shortcuts into their
    /// texts, and sends nothing when it is empty.
    SendChat(String),
    /// Chat (R7.15): mutes or unmutes another player, on this client only.
    SetMuted {
        /// The other player.
        slot: Slot,
        /// Muted or not.
        muted: bool,
    },
}

/// The module of this crate that handles a command (section 15.6, "One
/// package, one place").
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CommandOwner {
    /// [`crate::match_flow`]: everything a match against the AI
    /// also has. In an online session [`crate::online`] is shown the command
    /// first, because a joiner's lobby and surrender go through the host
    /// (sections 7.3 and R7.21).
    Match,
    /// [`crate::draft`]: the edits of the draft plan.
    Draft,
    /// [`crate::online`]: what exists only with a network
    /// session: hosting, joining, the notice a failed session leaves on the
    /// main menu, and chat (section 4.3: "There is no waiting, no allowance
    /// and no chat").
    Online,
}

impl Command {
    /// Which module handles this command. [`crate::Session::command`] routes
    /// by it.
    pub fn owner(&self) -> CommandOwner {
        match self {
            Command::Draft(_) => CommandOwner::Draft,
            Command::Host { .. }
            | Command::Join { .. }
            | Command::CancelJoin
            | Command::DismissNotice
            | Command::SendChat(_)
            | Command::SetMuted { .. } => CommandOwner::Online,
            Command::PlayAgainstAi { .. }
            | Command::Remember(_)
            | Command::SetShares(_)
            | Command::SetColour(_)
            | Command::SetReady(_)
            | Command::SetName(_)
            | Command::SetMatchSettings(_)
            | Command::SetLayout(_)
            | Command::StartMatch
            | Command::AddAi { .. }
            | Command::RemoveAi { .. }
            | Command::SetAiLevel { .. }
            | Command::ToggleBan(_)
            | Command::ConfirmBans
            | Command::LockIn
            | Command::SetSpeed(_)
            | Command::Continue
            | Command::SetRematch(_)
            | Command::SetPaused(_)
            | Command::Surrender
            | Command::Leave => CommandOwner::Match,
        }
    }
}

/// Why a command was not carried out. The interface says why (section 10);
/// the texts are in its text table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Refusal {
    /// The command does not apply in the session's state, or is not this
    /// player's to give: an edit after locking in, Start by a joiner, a
    /// pause in an online match.
    NotNow,
    /// The draft plan refused the edit (R8.25).
    Draft(EditRefusal),
    /// Section 10.4: a third ban; "You can ban 2".
    BanLimit,
    /// Section 10.3: another seat holds that team entry.
    ColourTaken,
    /// Section 10.3: the match cannot start yet.
    Start(StartBlocked),
    /// R7.21: the player cannot surrender now.
    Surrender(SurrenderBlocked),
}

/// Why the host cannot start the match (section 10.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StartBlocked {
    /// "Waiting for all seats to be filled".
    SeatsNotFilled,
    /// "Waiting for all players to be ready".
    NotAllReady,
}

/// Why the escape menu's Surrender is disabled (R7.21, section 10.10).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SurrenderBlocked {
    /// On the Result screen: "The round is being confirmed".
    RoundBeingConfirmed,
    /// The other player of a duel is gone, so the match is settled: "The
    /// other player has left".
    OtherPlayerLeft,
}

/// Section 12.11 (A142): the match settings a host last started a match
/// with, per mode: duel, free-for-all, round robin, in that order (the
/// order of [`RememberedSettings::index`]). `None` where none is
/// remembered. With them, the level the local player last gave an AI seat
/// (R19.2), as the settings file's `ai_level` holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RememberedSettings {
    /// The lobbies this client hosts online.
    pub online: [Option<MatchSettings>; 3],
    /// The lobbies against the AI.
    pub against_ai: [Option<MatchSettings>; 3],
    /// R19.2: the level a seat starts at when an AI is put in it, online
    /// and against the AI: Easy, Medium or Hard. Any other value is read
    /// as Medium.
    pub ai_level: AiLevel,
}

/// Nothing remembered: every lobby starts as section 4.4 says, and an AI
/// seat at Medium (R19.2).
impl Default for RememberedSettings {
    fn default() -> RememberedSettings {
        RememberedSettings {
            online: [None; 3],
            against_ai: [None; 3],
            ai_level: AiLevel::Medium,
        }
    }
}

impl RememberedSettings {
    /// The place of `layout` in each list: 0 duel, 1 free-for-all, 2 round
    /// robin; `None` for a layout no lobby offers.
    pub fn index(layout: LayoutId) -> Option<usize> {
        match layout {
            LayoutId::Duel => Some(0),
            LayoutId::Ffa4 => Some(1),
            LayoutId::Rr8 => Some(2),
            LayoutId::Test8 => None,
        }
    }
}
