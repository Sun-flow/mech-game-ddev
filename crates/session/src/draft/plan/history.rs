//! The undo history of a draft plan and the unit counters it has used
//! (SPECS.md rules R6.19 and R8.25, section 10.5).

use sim::data::pack;
use sim::{MatchState, RoundPlan, Slot, UnitId, UnitKind};

use super::edits::arrivals;

/// What Undo needs, and the counters the draft has given out.
///
/// Undo retraces the player's edits backwards, each step returning the plan
/// to a state it was in (R8.25, Q143). The history therefore keeps the plan
/// as it stood before each edit, whatever the edit was: a buy, a move, a
/// rotation, a sale of a pack, a tech purchase, a level, the sale of a tech
/// or a level taken back. A plan holds at most 3 packs and a
/// few techs, so a copy per edit is small.
#[derive(Clone, Debug, Default)]
pub(super) struct History {
    /// The plan before each edit that has not been undone, the most recent
    /// last.
    plans_before: Vec<RoundPlan>,
    /// The counter after the last unit of every pack this draft has bought
    /// or was given as a drop, or 0 before the first. Counters below it stay
    /// used after a sale or an undo (R6.19).
    counter_floor: u32,
    /// Every drop this draft was given, also one that has left it since: an
    /// undo may bring it back, and its ID is given to no other pack.
    drops: Vec<ArrivedDrop>,
}

/// A drop that was placed in the draft (R20.14, R20.17).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct ArrivedDrop {
    /// Its first unit's ID.
    pub(super) first_unit_id: UnitId,
    /// What gave it, as `sim`'s `GivenDrop::copy_of` says.
    pub(super) copy_of: Option<UnitId>,
}

/// What an accepted edit does to the history.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Record {
    /// An edit that changed the plan: one step for Undo.
    Edit,
    /// The most recent step was reverted.
    Undone,
}

impl History {
    /// Whether Undo has a step to revert.
    pub(super) fn can_undo(&self) -> bool {
        !self.plans_before.is_empty()
    }

    /// The plan Undo would bring back: the plan before the most recent edit
    /// that has not been undone.
    pub(super) fn plan_before_last_edit(&self) -> Option<&RoundPlan> {
        self.plans_before.last()
    }

    /// The counter of the next pack bought (R8.25): at least the player's
    /// next free counter, past every pack of `plan` (R8.22 step 2), and
    /// never one this draft has given out before (R6.19).
    pub(super) fn next_free_counter(
        &self,
        state: &MatchState,
        slot: Slot,
        plan: &RoundPlan,
    ) -> u32 {
        let players_next = state
            .player(slot)
            .map_or(0, |player| player.next_unit_counter);
        players_next
            .max(counter_after_packs(plan))
            .max(self.counter_floor)
    }

    /// What gave the drop whose first unit is `id`, as [`ArrivedDrop`] says
    /// it; `None` when this history does not know the drop.
    pub(super) fn source_of_drop(&self, id: UnitId) -> Option<Option<UnitId>> {
        self.drops
            .iter()
            .find(|drop| drop.first_unit_id == id)
            .map(|drop| drop.copy_of)
    }

    /// Takes in an accepted edit: `before` is the plan it was made to,
    /// `after` the plan it left and `arrived` the drops it placed.
    pub(super) fn record(
        &mut self,
        record: Record,
        before: RoundPlan,
        after: &RoundPlan,
        arrived: Vec<ArrivedDrop>,
    ) {
        self.drops.extend(arrived);
        match record {
            Record::Edit => self.plans_before.push(before),
            Record::Undone => {
                self.plans_before.pop();
            }
        }
        self.counter_floor = self.counter_floor.max(counter_after_packs(after));
    }
}

/// The counter after the last unit of the packs of `plan`, its drops among
/// them, or 0 for none (R8.22 step 2: a pack's counter + its size).
fn counter_after_packs(plan: &RoundPlan) -> u32 {
    arrivals(plan)
        .filter_map(|planned| {
            let kind = UnitKind::from_number(planned.kind)?;
            Some(
                planned
                    .first_unit_id
                    .counter()
                    .saturating_add(pack(kind).size),
            )
        })
        .max()
        .unwrap_or(0)
}
