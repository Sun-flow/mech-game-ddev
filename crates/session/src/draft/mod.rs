//! The draft plan: what the local player has bought in the current build
//! phase, and where each pack stands, before it is locked in (SPECS.md rule
//! R8.25 and section 10.5).
//!
//! This file and `edit.rs` belong to the interface.
//!
//! Everything here works on `sim` values (the match state, a slot, a round
//! plan), so the Build screen and its tests run the draft plan's edits
//! without a working match (section 15.6, "Tests first"). The rules of a
//! valid plan are `sim`'s (R8.22, R8.24); this module adds what the build
//! screen needs on top: where a bought pack drops, which packs an edit may
//! touch, the undo history, and the reason for each refusal.

mod edit;
mod plan;
mod preview;
mod shown;

pub use edit::DraftEdit;
pub use edit::EditRefusal;
pub use plan::DraftPlan;
pub(crate) use plan::drops_rotated;
pub(crate) use plan::free_spot;
pub use preview::can_buy;
pub use preview::check_edit;
pub use preview::gold_back;
pub use preview::gold_left;
pub use shown::DraftShown;
