//! What one edit makes of the draft plan, or why it is refused (SPECS.md
//! rules R8.24 and R8.25, section 10.5). Applying an edit and previewing it
//! both come here, so they always give the same answer. The rules of a
//! valid plan are `sim`'s: every candidate plan goes through its validator.

use sim::data::layout;
use sim::rules::{check_placement, pack_box, validate_plan};
use sim::{
    MatchState, PackId, PlacementFault, PlanFault, PlannedPack, PlannedTech, Rect, RoundPlan, Slot,
    Tech, TechFault, UnitId, UnitKind, Vec2,
};

use super::history::{History, PackPlacement, Record, Step};
use crate::draft::edit::{DraftEdit, EditRefusal};
use crate::draft::preview::{can_buy, landing};

/// An accepted edit: the plan after it and what it does to the history.
pub(super) struct Outcome {
    /// The plan after the edit.
    pub(super) plan: RoundPlan,
    /// What the history makes of it.
    pub(super) record: Record,
}

/// What `edit` makes of `plan`, the draft of the player in `slot` whose
/// undo history is `history`, or why it is refused. Nothing is changed.
pub(super) fn outcome(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    history: &History,
    edit: &DraftEdit,
) -> Result<Outcome, EditRefusal> {
    match edit {
        DraftEdit::Buy {
            kind,
            centre,
            rotated,
        } => {
            let counter = history.next_free_counter(state, slot, plan);
            bought(state, slot, plan, counter, *kind, *centre, *rotated)
        }
        DraftEdit::Move { packs, delta } => placed_again(state, slot, plan, packs, |planned| {
            planned.centre = planned.centre + *delta;
        }),
        DraftEdit::Rotate { packs } => placed_again(state, slot, plan, packs, |planned| {
            rotate_inside_zone(state, slot, planned);
        }),
        DraftEdit::Sell { packs } => sold(state, slot, plan, packs),
        DraftEdit::BuyTech { kind, tech } => tech_bought(state, slot, plan, *kind, *tech),
        DraftEdit::Undo => undone(state, slot, plan, history),
    }
}

/// Whether `edit` would be accepted for a draft whose plan is `plan`, as far
/// as the plan tells: Undo, which depends on the history, is not asked here.
pub(in crate::draft) fn check_on_plan(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    outcome(state, slot, plan, &History::default(), edit).map(|_| ())
}

/// Section 10.5, "Place": `wanted` moved the least distance that puts the
/// box of a pack of `kind` inside the deploy zone of `slot`. A slot without
/// a zone leaves it where it is.
pub(in crate::draft) fn centre_in_zone(
    state: &MatchState,
    slot: Slot,
    kind: UnitKind,
    wanted: Vec2,
    rotated: bool,
) -> Vec2 {
    let Some(zone) = deploy_zone(state, slot) else {
        return wanted;
    };
    let half_size = pack_box(kind, Vec2::ZERO, rotated).max;
    Vec2 {
        x: wanted
            .x
            .max(zone.min.x + half_size.x)
            .min(zone.max.x - half_size.x),
        y: wanted
            .y
            .max(zone.min.y + half_size.y)
            .min(zone.max.y - half_size.y),
    }
}

/// The ID of a pack of a plan: its first unit's ID (R6.20).
pub(super) fn pack_id_of(planned: &PlannedPack) -> PackId {
    PackId(planned.first_unit_id.0)
}

/// Buy: a pack of `kind` lands where `wanted` puts it and takes `counter`.
fn bought(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    counter: u32,
    kind: UnitKind,
    wanted: Vec2,
    rotated: bool,
) -> Result<Outcome, EditRefusal> {
    can_buy(state, slot, plan, kind)?;
    let landed = landing(state, slot, plan, kind, wanted, rotated);
    if let Some(fault) = landed.fault {
        return Err(EditRefusal::Placement(fault));
    }
    // R6.19: the counters of bought packs are used up. Checked before the ID
    // is made, because an ID keeps only the counter's low 24 bits.
    if counter > UnitId::MAX_PACK_COUNTER {
        return Err(EditRefusal::PackLimit);
    }
    let first_unit_id = UnitId::from_parts(slot, counter);
    let mut candidate = plan.clone();
    candidate.packs.push(PlannedPack {
        kind: kind as u8,
        centre: landed.centre,
        rotated,
        first_unit_id,
    });
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Step(Step::Bought(PackId(first_unit_id.0))),
    })
}

/// Move and Rotate: `change` is made to each of the named own packs of this
/// round, and all of them are placed again, or none.
///
/// Rotating several packs is all or none, and one undo step, like a move:
/// section 10.5 says so of a move only; this reading awaits treemom's word.
fn placed_again(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
    change: impl Fn(&mut PlannedPack),
) -> Result<Outcome, EditRefusal> {
    let own = own_packs(plan, named)?;
    let mut candidate = plan.clone();
    let mut before = Vec::with_capacity(own.len());
    for planned in &mut candidate.packs {
        if own.contains(&pack_id_of(planned)) {
            before.push(PackPlacement::of(planned));
            change(planned);
        }
    }
    first_placement_fault(state, slot, &candidate, &own)
        .map_or(Ok(()), |fault| Err(EditRefusal::Placement(fault)))?;
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Step(Step::Placed(before)),
    })
}

/// R8.25: rotating keeps the centre, moved the least distance needed to
/// keep the box inside the deploy zone.
fn rotate_inside_zone(state: &MatchState, slot: Slot, planned: &mut PlannedPack) {
    planned.rotated = !planned.rotated;
    if let Some(kind) = UnitKind::from_number(planned.kind) {
        planned.centre = centre_in_zone(state, slot, kind, planned.centre, planned.rotated);
    }
}

