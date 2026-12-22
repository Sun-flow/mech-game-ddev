//! Tests of what the plan's check hands from step 0 to the steps after it
//! (SPECS.md R20.10): "R8.22 gains steps before its step 1, and its other
//! steps read what they set", and steps 2 and 3 "hold for `packs` and
//! `drops` together".
//!
//! The steps are called here with a player and with drops made by hand, so
//! each is seen alone. Whole plans are tested in `rules/cards/tests/drops.rs`
//! (drops) and `rules/cards/deployment/tests.rs` (sells, moves, beacons).

use super::{
    PlacementFault, PlanError, PlanFault, PlannedPack, RoundPlan, check_placement,
    check_placement_for, check_placements, check_unit_ids, pack_boxes_of, player_for_plan,
    validate_plan,
};
use crate::data::{Card, LayoutId, SKIP_GOLD, UnitKind, WallLayoutId};
use crate::num::{Slot, UnitId, Vec2};
use crate::rules::cards::deployment::check_sells;
use crate::rules::match_state::test_support::{placed_pack, planned_pack};
use crate::rules::{
    MatchState, Offer, OfferedCard, PlacedPack, SellFault, apply_plan, new_match, packs_per_round,
    sells_per_round,
};
use crate::testing::point;

/// A duel in round 2 in which player 0 placed Strikers (units 1 to 3) at
/// (400, 480) in round 1 and both players hold 500 gold.
fn duel() -> MatchState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 2;
    for player in &mut state.players {
        player.gold = 500;
    }
    state.players[0].packs = vec![placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1)];
    state.players[0].next_unit_counter = 4;
    state
}

/// A Sniper of player 0: one unit, box 20 x 20.
fn sniper(counter: u32, centre: Vec2) -> PlannedPack {
    planned_pack(UnitKind::Sniper, 0, counter, centre)
}

/// A Sniper of player 0 as a drop's check hands it on: placed this round.
fn dropped_sniper(counter: u32, centre: Vec2) -> PlacedPack {
    placed_pack(UnitKind::Sniper, 0, counter, centre, 2)
}

/// Strikers of player 0 as a drop's check hands them on: three units.
fn dropped_strikers(counter: u32, centre: Vec2) -> PlacedPack {
    placed_pack(UnitKind::Striker, 0, counter, centre, 2)
}

fn at_entry(fault: PlanFault, index: u32) -> PlanError {
    PlanError {
        fault,
        index: Some(index),
    }
}

#[test]
fn r20_10_step_3_reads_the_packs_of_the_player_step_0_left() {
    let state = duel();
    // The player as a move of step 0b would leave them: the Strikers of
    // round 1 stand at (200, 100), not at (400, 480) as the state has them.
    let mut player = state.players[0].clone();
    player.packs[0].centre = point(200, 100);

    let where_they_were = [sniper(4, point(400, 480))];
    let where_they_are = [sniper(4, point(200, 100))];
    let kinds = [UnitKind::Sniper];
    assert_eq!(
        check_placements(&state, &player, &where_they_were, &kinds, &[]),
        Ok(())
    );
    assert_eq!(
        check_placements(&state, &player, &where_they_are, &kinds, &[]),
        Err(at_entry(
            PlanFault::Placement(PlacementFault::OverlapsPack),
            0
        ))
    );
    // The same asked of one pack, and of the state's own player, who has
    // not moved.
    let place = |centre| check_placement_for(&state, &player, &[], UnitKind::Sniper, centre, false);
    assert_eq!(place(point(400, 480)), Ok(()));
    assert_eq!(place(point(200, 100)), Err(PlacementFault::OverlapsPack));
    let in_state = |centre| check_placement(&state, Slot(0), &[], UnitKind::Sniper, centre, false);
    assert_eq!(in_state(point(400, 480)), Err(PlacementFault::OverlapsPack));
    assert_eq!(in_state(point(200, 100)), Ok(()));
    // The boxes to stay clear of are the player's, then the plan's.
    let boxes: Vec<_> = pack_boxes_of(&player, &where_they_were).collect();
    assert_eq!(
        boxes,
        [
            player.packs[0].pack_box(),
            where_they_were[0].pack_box().expect("a Sniper has a box"),
        ]
    );
    // The deploy zone and the walls are the state's whoever is asked for.
    assert_eq!(
        place(point(-500, 480)),
        Err(PlacementFault::OutsideDeployZone)
    );
}

#[test]
fn r20_10_step_2_reads_the_counter_of_the_player_step_0_left() {
    let state = duel();
    let mut player = state.players[0].clone();
    let packs = [sniper(4, point(200, 100))];
    let kinds = [UnitKind::Sniper];
    assert_eq!(check_unit_ids(&player, &packs, &kinds, &[]), Ok(5));
    // A player whose next free counter is further on: the state's is not
    // read.
    player.next_unit_counter = 10;
    assert_eq!(
        check_unit_ids(&player, &packs, &kinds, &[]),
        Err(at_entry(PlanFault::UnitId, 0))
    );
}

