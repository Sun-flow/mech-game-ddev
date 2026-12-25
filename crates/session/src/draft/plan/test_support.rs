//! Builders shared by the tests of the draft plan and of its previews. Every
//! state is built through `sim`'s public interface.

use sim::data::pack;
use sim::rules::{PlacedPack, apply_plan, begin_round, new_match, validate_plan};
use sim::{
    Fx, LayoutId, MatchState, PackId, PlannedPack, PlannedTech, RoundPlan, Slot, Tech, UnitId,
    UnitKind, Vec2, WallLayoutId,
};

use crate::draft::{DraftEdit, DraftPlan, EditRefusal, check_edit};

/// Wall layout 1, "Centre block": one wall at (1,000, 1,750), half width 85,
/// half height 165 (section 12.5). Its blocked rectangle (R8.2), by hand: the
/// wall grown by 15 spans x 900 to 1,100 and y 1,570 to 1,930; the cells
/// whose centres (10 c + 5) lie in it are columns 90 to 109 and rows 157 to
/// 192, so the rectangle runs from (900, 1,570) to (1,100 less raw 1, 1,930
/// less raw 1).
pub(crate) const CENTRE_BLOCK: WallLayoutId = WallLayoutId(1);

/// The player of slot 0, whose deploy zone in the duel layout is x 0 to
/// 1,000, y 0 to 3,500 (section 12.5).
pub(crate) const PLAYER_0: Slot = Slot(0);

/// The player of slot 1, whose deploy zone is x 1,000 to 2,000, y 0 to 3,500.
pub(crate) const PLAYER_1: Slot = Slot(1);

/// The point (x, y) in whole world units.
pub(crate) fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// The ID of the pack whose first unit has `counter` and belongs to `slot`.
pub(crate) fn pack_id(slot: Slot, counter: u32) -> PackId {
    PackId(UnitId::from_parts(slot, counter).0)
}

/// The first unit ID of the pack whose first unit has `counter` and belongs
/// to `slot`.
pub(crate) fn unit_id(slot: Slot, counter: u32) -> UnitId {
    UnitId::from_parts(slot, counter)
}

/// A duel in the build phase of round 1, with `wall_layout`, in which every
/// player holds `gold`.
pub(crate) fn round_one(wall_layout: WallLayoutId, gold: u32) -> MatchState {
    let mut state = new_match(LayoutId::Duel, wall_layout);
    begin_round(&mut state);
    set_gold(&mut state, gold);
    state
}

/// A duel without walls in the build phase of round 1, every player holding
/// `gold`.
pub(crate) fn open_round_one(gold: u32) -> MatchState {
    round_one(WallLayoutId::NONE, gold)
}

/// A duel without walls in the build phase of round 2, after player 0 locked
/// in `earlier` in round 1; every player holds `gold`.
pub(crate) fn round_two_after(earlier: &RoundPlan, gold: u32) -> MatchState {
    let mut state = open_round_one(100_000);
    apply_plan(&mut state, PLAYER_0, earlier).expect("the round 1 plan of the test is valid");
    begin_round(&mut state);
    set_gold(&mut state, gold);
    state
}

/// Every player of `state` holds `gold`.
fn set_gold(state: &mut MatchState, gold: u32) {
    for player in &mut state.players {
        player.gold = gold;
    }
}

/// A pack of player 0's plan, in the form of R8.21.
pub(crate) fn planned(kind: UnitKind, counter: u32, centre: Vec2, rotated: bool) -> PlannedPack {
    PlannedPack {
        kind: kind as u8,
        centre,
        rotated,
        first_unit_id: unit_id(PLAYER_0, counter),
    }
}

/// A tech purchase in the form of R8.21.
pub(crate) fn planned_tech(kind: UnitKind, tech: Tech) -> PlannedTech {
    PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    }
}

/// The edit that buys a pack of `kind`.
pub(crate) fn buy(kind: UnitKind) -> DraftEdit {
    DraftEdit::Buy { kind }
}

/// Sets a test up: buys a pack of `kind` and brings it, unrotated, to
/// (x, y). Returns its ID. A bought pack drops near the zone's centre, so
/// this takes a move, and a rotation where the pack dropped rotated: two or
/// three steps of the undo history, in an order the test does not rely on.
pub(crate) fn place(
    draft: &mut DraftPlan,
    state: &MatchState,
    kind: UnitKind,
    x: i32,
    y: i32,
) -> PackId {
    place_as(draft, state, kind, point(x, y), false)
}

