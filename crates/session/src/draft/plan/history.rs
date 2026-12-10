//! The undo history of a draft plan and the unit counters it has used
//! (SPECS.md rules R6.19 and R8.25, section 10.5).

use sim::data::pack;
use sim::{MatchState, PackId, PlannedPack, PlannedTech, RoundPlan, Slot, UnitKind, Vec2};

use super::edits::pack_id_of;

/// What Undo needs, and the counters the draft has given out.
#[derive(Clone, Debug, Default)]
pub(super) struct History {
    /// The steps Undo can revert, the most recent last.
    steps: Vec<Step>,
    /// The counter after the last unit of every pack this draft has bought,
    /// or 0 before the first buy. Counters below it stay used after a sale
    /// or an undo (R6.19).
    counter_floor: u32,
}

/// One step Undo can revert (R8.25).
#[derive(Clone, Debug)]
pub(super) enum Step {
    /// A pack was bought.
    Bought(PackId),
    /// Packs were moved or rotated together; each pack's placement before.
    Placed(Vec<PackPlacement>),
    /// A tech was bought.
    BoughtTech(PlannedTech),
}

/// Where a pack stood and whether it was rotated.
#[derive(Clone, Copy, Debug)]
pub(super) struct PackPlacement {
    /// The pack.
    pack: PackId,
    /// Its centre.
    centre: Vec2,
    /// Whether it was rotated.
    rotated: bool,
}

/// What an accepted edit does to the history.
#[derive(Clone, Debug)]
pub(super) enum Record {
    /// A step that Undo can revert.
    Step(Step),
    /// A sale of these packs: it cannot be undone, and their earlier steps
    /// leave the history (section 10.5).
    Sale(Vec<PackId>),
    /// The most recent step was reverted.
    Undone,
}

impl History {
    /// Whether Undo has a step to revert.
    pub(super) fn can_undo(&self) -> bool {
        !self.steps.is_empty()
    }

    /// The step Undo would revert.
    pub(super) fn last_step(&self) -> Option<&Step> {
        self.steps.last()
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

    /// Takes in an accepted edit, after which the plan is `plan`.
    pub(super) fn record(&mut self, record: Record, plan: &RoundPlan) {
        match record {
            Record::Step(step) => self.steps.push(step),
            Record::Sale(sold) => self.forget(&sold),
            Record::Undone => {
                self.steps.pop();
            }
        }
        self.counter_floor = self.counter_floor.max(counter_after_packs(plan));
    }

    /// Removes the steps of the `sold` packs (section 10.5). A move or
    /// rotation of several packs keeps the steps of the packs not sold.
    fn forget(&mut self, sold: &[PackId]) {
        for step in &mut self.steps {
            if let Step::Placed(placements) = step {
                placements.retain(|placement| !sold.contains(&placement.pack));
            }
        }
        self.steps.retain(|step| match step {
            Step::Bought(pack) => !sold.contains(pack),
            Step::Placed(placements) => !placements.is_empty(),
            Step::BoughtTech(_) => true,
        });
    }
}

impl Step {
    /// `plan` with this step reverted.
    pub(super) fn reverted(&self, plan: &RoundPlan) -> RoundPlan {
        let mut reverted = plan.clone();
        match self {
            Step::Bought(bought) => reverted
                .packs
                .retain(|planned| pack_id_of(planned) != *bought),
            Step::Placed(placements) => {
                for planned in &mut reverted.packs {
                    let before = placements
                        .iter()
                        .find(|placement| placement.pack == pack_id_of(planned));
                    if let Some(before) = before {
                        planned.centre = before.centre;
                        planned.rotated = before.rotated;
                    }
                }
            }
            Step::BoughtTech(bought) => {
                if let Some(index) = reverted.techs.iter().rposition(|tech| tech == bought) {
                    reverted.techs.remove(index);
                }
            }
        }
        reverted
    }
}

impl PackPlacement {
    /// Where `planned` stands now.
    pub(super) fn of(planned: &PlannedPack) -> PackPlacement {
        PackPlacement {
            pack: pack_id_of(planned),
            centre: planned.centre,
            rotated: planned.rotated,
        }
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
