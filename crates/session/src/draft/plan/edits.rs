//! What one edit makes of the draft plan, or why it is refused (SPECS.md
//! rules R8.24 and R8.25, section 10.5). Applying an edit and previewing it
//! both come here, so they always give the same answer. The rules of a
//! valid plan are `sim`'s: every candidate plan goes through its validator.

use sim::data::{layout, pack};
use sim::rules::{
    GivenDrop, check_placement_with, drops_given, is_banned, moves_per_round, pack_box, pack_price,
    packs_per_round, player_for_plan, sells_per_round, validate_plan,
};
use sim::{
    Fx, MatchState, MoveFault, PackId, PlacedPack, PlacementFault, PlanFault, PlannedBeacon,
    PlannedDrop, PlannedMove, PlannedPack, PlannedTech, Rect, RoundPlan, SeatRow, SellFault, Slot,
    Tech, UnitId, UnitKind, Vec2,
};

use super::drop::{drop_spot, drops_rotated};
use super::history::{ArrivedDrop, History, Record};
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
    /// The drops the edit placed ([`settle_drops`]).
    pub(super) arrived: Vec<ArrivedDrop>,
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
    let mut plan = plan_of(state, slot, draft, history, edit)?;
    let arrived = settle_drops(state, slot, draft.plan, &mut plan, history)?;
    validated(state, slot, &plan)?;
    let record = record_of(draft.plan, edit);
    // R8.25: "an edit after which the player would have made more sells
    // than they may ... is refused like one that makes the plan invalid".
    if sells_left(state, slot, &plan, history.own_sold_after(record)).is_none() {
        return Err(EditRefusal::NoSellLeft);
    }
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
        own_sold: history.own_sold_after(record),
    };
    after
        .gold_to_spend(state, slot)
        .ok_or(EditRefusal::NotEnoughGold)?;
    Ok(Outcome {
        plan,
        skip_clicked,
        record,
        arrived,
    })
}

/// What the history makes of `edit`, any but Undo, once `plan` accepted it:
/// the sale of a pack bought this round spends a sell the plan does not show
/// (R20.24).
fn record_of(plan: &RoundPlan, edit: &DraftEdit) -> Record {
    match edit {
        DraftEdit::Sell { pack } if plan.packs.iter().any(|own| pack_id_of(own) == *pack) => {
            Record::SoldOwn
        }
        _ => Record::Edit,
    }
}

/// R20.24: the sells the player in `slot` has left with the draft `plan`
/// and `own_sold` sells spent on packs bought this round, or `None` when
/// they have made more than they may. A drop given and not in the plan was
/// sold and counts too (R8.22), so the plan itself tells of it.
pub(super) fn sells_left(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    own_sold: u32,
) -> Option<u32> {
    let player = player_for_plan(state, slot, plan).ok()?;
    let given = drops_given(state, &player, &plan.packs).len();
    let drops_sold = given.saturating_sub(plan.drops.len());
    let made = u32::try_from(plan.sells.len() + drops_sold)
        .ok()?
        .checked_add(own_sold)?;
    sells_per_round(state, &player).checked_sub(made)
}

/// R20.23: the packs of earlier rounds the player in `slot` can still move
/// this round with the draft `plan`, besides those it moves already.
pub(super) fn moves_left(state: &MatchState, slot: Slot, plan: &RoundPlan) -> u32 {
    let most =
        player_for_plan(state, slot, plan).map_or(0, |player| moves_per_round(state, &player));
    most.saturating_sub(u32::try_from(plan.moves.len()).unwrap_or(u32::MAX))
}

