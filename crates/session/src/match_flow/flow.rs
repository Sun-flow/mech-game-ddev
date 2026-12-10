//! The lobby and the match state machine (SPECS.md sections 4 and 7.4), and
//! the functions the rest of the crate calls into.
//!
//! Owned by package 21, which fills in every body in this file and chooses
//! the private fields of [`Flow`].
//!
//! The flow is the whole of a match for one client, written as if a network
//! were there: what the local client says goes into
//! `Session::outgoing` as the messages of section 7.2, and what other
//! players say comes in through [`receive`]. Against the AI the flow produces
//! the AI's nonce, commitment and plan itself and hands them to [`receive`]
//! "exactly as if they had arrived from another player" (section 4.3); in an
//! online match [`crate::online`] does the handing. Where the local client is
//! the host, or plays against the AI, the flow also paces the match: it
//! writes the host's `Lobby`, `Start` and `Phase` messages (R7.1, R7.7).
//!
//! Package 23 builds on this file once it is filled in: it may call anything
//! `pub(crate)` here and changes nothing here.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 21 fills them"
)]

use protocol::Message;
use protocol::match_file::{AttemptStatus, OutReason};
use protocol::message::AiBuilder;
use sim::{MatchState, Slot};

use crate::command::{Command, Refusal};
use crate::draft::DraftPlan;
use crate::session::Session;
use crate::view::Place;

#[cfg(test)]
mod tests;

/// The state of the lobby and the match of one client. Its default is a
/// session with no lobby and no match. Its private fields are package 21's.
#[derive(Debug, Default)]
pub(crate) struct Flow {
    _private: (),
}

/// What an edit of the draft plan works on (R8.25): the match state the plan
/// must stay valid against, and the local player's draft.
pub(crate) struct Planning<'a> {
    /// The match state (R8.17).
    pub(crate) match_state: &'a MatchState,
    /// The local player's draft plan of this round.
    pub(crate) draft: &'a mut DraftPlan,
}

/// Carries out one command whose owner is the match
/// ([`crate::CommandOwner::Match`]), or refuses it: the lobby's (colour,
/// ready, match settings, start), the ban phase's, lock-in, the battle
/// speed, Continue, rematch, pause, surrender and leaving, and "Play against
/// the AI". Called by [`Session::command`] unless [`crate::online`] took the
/// command.
pub(crate) fn command(session: &mut Session, command: Command) -> Result<(), Refusal> {
    todo!()
}

/// Section 13.5: starts a match between two AI seats, each with its own
/// builder, with no person in it. Called by
/// [`Session::start_ai_only_match`].
pub(crate) fn start_ai_only_match(
    session: &mut Session,
    builders: [AiBuilder; 2],
) -> Result<(), Refusal> {
    todo!()
}

/// Opens the lobby of an online session the local client hosts, with the
/// host in seat 0 under `name` (section 7.3). [`crate::online`] calls it
/// once hosting has started.
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn open_online_lobby(session: &mut Session, name: &str) {
    todo!()
}

/// Seats a player who said `Hello` to the host's lobby: the lowest empty
/// slot and the lowest free colour entry (R7.6). Answers the slot, which
/// [`crate::online`] puts in `Welcome` and ties to the connection, or `None`
/// when no seat is empty. Whether the joiner is let in at all (version,
/// match already started) is checked by [`crate::online`] before the call.
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn seat_joiner(session: &mut Session, name: &str) -> Option<Slot> {
    todo!()
}

/// Section 5.4, steps 2 and 3: advances the state machine and its timers to
/// `Session::now_ms`, lets an AI seat act (section 8.12), and runs the
/// battle ticks that are due. Called once by every [`Session::update`],
/// after what arrived was handed in.
pub(crate) fn advance(session: &mut Session) {
    todo!()
}

/// Handles one message that changes the lobby or the match, as arrived from
/// the player in its `from` (R7.4). The flow calls it for an AI seat's
/// messages (section 4.3); [`crate::online`] calls it for another client's,
/// after the checks of R7.3, R7.4 and R7.19 and at the moment the message is
/// due (R7.19, "Kept"). A message the flow has no use for is ignored.
#[allow(dead_code, reason = "called from package 21 on")]
pub(crate) fn receive(session: &mut Session, message: &Message) {
    todo!()
}

/// Tells the flow how the confirmation of the current round and attempt
/// ended (section 7.5): verified, not verified (R7.12) or not confirmed
/// (R7.13). The Result screen's clock starts, and what follows is the Result
/// row of section 4.1: life points change only when verified. Against the
/// AI the flow settles a round itself when its battle ends (section 4.3).
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn settle_round(session: &mut Session, status: AttemptStatus) {
    todo!()
}

/// Tells the flow that a player is gone (section 7.6): their connection
/// closed, their waiting allowance ran out, or the host said so. The flow
/// applies the forfeit rule of section 4.1 for the state it is in: at once
/// in Ban, Build and Reveal; at the end of the Result screen, unless that
/// round already settled the match. `reason` is what the match file and the
/// `forfeit` event record.
#[allow(dead_code, reason = "called from package 23 on")]
pub(crate) fn player_gone(session: &mut Session, slot: Slot, reason: OutReason) {
    todo!()
}

/// The draft plan and the match state it is edited against, while the local
/// player may edit: in a build phase, before locking in (section 4.1).
/// `None` in every other state.
pub(crate) fn planning(session: &mut Session) -> Option<Planning<'_>> {
    todo!()
}

/// Where the session is, with what its screens show: everything of the view
/// but [`crate::view::OnlineView`].
pub(crate) fn view(session: &Session) -> Place<'_> {
    todo!()
}