#[test]
fn r20_10_step_2_each_lists_unit_ids_ascend_from_the_rounds_first_free_id() {
    let state = duel();
    let player = &state.players[0];
    // Packs at 10 and 11; drops at 4 to 6 and 7: "each list's unit IDs
    // ascend, every one is at or above the player's next free ID at the
    // start of the round", so a drop may lie below a pack. "The next free
    // ID becomes the highest used plus 1".
    let packs = [sniper(10, point(200, 100)), sniper(11, point(200, 140))];
    let kinds = [UnitKind::Sniper, UnitKind::Sniper];
    let drops = [
        dropped_strikers(4, point(200, 200)),
        dropped_sniper(7, point(200, 240)),
    ];
    assert_eq!(check_unit_ids(player, &packs, &kinds, &drops), Ok(12));
    // The highest ID may be a drop's.
    let high = [
        dropped_strikers(4, point(200, 200)),
        dropped_sniper(20, point(200, 240)),
    ];
    assert_eq!(check_unit_ids(player, &packs, &kinds, &high), Ok(21));
    assert_eq!(check_unit_ids(player, &[], &[], &high), Ok(21));

    // A drop below the round's first free ID, one that does not ascend,
    // and one of another player's slot: `drop`, with the entry's index.
    let below = [dropped_sniper(3, point(200, 200))];
    assert_eq!(
        check_unit_ids(player, &packs, &kinds, &below),
        Err(at_entry(PlanFault::Drop, 0))
    );
    let not_ascending = [
        dropped_strikers(4, point(200, 200)),
        dropped_sniper(6, point(200, 240)),
    ];
    assert_eq!(
        check_unit_ids(player, &packs, &kinds, &not_ascending),
        Err(at_entry(PlanFault::Drop, 1))
    );
    let mut of_another = dropped_sniper(7, point(200, 240));
    of_another.first_unit_id = UnitId::from_parts(Slot(1), 7);
    assert_eq!(
        check_unit_ids(player, &packs, &kinds, &[of_another]),
        Err(at_entry(PlanFault::Drop, 0))
    );
    // A pack at fault is still a `unit_id` fault, found before any drop.
    let bad_packs = [sniper(3, point(200, 100))];
    assert_eq!(
        check_unit_ids(player, &bad_packs, &kinds[..1], &below),
        Err(at_entry(PlanFault::UnitId, 0))
    );
}

#[test]
fn r20_10_step_2_no_two_entries_of_packs_and_drops_overlap() {
    let state = duel();
    let player = &state.players[0];
    // Strikers bought take 10 to 12.
    let packs = [planned_pack(UnitKind::Striker, 0, 10, point(200, 100))];
    let kinds = [UnitKind::Striker];
    for (counter, meets) in [(7, false), (8, true), (10, true), (12, true), (13, false)] {
        // Dropped Strikers take `counter` to `counter` + 2.
        let drops = [dropped_strikers(counter, point(200, 200))];
        let checked = check_unit_ids(player, &packs, &kinds, &drops);
        if meets {
            assert_eq!(
                checked,
                Err(at_entry(PlanFault::Drop, 0)),
                "a drop at {counter}"
            );
        } else {
            assert_eq!(checked, Ok(13.max(counter + 3)), "a drop at {counter}");
        }
    }
    // The second drop meets the pack: its index is named.
    let drops = [
        dropped_sniper(4, point(200, 200)),
        dropped_sniper(11, point(200, 240)),
    ];
    assert_eq!(
        check_unit_ids(player, &packs, &kinds, &drops),
        Err(at_entry(PlanFault::Drop, 1))
    );
}

#[test]
fn r20_10_step_3_a_drop_stays_clear_of_every_pack_and_of_the_drops_before_it() {
    let state = duel();
    let player = &state.players[0];
    let packs = [sniper(4, point(200, 100))];
    let kinds = [UnitKind::Sniper];
    let check = |drops: &[PlacedPack]| check_placements(&state, player, &packs, &kinds, drops);

    let clear = [
        dropped_sniper(5, point(200, 200)),
        dropped_sniper(6, point(200, 240)),
    ];
    assert_eq!(check(&clear), Ok(()));
    // On the Strikers of round 1, on the pack bought this round, on the
    // drop before it, and outside the deploy zone: `drop`, with the
    // entry's index and no placement reason.
    let on_an_earlier_pack = [dropped_sniper(5, point(400, 480))];
    assert_eq!(
        check(&on_an_earlier_pack),
        Err(at_entry(PlanFault::Drop, 0))
    );
    let on_a_bought_pack = [dropped_sniper(5, point(200, 100))];
    assert_eq!(check(&on_a_bought_pack), Err(at_entry(PlanFault::Drop, 0)));
    let on_a_drop = [
        dropped_sniper(5, point(200, 200)),
        dropped_sniper(6, point(210, 210)),
    ];
    assert_eq!(check(&on_a_drop), Err(at_entry(PlanFault::Drop, 1)));
    let outside = [dropped_sniper(5, point(-500, 480))];
    assert_eq!(check(&outside), Err(at_entry(PlanFault::Drop, 0)));
    // A pack is not checked against a drop: the drop is at fault.
    let pack_first = check_placements(&state, player, &packs, &kinds, &on_a_bought_pack);
    assert_eq!(pack_first, Err(at_entry(PlanFault::Drop, 0)));
}