/// The plan `edit`, any but Undo, makes of `draft`, before its drops are
/// settled, `sim` checks it and the sells of the round are counted, which
/// [`outcome`] does for every edit alike.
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
        DraftEdit::Move { packs, delta } => placed_again(state, slot, plan, packs, |packs| {
            for planned in packs {
                planned.centre = planned.centre + *delta;
            }
        }),
        DraftEdit::Rotate { packs } => {
            placed_again(state, slot, plan, packs, |packs| turn(state, slot, packs))
        }
        DraftEdit::Refund { packs } => refunded(plan, packs),
        DraftEdit::Sell { pack } => sold(state, slot, plan, *pack),
        DraftEdit::BuyTech { kind, tech } => tech_bought(plan, *kind, *tech),
        DraftEdit::BuyLevel { pack } => level_bought(plan, *pack),
        DraftEdit::RefundTech { kind, tech } => tech_refunded(plan, *kind, *tech),
        DraftEdit::TakeBackLevel { pack } => level_taken_back(plan, *pack),
        DraftEdit::TakeCard {
            position,
            kind,
            tech,
            pack,
        } => card_taken(plan, *position, (*kind, *tech, *pack)),
        DraftEdit::SkipCard => skip_marked(state, draft),
        DraftEdit::ClearCard => choice_cleared(draft),
        DraftEdit::DrawBeacon { beacon } => with_beacon(plan, Some(*beacon)),
        DraftEdit::RemoveBeacon => with_beacon(plan, None),
        DraftEdit::Undo => Err(EditRefusal::NothingToUndo),
    }
}

/// Whether `edit` would be accepted for `draft`, as far as it tells: Undo,
/// which depends on the history, is not asked here.
/// A buy is answered for the counter the plan and the match state give; the
/// draft itself also knows the counters of packs it refunded or undid
/// (R6.19), which matters only once the counters of bought packs are used
/// up.
pub(in crate::draft) fn check_on_draft(
    state: &MatchState,
    slot: Slot,
    draft: DraftShown<'_>,
    edit: &DraftEdit,
) -> Result<(), EditRefusal> {
    outcome(state, slot, draft, &History::of(draft), edit).map(|_| ())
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
    outcome(state, slot, draft, &History::of(draft), edit)
        .map(|outcome| (outcome.plan, outcome.skip_clicked))
}

/// The ID of a pack of a plan: its first unit's ID (R6.20).
pub(super) fn pack_id_of(planned: &PlannedPack) -> PackId {
    PackId(planned.first_unit_id.0)
}

