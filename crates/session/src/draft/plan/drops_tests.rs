//! Tests of the packs a card or Bulk Order brings into the draft plan
//! (SPECS.md rules R20.14 and R20.17, with the drops of R8.25). The drops
//! and their levels are those of section 20.5; the packs' sizes those of
//! section 12.2: Chaff 18, Strikers 3, Scouts 6, Sniper 1, Echo 1.

use sim::data::Card;
use sim::rules::HeldCard;
use sim::{
    MatchState, Offer, OfferedCard, PackId, PlacementFault, PlannedDrop, RoundPlan, UnitKind,
    WallLayoutId,
};

use super::test_support::{
    PLAYER_0, accept, buy, move_by, pack_id, point, refuse, rotate, round_two_with_packs, sell,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal, gold_left};

/// The edit that takes the card at `position`, for `kind` when it asks for
/// one.
fn take(position: u8, kind: Option<UnitKind>) -> DraftEdit {
    DraftEdit::TakeCard {
        position,
        kind,
        tech: None,
        pack: None,
    }
}

/// Round 2 with 2,000 gold, in which player 0 has Strikers of round 1 (units
/// 1 to 3) and the offer is `cards`.
fn offering(cards: &[Card]) -> MatchState {
    let mut state = round_two_with_packs(
        WallLayoutId::NONE,
        2_000,
        &[(UnitKind::Striker, point(400, 480), false)],
    );
    let offered = |&card| OfferedCard { card, kind: None };
    state.offer = Some(Offer {
        cards: cards.iter().map(offered).collect(),
        wild_kinds: vec![(PLAYER_0, UnitKind::Bruiser)],
    });
    state
}

/// [`offering`] nothing, in a match of five packs a round, with Bulk Order
/// held since round 1 and `count` tier 1 packs bought with it.
fn with_bulk_order(count: u32) -> MatchState {
    let mut state = offering(&[]);
    state.rules.packs_per_round = 5;
    state.players[0].cards = vec![HeldCard {
        card: Card::BulkOrder,
        kind: None,
        tech: None,
        round: 1,
        used: false,
    }];
    state.players[0].bulk_count = count;
    state
}

/// The kinds and levels of the draft's drops.
fn drops(draft: &DraftPlan) -> Vec<(UnitKind, u8)> {
    let entry = |drop: &PlannedDrop| (drop.pack.kind().expect("a kind"), drop.level);
    draft.plan().drops.iter().map(entry).collect()
}

fn id_of(drop: &PlannedDrop) -> PackId {
    PackId(drop.pack.first_unit_id.0)
}

fn bought_ids(draft: &DraftPlan) -> Vec<PackId> {
    let packs = draft.plan().packs.iter();
    packs.map(|pack| PackId(pack.first_unit_id.0)).collect()
}

#[test]
fn r20_14_taking_a_drop_card_places_its_packs_and_a_change_of_card_takes_them_away() {
    let state = offering(&[Card::SwarmDrop, Card::TwinDrop, Card::SupplyLine]);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take(1, None));
    assert_eq!(drops(&draft), [(UnitKind::Chaff, 1)]);
    // The first free unit IDs, at the spot a bought pack would drop to: the
    // zone's centre, (360, 1,260), turned across the owner's screen (A90).
    let chaff = draft.plan().drops[0].pack;
    assert_eq!(chaff.first_unit_id.counter(), 4);
    assert_eq!((chaff.centre, chaff.rotated), (point(360, 1_260), true));
    // Another card: its drops for the other's. The Chaff's IDs are not
    // given out again (R6.19).
    accept(&mut draft, &state, take(2, Some(UnitKind::Echo)));
    assert_eq!(drops(&draft), [(UnitKind::Echo, 1), (UnitKind::Echo, 1)]);
    let counters: Vec<u32> = draft
        .plan()
        .drops
        .iter()
        .map(|drop| drop.pack.first_unit_id.counter())
        .collect();
    assert_eq!(counters, [22, 23]);
    // The same card for another kind.
    accept(&mut draft, &state, take(2, Some(UnitKind::Striker)));
    assert_eq!(
        drops(&draft),
        [(UnitKind::Striker, 1), (UnitKind::Striker, 1)]
    );
    // A card that drops nothing, and a skip.
    accept(&mut draft, &state, take(3, None));
    assert_eq!(drops(&draft), []);
    accept(&mut draft, &state, take(1, None));
    accept(&mut draft, &state, DraftEdit::SkipCard);
    assert_eq!(draft.plan(), &RoundPlan::default());
    // Undo brings the Chaff back with the card.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(drops(&draft), [(UnitKind::Chaff, 1)]);
}

