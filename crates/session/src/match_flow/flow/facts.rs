//! What the network side asks the match flow (SPECS.md sections 7.5 to 7.7,
//! R7.7, R7.19 and R7.21): single facts about where the lobby or the match
//! stands, each answered from the flow's own state and not from the view
//! the screens are shown (Q288).

use super::Stage;
use crate::session::Session;

/// R7.21: whether every other player still in the match the session is in
/// is gone, which settles a duel: "the other player has left". `false`
/// outside a match.
pub(crate) fn others_are_gone(session: &Session) -> bool {
    matches!(&session.flow.stage, Stage::Match(game) if game.others_are_gone())
}