/// Buy (R8.25): a pack of `kind` takes `counter` and drops into the deploy
/// zone at the free spot nearest the zone's centre, turned for its owner's
/// seat (A90). Checked for the pack limit, then a banned kind, then the
/// gold, then the room, which Bulk Order's free copy needs too: "with no
/// room for it the purchase is refused" (R20.17), as [`settle_drops`] does.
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
    // A spawned kind has no pack to read below: it is refused as R8.22
    // step 1 refuses its number, an unknown kind (R21.13).
    if kind.is_spawned_kind() {
        return Err(EditRefusal::KindBanned);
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
    if gold_left(state, slot, draft) < price {
        return Err(EditRefusal::NotEnoughGold);
    }
    let mut candidate = plan.clone();
    candidate
        .packs
        .push(arriving_pack(state, slot, plan, counter, kind)?);
    Ok(candidate)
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

/// Move and Rotate: `change` is made to the named own packs of this round,
/// its drops among them (R8.25), and, while the player has moves (R20.23), of earlier rounds, all at once;
/// all of them are placed again, or none.
///
/// Moving or rotating several packs is all or none, and one undo step
/// (section 10.5, Q78).
fn placed_again(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
    change: impl Fn(&mut [&mut PlannedPack]),
) -> Result<RoundPlan, EditRefusal> {
    let mut changed = own_packs(arrivals(plan), named);
    let earlier = movable_earlier_packs(state, slot, plan, named)?;
    if changed.is_empty() && earlier.is_empty() {
        return Err(EditRefusal::NoOwnPack);
    }
    let mut candidate = plan.clone();
    let mut again: Vec<PlannedPack> = earlier
        .iter()
        .map(|placed| as_planned(plan, placed))
        .collect();
    let drops = candidate.drops.iter_mut().map(|drop| &mut drop.pack);
    let mut all: Vec<&mut PlannedPack> = candidate
        .packs
        .iter_mut()
        .chain(drops)
        .filter(|planned| changed.contains(&pack_id_of(planned)))
        .chain(&mut again)
        .collect();
    change(&mut all);
    for (placed, pack) in earlier.iter().zip(&again) {
        write_move(&mut candidate, placed, pack);
        changed.push(PackId(placed.first_unit_id.0));
    }
    first_placement_fault(state, slot, &candidate, &changed)
        .map_or(Ok(()), |fault| Err(EditRefusal::Placement(fault)))?;
    Ok(candidate)
}

/// R8.25 with R20.23: the `named` packs of earlier rounds that Move and
/// Rotate act on, as the match state holds them, in purchase order: those
/// `plan` moves already, and the others while there are moves for all of
/// them. "With no move left, those packs are left alone" (P69.2): the edit
/// is refused only when it then has nothing at all to act on in a round in
/// which the player has moves.
fn movable_earlier_packs(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    named: &[PackId],
) -> Result<Vec<PlacedPack>, EditRefusal> {
    let is_moved = |id: UnitId| plan.moves.iter().any(|moved| moved.first_unit_id == id);
    let mut packs: Vec<PlacedPack> = earlier_packs(state, slot, plan)
        .filter(|placed| named.contains(&PackId(placed.first_unit_id.0)))
        .copied()
        .collect();
    let fresh = packs
        .iter()
        .filter(|placed| !is_moved(placed.first_unit_id))
        .count();
    let left = moves_left(state, slot, plan);
    if u32::try_from(fresh).is_ok_and(|fresh| fresh <= left) {
        return Ok(packs);
    }
    if left > 0 {
        return Err(EditRefusal::NoMoveLeft);
    }
    packs.retain(|placed| is_moved(placed.first_unit_id));
    let nothing_else = packs.is_empty() && own_packs(arrivals(plan), named).is_empty();
    if nothing_else && !plan.moves.is_empty() {
        return Err(EditRefusal::NoMoveLeft);
    }
    Ok(packs)
}

/// The packs of earlier rounds that the player in `slot` still has with
/// `plan`: those of the match state it does not sell, where they stood when
/// the build phase began.
fn earlier_packs<'a>(
    state: &'a MatchState,
    slot: Slot,
    plan: &'a RoundPlan,
) -> impl Iterator<Item = &'a PlacedPack> {
    state
        .player(slot)
        .into_iter()
        .flat_map(|player| &player.packs)
        .filter(|placed| !plan.sells.contains(&placed.first_unit_id))
}

/// The pack `placed` of an earlier round as `plan` has it stand: at its
/// entry in `moves`, or where it stood when the build phase began.
fn as_planned(plan: &RoundPlan, placed: &PlacedPack) -> PlannedPack {
    let id = placed.first_unit_id;
    let entry = plan.moves.iter().find(|moved| moved.first_unit_id == id);
    PlannedPack {
        kind: placed.kind as u8,
        centre: entry.map_or(placed.centre, |moved| moved.centre),
        rotated: entry.map_or(placed.rotated, |moved| moved.rotated),
        first_unit_id: id,
    }
}

/// R8.25: writes into `plan` that the pack `placed` of an earlier round now
/// stands as `pack`: "the first move or rotation of such a pack adds its
/// entry to `moves`, later ones change that entry, and a pack brought back
/// to where it stood when the build phase began, turned as it was then,
/// leaves `moves`".
fn write_move(plan: &mut RoundPlan, placed: &PlacedPack, pack: &PlannedPack) {
    let id = placed.first_unit_id;
    let moved = PlannedMove {
        first_unit_id: id,
        centre: pack.centre,
        rotated: pack.rotated,
    };
    let at_home = (moved.centre, moved.rotated) == (placed.centre, placed.rotated);
    let entry = plan
        .moves
        .iter()
        .position(|moved| moved.first_unit_id == id);
    match entry {
        Some(index) if at_home => {
            plan.moves.remove(index);
        }
        Some(index) => {
            if let Some(entry) = plan.moves.get_mut(index) {
                *entry = moved;
            }
        }
        None if at_home => {}
        None => plan.moves.push(moved),
    }
}

