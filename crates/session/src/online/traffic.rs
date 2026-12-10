//! What arrived from the transport, and what goes out to it (SPECS.md
//! sections 5.4, 7.1 to 7.3 and 7.5 to 7.7).
//!
//! Owned by package 23, which fills in every body in this file.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 23 fills them"
)]

use crate::output::TransportInput;
use crate::session::Session;

/// Section 5.4, step 2, coming in: takes what arrived from the transport, in
/// order. Bytes from the network are never trusted and never panic (R5.5): a
/// message that fails R7.3, R7.4 or R7.19 closes its connection with the
/// right code and is logged. A message that is due is handed to the match
/// flow; one that is early is kept (R7.19); the host relays (R7.20). Called
/// first by every [`Session::update`].
///
/// Empty until package 23 fills it: without a network session nothing
/// arrives.
pub(crate) fn receive(session: &mut Session, arrived: Vec<TransportInput>) {}

/// Section 5.4, step 2, going out: turns the messages the match flow wrote
/// into `Session::outgoing` during this update into transport requests, and
/// does what only time brings about on the network side: keep-alives, the
/// waiting allowance of late players, connections that stay silent (section
/// 7.6). Called last by every [`Session::update`], which then empties the
/// list.
///
/// Empty until package 23 fills it: without a network session nobody
/// listens.
pub(crate) fn send(session: &mut Session) {}

#[cfg(test)]
mod tests;