#[test]
fn r8_25_a_drop_moves_and_turns_like_a_bought_pack_and_keeps_its_place() {
    let state = offering(&[Card::SwarmDrop]);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take(1, None));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    let chaff = id_of(&draft.plan().drops[0]);
    let sniper = bought_ids(&draft)[0];
    // Both together, as one step.
    let before = draft.plan().clone();
    accept(&mut draft, &state, move_by(&[chaff, sniper], -100, -200));
    assert_eq!(draft.plan().drops[0].pack.centre, point(260, 1_060));
    assert_eq!(
        draft.plan().packs[0].centre,
        before.packs[0].centre + point(-100, -200)
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &before);
    accept(&mut draft, &state, move_by(&[chaff], -100, -200));
    accept(&mut draft, &state, rotate(&[chaff]));
    assert!(!draft.plan().drops[0].pack.rotated);
    // Not onto the Strikers of round 1, nor a bought pack onto the drop, nor
    // out of the zone.
    let overlaps = EditRefusal::Placement(PlacementFault::OverlapsPack);
    refuse(&mut draft, &state, move_by(&[chaff], 140, -580), overlaps);
    let sniper_at = draft.plan().packs[0].centre;
    let onto = point(260, 1_060) - sniper_at;
    let onto = DraftEdit::Move {
        packs: vec![sniper],
        delta: onto,
    };
    refuse(&mut draft, &state, onto, overlaps);
    refuse(
        &mut draft,
        &state,
        move_by(&[chaff], 600, 0),
        EditRefusal::Placement(PlacementFault::OutsideDeployZone),
    );
    // Another buy leaves it where the player put it.
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(draft.plan().drops[0].pack.centre, point(260, 1_060));
}

#[test]
fn r20_14_a_drop_cannot_be_refunded() {
    let state = offering(&[Card::SwarmDrop]);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take(1, None));
    let chaff = id_of(&draft.plan().drops[0]);
    refuse(&mut draft, &state, sell(&[chaff]), EditRefusal::NoOwnPack);
    // Named with a bought pack, it is left alone.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    let sniper = bought_ids(&draft)[0];
    accept(&mut draft, &state, sell(&[chaff, sniper]));
    assert_eq!(drops(&draft), [(UnitKind::Chaff, 1)]);
    assert!(draft.plan().packs.is_empty());
}

#[test]
fn r20_17_the_third_tier_1_pack_brings_its_copy_and_takes_it_away_again() {
    let state = with_bulk_order(1);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(drops(&draft), []);
    // The count was 1 and the Sniper made it 2: the Scouts are the third.
    accept(&mut draft, &state, buy(UnitKind::Scout));
    assert_eq!(drops(&draft), [(UnitKind::Scout, 1)]);
    // 100 + 200 + 100 (and the offer's skip, 50): the copy is free.
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 2_050 - 400);
    accept(&mut draft, &state, buy(UnitKind::Chaff));
    assert_eq!(drops(&draft), [(UnitKind::Scout, 1)], "the fourth");
    // Without the Sniper the Chaff is the third: its copy for the Scouts'.
    let sniper = bought_ids(&draft)[0];
    accept(&mut draft, &state, sell(&[sniper]));
    assert_eq!(drops(&draft), [(UnitKind::Chaff, 1)]);
    // Without the Strikers nothing changes: tier 2 is not counted.
    let strikers = bought_ids(&draft)[0];
    let kept = draft.plan().drops.clone();
    accept(&mut draft, &state, sell(&[strikers]));
    assert_eq!(draft.plan().drops, kept);
    // Without the Chaff there is no third.
    let chaff = bought_ids(&draft)[1];
    accept(&mut draft, &state, sell(&[chaff]));
    assert_eq!(drops(&draft), []);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().drops, kept, "back where it stood");
}