/// R8.25: turns `packs` as one block, a quarter turn clockwise on the
/// screen about the centre of the box around them, then moves them all by
/// the least offset that puts the block inside the deploy zone. One pack is
/// a block of its own and keeps its centre (A230).
fn turn(state: &MatchState, slot: Slot, packs: &mut [&mut PlannedPack]) {
    let Some(before) = box_around(packs) else {
        return;
    };
    let pivot = Vec2 {
        x: (before.min.x + before.max.x).div_int(2),
        y: (before.min.y + before.max.y).div_int(2),
    };
    for planned in packs.iter_mut() {
        let from = planned.centre - pivot;
        planned.centre = pivot
            + Vec2 {
                x: -from.y,
                y: from.x,
            };
        planned.rotated = !planned.rotated;
    }
    let (Some(block), Some(zone)) = (box_around(packs), deploy_zone(state, slot)) else {
        return;
    };
    let offset = Vec2 {
        x: offset_inside(block.min.x, block.max.x, zone.min.x, zone.max.x),
        y: offset_inside(block.min.y, block.max.y, zone.min.y, zone.max.y),
    };
    for planned in packs.iter_mut() {
        planned.centre = planned.centre + offset;
    }
}

/// The box around the boxes of `packs`; `None` for no pack.
fn box_around(packs: &[&mut PlannedPack]) -> Option<Rect> {
    packs
        .iter()
        .filter_map(|planned| planned.pack_box())
        .reduce(|all, one| Rect {
            min: Vec2 {
                x: all.min.x.min(one.min.x),
                y: all.min.y.min(one.min.y),
            },
            max: Vec2 {
                x: all.max.x.max(one.max.x),
                y: all.max.y.max(one.max.y),
            },
        })
}

/// The least offset that puts the span from `min` to `max` inside the one
/// from `least` to `most`. A span too long for it still sticks out, and the
/// placement check refuses it.
fn offset_inside(min: Fx, max: Fx, least: Fx, most: Fx) -> Fx {
    if min < least {
        least - min
    } else if max > most {
        most - max
    } else {
        Fx::ZERO
    }
}

/// Refund (R20.24): the named own packs of this round leave the plan and
/// what it paid for them comes back, which the gold left shows (R8.25). The
/// techs stay, also when a pack refunded was the last of its kind (Q151).
/// Refunding several packs is one undo step (section 10.5, Q78). A drop
/// "cannot be refunded" (R20.14), so one that is named is left alone.
fn refunded(plan: &RoundPlan, named: &[PackId]) -> Result<RoundPlan, EditRefusal> {
    let own = own_packs(plan.packs.iter(), named);
    if own.is_empty() {
        return Err(EditRefusal::NoOwnPack);
    }
    let mut candidate = plan.clone();
    candidate
        .packs
        .retain(|planned| !own.contains(&pack_id_of(planned)));
    Ok(candidate)
}

/// Sell (R20.24, R8.25): `pack`, one pack and exactly that one, is sold.
/// Of an earlier round, it becomes an entry of `sells`, "and its entry in
/// `moves` and its levels bought this build phase leave the plan with it,
/// so the gold returned is its `paid` and what those levels cost". Bought
/// this round, it "leaves `packs` as by a refund", and the history counts
/// the sell ([`record_of`]). A drop leaves `drops`, which is how a plan says
/// that it was sold (R8.22). Whether the player has a sell for it is
/// [`outcome`]'s to say.
fn sold(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    pack: PackId,
) -> Result<RoundPlan, EditRefusal> {
    let mut candidate = plan.clone();
    let id = UnitId(pack.0);
    if plan.packs.iter().any(|planned| planned.first_unit_id == id) {
        candidate
            .packs
            .retain(|planned| planned.first_unit_id != id);
    } else if plan.drops.iter().any(|drop| drop.pack.first_unit_id == id) {
        candidate.drops.retain(|drop| drop.pack.first_unit_id != id);
    } else if earlier_packs(state, slot, plan).any(|placed| placed.first_unit_id == id) {
        candidate.sells.push(id);
        candidate.moves.retain(|moved| moved.first_unit_id != id);
        candidate.levels.retain(|&levelled| levelled != id);
    } else {
        return Err(EditRefusal::NoOwnPack);
    }
    Ok(candidate)
}

