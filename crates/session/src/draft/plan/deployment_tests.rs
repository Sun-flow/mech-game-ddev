//! Tests of the draft's sells, moves of packs of earlier rounds and beacon
//! (SPECS.md R8.25 with R20.23 to R20.25; AC122). The cards are held from
//! earlier rounds, or taken from an offer, as section 20.8 gives them.

use sim::data::Card;
use sim::rules::HeldCard;
use sim::{
    BeaconFault, MatchState, Offer, OfferedCard, PackId, PlacementFault, PlannedBeacon,
    PlannedMove, UnitKind, Vec2, WallLayoutId,
};

use super::test_support::{
    PLAYER_0, PLAYER_1, accept, buy, buy_level, move_by, pack_id, place, point, refund, refuse,
    rotate, round_two_with_packs, unit_id,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal, check_edit, gold_back, gold_left};

/// Round 2 with 1,000 gold, in which player 0 has, of round 1, Strikers
/// (units 1 to 3, box 70 x 20, cost 200) at (400, 480), a Sniper (unit 4,
/// box 20 x 20, cost 100) at (300, 300) and one (unit 5) at (100, 300), and
/// holds `cards` since round 1. There is no offer.
fn holding(cards: &[Card]) -> MatchState {
    let mut state = round_two_with_packs(
        WallLayoutId::NONE,
        1_000,
        &[
            (UnitKind::Striker, point(400, 480), false),
            (UnitKind::Sniper, point(300, 300), false),
            (UnitKind::Sniper, point(100, 300), false),
        ],
    );
    state.players[0].cards = cards
        .iter()
        .map(|&card| HeldCard {
            card,
            kind: None,
            tech: None,
            round: 1,
            used: false,
        })
        .collect();
    state
}

/// [`holding`] nothing, with an offer of `card` alone.
fn offering(card: Card) -> MatchState {
    let mut state = holding(&[]);
    state.offer = Some(Offer {
        cards: vec![OfferedCard { card, kind: None }],
        wild_kinds: Vec::new(),
    });
    state
}

/// The edit that takes the offer's one card.
fn take() -> DraftEdit {
    DraftEdit::TakeCard {
        position: 1,
        kind: None,
        tech: None,
        pack: None,
    }
}

fn strikers() -> PackId {
    pack_id(PLAYER_0, 1)
}

fn sniper() -> PackId {
    pack_id(PLAYER_0, 4)
}

fn other_sniper() -> PackId {
    pack_id(PLAYER_0, 5)
}

fn sell(pack: PackId) -> DraftEdit {
    DraftEdit::Sell { pack }
}

fn gold(state: &MatchState, draft: &DraftPlan) -> u32 {
    gold_left(state, PLAYER_0, draft.plan())
}

fn moved(counter: u32, centre: Vec2, rotated: bool) -> PlannedMove {
    PlannedMove {
        first_unit_id: unit_id(PLAYER_0, counter),
        centre,
        rotated,
    }
}

// ---- Selling (R20.24) ----

#[test]
fn ac122_a_pack_of_an_earlier_round_is_sold_for_what_was_paid_and_undo_gives_it_back() {
    let mut state = holding(&[]);
    // R20.9: bought at 150 after a discount and levelled for 200.
    state.players[0].packs[0].paid = 350;
    let mut draft = DraftPlan::new(PLAYER_0);
    assert_eq!(draft.sells_left(&state), 1);
    assert_eq!(
        gold_back(&state, PLAYER_0, draft.plan(), &sell(strikers())),
        Some(350)
    );
    accept(&mut draft, &state, sell(strikers()));
    assert_eq!(draft.plan().sells, [unit_id(PLAYER_0, 1)]);
    assert_eq!(gold(&state, &draft), 1_350);
    assert_eq!(draft.sells_left(&state), 0);
    // "1 pack a round", and never a pack twice.
    refuse(&mut draft, &state, sell(sniper()), EditRefusal::NoSellLeft);
    refuse(&mut draft, &state, sell(strikers()), EditRefusal::NoOwnPack);

    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.plan().sells.is_empty());
    assert_eq!(draft.sells_left(&state), 1);
    accept(&mut draft, &state, sell(sniper()));
    assert_eq!(gold(&state, &draft), 1_100);
}

