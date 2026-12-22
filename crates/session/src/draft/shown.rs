//! The draft as the Build screen shows it: its plan, and whether the player
//! clicked Skip (SPECS.md rule R20.8; A223).

use sim::data::SKIP_GOLD;
use sim::rules::validate_plan;
use sim::{MatchState, RoundPlan, Slot};

/// A draft plan and what the draft remembers beside it.
///
/// "The draft also remembers whether the player clicked Skip, which is not
/// part of the plan: until they did, the 50 gold of the skip is left out of
/// the gold the Build screen shows and lets them spend" (R20.8). A plan
/// alone converts into a draft in which Skip was not clicked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DraftShown<'a> {
    /// The round plan as it stands.
    pub plan: &'a RoundPlan,
    /// Whether the player clicked Skip and has not unmarked it since.
    pub skip_clicked: bool,
    /// The sells spent on packs bought this round, which leave no trace in
    /// the plan (R20.24).
    pub own_sold: u32,
}

impl<'a> From<&'a RoundPlan> for DraftShown<'a> {
    fn from(plan: &'a RoundPlan) -> DraftShown<'a> {
        DraftShown {
            plan,
            skip_clicked: false,
            own_sold: 0,
        }
    }
}

impl DraftShown<'_> {
    /// The gold the skip gives that the player has not claimed: 50 in a
    /// round with an offer while no card is taken and Skip is not clicked,
    /// else 0. The plan's check counts it (R20.6), the draft does not.
    fn gold_held_back(self, state: &MatchState) -> u32 {
        let unclaimed =
            state.offer.is_some() && self.plan.card == RoundPlan::NO_CARD && !self.skip_clicked;
        if unclaimed { SKIP_GOLD } else { 0 }
    }

    /// The gold left to spend after the plan, or `None` when the plan
    /// spends some of the gold held back. A plan `sim` rejects leaves none.
    pub(super) fn gold_to_spend(self, state: &MatchState, slot: Slot) -> Option<u32> {
        validate_plan(state, slot, self.plan)
            .unwrap_or(0)
            .checked_sub(self.gold_held_back(state))
    }
}