/// R20.25: "drawing a beacon puts it in `beacon`, in place of the one
/// there; removing it empties the list" (R8.25).
fn with_beacon(plan: &RoundPlan, beacon: Option<PlannedBeacon>) -> Result<RoundPlan, EditRefusal> {
    if beacon.is_none() && plan.beacon.is_empty() {
        return Err(EditRefusal::NoBeacon);
    }
    let mut candidate = plan.clone();
    candidate.beacon = beacon.into_iter().collect();
    Ok(candidate)
}

/// Buy a tech (R8.22 step 4): appended to the plan's techs.
fn tech_bought(plan: &RoundPlan, kind: UnitKind, tech: Tech) -> Result<RoundPlan, EditRefusal> {
    let planned = PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    };
    let mut candidate = plan.clone();
    candidate.techs.push(planned);
    Ok(candidate)
}

/// Buy a level (R17.10; R8.22, the step between 4 and 5): the pack is
/// appended to the plan's levels.
fn level_bought(plan: &RoundPlan, pack: PackId) -> Result<RoundPlan, EditRefusal> {
    let mut candidate = plan.clone();
    candidate.levels.push(UnitId(pack.0));
    Ok(candidate)
}

/// Refund a tech (R8.25, A195): the last entry of the plan's techs that
/// names `kind` and `tech` leaves it, so of a tech with levels the highest
/// level bought this build phase. The validator works the costs of the
/// entries that stay out again (R8.22 step 4), which the gold left shows.
/// With no such entry there is nothing to refund; a level owned from an
/// earlier round is not in the plan.
fn tech_refunded(plan: &RoundPlan, kind: UnitKind, tech: Tech) -> Result<RoundPlan, EditRefusal> {
    let refunded = PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    };
    let last = plan
        .techs
        .iter()
        .rposition(|planned| *planned == refunded)
        .ok_or(EditRefusal::NothingToRefund)?;
    let mut candidate = plan.clone();
    candidate.techs.remove(last);
    Ok(candidate)
}

/// Take back a level (R8.25, Q428): the last entry of the plan's levels
/// that names `pack` leaves it, and what it cost comes back, which the
/// gold left shows. With no such entry there is nothing to take back.
fn level_taken_back(plan: &RoundPlan, pack: PackId) -> Result<RoundPlan, EditRefusal> {
    let last = plan
        .levels
        .iter()
        .rposition(|levelled| levelled.0 == pack.0)
        .ok_or(EditRefusal::NothingToRefund)?;
    let mut candidate = plan.clone();
    candidate.levels.remove(last);
    Ok(candidate)
}

/// R20.8: "Taking a card, changing it and going back to a skip are edits
/// of R8.25: each is refused when it would leave the plan invalid". The
/// card at `position` with `choice` (a kind, a tech, a pack) takes the
/// place of the draft's card or skip; `sim` says whether the round offers
/// it, the player may take it and can pay for it. The drops of the card
/// before it leave and its own are placed ([`settle_drops`]).
fn card_taken(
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
    Ok(candidate)
}

/// R20.8: clicking Skip: the draft's card and its choice go, and the skip's
/// gold counts from now on. Without an offer there is nothing to skip; with
/// Skip clicked already nothing would change. It is refused when the plan
/// without the card is not valid, as when the rest of the plan needs
/// something the card gave; the packs it dropped leave with it.
fn skip_marked(state: &MatchState, draft: DraftShown<'_>) -> Result<RoundPlan, EditRefusal> {
    if state.offer.is_none() {
        return Err(EditRefusal::Card);
    }
    if draft.skip_clicked {
        return Err(EditRefusal::NoCardTaken);
    }
    Ok(without_card(draft.plan))
}