#[test]
fn r20_24_the_pack_named_is_the_pack_sold() {
    // Two Snipers of the same round and kind: the second is clicked.
    let state = holding(&[]);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, sell(other_sniper()));
    assert_eq!(draft.plan().sells, [unit_id(PLAYER_0, 5)]);
}

#[test]
fn r20_24_a_pack_bought_this_round_can_be_sold_which_spends_a_sell_a_refund_does_not() {
    let state = holding(&[]);
    let mut draft = DraftPlan::new(PLAYER_0);
    let first = place(&mut draft, &state, UnitKind::Chaff, 200, 700);
    let second = place(&mut draft, &state, UnitKind::Chaff, 200, 800);
    let third = place(&mut draft, &state, UnitKind::Chaff, 200, 900);
    accept(&mut draft, &state, refund(&[first]));
    assert_eq!(draft.sells_left(&state), 1);
    let before = draft.plan().clone();
    accept(&mut draft, &state, sell(second));
    // "Leaves no trace in the plan": only the draft knows.
    assert_eq!(draft.plan().packs.len(), 1);
    assert!(draft.plan().sells.is_empty());
    assert_eq!(gold(&state, &draft), 900);
    assert_eq!(draft.sells_left(&state), 0);
    let after = draft.plan().clone();
    for pack in [third, strikers()] {
        assert_eq!(
            draft.apply(&state, &sell(pack)),
            Err(EditRefusal::NoSellLeft)
        );
        assert_eq!(draft.plan(), &after);
    }
    // A refund still needs no sell; undone both, the sell is back.
    accept(&mut draft, &state, refund(&[third]));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.sells_left(&state), 0);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &before);
    assert_eq!(draft.sells_left(&state), 1);
    accept(&mut draft, &state, sell(strikers()));
}

#[test]
fn r8_25_a_pack_sold_takes_its_move_and_its_levels_with_it() {
    let mut state = holding(&[Card::MobileCommand]);
    state.players[0].packs[0].xp = 10_000;
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    accept(&mut draft, &state, move_by(&[strikers()], 0, 200));
    assert_eq!(gold(&state, &draft), 800);
    assert_eq!(draft.moves_left(&state), 0);
    // Its 200, and the 200 of the level bought this build phase.
    assert_eq!(
        gold_back(&state, PLAYER_0, draft.plan(), &sell(strikers())),
        Some(400)
    );
    let before = draft.plan().clone();
    accept(&mut draft, &state, sell(strikers()));
    assert!(draft.plan().levels.is_empty());
    assert!(draft.plan().moves.is_empty());
    assert_eq!(gold(&state, &draft), 1_200);
    assert_eq!(draft.moves_left(&state), 1);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &before);
}

#[test]
fn r8_25_dropping_recycler_after_its_sells_is_refused() {
    // One sell of an earlier pack and one of a pack bought this round: the
    // second is Recycler's, and the plan alone does not show it.
    let state = offering(Card::Recycler);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take());
    assert_eq!(draft.sells_left(&state), 3);
    let bought = place(&mut draft, &state, UnitKind::Chaff, 200, 700);
    accept(&mut draft, &state, sell(bought));
    accept(&mut draft, &state, sell(sniper()));
    assert_eq!(draft.sells_left(&state), 1);
    let before = draft.plan().clone();
    assert_eq!(
        draft.apply(&state, &DraftEdit::SkipCard),
        Err(EditRefusal::NoSellLeft)
    );
    assert_eq!(draft.plan(), &before);
    // With one of the two undone it is allowed.
    accept(&mut draft, &state, DraftEdit::Undo);
    accept(&mut draft, &state, DraftEdit::SkipCard);
    assert_eq!(draft.sells_left(&state), 0);
    // Two sells of earlier packs are refused by the plan itself.
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take());
    accept(&mut draft, &state, sell(strikers()));
    accept(&mut draft, &state, sell(sniper()));
    refuse(
        &mut draft,
        &state,
        DraftEdit::SkipCard,
        EditRefusal::NoSellLeft,
    );
}

