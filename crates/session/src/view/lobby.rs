//! The lobby (SPECS.md sections 4.1, 7.3 and 10.3).

use protocol::message::LobbyState;
use sim::Slot;

use super::PlayMode;
use crate::command::StartBlocked;

/// The Lobby state: the seats, the match settings and whether the match can
/// start.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LobbyView<'a> {
    /// Online, or against the AI (then seat 1 is the AI and there is no
    /// invite).
    pub mode: PlayMode,
    /// The local player's slot. Slot 0 is the host, who edits the match
    /// settings and starts the match.
    pub local_slot: Slot,
    /// The lobby as it stands: the layout, the match settings and one seat
    /// per seat of the layout in slot order, each with its kind, name, team
    /// entry and ready flag. On a joiner these are the host's values. A name
    /// is as it is shown: never longer than 24 characters (a longer one is
    /// refused on arrival, R7.3), control characters removed (section
    /// 10.1); an empty one is shown as "Player" and the slot number
    /// plus 1.
    pub lobby: &'a LobbyState,
    /// Whether Start is possible, or the reason it is disabled (section
    /// 10.3). It is the host's button; a joiner is not shown it.
    pub start: Result<(), StartBlocked>,
}
