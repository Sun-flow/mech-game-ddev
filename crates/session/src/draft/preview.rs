//! Answers for the Build screen that change nothing (SPECS.md section 10.5).
//!
//! Each function is a pure function of the match state, the player's slot and
//! the draft as it stands, which is what the view hands the screen
//! ([`crate::view::BuildView`]).

use sim::{MatchState, Slot, UnitKind};

use super::edit::{DraftEdit, EditRefusal};
use super::plan::edits::{check_on_draft, draft_after};
use super::shown::DraftShown;

#[cfg(test)]
mod tests;

/// Whether `edit` would be accepted now, and why not if not: the reason the
/// screen shows when the player tries a faded shop item or tech card
/// (section 10.5, "Cannot buy"), and whether a move or rotation would be
/// refused, which the screen shows by the warning colour and a cross,
/// without a sentence. It answers as [`super::DraftPlan::apply`] would for
/// every edit but those that depend on the history: Undo
/// ([`crate::view::BuildView::can_undo`]), which is always accepted here,
/// and, once a pack bought this round was sold, which the plan does not
/// show, another sale and an edit that takes Recycler out of the draft. For
/// those, [`crate::view::BuildView::sells_left`] counts every sell made.
pub fn check_edit<'a>(
    state: &MatchState,
    slot: Slot,
    draft: impl Into<DraftShown<'a>>,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    match edit {
        DraftEdit::Undo => Ok(()),
        _ => check_on_draft(state, slot, draft.into(), edit),
    }
}

/// Whether a pack of `kind` could be bought now, and why not if not: the
/// reason a faded shop item gives when the player tries it (section 10.5,
/// "Cannot buy"). Checked in the order of R8.25: the pack limit ("3 packs
/// already bought this round"; a buy for which the unit counters are used
/// up is refused the same way), a banned kind, the gold ("Not enough
/// gold"), then the room ("No room in the deploy zone": no spot at which
/// the pack would be validly placed). It never answers with a placement
/// fault, and answers as [`check_edit`] does for [`DraftEdit::Buy`].
pub fn can_buy<'a>(
    state: &MatchState,
    slot: Slot,
    draft: impl Into<DraftShown<'a>>,
    kind: UnitKind,
) -> Result<(), EditRefusal> {
    check_on_draft(state, slot, draft.into(), &DraftEdit::Buy { kind })
}

/// The gold `edit` would give back now: the gold left after it less the
/// gold left before it. It is the N of "Right click to sell: +N gold" for
/// the refund of a tech, the cost of the plan before the refund less its
/// cost after it, what a sale would bring (R20.24), and of "Right click to take the level back: +N gold" for a
/// level, the pack's cost (R8.25; section 10.5). `None` for an edit that
/// would be refused, as one with nothing to refund is, and for Undo, which
/// depends on the history; 0 for an accepted edit that gives nothing back.
pub fn gold_back<'a>(
    state: &MatchState,
    slot: Slot,
    draft: impl Into<DraftShown<'a>>,
    edit: &DraftEdit,
) -> Option<u32> {
    if matches!(edit, DraftEdit::Undo) {
        return None;
    }
    let draft = draft.into();
    let (plan, skip_clicked) = draft_after(state, slot, draft, edit).ok()?;
    let after = DraftShown {
        plan: &plan,
        skip_clicked,
    };
    Some(gold_left(state, slot, after).saturating_sub(gold_left(state, slot, draft)))
}

/// The player's gold after everything in the plan is paid for: the gold the
/// Build screen's top bar shows (R8.22, step 5). The 50 gold of a skip is
/// left out until Skip is clicked (R20.8; A223).
pub fn gold_left<'a>(state: &MatchState, slot: Slot, draft: impl Into<DraftShown<'a>>) -> u32 {
    // The plan is valid after every edit (R8.25); one `sim` rejects leaves
    // nothing to spend.
    draft.into().gold_to_spend(state, slot).unwrap_or(0)
}