#[test]
fn r20_24_only_an_own_pack_can_be_sold() {
    let state = holding(&[]);
    let mut draft = DraftPlan::new(PLAYER_0);
    for stranger in [pack_id(PLAYER_1, 1), pack_id(PLAYER_0, 2), PackId(0)] {
        refuse(&mut draft, &state, sell(stranger), EditRefusal::NoOwnPack);
    }
}

#[test]
fn r8_25_a_bought_pack_can_drop_where_a_sold_one_stood() {
    // With the Strikers moved to the zone's centre the first drop avoids
    // them; sold, the centre is free.
    let mut state = holding(&[]);
    let centre = point(360, 1_260);
    state.players[0].packs[0].centre = centre;
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_ne!(draft.plan().packs[0].centre, centre);
    accept(&mut draft, &state, DraftEdit::Undo);
    accept(&mut draft, &state, sell(strikers()));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(draft.plan().packs[0].centre, centre);
}

// ---- Moving packs of earlier rounds (R20.23) ----

#[test]
fn r20_23_an_earlier_pack_moves_with_a_move_and_goes_home_to_give_it_back() {
    let state = holding(&[Card::MobileCommand]);
    let mut draft = DraftPlan::new(PLAYER_0);
    assert_eq!(draft.moves_left(&state), 1);
    accept(&mut draft, &state, move_by(&[strikers()], 10, 200));
    assert_eq!(draft.plan().moves, [moved(1, point(410, 680), false)]);
    assert_eq!(draft.moves_left(&state), 0);
    // The same pack moves and turns on, on the one move.
    accept(&mut draft, &state, move_by(&[strikers()], -10, 0));
    accept(&mut draft, &state, rotate(&[strikers()]));
    assert_eq!(draft.plan().moves, [moved(1, point(400, 680), true)]);
    // Another needs a move of its own.
    refuse(
        &mut draft,
        &state,
        move_by(&[sniper()], 0, 100),
        EditRefusal::NoMoveLeft,
    );
    // Back where it stood but still turned it keeps the move; turned back
    // it gives it up.
    accept(&mut draft, &state, move_by(&[strikers()], 0, -200));
    assert_eq!(draft.moves_left(&state), 0);
    accept(&mut draft, &state, rotate(&[strikers()]));
    assert!(draft.plan().moves.is_empty());
    assert_eq!(draft.moves_left(&state), 1);
    accept(&mut draft, &state, move_by(&[sniper()], 0, 100));
    // Undo steps back through all of it.
    accept(&mut draft, &state, DraftEdit::Undo);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().moves, [moved(1, point(400, 480), true)]);
}

/// By hand: the box round the Strikers (365 to 435, 470 to 490) and the
/// Sniper (390 to 410, 510 to 530) has its centre at (400, 500), and a
/// quarter turn takes 20 above it to 20 right of it and 20 below to 20 left.
#[test]
fn r8_25_an_earlier_pack_and_one_of_this_round_turn_as_one_block() {
    let state = holding(&[Card::MobileCommand]);
    let mut draft = DraftPlan::new(PLAYER_0);
    let bought = place(&mut draft, &state, UnitKind::Sniper, 400, 520);
    let rotated = draft.plan().packs[0].rotated;
    accept(&mut draft, &state, rotate(&[strikers(), bought]));
    assert_eq!(draft.plan().moves, [moved(1, point(420, 500), true)]);
    assert_eq!(draft.plan().packs[0].centre, point(380, 500));
    assert_eq!(draft.plan().packs[0].rotated, !rotated);
    // With its move spent on the Strikers, the Sniper of round 1 is no part
    // of the block and stays.
    accept(&mut draft, &state, rotate(&[strikers(), sniper(), bought]));
    assert_eq!(draft.plan().moves, [moved(1, point(400, 520), false)]);
    assert_eq!(draft.plan().packs[0].centre, point(400, 480));
    accept(&mut draft, &state, DraftEdit::Undo);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.plan().moves.is_empty());
    assert_eq!(draft.plan().packs[0].centre, point(400, 520));
}

#[test]
fn r8_27_without_a_move_a_pack_of_an_earlier_round_stays_where_it_is() {
    let state = holding(&[]);
    let mut draft = DraftPlan::new(PLAYER_0);
    for edit in [move_by(&[strikers()], 0, 100), rotate(&[strikers()])] {
        refuse(&mut draft, &state, edit, EditRefusal::NoOwnPack);
    }
}

