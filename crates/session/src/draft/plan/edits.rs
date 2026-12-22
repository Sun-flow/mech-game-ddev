//! What one edit makes of the draft plan, or why it is refused (SPECS.md
//! rules R8.24 and R8.25, section 10.5). Applying an edit and previewing it
//! both come here, so they always give the same answer. The rules of a
//! valid plan are `sim`'s: every candidate plan goes through its validator.

use sim::data::{layout, pack};
use sim::rules::{
    GivenDrop, check_placement, drops_given, is_banned, pack_box, pack_price, packs_per_round,
    player_for_plan, validate_plan,
};
use sim::{
    MatchState, PackId, PlacementFault, PlanFault, PlannedDrop, PlannedPack, PlannedTech, Rect,
    RoundPlan, SeatRow, Slot, Tech, UnitId, UnitKind, Vec2,
};

use super::drop::{drop_spot, drops_rotated};
use super::history::{ArrivedDrop, History, Record};
use crate::draft::edit::{DraftEdit, EditRefusal};
use crate::draft::preview::gold_left;

/// An accepted edit: the plan after it and what it does to the history.
pub(super) struct Outcome {
    /// The plan after the edit.
    pub(super) plan: RoundPlan,
    /// What the history makes of it.
    pub(super) record: Record,
    /// The drops the edit placed ([`settle_drops`]).
    pub(super) arrived: Vec<ArrivedDrop>,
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
        DraftEdit::Buy { kind } => bought(state, slot, plan, history, *kind),
        DraftEdit::Move { packs, delta } => placed_again(state, slot, plan, packs, |planned| {
            planned.centre = planned.centre + *delta;
        }),
        DraftEdit::Rotate { packs } => placed_again(state, slot, plan, packs, |planned| {
            rotate_inside_zone(state, slot, planned);
        }),
        DraftEdit::Sell { packs } => sold(state, slot, plan, history, packs),
        DraftEdit::BuyTech { kind, tech } => tech_bought(state, slot, plan, *kind, *tech),
        DraftEdit::BuyLevel { pack } => level_bought(state, slot, plan, *pack),
        DraftEdit::SellTech { kind, tech } => tech_sold(state, slot, plan, *kind, *tech),
        DraftEdit::TakeBackLevel { pack } => level_taken_back(state, slot, plan, *pack),
        DraftEdit::TakeCard {
            position,
            kind,
            tech,
            pack,
        } => {
            let choice = (*kind, *tech, *pack);
            card_taken(state, slot, plan, history, *position, choice)
        }
        DraftEdit::SkipCard => card_dropped(state, slot, plan, history),
        DraftEdit::Undo => undone(history),
    }
}

/// Whether `edit` would be accepted for a draft whose plan is `plan`, as far
/// as the plan tells: Undo, which depends on the history, is not asked here.
/// A buy is answered for the counter the plan and the match state give; the
/// draft itself also knows the counters of packs it sold or undid (R6.19),
/// which matters only once the counters of bought packs are used up.
pub(in crate::draft) fn check_on_plan(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    outcome(state, slot, plan, &History::default(), edit).map(|_| ())
}

/// The plan `edit` would leave of `plan`, as [`check_on_plan`] asks: what a
/// preview compares with the plan as it stands.
pub(in crate::draft) fn plan_after(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    edit: &DraftEdit,
) -> Result<RoundPlan, EditRefusal> {
    outcome(state, slot, plan, &History::default(), edit).map(|outcome| outcome.plan)
}