/// Sell: the named own packs of this round leave the plan and their cost is
/// refunded, which the gold left shows (R8.25).
///
/// Selling several packs is all or none, like a move: section 10.5 says so
/// of a move only; this reading awaits treemom's word.
fn sold(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
) -> Result<Outcome, EditRefusal> {
    let own = own_packs(plan, named)?;
    let mut candidate = plan.clone();
    candidate
        .packs
        .retain(|planned| !own.contains(&pack_id_of(planned)));
    validated(state, slot, &candidate).map_err(needed_by_tech)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Sale(own),
    })
}

/// Buy a tech (R8.22 step 4): appended to the plan's techs.
fn tech_bought(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    kind: UnitKind,
    tech: Tech,
) -> Result<Outcome, EditRefusal> {
    let planned = PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    };
    let mut candidate = plan.clone();
    candidate.techs.push(planned);
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Step(Step::BoughtTech(planned)),
    })
}

/// Undo: the most recent step is reverted.
///
/// The section is silent on undoing a buy when a tech bought this round
/// needs that pack, which a sale can bring about: the most conservative
/// reading is taken, and the undo is refused like such a sale, because the
/// plan must stay valid (R8.25).
fn undone(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    history: &History,
) -> Result<Outcome, EditRefusal> {
    let step = history.last_step().ok_or(EditRefusal::NothingToUndo)?;
    let candidate = step.reverted(plan);
    validated(state, slot, &candidate).map_err(needed_by_tech)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Undone,
    })
}

/// The IDs of the `named` packs that are own packs of this round, in
/// purchase order and each once; refused when there is none (section 10.5).
fn own_packs(plan: &RoundPlan, named: &[PackId]) -> Result<Vec<PackId>, EditRefusal> {
    let own: Vec<PackId> = plan
        .packs
        .iter()
        .map(pack_id_of)
        .filter(|pack| named.contains(pack))
        .collect();
    if own.is_empty() {
        Err(EditRefusal::NoOwnPack)
    } else {
        Ok(own)
    }
}

/// R8.24 for the `changed` packs of `candidate`, each against every other
/// pack: the first fault in the rule's order (zone, own packs, walls) that
/// any of them has. `sim`'s check gives each pack's first fault in that
/// order, so the earliest of those is the answer.
fn first_placement_fault(
    state: &MatchState,
    slot: Slot,
    candidate: &RoundPlan,
    changed: &[PackId],
) -> Option<PlacementFault> {
    changed
        .iter()
        .filter_map(|&changed_pack| placement_fault(state, slot, candidate, changed_pack))
        .min_by_key(|&fault| rule_order(fault))
}

/// R8.24 for the pack `changed` of `candidate`, against every other pack.
fn placement_fault(
    state: &MatchState,
    slot: Slot,
    candidate: &RoundPlan,
    changed: PackId,
) -> Option<PlacementFault> {
    let placed = candidate
        .packs
        .iter()
        .find(|planned| pack_id_of(planned) == changed)?;
    let kind = UnitKind::from_number(placed.kind)?;
    let others: Vec<PlannedPack> = candidate
        .packs
        .iter()
        .copied()
        .filter(|planned| pack_id_of(planned) != changed)
        .collect();
    check_placement(state, slot, &others, kind, placed.centre, placed.rotated).err()
}

/// The place of `fault` in R8.24's order.
fn rule_order(fault: PlacementFault) -> u8 {
    match fault {
        PlacementFault::OutsideDeployZone => 0,
        PlacementFault::OverlapsPack => 1,
        PlacementFault::OverlapsWall => 2,
    }
}

/// The deploy zone of `slot` in the match's layout (section 12.5).
fn deploy_zone(state: &MatchState, slot: Slot) -> Option<Rect> {
    layout(state.layout)
        .seats
        .iter()
        .find(|seat| seat.slot == slot)
        .map(|seat| seat.deploy_zone)
}

/// R8.25: `candidate` passes `sim`'s validator (R8.22), or the reason the
/// Build screen shows.
fn validated(state: &MatchState, slot: Slot, candidate: &RoundPlan) -> Result<(), EditRefusal> {
    validate_plan(state, slot, candidate)
        .map(|_| ())
        .map_err(|error| refusal_for(error.fault))
}

/// The Build screen's reason for a fault of R8.22.
fn refusal_for(fault: PlanFault) -> EditRefusal {
    match fault {
        // A unit ID fails only once the counters of bought packs are used
        // up (R6.19): no more packs can be bought.
        PlanFault::PackCount | PlanFault::UnitId => EditRefusal::PackLimit,
        // The validator of a plan never answers with a ban list's fault.
        PlanFault::Kind | PlanFault::BanList => EditRefusal::KindBanned,
        PlanFault::Placement(fault) => EditRefusal::Placement(fault),
        PlanFault::Tech(fault) => EditRefusal::Tech(fault),
        PlanFault::Gold => EditRefusal::NotEnoughGold,
    }
}

/// For an edit that removes packs: a tech of this round left without a
/// pack of its kind is "A tech bought this round needs this pack".
fn needed_by_tech(refusal: EditRefusal) -> EditRefusal {
    match refusal {
        EditRefusal::Tech(TechFault::NoPackOfKind) => EditRefusal::TechNeedsPack,
        other => other,
    }
}
