//! What one edit makes of the draft plan, or why it is refused (SPECS.md
//! rules R8.24 and R8.25, section 10.5). Applying an edit and previewing it
//! both come here, so they always give the same answer. The rules of a
//! valid plan are `sim`'s: every candidate plan goes through its validator.

use sim::data::{layout, pack};
use sim::rules::{
    check_placement, is_banned, pack_box, pack_price, packs_per_round, player_for_plan,
    validate_plan,
};
use sim::{
    MatchState, PackId, PlacementFault, PlanFault, PlannedPack, PlannedTech, Rect, RoundPlan,
    SeatRow, Slot, Tech, UnitId, UnitKind, Vec2,
};

use super::drop::{drop_spot, drops_rotated};
use super::history::{History, Record};
use crate::draft::edit::{DraftEdit, EditRefusal};
use crate::draft::preview::gold_left;
use crate::draft::shown::DraftShown;

/// An accepted edit: the draft after it and what it does to the history.
pub(super) struct Outcome {
    /// The plan after the edit.
    pub(super) plan: RoundPlan,
    /// Whether Skip counts as clicked after the edit (R20.8).
    pub(super) skip_clicked: bool,
    /// What the history makes of it.
    pub(super) record: Record,
}

/// What `edit` makes of `draft`, the draft of the player in `slot` whose
/// undo history is `history`, or why it is refused. Nothing is changed.
pub(super) fn outcome(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
    history: &History,
    edit: &DraftEdit,
) -> Result<Outcome, EditRefusal> {
    if matches!(edit, DraftEdit::Undo) {
        return undone(history);
    }
    let plan = plan_of(state, slot, draft, history, edit)?;
    let skip_clicked = match edit {
        DraftEdit::SkipCard => true,
        DraftEdit::TakeCard { .. } | DraftEdit::ClearCard => false,
        _ => draft.skip_clicked,
    };
    // R20.8: the gold of a skip that was not clicked cannot be spent. The
    // plan's check, which counts it (R20.6), cannot tell.
    let after = DraftShown {
        plan: &plan,
        skip_clicked,
    };
    after
        .gold_to_spend(state, slot)
        .ok_or(EditRefusal::NotEnoughGold)?;
    Ok(Outcome {
        plan,
        skip_clicked,
        record: Record::Edit,
    })
}

/// The plan `edit`, any but Undo, makes of `draft`, checked by `sim`.
fn plan_of(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
    history: &History,
    edit: &DraftEdit,
) -> Result<RoundPlan, EditRefusal> {
    let plan = draft.plan;
    match edit {
        DraftEdit::Buy { kind } => {
            let counter = history.next_free_counter(state, slot, plan);
            bought(state, slot, draft, counter, *kind)
        }
        DraftEdit::Move { packs, delta } => placed_again(state, slot, plan, packs, |planned| {
            planned.centre = planned.centre + *delta;
        }),
        DraftEdit::Rotate { packs } => placed_again(state, slot, plan, packs, |planned| {
            rotate_inside_zone(state, slot, planned);
        }),
        DraftEdit::Sell { packs } => sold(state, slot, plan, packs),
        DraftEdit::BuyTech { kind, tech } => tech_bought(state, slot, plan, *kind, *tech),
        DraftEdit::BuyLevel { pack } => level_bought(state, slot, plan, *pack),
        DraftEdit::SellTech { kind, tech } => tech_sold(state, slot, plan, *kind, *tech),
        DraftEdit::TakeBackLevel { pack } => level_taken_back(state, slot, plan, *pack),
        DraftEdit::TakeCard {
            position,
            kind,
            tech,
            pack,
        } => card_taken(state, slot, plan, *position, (*kind, *tech, *pack)),
        DraftEdit::SkipCard => skip_marked(state, slot, draft),
        DraftEdit::ClearCard => choice_cleared(state, slot, draft),
        DraftEdit::Undo => Err(EditRefusal::NothingToUndo),
    }
}

