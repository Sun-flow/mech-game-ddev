//! The lobby and the match state machine for one client, headless (SPECS.md
//! sections 4, 5 and 7).
//!
//! A [`Session`] takes messages, the current time and a random source as
//! input, steps the battle, and produces messages, game events, presentation
//! events, the match file's contents, and a view of the match for the
//! interface (section 5.1). It never calls the transport, reads a clock or
//! draws a random number of its own (R5.2, R5.3): `game`, the harness and the
//! tests hand all three in.
//!
//! Only this crate knows which slot is the local player's (section 5.4, "The
//! local player"). Game rules, messages and files never say it; the
//! presentation asks the view.
//!
//! # How the modules meet
//!
//! Each module's file says what it holds. Against the AI there is no network
//! session (section 4.3), so everything a match needs is in [`match_flow`].
//! In an online match [`online`] stands between the transport and the match
//! flow: it turns what arrived into messages for the flow, and the messages
//! the flow says into transport requests.
//! [`replay`] rebuilds a match from its match file, for the replay in the
//! game and for [`report`]'s re-run (section 13.3).
//! [`sandbox`] stands beside all of them: a board the player edits and its
//! battles, which no match touches (section 23).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod command;
mod constants;
pub mod draft;
pub mod match_flow;
pub(crate) mod online;
mod output;
mod random;
pub mod replay;
pub mod report;
pub mod sandbox;
mod session;
pub mod view;

/// The crate's items under the names the shared test table reads them by.
#[cfg(test)]
mod api {
    pub(crate) use crate::Command;
    pub(crate) use crate::Output;
    pub(crate) use crate::PresentationEvent;
    pub(crate) use crate::RandomSource;
    pub(crate) use crate::Refusal;
    pub(crate) use crate::ReportRequest;
    pub(crate) use crate::Session;
    pub(crate) use crate::SessionConfig;
    pub(crate) use crate::TransportInput;
    pub(crate) use crate::TransportRequest;
    pub(crate) use crate::draft;
    pub(crate) use crate::replay;
    pub(crate) use crate::view;
}
/// The table and helpers of `tests/support`, for the tests inside the crate.
#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;

pub use command::Command;
pub use command::CommandOwner;
pub use command::Refusal;
pub use command::RememberedSettings;
pub use command::StartBlocked;
pub use command::SurrenderBlocked;
pub use constants::FLOW_CONSTANTS;
pub use draft::DraftEdit;
pub use draft::DraftPlan;
pub use draft::EditRefusal;
pub use output::Output;
pub use output::PresentationEvent;
pub use output::TransportInput;
pub use output::TransportRequest;
pub use random::RandomSource;
pub use report::ReportRequest;
pub use session::Session;
pub use session::SessionConfig;
