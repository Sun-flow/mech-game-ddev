//! What the network side asks the match flow (SPECS.md sections 7.5 to 7.7,
//! R7.7, R7.19 and R7.21): single facts about where the lobby or the match
//! stands, each answered from the flow's own state and not from the view
//! the screens are shown (Q288).

use protocol::message::{LobbyState, PhaseKind, SeatKind};
use protocol::{EventContext, MatchId};
use sim::Slot;

use super::Stage;
use super::game::first_phase;
use crate::session::Session;

/// The top of the state machine of section 4.1: where the session is,
/// without what is in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum At {
    /// No lobby and no match.
    Menu,
    /// The Lobby state.
    Lobby,
    /// Every state from Ban to Game over.
    Match {
        /// Whether the match is on Game over.
        over: bool,
    },
}

/// Where the session is.
pub(crate) fn at(session: &Session) -> At {
    match &session.flow.stage {
        Stage::Menu => At::Menu,
        Stage::Lobby(_) => At::Lobby,
        Stage::Match(game) => At::Match {
            over: game.is_over(),
        },
    }
}

/// R7.21: whether every other player still in the match the session is in
/// is gone, which settles a duel: "the other player has left". `false`
/// outside a match.
pub(crate) fn others_are_gone(session: &Session) -> bool {
    matches!(&session.flow.stage, Stage::Match(game) if game.others_are_gone())
}

/// R7.7: the one `Phase` of the host, as (round, attempt, phase), that
/// follows from the state of the match the session is in, if one does.
/// `None` outside a match.
pub(crate) fn phase_that_follows(session: &Session) -> Option<(u32, u8, PhaseKind)> {
    match &session.flow.stage {
        Stage::Match(game) => game.phase_that_follows(),
        Stage::Menu | Stage::Lobby(_) => None,
    }
}

/// R7.7 for a player who is out: whether the local player of the match the
/// session is in is out and `asked`, as (round, attempt, phase), is a later
/// phase than the one this client is in. `false` outside a match.
pub(crate) fn out_player_may_follow(session: &Session, asked: (u32, u8, PhaseKind)) -> bool {
    matches!(&session.flow.stage, Stage::Match(game) if game.out_player_may_follow(asked))
}

/// Section 13.2: the context of an event written now, where the session
/// is: inside a match, the match; inside a round, also the round and the
/// attempt. Empty outside a match.
pub(crate) fn context(session: &Session) -> EventContext {
    match &session.flow.stage {
        Stage::Match(game) => game.context(),
        Stage::Menu | Stage::Lobby(_) => EventContext::default(),
    }
}

/// Section 7.3 and R7.7, on a joiner in the lobby: the first `Phase` of the
/// host's `Start` that arrived, as (round, attempt, phase), until it
/// arrives and the match begins: "(0, 0, ban) with draft/ban on, otherwise
/// (1, 0, build)", or the round of the situation this client was told
/// (section 13.11). `None` when no `Start` arrived in the lobby the session
/// is in, and outside a lobby.
pub(crate) fn first_phase_awaited(session: &Session) -> Option<(u32, u8, PhaseKind)> {
    match &session.flow.stage {
        Stage::Lobby(lobby) => {
            let situation = session.flow.next_situation.as_ref();
            lobby.starting.map(|_| first_phase(&lobby.state, situation))
        }
        Stage::Menu | Stage::Match(_) => None,
    }
}

/// The lobby the session is in, as it stands: on the client that owns it
/// its own, on a joiner the host's values (section 7.3). `None` outside a
/// lobby.
pub(crate) fn lobby_state(session: &Session) -> Option<&LobbyState> {
    match &session.flow.stage {
        Stage::Lobby(lobby) => Some(&lobby.state),
        Stage::Menu | Stage::Match(_) => None,
    }
}

/// Whether a person sits in `slot`, in the lobby or in the match the
/// session is in.
pub(crate) fn has_person(session: &Session, slot: Slot) -> bool {
    match &session.flow.stage {
        Stage::Menu => false,
        Stage::Lobby(lobby) => lobby
            .state
            .seats
            .iter()
            .any(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Person),
        Stage::Match(game) => game
            .player(slot)
            .is_some_and(|player| player.kind == SeatKind::Person),
    }
}

/// The match ID of the match the session is in, from its `Start` (section
/// 7.3). `None` outside a match.
pub(crate) fn match_id(session: &Session) -> Option<MatchId> {
    match &session.flow.stage {
        Stage::Match(game) => Some(game.match_id),
        Stage::Menu | Stage::Lobby(_) => None,
    }
}