#[test]
fn p69_2_more_earlier_packs_than_moves_are_refused_and_with_none_left_they_are_left_alone() {
    let state = offering(Card::Redeploy);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take());
    assert_eq!(draft.moves_left(&state), 2);
    let bought = place(&mut draft, &state, UnitKind::Chaff, 200, 700);
    let all = [strikers(), sniper(), other_sniper(), bought];
    refuse(
        &mut draft,
        &state,
        move_by(&all, 0, 50),
        EditRefusal::NoMoveLeft,
    );
    accept(&mut draft, &state, move_by(&all[..2], 0, 50));
    assert_eq!(draft.moves_left(&state), 0);
    // None left: the group moves without the pack that has no move.
    accept(&mut draft, &state, move_by(&all, 0, 50));
    assert_eq!(
        draft.plan().moves,
        [
            moved(1, point(400, 580), false),
            moved(4, point(300, 400), false)
        ]
    );
    assert_eq!(draft.plan().packs[0].centre, point(200, 750));
    // Dropping the card after its moves is refused.
    refuse(
        &mut draft,
        &state,
        DraftEdit::SkipCard,
        EditRefusal::NoMoveLeft,
    );
}

#[test]
fn r20_23_placements_are_checked_on_the_board_as_the_draft_leaves_it() {
    let state = holding(&[Card::MobileCommand]);
    let mut draft = DraftPlan::new(PLAYER_0);
    let overlap = EditRefusal::Placement(PlacementFault::OverlapsPack);
    // Onto the Sniper at (300, 300), and out of the zone.
    refuse(
        &mut draft,
        &state,
        move_by(&[strikers()], -100, -180),
        overlap,
    );
    refuse(
        &mut draft,
        &state,
        move_by(&[strikers()], 300, 0),
        EditRefusal::Placement(PlacementFault::OutsideDeployZone),
    );
    // Its old place is free once it has moved, and its new one is taken; a
    // pack that stands there keeps it from coming home.
    accept(&mut draft, &state, move_by(&[strikers()], 0, 200));
    let bought = place(&mut draft, &state, UnitKind::Sniper, 400, 480);
    refuse(&mut draft, &state, move_by(&[bought], 0, 200), overlap);
    refuse(&mut draft, &state, move_by(&[strikers()], 0, -200), overlap);
    // An earlier pack and one of this round move together.
    accept(&mut draft, &state, move_by(&[strikers(), bought], 5, 5));
    assert_eq!(draft.plan().packs[0].centre, point(405, 485));
    assert_eq!(draft.plan().moves, [moved(1, point(405, 685), false)]);
}

// ---- The beacon (R20.25) ----

#[test]
fn r20_25_a_beacon_is_drawn_drawn_again_removed_and_undone() {
    let state = holding(&[Card::CommandBeacon]);
    let mut draft = DraftPlan::new(PLAYER_0);
    let drawn = |y| PlannedBeacon {
        centre: point(400, 480),
        bend: point(700, y),
        end: point(1_000, y),
    };
    let draw = |y| DraftEdit::DrawBeacon { beacon: drawn(y) };
    refuse(
        &mut draft,
        &state,
        DraftEdit::RemoveBeacon,
        EditRefusal::NoBeacon,
    );
    accept(&mut draft, &state, draw(500));
    accept(&mut draft, &state, draw(900));
    assert_eq!(draft.plan().beacon, [drawn(900)]);
    refuse(
        &mut draft,
        &state,
        draw(2_521),
        EditRefusal::Beacon(BeaconFault::OutsideArena),
    );
    accept(&mut draft, &state, DraftEdit::RemoveBeacon);
    assert!(draft.plan().beacon.is_empty());
    accept(&mut draft, &state, DraftEdit::Undo);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().beacon, [drawn(500)]);

    let without = holding(&[]);
    assert_eq!(
        check_edit(
            &without,
            PLAYER_0,
            DraftPlan::new(PLAYER_0).plan(),
            &draw(500)
        ),
        Err(EditRefusal::Beacon(BeaconFault::NoCard))
    );
}
