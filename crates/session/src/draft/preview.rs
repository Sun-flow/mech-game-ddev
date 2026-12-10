//! Answers for the Build screen that change nothing (SPECS.md section 10.5).
//!
//! Owned by package 22, which fills in every body in this file. Each
//! function is a pure function of the match state, the player's slot and the
//! round plan as it stands, which is what the view hands the screen
//! ([`crate::view::BuildView`]).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 22 fills them"
)]

use sim::{MatchState, RoundPlan, Slot, UnitKind, Vec2};

use super::edit::{DraftEdit, EditRefusal, Landing};

#[cfg(test)]
mod tests;

/// Whether `edit` would be accepted now, and why not if not: what the screen
/// shows on a disabled shop item or tech card and next to a refused move
/// (section 10.5, "Cannot buy"). It answers as [`super::DraftPlan::apply`]
/// would for every edit but Undo, which depends on the history
/// ([`crate::view::BuildView::can_undo`]) and is always accepted here.
pub fn check_edit(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    todo!()
}

/// Whether a pack of `kind` could be bought now, wherever it is placed, and
/// why not if not: the reason on a disabled shop item (section 10.5,
/// "Cannot buy"): not enough gold, the pack limit, or a banned kind. It
/// never answers with a placement fault.
pub fn can_buy(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    kind: UnitKind,
) -> Result<(), EditRefusal> {
    todo!()
}

/// Where a pack of `kind` would land if the player placed it with its centre
/// at `wanted` (section 10.5, "Place"): the centre moved the least distance
/// that puts the box inside the deploy zone, and why that spot is invalid if
/// it is.
pub fn landing(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    kind: UnitKind,
    wanted: Vec2,
    rotated: bool,
) -> Landing {
    todo!()
}

/// The player's gold after everything in the plan is paid for: the gold the
/// Build screen's top bar shows (R8.22, step 5).
pub fn gold_left(state: &MatchState, slot: Slot, plan: &RoundPlan) -> u32 {
    todo!()
}
