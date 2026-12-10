//! The draft plan: what the local player has bought and placed in the
//! current build phase, before it is locked in (SPECS.md rule R8.25 and
//! section 10.5).
//!
//! Owned by package 22, which fills in every body in `plan.rs` and
//! `preview.rs` and may add private submodules beneath them. This file and
//! `edit.rs` belong to the interface.
//!
//! Everything here works on `sim` values (the match state, a slot, a round
//! plan), so the Build screen and its tests run the draft plan's edits
//! without a working match (section 15.6, "Tests first"). The rules of a
//! valid plan are `sim`'s (R8.22, R8.24); this module adds what the build
//! screen needs on top: where a pack lands, which packs an edit may touch,
//! the undo history, and the reason for each refusal.
//!
//! | File | Holds |
//! | --- | --- |
//! | `edit.rs` | The edits, the reasons for a refusal and a landing: plain data |
//! | `plan.rs` | The draft plan and applying an edit to it |
//! | `preview.rs` | Answers for the screen that change nothing: whether an edit would be accepted, where a pack would land, the gold left |

mod edit;
mod plan;
mod preview;

pub use edit::{DraftEdit, EditRefusal, Landing};
pub use plan::DraftPlan;
pub use preview::{can_buy, check_edit, gold_left, landing};
