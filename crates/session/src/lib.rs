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
//! # Modules and the packages that own them
//!
//! Section 15.6 gives each work package its own modules, so that two packages
//! never edit the same file. Package 2 wrote every public type and signature,
//! and the command handling, the update and the view of [`Session`] as calls
//! into one function per module. Each later package fills in the bodies of
//! its own files and changes nothing outside them; it may add private
//! submodules beneath a file it owns. An interface changes only in a pull
//! request of its own.
//!
//! | Module | Holds | Package |
//! | --- | --- | --- |
//! | `session`, `command`, `output`, `random`, `constants` | The interface: the session and its three entry points, the commands and their refusals, what an update takes and returns, the random source, the table of timers and limits (section 12.4) | 2 |
//! | [`view`] | The view of the match that the interface is shown: plain data, with no behaviour | 2 |
//! | [`match_flow`] | A match against the AI: the lobby, the state machine, timers, the plan exchange, battle pacing and speed, events, the match file's contents, the fault-injection hook (sections 4, 7.4, 7.5, 7.7) | 21 |
//! | [`draft`] | The draft plan: buy, place, move, rotate, sell, undo, and the reason for each refusal (R8.25, section 10.5) | 22 |
//! | [`online`] | Online play: hosting and joining, lobby messages, relaying, confirmation between clients, late and gone players, surrender, leaving, rematch, chat (sections 7.1 to 7.3, 7.5, 7.6, 7.9, 7.10) | 23 |
//! | [`report`] | The re-run that builds a mismatch report (section 13.4) | 24 |
//!
//! # How the modules meet
//!
//! Against the AI there is no network session (section 4.3), so everything a
//! match needs is in [`match_flow`], and the functions of [`online`] that
//! every update and every view call are empty until package 23 fills them:
//! a match against the AI runs without them. In an online match [`online`]
//! stands between the transport and the match flow: it turns what arrived
//! into messages for the flow, and the messages the flow says into transport
//! requests. The crate-internal functions where the two meet are documented
//! where they are declared, in `match_flow/flow.rs` and in the files of
//! `online`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod command;
mod constants;
pub mod draft;
pub mod match_flow;
pub mod online;
mod output;
mod random;
pub mod report;
mod session;
pub mod view;

pub use command::{Command, CommandOwner, Refusal, StartBlocked, SurrenderBlocked};
pub use constants::{FLOW_CONSTANTS, FlowConstants};
pub use draft::{DraftEdit, DraftPlan, EditRefusal, Landing};
pub use output::{Output, PresentationEvent, TransportInput, TransportRequest};
pub use random::RandomSource;
pub use report::ReportRequest;
pub use session::{Session, SessionConfig};
pub use view::View;