/// R8.25, rotating: `wanted` moved the least distance that puts the box of
/// a pack of `kind` inside the deploy zone of `slot`. A slot without a zone
/// leaves it where it is.
fn centre_in_zone(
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

/// Buy (R8.25): a pack of `kind` takes the next free counter and drops into
/// the deploy zone at the free spot nearest the zone's centre, turned for
/// its owner's seat (A90). Checked for the pack limit, then a banned kind,
/// then the gold, then the room, which Bulk Order's free copy needs too:
/// "with no room for it the purchase is refused" (R20.17).
fn bought(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    history: &History,
    kind: UnitKind,
) -> Result<Outcome, EditRefusal> {
    let counter = history.next_free_counter(state, slot, plan);
    // In the order of R8.22: the number of packs (step 1), with it the
    // counters of bought packs (step 2, R6.19), the kind (step 1), the gold
    // (step 5).
    // R20.10: the limit and the price are those of the player as the
    // plan's card leaves them, whom the plan's check reads too. A draft is
    // valid after every edit (R8.25), so only a slot with no player has
    // none: it gets the match's limit and the cost of section 12.2.
    let player = player_for_plan(state, slot, plan).ok();
    let most_packs = player
        .as_ref()
        .map_or(state.rules.packs_per_round, |player| {
            packs_per_round(state, player)
        });
    if u32::try_from(plan.packs.len()).map_or(true, |bought| bought >= most_packs) {
        return Err(EditRefusal::PackLimit);
    }
    // A buy for which the counters are used up is refused as the pack limit
    // is.
    if !counters_left(counter, kind) {
        return Err(EditRefusal::PackLimit);
    }
    if is_banned(state, kind) {
        return Err(EditRefusal::KindBanned);
    }
    // R20.16: the price the plan's check will take for it.
    let price = player
        .as_ref()
        .map_or(pack(kind).cost, |player| pack_price(player, kind));
    if gold_left(state, slot, plan) < price {
        return Err(EditRefusal::NotEnoughGold);
    }
    let mut candidate = plan.clone();
    let bought = arriving_pack(state, slot, plan, counter, kind)?;
    candidate.packs.push(bought);
    let arrived = settle_drops(state, slot, plan, &mut candidate, history)?;
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived,
    })
}

/// Whether a pack of `kind` whose first unit takes `counter` stays within
/// the counters of bought packs (R6.19). Asked before an ID is made,
/// because an ID keeps only the counter's low 24 bits.
fn counters_left(counter: u32, kind: UnitKind) -> bool {
    pack(kind)
        .size
        .checked_sub(1)
        .and_then(|rest| counter.checked_add(rest))
        .is_some_and(|last| last <= UnitId::MAX_PACK_COUNTER)
}

/// R8.25: a pack of `kind` as it arrives in the deploy zone with `plan` as
/// the draft stands, its first unit's counter being `counter`: bought, or a
/// drop, which is placed "at the spot R8.25 gives a bought pack" (R20.14).
/// Refused when the zone has no room for it.
fn arriving_pack(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    counter: u32,
    kind: UnitKind,
) -> Result<PlannedPack, EditRefusal> {
    let rotated = seat(state, slot).is_some_and(|seat| drops_rotated(seat.camera_up));
    let centre = drop_spot(state, slot, plan, kind, rotated).ok_or(EditRefusal::NoRoom)?;
    Ok(PlannedPack {
        kind: kind as u8,
        centre,
        rotated,
        first_unit_id: UnitId::from_parts(slot, counter),
    })
}

/// R20.14 and R20.17: gives `candidate`, the plan an edit made of `before`,
/// the drops its cards give it. "Taking a drop card places each of its packs
/// at once", and so is Bulk Order's copy; a drop the cards no longer give,
/// because the card was changed or "a refund or a change of card makes
/// another pack the third", leaves the draft. Every other drop stays as it
/// is, where the player has moved it: of two drops of one kind and level
/// the one that goes is the one given by what the edit took away, which
/// `history` remembers of each. Returns the drops that arrived, with what
/// gave them, for the history.
///
/// Only what the edit changed is touched: a drop given before and after it
/// that has no entry was sold (R20.24) and stays sold. Refused when the
/// zone has no room for a new drop, "so a draft never holds a drop that is
/// not placed".
fn settle_drops(
    state: &MatchState,
    slot: Slot,
    before: &RoundPlan,
    candidate: &mut RoundPlan,
    history: &History,
) -> Result<Vec<ArrivedDrop>, EditRefusal> {
    let given_to = |plan: &RoundPlan| -> Result<Vec<GivenDrop>, EditRefusal> {
        let player =
            player_for_plan(state, slot, plan).map_err(|error| refusal_for(error.fault))?;
        Ok(drops_given(state, &player, &plan.packs))
    };
    let mut gone = given_to(before)?;
    let mut new = Vec::new();
    for given in given_to(candidate)? {
        match gone.iter().position(|had| *had == given) {
            Some(place) => {
                gone.remove(place);
            }
            None => new.push(given),
        }
    }
    for given in gone {
        // A preview has no history and takes the last that fits.
        let is_gone = |entry: &PlannedDrop| {
            let source = history.source_of_drop(entry.pack.first_unit_id);
            given.is(entry) && source.is_none_or(|copy_of| copy_of == given.copy_of)
        };
        if let Some(place) = candidate.drops.iter().rposition(is_gone) {
            candidate.drops.remove(place);
        }
    }
    let mut arrived = Vec::new();
    for GivenDrop {
        kind,
        level,
        copy_of,
    } in new
    {
        let counter = history.next_free_counter(state, slot, candidate);
        if !counters_left(counter, kind) {
            return Err(EditRefusal::PackLimit);
        }
        let pack = arriving_pack(state, slot, candidate, counter, kind)?;
        candidate.drops.push(PlannedDrop { pack, level });
        arrived.push(ArrivedDrop {
            first_unit_id: pack.first_unit_id,
            copy_of,
        });
    }
    Ok(arrived)
}

