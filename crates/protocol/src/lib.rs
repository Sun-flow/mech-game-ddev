//! What clients say to each other and what they write down (SPECS.md
//! sections 7 and 13): the network messages and their envelope, their
//! encoding and decoding, the BLAKE3 digests, commitments and seeds, the
//! invite code, the match file's layout, and the game-event,
//! mismatch-report and feedback-file types.
//!
//! Package 1 wrote every public type and signature. Package 5 owns the whole
//! crate and fills in every body. An interface changes only in a pull request
//! of its own (section 15.6).
//!
//! | Module | Holds |
//! | --- | --- |
//! | [`envelope`] | The 12 header bytes, the limits, decoding errors and close codes (R7.2, R7.3) |
//! | [`message`] | The twenty messages (section 7.2) |
//! | [`plan`] | The bytes of a round plan and of a ban list (section 7.2) |
//! | [`hash`] | The fixed-size values and every BLAKE3 hash (R6.27, R7.8 to R7.10, R8.31) |
//! | [`invite`] | The invite code (R7.5) |
//! | [`match_file`] | The match file (section 13.3) |
//! | [`event`] | The game events (section 13.2) |
//! | [`report`] | The mismatch report (section 13.4) |
//! | [`feedback`] | The feedback file (section 13.10) |
//!
//! No code path here that handles bytes from the network, a file or the
//! clipboard may panic (R5.5): every decoder returns an error instead.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod envelope;
pub mod event;
pub mod feedback;
pub mod hash;
pub mod invite;
pub mod match_file;
pub mod message;
pub mod plan;
pub mod report;

pub use envelope::{CloseCode, DecodeError, Header};
pub use event::{EventContext, EventKind, EventLevel, GameEvent, PathKind};
pub use feedback::FeedbackFile;
pub use hash::{Commitment, MatchId, Nonce, StateDigest};
pub use invite::{Invite, InviteError};
pub use match_file::MatchFile;
pub use message::{Message, MessageType};
pub use plan::PlanDecodeError;
pub use report::MismatchReport;