/// As [`place`], with the pack rotated.
pub(crate) fn place_rotated(
    draft: &mut DraftPlan,
    state: &MatchState,
    kind: UnitKind,
    x: i32,
    y: i32,
) -> PackId {
    place_as(draft, state, kind, point(x, y), true)
}

/// Buys a pack of `kind` and brings it to `centre`, turned as `rotated`
/// says, by edits a player could make.
pub(crate) fn place_as(
    draft: &mut DraftPlan,
    state: &MatchState,
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
) -> PackId {
    accept(draft, state, buy(kind));
    let dropped = *draft
        .plan()
        .packs
        .last()
        .expect("an accepted buy appends a pack");
    let id = PackId(dropped.first_unit_id.0);
    // Where the pack must turn, it turns where it dropped and then moves,
    // or moves and then turns, whichever the rules allow from here.
    let turn_first = dropped.rotated != rotated;
    let orders: &[&[bool]] = if turn_first {
        &[&[true, false], &[false, true, false]]
    } else {
        &[&[false]]
    };
    let arrived = orders.iter().find_map(|order| {
        let mut trial = draft.clone();
        for &turn in *order {
            let edit = if turn {
                rotate(&[id])
            } else {
                let now = centre_of(&trial, id)?;
                if now == centre {
                    continue;
                }
                DraftEdit::Move {
                    packs: vec![id],
                    delta: centre - now,
                }
            };
            trial.apply(state, &edit).ok()?;
        }
        Some(trial)
    });
    *draft = arrived.expect("the pack of the test can be brought to its place");
    let placed = pack_of(draft, id).expect("the pack is in the plan");
    assert_eq!((placed.centre, placed.rotated), (centre, rotated));
    assert_valid(draft, state);
    id
}

/// A pack of player 0 from round 1, as the match state keeps it.
pub(crate) fn earlier_pack(
    kind: UnitKind,
    counter: u32,
    centre: Vec2,
    rotated: bool,
) -> PlacedPack {
    PlacedPack {
        kind,
        centre,
        rotated,
        first_unit_id: unit_id(PLAYER_0, counter),
        round: 1,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    }
}

/// A duel in the build phase of round 2 in which player 0 already has a
/// pack of each `(kind, centre, rotated)`, with the counters they take in
/// that order, and every player holds `gold`. The packs are put into the
/// state by hand, so that a test can fill a deploy zone, which no single
/// round's plan can.
pub(crate) fn round_two_with_packs(
    wall_layout: WallLayoutId,
    gold: u32,
    packs: &[(UnitKind, Vec2, bool)],
) -> MatchState {
    let mut state = round_one(wall_layout, gold);
    begin_round(&mut state);
    set_gold(&mut state, gold);
    let mut counter = 1;
    for &(kind, centre, rotated) in packs {
        state.players[0]
            .packs
            .push(earlier_pack(kind, counter, centre, rotated));
        counter += pack(kind).size;
    }
    state.players[0].next_unit_counter = counter;
    state
}

/// The edit that moves `packs` by (dx, dy).
pub(crate) fn move_by(packs: &[PackId], dx: i32, dy: i32) -> DraftEdit {
    DraftEdit::Move {
        packs: packs.to_vec(),
        delta: point(dx, dy),
    }
}

/// The edit that rotates `packs`.
pub(crate) fn rotate(packs: &[PackId]) -> DraftEdit {
    DraftEdit::Rotate {
        packs: packs.to_vec(),
    }
}

/// The edit that refunds `packs`.
pub(crate) fn refund(packs: &[PackId]) -> DraftEdit {
    DraftEdit::Refund {
        packs: packs.to_vec(),
    }
}

/// The edit that buys a level for the pack whose first unit has `counter`
/// and belongs to player 0.
pub(crate) fn buy_level(counter: u32) -> DraftEdit {
    DraftEdit::BuyLevel {
        pack: pack_id(PLAYER_0, counter),
    }
}