/// Move and Rotate: `change` is made to each of the named own packs of this
/// round, the drops among them (R8.25), and all of them are placed again, or
/// none.
///
/// Moving or rotating several packs is all or none, and one undo step
/// (section 10.5, Q78).
fn placed_again(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
    change: impl Fn(&mut PlannedPack),
) -> Result<Outcome, EditRefusal> {
    let own = own_packs(arrivals(plan), named)?;
    let mut candidate = plan.clone();
    let drops = candidate.drops.iter_mut().map(|drop| &mut drop.pack);
    for planned in candidate.packs.iter_mut().chain(drops) {
        if own.contains(&pack_id_of(planned)) {
            change(planned);
        }
    }
    first_placement_fault(state, slot, &candidate, &own)
        .map_or(Ok(()), |fault| Err(EditRefusal::Placement(fault)))?;
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived: Vec::new(),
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
/// refunded, which the gold left shows (R8.25). The techs stay, also when a
/// pack sold was the last of its kind (Q151). It is refused only where it
/// makes another pack Bulk Order's third and there is no room for its copy
/// (R20.17). Selling several packs is one undo step (section 10.5, Q78). A drop "cannot be refunded" (R20.14), so one that is
/// named is left alone.
fn sold(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    history: &History,
    named: &[PackId],
) -> Result<Outcome, EditRefusal> {
    let own = own_packs(plan.packs.iter(), named)?;
    let mut candidate = plan.clone();
    candidate
        .packs
        .retain(|planned| !own.contains(&pack_id_of(planned)));
    let arrived = settle_drops(state, slot, plan, &mut candidate, history)?;
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived,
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
        record: Record::Edit,
        arrived: Vec::new(),
    })
}

/// Buy a level (R17.10; R8.22, the step between 4 and 5): the pack is
/// appended to the plan's levels.
fn level_bought(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    pack: PackId,
) -> Result<Outcome, EditRefusal> {
    let mut candidate = plan.clone();
    candidate.levels.push(UnitId(pack.0));
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived: Vec::new(),
    })
}

/// Sell a tech (R8.25, A195): the last entry of the plan's techs that
/// names `kind` and `tech` leaves it, so of a tech with levels the highest
/// level bought this build phase. The validator works the costs of the
/// entries that stay out again (R8.22 step 4), which the gold left shows.
/// With no such entry there is nothing to sell; a level owned from an
/// earlier round is not in the plan.
fn tech_sold(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    kind: UnitKind,
    tech: Tech,
) -> Result<Outcome, EditRefusal> {
    let sold = PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    };
    let last = plan
        .techs
        .iter()
        .rposition(|planned| *planned == sold)
        .ok_or(EditRefusal::NothingToSell)?;
    let mut candidate = plan.clone();
    candidate.techs.remove(last);
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived: Vec::new(),
    })
}

/// Take back a level (R8.25, Q428): the last entry of the plan's levels
/// that names `pack` leaves it, and what it cost comes back, which the
/// gold left shows. With no such entry there is nothing to take back.
fn level_taken_back(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    pack: PackId,
) -> Result<Outcome, EditRefusal> {
    let last = plan
        .levels
        .iter()
        .rposition(|levelled| levelled.0 == pack.0)
        .ok_or(EditRefusal::NothingToSell)?;
    let mut candidate = plan.clone();
    candidate.levels.remove(last);
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived: Vec::new(),
    })
}

