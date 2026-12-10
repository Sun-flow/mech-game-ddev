//! The draft plan and applying an edit to it (SPECS.md rule R8.25).
//!
//! Owned by package 22, which fills in every body in this file and chooses
//! the private fields of [`DraftPlan`].

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 22 fills them"
)]

use sim::{MatchState, RoundPlan, Slot};

use super::edit::{DraftEdit, EditRefusal};

#[cfg(test)]
pub(super) mod test_support;
#[cfg(test)]
mod tests;

/// One player's draft plan of one build phase: the round plan as it stands
/// and the history Undo needs. It is made empty when the build phase starts
/// and locked in as [`DraftPlan::plan`] (R8.28).
#[derive(Clone, Debug)]
pub struct DraftPlan {
    _private: (),
}

impl DraftPlan {
    /// An empty draft for the player in `slot`: no packs, no techs, nothing
    /// to undo.
    pub fn new(slot: Slot) -> DraftPlan {
        todo!()
    }

    /// The player whose draft this is.
    pub fn slot(&self) -> Slot {
        todo!()
    }

    /// The round plan as it stands (R8.21). It is valid for `slot` against
    /// the match state after every edit (R8.25).
    pub fn plan(&self) -> &RoundPlan {
        todo!()
    }

    /// Whether Undo has a step to revert.
    pub fn can_undo(&self) -> bool {
        todo!()
    }

    /// Applies one edit, or refuses it and changes nothing. `state` is the
    /// match state of this build phase: the player's gold, earlier packs and
    /// techs, next free unit counter, deploy zone, the walls and the bans.
    pub fn apply(&mut self, state: &MatchState, edit: &DraftEdit) -> Result<(), EditRefusal> {
        todo!()
    }
}
