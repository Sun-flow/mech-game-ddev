//! The commands of hosting, joining and chat, and the first look at a
//! command of the match (SPECS.md sections 7.3, 7.9 and R7.21).
//!
//! Owned by package 23, which fills in every body in this file.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 23 fills them"
)]

use crate::command::{Command, Refusal};
use crate::session::Session;

/// Carries out one command whose owner is the network side
/// ([`crate::CommandOwner::Online`]): Host, Join, Cancel, dismissing the
/// main menu's notice, sending a chat message, and muting. Called by [`Session::command`].
pub(crate) fn command(session: &mut Session, command: Command) -> Result<(), Refusal> {
    todo!()
}

/// The first look at a command of the match. `Some` when the network side
/// handles it in place of the match flow, with its answer: a joiner's colour
/// and ready go to the host, who owns the lobby (section 7.3); a joiner's
/// surrender takes effect when it comes back from the host, and leaving a
/// match is a surrender, a wait and a `Leave` (R7.21). `None` leaves the
/// command to the match flow, which is every command when there is no
/// network session.
///
/// Empty until package 23 fills it: it takes no command.
pub(crate) fn intercept(session: &mut Session, command: &Command) -> Option<Result<(), Refusal>> {
    None
}