/// R20.8: "Taking a card, changing it and going back to a skip are edits
/// of R8.25: each is refused when it would leave the plan invalid". The
/// card at `position` with `choice` (a kind, a tech, a pack) takes the
/// place of the draft's card or skip; `sim` says whether the round offers
/// it, the player may take it and can pay for it. The drops of the card
/// before it leave and its own are placed ([`settle_drops`]).
fn card_taken(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    history: &History,
    position: u8,
    choice: (Option<UnitKind>, Option<Tech>, Option<PackId>),
) -> Result<Outcome, EditRefusal> {
    let (kind, tech, pack) = choice;
    // A skip is its own edit, and a pack is never named by 0, the "none"
    // of `card_pack` (R6.19: a counter is at least 1).
    if position == RoundPlan::NO_CARD || pack == Some(PackId(RoundPlan::NO_PACK.0)) {
        return Err(EditRefusal::Card);
    }
    let mut candidate = plan.clone();
    candidate.card = position;
    candidate.card_kind = kind.map_or(RoundPlan::NO_KIND, |kind| kind as u8);
    candidate.card_tech = tech.map_or(RoundPlan::NO_TECH, |tech| tech as u8);
    candidate.card_pack = pack.map_or(RoundPlan::NO_PACK, |pack| UnitId(pack.0));
    let arrived = settle_drops(state, slot, plan, &mut candidate, history)?;
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived,
    })
}

/// R20.8: going back to a skip: the draft's card and its choice go; with
/// no card there is nothing to drop. It is refused when the plan without
/// the card is not valid, as when the rest of the plan needs something the
/// card gave; the packs it dropped leave with it.
fn card_dropped(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    history: &History,
) -> Result<Outcome, EditRefusal> {
    if plan.card == RoundPlan::NO_CARD {
        return Err(EditRefusal::NoCardTaken);
    }
    let mut candidate = plan.clone();
    candidate.card = RoundPlan::NO_CARD;
    candidate.card_kind = RoundPlan::NO_KIND;
    candidate.card_tech = RoundPlan::NO_TECH;
    candidate.card_pack = RoundPlan::NO_PACK;
    let arrived = settle_drops(state, slot, plan, &mut candidate, history)?;
    validated(state, slot, &candidate)?;
    Ok(Outcome {
        plan: candidate,
        record: Record::Edit,
        arrived,
    })
}

/// Undo (R8.25, Q143): the plan is again what it was before the most
/// recent edit that has not been undone. That plan was valid in this build
/// phase, so nothing is checked and an Undo with a step left is never
/// refused.
fn undone(history: &History) -> Result<Outcome, EditRefusal> {
    let before = history
        .plan_before_last_edit()
        .ok_or(EditRefusal::NothingToUndo)?;
    Ok(Outcome {
        plan: before.clone(),
        record: Record::Undone,
        arrived: Vec::new(),
    })
}

/// The packs that arrive with `plan`: those bought, in purchase order, then
/// the drops (R20.14).
pub(super) fn arrivals(plan: &RoundPlan) -> impl Iterator<Item = &PlannedPack> {
    plan.packs
        .iter()
        .chain(plan.drops.iter().map(|drop| &drop.pack))
}

/// The IDs of the `named` packs that are among `packs`, own packs of this
/// round, in their order and each once; refused when there is none (section
/// 10.5).
fn own_packs<'a>(
    packs: impl Iterator<Item = &'a PlannedPack>,
    named: &[PackId],
) -> Result<Vec<PackId>, EditRefusal> {
    let own: Vec<PackId> = packs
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
    let placed = arrivals(candidate).find(|planned| pack_id_of(planned) == changed)?;
    let kind = UnitKind::from_number(placed.kind)?;
    let others: Vec<PlannedPack> = arrivals(candidate)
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

/// The seat of `slot` in the match's layout (section 12.5).
fn seat(state: &MatchState, slot: Slot) -> Option<&'static SeatRow> {
    layout(state.layout).seat(slot)
}

/// The deploy zone of `slot` in the match's layout (section 12.5).
pub(super) fn deploy_zone(state: &MatchState, slot: Slot) -> Option<Rect> {
    seat(state, slot).map(|seat| seat.deploy_zone)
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
        PlanFault::Level(fault) => EditRefusal::Level(fault),
        PlanFault::Gold => EditRefusal::NotEnoughGold,
        // Step 0a of R20.10. The lists of R20.8 fail only in a plan no
        // edit of this file makes: `drops` holds what the plan's cards give
        // ([`settle_drops`]), and package 69 gives the others refusals of
        // their own with the edits that fill them.
        PlanFault::Card
        | PlanFault::Sell
        | PlanFault::Move
        | PlanFault::Drop
        | PlanFault::Beacon => EditRefusal::Card,
    }
}
