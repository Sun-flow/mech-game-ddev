//! The undo history of a draft plan and the unit counters it has used
//! (SPECS.md rules R6.19 and R8.25, section 10.5).

use sim::data::pack;
use sim::{MatchState, RoundPlan, Slot, UnitKind};

/// What Undo needs, and the counters the draft has given out.
///
/// Undo retraces the player's edits backwards, each step returning the plan
/// to a state it was in (R8.25, Q143). The history therefore keeps the plan
/// as it stood before each edit, whatever the edit was. A plan holds a
/// few packs and techs, so a copy per edit is small.
#[derive(Clone, Debug, Default)]
pub(super) struct History {
    /// The plan before each edit that has not been undone, with `own_sold`
    /// as it was then, the most recent last.
    plans_before: Vec<(RoundPlan, u32)>,
    /// The sells spent on packs bought this round (R20.24). Such a sale
    /// leaves no trace in the plan, so "the draft remembers that a sell was
    /// spent on it" (R8.25) here.
    own_sold: u32,
    /// The counter after the last unit of every pack this draft has bought,
    /// or 0 before the first buy. Counters below it stay used after a sale
    /// or an undo (R6.19).
    counter_floor: u32,
}

/// What an accepted edit does to the history.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Record {
    /// An edit that changed the plan: one step for Undo.
    Edit,
    /// The sale of a pack bought this round: an edit that spent a sell the
    /// plan does not show.
    SoldOwn,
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
        self.plans_before.last().map(|(plan, _)| plan)
    }

    /// The sells spent on packs bought this round.
    pub(super) fn own_sold(&self) -> u32 {
        self.own_sold
    }

    /// The sells spent on packs bought this round once an edit recorded as
    /// `record` is taken in; before it, for [`Record::Edit`].
    pub(super) fn own_sold_after(&self, record: Record) -> u32 {
        match record {
            Record::Edit => self.own_sold,
            Record::SoldOwn => self.own_sold.saturating_add(1),
            Record::Undone => self.plans_before.last().map_or(0, |(_, sold)| *sold),
        }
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

    /// Takes in an accepted edit: `before` is the plan it was made to and
    /// `after` the plan it left.
    pub(super) fn record(&mut self, record: Record, before: RoundPlan, after: &RoundPlan) {
        let own_sold = self.own_sold_after(record);
        match record {
            Record::Edit | Record::SoldOwn => self.plans_before.push((before, self.own_sold)),
            Record::Undone => {
                self.plans_before.pop();
            }
        }
        self.own_sold = own_sold;
        self.counter_floor = self.counter_floor.max(counter_after_packs(after));
    }
}

/// The counter after the last unit of the packs of `plan`, or 0 for none
/// (R8.22 step 2: a pack's counter + its size).
fn counter_after_packs(plan: &RoundPlan) -> u32 {
    plan.packs
        .iter()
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
