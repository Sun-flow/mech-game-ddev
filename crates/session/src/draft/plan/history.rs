//! The undo history of a draft plan and the unit counters it has used
//! (SPECS.md rules R6.19 and R8.25, section 10.5).

use sim::data::pack;
use sim::{MatchState, RoundPlan, Slot, UnitId, UnitKind};

use super::edits::arrivals;
use crate::draft::shown::DraftShown;

/// A draft as it stood before an edit: its plan, and whether the player had
/// clicked Skip, since "Marking and unmarking Skip are steps of Undo like
/// taking a card" (R20.8).
#[derive(Clone, Debug)]
pub(super) struct Step {
    /// The plan.
    pub(super) plan: RoundPlan,
    /// Whether Skip was clicked.
    pub(super) skip_clicked: bool,
}

/// What Undo needs, and the counters the draft has given out.
///
/// Undo retraces the player's edits backwards, each step returning the plan
/// to a state it was in (R8.25, Q143). The history therefore keeps the plan
/// as it stood before each edit, whatever the edit was. A plan holds a
/// few packs and techs, so a copy per edit is small.
#[derive(Clone, Debug, Default)]
pub(super) struct History {
    /// The draft before each edit that has not been undone, with `own_sold`
    /// as it was then, the most recent last.
    before: Vec<(Step, u32)>,
    /// The sells spent on packs bought this round (R20.24). Such a sale
    /// leaves no trace in the plan, so "the draft remembers that a sell was
    /// spent on it" (R8.25) here.
    own_sold: u32,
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
    /// The sale of a pack bought this round: an edit that spent a sell the
    /// plan does not show.
    SoldOwn,
    /// The most recent step was reverted.
    Undone,
}

impl History {
    /// A history that knows of `draft` only what it shows: no step to undo,
    /// and the sells it spent on packs bought this round.
    pub(super) fn of(draft: DraftShown<'_>) -> History {
        History {
            own_sold: draft.own_sold,
            ..History::default()
        }
    }

    /// Whether Undo has a step to revert.
    pub(super) fn can_undo(&self) -> bool {
        !self.before.is_empty()
    }

    /// The draft Undo would bring back: the draft before the most recent edit
    /// that has not been undone.
    pub(super) fn before_last_edit(&self) -> Option<&Step> {
        self.before.last().map(|(step, _)| step)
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
            Record::Undone => self.before.last().map_or(0, |(_, sold)| *sold),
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

    /// What gave the drop whose first unit is `id`, as [`ArrivedDrop`] says
    /// it; `None` when this history does not know the drop.
    pub(super) fn source_of_drop(&self, id: UnitId) -> Option<Option<UnitId>> {
        self.drops
            .iter()
            .find(|drop| drop.first_unit_id == id)
            .map(|drop| drop.copy_of)
    }

    /// Takes in an accepted edit: `before` is the draft it was made to,
    /// `after` the plan it left and `arrived` the drops it placed.
    pub(super) fn record(
        &mut self,
        record: Record,
        before: Step,
        after: &RoundPlan,
        arrived: Vec<ArrivedDrop>,
    ) {
        self.drops.extend(arrived);
        let own_sold = self.own_sold_after(record);
        match record {
            Record::Edit | Record::SoldOwn => self.before.push((before, self.own_sold)),
            Record::Undone => {
                self.before.pop();
            }
        }
        self.own_sold = own_sold;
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
