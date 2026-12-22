//! The draft plan and applying an edit to it (SPECS.md rule R8.25).

use sim::{MatchState, RoundPlan, Slot};

use super::edit::{DraftEdit, EditRefusal};
use super::shown::DraftShown;
use history::{History, Step};

#[cfg(test)]
mod card_tests;
mod drop;
pub(super) mod edits;
mod history;
#[cfg(test)]
mod sell_tests;
#[cfg(test)]
pub(super) mod test_support;
#[cfg(test)]
mod tests;

/// One player's draft plan of one build phase: the round plan as it stands
/// and the history Undo needs. It is made empty when the build phase starts
/// and locked in as [`DraftPlan::plan`] (R8.28). Each build phase has a
/// draft of its own, so Undo never reaches an edit of an earlier phase
/// (R8.25).
#[derive(Clone, Debug)]
pub struct DraftPlan {
    /// The player whose draft this is.
    slot: Slot,
    /// The round plan as it stands.
    plan: RoundPlan,
    /// Whether the player clicked Skip (R20.8), which no plan holds.
    skip_clicked: bool,
    /// The steps Undo can revert and the unit counters given out.
    history: History,
}

impl DraftPlan {
    /// An empty draft for the player in `slot`: no packs, no techs, nothing
    /// to undo.
    pub fn new(slot: Slot) -> DraftPlan {
        DraftPlan {
            slot,
            plan: RoundPlan::default(),
            skip_clicked: false,
            history: History::default(),
        }
    }

    /// The player whose draft this is.
    #[cfg(test)]
    pub(crate) fn slot(&self) -> Slot {
        self.slot
    }

    /// The round plan as it stands (R8.21). It is valid for `slot` against
    /// the match state after every edit (R8.25).
    pub fn plan(&self) -> &RoundPlan {
        &self.plan
    }

    /// The draft as the Build screen shows it: the plan, and whether the
    /// player clicked Skip (R20.8).
    pub fn shown(&self) -> DraftShown<'_> {
        DraftShown {
            plan: &self.plan,
            skip_clicked: self.skip_clicked,
        }
    }

    /// Whether Undo has a step to revert: an edit of this build phase that
    /// has not been undone. The Build screen disables Undo otherwise.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Applies one edit, or refuses it and changes nothing. `state` is the
    /// match state of this build phase: the player's gold, earlier packs and
    /// techs, next free unit counter, deploy zone, the walls and the bans.
    pub fn apply(&mut self, state: &MatchState, edit: &DraftEdit) -> Result<(), EditRefusal> {
        let outcome = edits::outcome(state, self.slot, self.shown(), &self.history, edit)?;
        let before = Step {
            plan: std::mem::replace(&mut self.plan, outcome.plan),
            skip_clicked: std::mem::replace(&mut self.skip_clicked, outcome.skip_clicked),
        };
        self.history.record(outcome.record, before, &self.plan);
        Ok(())
    }
}