#[test]
fn r20_10_the_player_for_a_plan_is_the_player_as_step_0_leaves_them() {
    let mut state = duel();
    state.offer = Some(Offer {
        cards: vec![OfferedCard {
            card: Card::SupplyLine,
            kind: None,
        }],
        wild_kinds: Vec::new(),
    });
    let before = state.clone();

    // A skip: 50 gold more, no card.
    let skipped = player_for_plan(&state, Slot(0), &RoundPlan::default()).expect("a skip");
    assert_eq!(skipped.gold, 500 + SKIP_GOLD);
    assert!(skipped.cards.is_empty());
    // A card: held, and not yet paid for, which is step 5's.
    let taking = RoundPlan {
        card: 1,
        ..RoundPlan::default()
    };
    let took = player_for_plan(&state, Slot(0), &taking).expect("a card that can be taken");
    assert_eq!(took.gold, 500);
    assert_eq!(took.cards.len(), 1);
    assert_eq!(took.cards[0].card, Card::SupplyLine);
    assert_eq!(took.cards[0].round, 2);
    // Nothing else of the player is changed, and nothing of the state.
    let mut plain = took.clone();
    plain.cards.clear();
    assert_eq!(plain, state.players[0]);
    assert_eq!(state, before);

    // What the plan's own check reads: applying the plan leaves the same
    // held cards, and the limits asked of this player are the check's.
    let mut applied = state.clone();
    apply_plan(&mut applied, Slot(0), &taking).expect("a valid plan");
    assert_eq!(applied.players[0].cards, took.cards);
    assert_eq!(packs_per_round(&state, &took), state.rules.packs_per_round);

    // Step 0's own failures are its answer: a card the offer does not
    // hold, a sell, a move; and a slot with no player.
    let fault_of = |plan: &RoundPlan| {
        let error = player_for_plan(&state, Slot(0), plan).expect_err("step 0 fails");
        assert_eq!(validate_plan(&state, Slot(0), plan), Err(error));
        error.fault
    };
    let no_such_card = RoundPlan {
        card: 2,
        ..RoundPlan::default()
    };
    assert_eq!(fault_of(&no_such_card), PlanFault::Card);
    let selling = RoundPlan {
        sells: vec![UnitId::from_parts(Slot(0), 99)],
        ..RoundPlan::default()
    };
    assert_eq!(fault_of(&selling), PlanFault::Sell(SellFault::NoSuchPack));
    assert_eq!(
        player_for_plan(&state, Slot(7), &RoundPlan::default()).map_err(|error| error.fault),
        Err(PlanFault::UnitId)
    );
    // A fault of a later step is not step 0's: the player is given.
    let too_dear = RoundPlan {
        packs: vec![
            planned_pack(UnitKind::Striker, 0, 4, point(200, 100)),
            planned_pack(UnitKind::Striker, 0, 7, point(200, 140)),
            planned_pack(UnitKind::Striker, 0, 10, point(200, 180)),
        ],
        ..RoundPlan::default()
    };
    assert_eq!(
        validate_plan(&state, Slot(0), &too_dear).map_err(|error| error.fault),
        Err(PlanFault::Gold)
    );
    assert_eq!(player_for_plan(&state, Slot(0), &too_dear), Ok(skipped));
}

#[test]
fn r20_10_step_0b_hands_on_the_sells_that_are_left() {
    // The drops sold count against them together with the plan's `sells`.
    let state = duel();
    let mut player = state.players[0].clone();
    assert_eq!(sells_per_round(&state, &player), 1);
    assert_eq!(
        check_sells(&state, &mut player, &RoundPlan::default()),
        Ok(1)
    );
    assert_eq!(player, state.players[0]);
    let sold = player.packs[0];
    let plan = RoundPlan {
        sells: vec![sold.first_unit_id],
        ..RoundPlan::default()
    };
    assert_eq!(check_sells(&state, &mut player, &plan), Ok(0));
    assert_eq!(player.gold, state.players[0].gold + sold.paid);
}