/// R20.8: clicking what is marked, the card or Skip, "which leaves nothing
/// chosen" (section 20.10).
fn choice_cleared(draft: DraftShown<'_>) -> Result<RoundPlan, EditRefusal> {
    if draft.plan.card == RoundPlan::NO_CARD && !draft.skip_clicked {
        return Err(EditRefusal::NoCardTaken);
    }
    Ok(without_card(draft.plan))
}

/// `plan` with no card and no choice.
fn without_card(plan: &RoundPlan) -> RoundPlan {
    let mut candidate = plan.clone();
    candidate.card = RoundPlan::NO_CARD;
    candidate.card_kind = RoundPlan::NO_KIND;
    candidate.card_tech = RoundPlan::NO_TECH;
    candidate.card_pack = RoundPlan::NO_PACK;
    candidate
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
/// round, in their order and each once (section 10.5).
fn own_packs<'a>(packs: impl Iterator<Item = &'a PlannedPack>, named: &[PackId]) -> Vec<PackId> {
    packs
        .map(pack_id_of)
        .filter(|pack| named.contains(pack))
        .collect()
}

/// A pack on the player's board as a draft plan leaves it.
struct StandingPack {
    id: PackId,
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
}

/// Where the packs of the player in `slot` stand with `plan`: those of
/// earlier rounds it does not sell, moved as it moves them, then its own,
/// the drops last.
fn board(state: &MatchState, slot: Slot, plan: &RoundPlan) -> Vec<StandingPack> {
    let earlier = earlier_packs(state, slot, plan).map(|placed| {
        let id = placed.first_unit_id;
        let moved = plan.moves.iter().find(|moved| moved.first_unit_id == id);
        StandingPack {
            id: PackId(id.0),
            kind: placed.kind,
            centre: moved.map_or(placed.centre, |moved| moved.centre),
            rotated: moved.map_or(placed.rotated, |moved| moved.rotated),
        }
    });
    let own = arrivals(plan).filter_map(|planned| {
        Some(StandingPack {
            id: pack_id_of(planned),
            kind: UnitKind::from_number(planned.kind)?,
            centre: planned.centre,
            rotated: planned.rotated,
        })
    });
    earlier.chain(own).collect()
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
    let board = board(state, slot, candidate);
    board
        .iter()
        .filter(|pack| changed.contains(&pack.id))
        .filter_map(|pack| placement_fault(state, slot, &board, pack))
        .min_by_key(|&fault| rule_order(fault))
}

/// R8.24 for `changed`, a pack of `board`, against every other pack of it.
fn placement_fault(
    state: &MatchState,
    slot: Slot,
    board: &[StandingPack],
    changed: &StandingPack,
) -> Option<PlacementFault> {
    let others = board
        .iter()
        .filter(|pack| pack.id != changed.id)
        .map(|pack| pack_box(pack.kind, pack.centre, pack.rotated));
    check_placement_with(
        state,
        slot,
        others,
        changed.kind,
        changed.centre,
        changed.rotated,
    )
    .err()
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
        PlanFault::Sell(SellFault::NoneLeft) => EditRefusal::NoSellLeft,
        PlanFault::Move(MoveFault::NoneLeft) => EditRefusal::NoMoveLeft,
        PlanFault::Move(MoveFault::Placement(fault)) => EditRefusal::Placement(fault),
        // No edit of this file names a pack the player does not have, or
        // one twice.
        PlanFault::Sell(SellFault::NoSuchPack)
        | PlanFault::Move(MoveFault::NoSuchPack | MoveFault::MovedTwice) => EditRefusal::NoOwnPack,
        PlanFault::Beacon(fault) => EditRefusal::Beacon(fault),
        // Step 0a of R20.10. `drops` fails only in a plan no edit of this
        // file makes: it holds what the plan's cards give
        // ([`settle_drops`]).
        PlanFault::Card | PlanFault::Drop => EditRefusal::Card,
    }
}