/// The edit that buys `tech` for `kind`.
pub(crate) fn buy_tech(kind: UnitKind, tech: Tech) -> DraftEdit {
    DraftEdit::BuyTech { kind, tech }
}

/// The edit that refunds `tech` for `kind`: its last level bought this build
/// phase (R8.25).
pub(crate) fn refund_tech(kind: UnitKind, tech: Tech) -> DraftEdit {
    DraftEdit::RefundTech { kind, tech }
}

/// The edit that takes back the last level bought this build phase for the
/// pack whose first unit has `counter` and belongs to player 0 (R8.25).
pub(crate) fn take_back_level(counter: u32) -> DraftEdit {
    DraftEdit::TakeBackLevel {
        pack: pack_id(PLAYER_0, counter),
    }
}

/// Applies `edit`, which the test expects to be accepted. Before, the preview
/// must give the same answer (Undo excepted); after, `sim`'s validator must
/// accept the draft's plan (R8.25).
pub(crate) fn accept(draft: &mut DraftPlan, state: &MatchState, edit: DraftEdit) {
    if edit != DraftEdit::Undo {
        assert_eq!(
            check_edit(state, draft.slot(), draft.shown(), &edit),
            Ok(()),
            "the preview of {edit:?}"
        );
    }
    assert_eq!(draft.apply(state, &edit), Ok(()), "applying {edit:?}");
    assert_valid(draft, state);
}

/// Applies `edit`, which the test expects to be refused with `refusal`, and
/// checks that the preview agrees (Undo excepted) and that nothing changed:
/// the plan, whether Undo has a step, and the counter the next buy takes.
pub(crate) fn refuse(
    draft: &mut DraftPlan,
    state: &MatchState,
    edit: DraftEdit,
    refusal: EditRefusal,
) {
    if edit != DraftEdit::Undo {
        assert_eq!(
            check_edit(state, draft.slot(), draft.shown(), &edit),
            Err(refusal),
            "the preview of {edit:?}"
        );
    }
    let before = draft.clone();
    assert_eq!(draft.apply(state, &edit), Err(refusal), "applying {edit:?}");
    assert_eq!(
        draft.plan(),
        before.plan(),
        "the plan after refusing {edit:?}"
    );
    assert_eq!(draft.can_undo(), before.can_undo());
    assert_eq!(
        counter_of_next_buy(draft, state),
        counter_of_next_buy(&before, state),
        "the next free counter after refusing {edit:?}"
    );
    assert_valid(draft, state);
}

/// The counter a Sniper bought next by a copy of `draft` would take, with
/// all the gold it needs, or `None` if the copy cannot buy one (the zone
/// has no room for it, or the counters are used up).
fn counter_of_next_buy(draft: &DraftPlan, state: &MatchState) -> Option<u32> {
    let mut rich = state.clone();
    set_gold(&mut rich, 1_000_000);
    rich.banned.clear();
    let mut copy = draft.clone();
    // At the pack limit, selling the copy's packs makes room; the counters
    // they used stay taken.
    if copy.plan().packs.len() >= 3 {
        let own: Vec<PackId> = copy
            .plan()
            .packs
            .iter()
            .map(|planned| PackId(planned.first_unit_id.0))
            .collect();
        copy.apply(&rich, &refund(&own)).ok()?;
    }
    copy.apply(&rich, &buy(UnitKind::Sniper)).ok()?;
    copy.plan()
        .packs
        .last()
        .map(|planned| planned.first_unit_id.counter())
}

/// `sim`'s validator accepts the draft's plan (R8.22).
pub(crate) fn assert_valid(draft: &DraftPlan, state: &MatchState) {
    assert!(
        validate_plan(state, draft.slot(), draft.plan()).is_ok(),
        "sim rejects the draft plan {:?}",
        draft.plan()
    );
}

/// The centre of the pack with `id` in the draft's plan.
pub(crate) fn centre_of(draft: &DraftPlan, id: PackId) -> Option<Vec2> {
    pack_of(draft, id).map(|planned| planned.centre)
}

/// The pack with `id` in the draft's plan.
pub(crate) fn pack_of(draft: &DraftPlan, id: PackId) -> Option<PlannedPack> {
    draft
        .plan()
        .packs
        .iter()
        .copied()
        .find(|planned| planned.first_unit_id.0 == id.0)
}