/// Whether `edit` would be accepted for `draft`, as far as it tells: Undo,
/// which depends on the history, is not asked here.
/// A buy is answered for the counter the plan and the match state give; the
/// draft itself also knows the counters of packs it sold or undid (R6.19),
/// which matters only once the counters of bought packs are used up.
pub(in crate::draft) fn check_on_draft(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    outcome(state, slot, draft, &History::default(), edit).map(|_| ())
}

/// The plan `edit` would leave of `draft` and whether Skip would count as
/// clicked, as [`check_on_draft`] asks: what a preview compares with the
/// draft as it stands.
pub(in crate::draft) fn draft_after(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
    edit: &DraftEdit,
) -> Result<(RoundPlan, bool), EditRefusal> {
    outcome(state, slot, draft, &History::default(), edit)
        .map(|outcome| (outcome.plan, outcome.skip_clicked))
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

/// Buy (R8.25): a pack of `kind` takes `counter` and drops into the deploy
/// zone at the free spot nearest the zone's centre, turned for its owner's
/// seat (A90). Checked for the pack limit, then a banned kind, then the
/// gold, then the room.
fn bought(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
    counter: u32,
    kind: UnitKind,
) -> Result<RoundPlan, EditRefusal> {
    let plan = draft.plan;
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
    // is. Checked before the ID is made, because an ID keeps only the
    // counter's low 24 bits.
    let last_counter = pack(kind)
        .size
        .checked_sub(1)
        .and_then(|rest| counter.checked_add(rest));
    if last_counter.is_none_or(|last| last > UnitId::MAX_PACK_COUNTER) {
        return Err(EditRefusal::PackLimit);
    }
    if is_banned(state, kind) {
        return Err(EditRefusal::KindBanned);
    }
    // R20.16: the price the plan's check will take for it.
    let price = player
        .as_ref()
        .map_or(pack(kind).cost, |player| pack_price(player, kind));
    if gold_left(state, slot, draft) < price {
        return Err(EditRefusal::NotEnoughGold);
    }
    let rotated = seat(state, slot).is_some_and(|seat| drops_rotated(seat.camera_up));
    let centre = drop_spot(state, slot, plan, kind, rotated).ok_or(EditRefusal::NoRoom)?;
    let first_unit_id = UnitId::from_parts(slot, counter);
    let mut candidate = plan.clone();
    candidate.packs.push(PlannedPack {
        kind: kind as u8,
        centre,
        rotated,
        first_unit_id,
    });
    validated(state, slot, &candidate)?;
    Ok(candidate)
}

/// Move and Rotate: `change` is made to each of the named own packs of this
/// round, and all of them are placed again, or none.
///
/// Moving or rotating several packs is all or none, and one undo step
/// (section 10.5, Q78).
fn placed_again(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
    change: impl Fn(&mut PlannedPack),
) -> Result<RoundPlan, EditRefusal> {
    let own = own_packs(plan, named)?;
    let mut candidate = plan.clone();
    for planned in &mut candidate.packs {
        if own.contains(&pack_id_of(planned)) {
            change(planned);
        }
    }
    first_placement_fault(state, slot, &candidate, &own)
        .map_or(Ok(()), |fault| Err(EditRefusal::Placement(fault)))?;
    validated(state, slot, &candidate)?;
    Ok(candidate)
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
/// pack sold was the last of its kind (Q151), so a sale of own packs of
/// this round is never refused. Selling several packs is one undo step
/// (section 10.5, Q78).
fn sold(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
) -> Result<RoundPlan, EditRefusal> {
    let own = own_packs(plan, named)?;
    let mut candidate = plan.clone();
    candidate
        .packs
        .retain(|planned| !own.contains(&pack_id_of(planned)));
    validated(state, slot, &candidate)?;
    Ok(candidate)
}

/// Buy a tech (R8.22 step 4): appended to the plan's techs.
fn tech_bought(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    kind: UnitKind,
    tech: Tech,
) -> Result<RoundPlan, EditRefusal> {
    let planned = PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    };
    let mut candidate = plan.clone();
    candidate.techs.push(planned);
    validated(state, slot, &candidate)?;
    Ok(candidate)
}

/// Buy a level (R17.10; R8.22, the step between 4 and 5): the pack is
/// appended to the plan's levels.
fn level_bought(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    pack: PackId,
) -> Result<RoundPlan, EditRefusal> {
    let mut candidate = plan.clone();
    candidate.levels.push(UnitId(pack.0));
    validated(state, slot, &candidate)?;
    Ok(candidate)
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
) -> Result<RoundPlan, EditRefusal> {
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
    Ok(candidate)
}

/// Take back a level (R8.25, Q428): the last entry of the plan's levels
/// that names `pack` leaves it, and the pack's cost comes back, which the
/// gold left shows. With no such entry there is nothing to take back.
fn level_taken_back(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    pack: PackId,
) -> Result<RoundPlan, EditRefusal> {
    let last = plan
        .levels
        .iter()
        .rposition(|levelled| levelled.0 == pack.0)
        .ok_or(EditRefusal::NothingToSell)?;
    let mut candidate = plan.clone();
    candidate.levels.remove(last);
    validated(state, slot, &candidate)?;
    Ok(candidate)
}

/// R20.8: "Taking a card, changing it and going back to a skip are edits
/// of R8.25: each is refused when it would leave the plan invalid". The
/// card at `position` with `choice` (a kind, a tech, a pack) takes the
/// place of the draft's card or skip; `sim` says whether the round offers
/// it, the player may take it and can pay for it.
fn card_taken(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    position: u8,
    choice: (Option<UnitKind>, Option<Tech>, Option<PackId>),
) -> Result<RoundPlan, EditRefusal> {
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
    validated(state, slot, &candidate)?;
    Ok(candidate)
}

/// R20.8: clicking Skip: the draft's card and its choice go, and the skip's
/// gold counts from now on. Without an offer there is nothing to skip; with
/// Skip clicked already nothing would change. It is refused when the plan
/// without the card is not valid, as when the rest of the plan needs
/// something the card gave.
fn skip_marked(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
) -> Result<RoundPlan, EditRefusal> {
    if state.offer.is_none() {
        return Err(EditRefusal::Card);
    }
    if draft.skip_clicked {
        return Err(EditRefusal::NoCardTaken);
    }
    without_card(state, slot, draft.plan)
}

/// R20.8: clicking what is marked, the card or Skip, "which leaves nothing
/// chosen" (section 20.10).
fn choice_cleared(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
) -> Result<RoundPlan, EditRefusal> {
    if draft.plan.card == RoundPlan::NO_CARD && !draft.skip_clicked {
        return Err(EditRefusal::NoCardTaken);
    }
    without_card(state, slot, draft.plan)
}

/// `plan` with no card and no choice.
fn without_card(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
) -> Result<RoundPlan, EditRefusal> {
    let mut candidate = plan.clone();
    candidate.card = RoundPlan::NO_CARD;
    candidate.card_kind = RoundPlan::NO_KIND;
    candidate.card_tech = RoundPlan::NO_TECH;
    candidate.card_pack = RoundPlan::NO_PACK;
    validated(state, slot, &candidate)?;
    Ok(candidate)
}

/// Undo (R8.25, Q143): the plan is again what it was before the most
/// recent edit that has not been undone. That plan was valid in this build
/// phase, so nothing is checked and an Undo with a step left is never
/// refused.
fn undone(history: &History) -> Result<Outcome, EditRefusal> {
    let before = history
        .before_last_edit()
        .ok_or(EditRefusal::NothingToUndo)?;
    Ok(Outcome {
        plan: before.plan.clone(),
        skip_clicked: before.skip_clicked,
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
        // edit of this file makes: packages 66 and 69 give them refusals
        // of their own with the edits that fill them.
        PlanFault::Card
        | PlanFault::Sell
        | PlanFault::Move
        | PlanFault::Drop
        | PlanFault::Beacon => EditRefusal::Card,
    }
}