#[test]
fn r20_17_bulk_order_taken_after_the_packs_places_their_copy_and_leaves_with_it() {
    let state = offering(&[Card::BulkOrder]);
    let mut draft = DraftPlan::new(PLAYER_0);
    for _ in 0..3 {
        accept(&mut draft, &state, buy(UnitKind::Sniper));
    }
    assert_eq!(drops(&draft), []);
    accept(&mut draft, &state, take(1, None));
    assert_eq!(drops(&draft), [(UnitKind::Sniper, 1)]);
    // 2,000 less 300 for the card and 300 for the packs.
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 1_400);
    accept(&mut draft, &state, DraftEdit::SkipCard);
    assert_eq!(drops(&draft), []);
}

/// `state` with player 0's zone, x 0 to 720 and y 0 to 2,520, filled with
/// Snipers of round 1 (boxes of 20 by 20) edge to edge, but for the lowest
/// `free` columns of its last row.
fn filled_but_for(mut state: MatchState, free: i32) -> MatchState {
    let snipers = round_two_with_packs(
        WallLayoutId::NONE,
        0,
        &(0..126)
            .flat_map(|row| (0..36).map(move |column| (row, column)))
            .filter(|&(row, column)| row < 125 || column >= free)
            .map(|(row, column)| {
                let centre = point(10 + 20 * column, 10 + 20 * row);
                (UnitKind::Sniper, centre, false)
            })
            .collect::<Vec<_>>(),
    );
    state.players[0].packs = snipers.players[0].packs.clone();
    state.players[0].next_unit_counter = snipers.players[0].next_unit_counter;
    state
}

#[test]
fn r20_14_with_no_room_for_every_drop_the_edit_is_refused() {
    // Room for one Sniper and no more.
    let one = |state| filled_but_for(state, 1);
    let mut draft = DraftPlan::new(PLAYER_0);
    let state = one(offering(&[
        Card::MarksmanDrop,
        Card::SwarmDrop,
        Card::BulkOrder,
    ]));
    refuse(&mut draft, &state, take(2, None), EditRefusal::NoRoom);
    accept(&mut draft, &state, take(1, None));
    assert_eq!(drops(&draft), [(UnitKind::Sniper, 2)]);
    assert_eq!(draft.plan().drops[0].pack.centre, point(10, 2_510));
    // The drop stands in the way of a bought pack.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper),
        EditRefusal::NoRoom,
    );

    // R20.17: "with no room for it the purchase is refused": there is room
    // for the third Sniper and none for its copy; with room for two both
    // come.
    let mut draft = DraftPlan::new(PLAYER_0);
    let state = one(with_bulk_order(2));
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper),
        EditRefusal::NoRoom,
    );
    let state = filled_but_for(with_bulk_order(2), 2);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(drops(&draft), [(UnitKind::Sniper, 1)]);
}

#[test]
fn r20_16_the_draft_prices_again_when_the_card_changes() {
    // Surplus Stock (100): each Sniper costs 75 while it is taken.
    let state = offering(&[Card::SurplusStock]);
    let mut draft = DraftPlan::new(PLAYER_0);
    for _ in 0..3 {
        accept(&mut draft, &state, buy(UnitKind::Sniper));
    }
    let gold = |draft: &DraftPlan| gold_left(&state, PLAYER_0, draft.plan());
    assert_eq!(gold(&draft), 2_050 - 300);
    accept(&mut draft, &state, take(1, None));
    assert_eq!(gold(&draft), 2_000 - 100 - 225);
    // A refund returns the 75 that was paid (R20.9).
    let one = bought_ids(&draft)[0];
    accept(&mut draft, &state, sell(&[one]));
    assert_eq!(gold(&draft), 2_000 - 100 - 150);
    accept(&mut draft, &state, DraftEdit::SkipCard);
    assert_eq!(gold(&draft), 2_050 - 200);
    // A pack of round 1 named with them is no pack of this round.
    refuse(
        &mut draft,
        &state,
        sell(&[pack_id(PLAYER_0, 1)]),
        EditRefusal::NoOwnPack,
    );
}
