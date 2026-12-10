//! Answers for the Build screen that change nothing (SPECS.md section 10.5).
//!
//! Owned by package 22, which fills in every body in this file. Each
//! function is a pure function of the match state, the player's slot and the
//! round plan as it stands, which is what the view hands the screen
//! ([`crate::view::BuildView`]).

use sim::data::{pack, rule_constants};
use sim::rules::{check_placement, is_banned, validate_plan};
use sim::{MatchState, RoundPlan, Slot, UnitKind, Vec2};

use super::edit::{DraftEdit, EditRefusal, Landing};
use super::plan::edits::{centre_in_zone, check_on_plan};

#[cfg(test)]
mod tests;

/// Whether `edit` would be accepted now, and why not if not: the reason the
/// screen shows on a disabled shop item or tech card (section 10.5, "Cannot
/// buy"), and whether a move would be refused, which the screen shows by the
/// warning colour and a cross, without a sentence. It answers as
/// [`super::DraftPlan::apply`] would for every edit but Undo, which depends
/// on the history ([`crate::view::BuildView::can_undo`]) and is always
/// accepted here.
pub fn check_edit(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    match edit {
        DraftEdit::Undo => Ok(()),
        _ => check_on_plan(state, slot, plan, edit),
    }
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
    // In the order of R8.22: the number of packs (step 1), the kind (step
    // 1), the gold (step 5).
    let packs_per_round = rule_constants().packs_per_round;
    if u32::try_from(plan.packs.len()).map_or(true, |bought| bought >= packs_per_round) {
        return Err(EditRefusal::PackLimit);
    }
    if is_banned(state, kind) {
        return Err(EditRefusal::KindBanned);
    }
    if gold_left(state, slot, plan) < pack(kind).cost {
        return Err(EditRefusal::NotEnoughGold);
    }
    Ok(())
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
    let centre = centre_in_zone(state, slot, kind, wanted, rotated);
    Landing {
        centre,
        fault: check_placement(state, slot, &plan.packs, kind, centre, rotated).err(),
    }
}

/// The player's gold after everything in the plan is paid for: the gold the
/// Build screen's top bar shows (R8.22, step 5).
pub fn gold_left(state: &MatchState, slot: Slot, plan: &RoundPlan) -> u32 {
    // The plan is valid after every edit (R8.25); one `sim` rejects leaves
    // nothing to spend.
    validate_plan(state, slot, plan).unwrap_or(0)
}
