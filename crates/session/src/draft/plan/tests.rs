//! Tests of the draft plan, from SPECS.md R6.19, R8.21 to R8.25 and section
//! 10.5. Pack sizes, boxes and costs are those of section 12.2; deploy zones
//! and walls those of section 12.5.

use sim::{Fx, PackId, PlacementFault, RoundPlan, Tech, TechFault, UnitKind, Vec2};

use super::test_support::{
    CENTRE_BLOCK, PLAYER_0, PLAYER_1, accept, buy, buy_rotated, buy_tech, centre_of,
    open_round_one, pack_id, pack_of, planned, planned_tech, point, refuse, rotate, round_one,
    round_two_after, sell, unit_id,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal, gold_left};

fn overlaps_pack() -> EditRefusal {
    EditRefusal::Placement(PlacementFault::OverlapsPack)
}

fn overlaps_wall() -> EditRefusal {
    EditRefusal::Placement(PlacementFault::OverlapsWall)
}

fn outside_zone() -> EditRefusal {
    EditRefusal::Placement(PlacementFault::OutsideDeployZone)
}

fn move_by(packs: &[PackId], dx: i32, dy: i32) -> DraftEdit {
    super::test_support::move_by(packs, dx, dy)
}

/// The counters of the packs of the draft's plan, in purchase order.
fn counters(draft: &DraftPlan) -> Vec<u32> {
    draft
        .plan()
        .packs
        .iter()
        .map(|planned| planned.first_unit_id.counter())
        .collect()
}

/// Round 1's plan of player 0 in the round 2 tests: Strikers (units 1 to 3)
/// at (400, 480), box x 365 to 435, y 470 to 490.
fn earlier_strikers() -> RoundPlan {
    RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(400, 480), false)],
        techs: Vec::new(),
    }
}

// A new draft.

#[test]
fn a_new_draft_is_empty_and_has_nothing_to_undo() {
    let draft = DraftPlan::new(PLAYER_1);
    assert_eq!(draft.slot(), PLAYER_1);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

// Buy (R8.25, section 10.5 "Place").

#[test]
fn r8_25_buying_appends_the_pack_with_the_next_free_counter_as_its_id() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // A Sniper pack has 1 unit, so the next free counter is 1 + 1 = 2.
    accept(&mut draft, &state, buy(UnitKind::Striker, 300, 100));
    // Strikers have 3 units: 2 + 3 = 5.
    accept(&mut draft, &state, buy_rotated(UnitKind::Chaff, 400, 300));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Sniper, 1, point(100, 100), false),
            planned(UnitKind::Striker, 2, point(300, 100), false),
            planned(UnitKind::Chaff, 5, point(400, 300), true),
        ]
    );
    assert!(draft.plan().techs.is_empty());
}

#[test]
fn r6_19_a_packs_id_carries_the_slot_in_its_top_8_bits() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_1);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 700, 100));
    // Slot 1 in the top 8 bits, counter 1: 1 x 2^24 + 1 = 16,777,217.
    assert_eq!(draft.plan().packs[0].first_unit_id.0, 16_777_217);
}

#[test]
fn r8_22_the_first_counter_of_a_round_is_the_players_next_free_counter() {
    // Round 1 used units 1 to 3, so the player's next free counter is 4.
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    assert_eq!(counters(&draft), vec![4]);
}

#[test]
fn place_the_centre_is_moved_the_least_distance_that_puts_the_box_in_the_zone() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Sniper box 20 x 20 in zone x 0 to 480, y 0 to 1,680: the centre must
    // lie in x 10 to 470, y 10 to 1,670.
    accept(&mut draft, &state, buy(UnitKind::Sniper, -50, 2_000));
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_0, 1)),
        Some(point(10, 1_670))
    );
    // Rotated Strikers have a 20 x 70 box: x 10 to 470, y 35 to 1,645.
    accept(&mut draft, &state, buy_rotated(UnitKind::Striker, 900, 0));
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_0, 2)),
        Some(point(470, 35))
    );
    // Chaff are 72.5 x 35: the smallest x is 72.5 / 2 = 36.25.
    accept(&mut draft, &state, buy(UnitKind::Chaff, 0, 480));
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_0, 5)),
        Some(Vec2 {
            x: Fx::from_decimal(3_625, 100),
            y: Fx::from_int(480),
        })
    );
}

#[test]
fn place_player_1_lands_in_its_own_zone() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_1);
    // Zone x 480 to 960: a Sniper's centre is at least 490.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 440, 480));
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_1, 1)),
        Some(point(490, 480))
    );
}

#[test]
fn r8_22_buying_needs_the_gold() {
    let state = open_round_one(150);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker, 100, 100),
        EditRefusal::NotEnoughGold,
    );
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // 150 - 100 = 50 left, a Sniper costs 100.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 200, 100),
        EditRefusal::NotEnoughGold,
    );
}

#[test]
fn r8_22_exactly_enough_gold_is_enough() {
    let state = open_round_one(200);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 100, 100));
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 0);
}

#[test]
fn r8_20_at_most_3_packs_a_round() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 200, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 300, 100));
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 400, 100),
        EditRefusal::PackLimit,
    );
}

#[test]
fn r8_29_a_banned_kind_cannot_be_bought() {
    let mut state = open_round_one(1_000);
    sim::rules::apply_bans(&mut state, &[UnitKind::Sniper]);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 100, 100),
        EditRefusal::KindBanned,
    );
    accept(&mut draft, &state, buy(UnitKind::Striker, 100, 100));
}

#[test]
fn r8_24_a_bought_pack_may_not_overlap_an_own_pack_of_this_round_but_may_touch_it() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Box x 90 to 110, y 90 to 110.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // Box x 100 to 120: overlaps.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 110, 100),
        overlaps_pack(),
    );
    // Box x 110 to 130: touches the edge at x = 110.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 120, 100));
}

#[test]
fn r8_24_a_bought_pack_may_not_overlap_an_own_pack_of_an_earlier_round() {
    // Earlier Strikers: box x 365 to 435, y 470 to 490.
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 400, 480),
        overlaps_pack(),
    );
    // Box y 490 to 510: touches at y = 490.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 400, 500));
}

#[test]
fn r8_24_a_bought_pack_may_not_overlap_a_walls_blocked_rectangle() {
    let state = round_one(CENTRE_BLOCK, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Box x 401 to 421, y 830 to 850, crosses the blocked rectangle's left
    // edge at x = 420.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 411, 840),
        overlaps_wall(),
    );
    // Box x 400 to 420 touches it.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 410, 840));
}

#[test]
fn r8_24_a_bought_pack_on_a_pack_and_a_wall_overlaps_the_pack_first() {
    let state = round_one(CENTRE_BLOCK, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 410, 840));
    // Box x 405 to 425 overlaps the Sniper (to 420) and the wall (from 420).
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper, 415, 840),
        overlaps_pack(),
    );
}

// Move (section 10.5).

#[test]
fn moving_one_pack_adds_the_offset_to_its_centre() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 1)], 30, -20),
    );
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_0, 1)),
        Some(point(130, 80))
    );
}

#[test]
fn moving_several_packs_moves_each_by_the_offset() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Striker, 200, 100));
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    accept(&mut draft, &state, move_by(&both, 10, 10));
    assert_eq!(centre_of(&draft, both[0]), Some(point(110, 110)));
    assert_eq!(centre_of(&draft, both[1]), Some(point(210, 110)));
}

#[test]
fn a_move_of_several_packs_applies_to_all_or_to_none() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 440, 100));
    // The second Sniper's box would run to x 500, past the zone's 480.
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    refuse(&mut draft, &state, move_by(&both, 50, 0), outside_zone());
    assert_eq!(centre_of(&draft, both[0]), Some(point(100, 100)));
}

#[test]
fn a_move_out_of_the_zone_is_refused_not_clamped() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // Box x -5 to 15.
    refuse(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 1)], -95, 0),
        outside_zone(),
    );
}

#[test]
fn a_move_onto_another_own_pack_is_refused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 130, 100));
    // The second box would be x 95 to 115: over the first (90 to 110).
    refuse(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 2)], -25, 0),
        overlaps_pack(),
    );
    // To x 110 to 130 it only touches.
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_0, 2)], -10, 0));
}

#[test]
fn r8_24_a_move_onto_a_later_pack_and_a_wall_reports_the_pack() {
    let state = round_one(CENTRE_BLOCK, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // First pack: box x 400 to 420, y 990 to 1,010. Second: y 950 to 970.
    // Both are below the blocked rectangle, which ends just above y = 940.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 410, 1_000));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 410, 960));
    // The first moves to (415, 945): box x 405 to 425, y 935 to 955. It
    // overlaps the second pack (x 405 to 420, y 950 to 955) and the blocked
    // rectangle (x 420 to 425, y 935 to 940).
    refuse(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 1)], 5, -55),
        overlaps_pack(),
    );
}

#[test]
fn r8_24_a_move_of_several_reports_the_zone_before_an_overlap() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 130, 300));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 415, 100));
    // Moving the second and third by (-25, -200): the second's box becomes
    // x 95 to 115, y 90 to 110, over the first; the third's x 380 to 400,
    // y -110 to -90, outside the zone.
    let group = [pack_id(PLAYER_0, 2), pack_id(PLAYER_0, 3)];
    refuse(
        &mut draft,
        &state,
        move_by(&group, -25, -200),
        outside_zone(),
    );
}

#[test]
fn a_move_acts_only_on_own_packs_of_this_round_and_leaves_the_others_alone() {
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // The earlier Strikers (unit 1), another player's pack and a pack that
    // does not exist are named too.
    let named = [
        pack_id(PLAYER_0, 1),
        pack_id(PLAYER_0, 4),
        pack_id(PLAYER_1, 1),
        pack_id(PLAYER_0, 500),
    ];
    accept(&mut draft, &state, move_by(&named, 0, 50));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 4, point(100, 150), false)]
    );
    assert_eq!(state.players[0].packs[0].centre, point(400, 480));
}

#[test]
fn an_edit_naming_no_own_pack_of_this_round_is_refused() {
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    let earlier = [pack_id(PLAYER_0, 1)];
    let others = [pack_id(PLAYER_1, 4), pack_id(PLAYER_0, 77)];
    for packs in [&earlier[..], &others[..], &[][..]] {
        refuse(
            &mut draft,
            &state,
            move_by(packs, 10, 0),
            EditRefusal::NoOwnPack,
        );
        refuse(&mut draft, &state, rotate(packs), EditRefusal::NoOwnPack);
        refuse(&mut draft, &state, sell(packs), EditRefusal::NoOwnPack);
    }
}

// Rotate (R8.25).

#[test]
fn r8_25_rotating_keeps_the_centre() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 480));
    accept(&mut draft, &state, rotate(&[pack_id(PLAYER_0, 1)]));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Striker, 1, point(400, 480), true)]
    );
    accept(&mut draft, &state, rotate(&[pack_id(PLAYER_0, 1)]));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Striker, 1, point(400, 480), false)]
    );
}

#[test]
fn r8_25_rotating_moves_the_centre_the_least_distance_into_the_zone() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Strikers box 70 x 20 at (400, 10): y 0 to 20. Rotated it is 20 x 70,
    // so the centre's y must be at least 35.
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 10));
    accept(&mut draft, &state, rotate(&[pack_id(PLAYER_0, 1)]));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Striker, 1, point(400, 35), true)]
    );
}

#[test]
fn r8_25_a_rotation_that_would_overlap_is_refused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Strikers box x 365 to 435, y 470 to 490; Sniper box x 390 to 410,
    // y 500 to 520. Rotated, the Strikers' box is x 390 to 410, y 445 to 515.
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 480));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 400, 510));
    refuse(
        &mut draft,
        &state,
        rotate(&[pack_id(PLAYER_0, 1)]),
        overlaps_pack(),
    );
}

#[test]
fn r8_25_a_rotation_onto_a_wall_is_refused() {
    let state = round_one(CENTRE_BLOCK, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Rotated Strikers at (410, 840): box x 400 to 420, y 805 to 875,
    // touching the blocked rectangle. Unrotated, the box is x 375 to 445, y
    // 830 to 850: over it, and inside the zone, so the centre is not moved.
    accept(&mut draft, &state, buy_rotated(UnitKind::Striker, 410, 840));
    refuse(
        &mut draft,
        &state,
        rotate(&[pack_id(PLAYER_0, 1)]),
        overlaps_wall(),
    );
}

#[test]
fn rotating_several_packs_applies_to_all_or_to_none() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 480));
    accept(&mut draft, &state, buy(UnitKind::Striker, 200, 480));
    // Under the second Strikers: it cannot rotate.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 200, 510));
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    refuse(&mut draft, &state, rotate(&both), overlaps_pack());
    assert!(!pack_of(&draft, both[0]).is_some_and(|planned| planned.rotated));
}

#[test]
fn rotating_several_packs_rotates_each() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 480));
    accept(&mut draft, &state, buy(UnitKind::Striker, 200, 480));
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    accept(&mut draft, &state, rotate(&both));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Striker, 1, point(400, 480), true),
            planned(UnitKind::Striker, 4, point(200, 480), true),
        ]
    );
}

// Sell (R8.25, section 10.5).

#[test]
fn r8_25_selling_refunds_the_full_cost() {
    let state = open_round_one(300);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 480));
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 100);
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 1)]));
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 300);
}

#[test]
fn r6_19_the_counters_of_a_sold_pack_are_not_given_out_again() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 1)]));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    assert_eq!(counters(&draft), vec![2]);
}

#[test]
fn r6_19_selling_a_pack_in_the_middle_keeps_the_plan_valid_and_the_counters_unused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Counters 1, then 2 to 4, then 5.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Striker, 300, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 300));
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 2)]));
    assert_eq!(counters(&draft), vec![1, 5]);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 300, 300));
    assert_eq!(counters(&draft), vec![1, 5, 6]);
}

#[test]
fn selling_several_packs_sells_each() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Striker, 300, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 300));
    let first_and_last = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 5)];
    accept(&mut draft, &state, sell(&first_and_last));
    assert_eq!(counters(&draft), vec![2]);
    // 1,000 - 200 for the Strikers.
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 800);
}

#[test]
fn section_10_5_a_sale_that_leaves_a_tech_of_this_round_without_its_kind_is_refused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    refuse(
        &mut draft,
        &state,
        sell(&[pack_id(PLAYER_0, 1)]),
        EditRefusal::TechNeedsPack,
    );
}

#[test]
fn section_10_5_a_sale_is_allowed_when_another_pack_of_the_kind_remains_this_round() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 200, 100));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    // Both at once would leave none: all or none, so neither is sold.
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    refuse(&mut draft, &state, sell(&both), EditRefusal::TechNeedsPack);
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 1)]));
    assert_eq!(counters(&draft), vec![2]);
}

#[test]
fn section_10_5_a_sale_is_allowed_when_a_pack_of_the_kind_remains_from_an_earlier_round() {
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 100, 100));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RapidFire),
    );
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 4)]));
    assert_eq!(
        draft.plan(),
        &RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Striker, Tech::RapidFire)],
        }
    );
}

#[test]
fn r8_25_a_sale_cannot_be_undone() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 1)]));
    assert!(!draft.can_undo());
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::NothingToUndo,
    );
}

#[test]
fn section_10_5_selling_a_pack_removes_its_earlier_steps_from_the_undo_history() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 300, 100));
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_0, 1)], 0, 50));
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 1)]));
    // Left: buying the second Sniper.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

#[test]
fn section_10_5_selling_one_pack_of_a_group_move_keeps_the_others_step() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Sniper, 300, 100));
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    accept(&mut draft, &state, move_by(&both, 0, 50));
    accept(&mut draft, &state, sell(&[both[0]]));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 2, point(300, 100), false)]
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

// Buy a tech (R8.22 step 4).

#[test]
fn r8_22_a_tech_costs_200_plus_200_for_each_tech_owned_for_the_kind() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // 1,000 - 100 = 900; the first tech costs 200: 700.
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 700);
    // The second costs 200 + 200 x 1 = 400: 300.
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::HardenedFrame),
    );
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 300);
    assert_eq!(
        draft.plan().techs,
        vec![
            planned_tech(UnitKind::Sniper, Tech::ArmourBoost),
            planned_tech(UnitKind::Sniper, Tech::HardenedFrame),
        ]
    );
}

#[test]
fn r8_22_a_tech_owned_from_an_earlier_round_raises_the_cost() {
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(400, 480), false)],
        techs: vec![planned_tech(UnitKind::Striker, Tech::RapidFire)],
    };
    let state = round_two_after(&earlier, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // The earlier Strikers count as a pack of the kind; 200 + 200 x 1 = 400.
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 600);
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RapidFire),
        EditRefusal::Tech(TechFault::AlreadyOwned),
    );
}

#[test]
fn r8_22_a_tech_needs_a_pack_of_its_kind() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 100, 100));
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
        EditRefusal::Tech(TechFault::NoPackOfKind),
    );
}

#[test]
fn r8_22_a_tech_must_apply_to_the_kind() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // Frenzy is a Chaff tech (section 12.3).
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::Frenzy),
        EditRefusal::Tech(TechFault::NotForKind),
    );
}

#[test]
fn r8_22_a_tech_cannot_be_bought_twice() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
        EditRefusal::Tech(TechFault::AlreadyOwned),
    );
}

#[test]
fn r8_22_a_tech_needs_the_gold() {
    let state = open_round_one(250);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    // 150 left; the tech costs 200.
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
        EditRefusal::NotEnoughGold,
    );
}

// Undo (R8.25).

#[test]
fn r8_25_undo_with_no_step_is_refused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    assert!(!draft.can_undo());
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::NothingToUndo,
    );
}

#[test]
fn r8_25_undo_reverts_a_buy_and_keeps_its_counter_used() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 100, 100));
    assert!(draft.can_undo());
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 1_000);
    // Units 1 to 3 stay used.
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    assert_eq!(counters(&draft), vec![4]);
}

#[test]
fn r8_25_undo_reverts_the_most_recent_step_first() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_0, 1)], 20, 0));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::Stabilizer),
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan(),
        &RoundPlan {
            packs: vec![planned(UnitKind::Sniper, 1, point(120, 100), false)],
            techs: Vec::new(),
        }
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 1, point(100, 100), false)]
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

#[test]
fn r8_25_undo_reverts_a_group_move_as_one_step() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, buy(UnitKind::Striker, 300, 100));
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    accept(&mut draft, &state, move_by(&both, 10, 10));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Sniper, 1, point(100, 100), false),
            planned(UnitKind::Striker, 2, point(300, 100), false),
        ]
    );
}

#[test]
fn r8_25_undo_reverts_a_rotation_with_the_centre_it_moved() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 10));
    accept(&mut draft, &state, rotate(&[pack_id(PLAYER_0, 1)]));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Striker, 1, point(400, 10), false)]
    );
}

#[test]
fn undo_reverts_a_group_rotation_as_one_step() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker, 400, 10));
    accept(&mut draft, &state, buy(UnitKind::Striker, 200, 480));
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    accept(&mut draft, &state, rotate(&both));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Striker, 1, point(400, 10), false),
            planned(UnitKind::Striker, 4, point(200, 480), false),
        ]
    );
}

#[test]
fn r8_25_undo_reverts_a_tech_purchase() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.plan().techs.is_empty());
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 900);
}

#[test]
fn r8_25_undo_of_a_buy_that_a_tech_of_this_round_needs_is_refused() {
    // The undo would leave the tech without a pack of its kind, so the plan
    // would be invalid (R8.22 step 4); the draft must stay valid (R8.25).
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    accept(&mut draft, &state, buy(UnitKind::Sniper, 300, 100));
    accept(&mut draft, &state, sell(&[pack_id(PLAYER_0, 1)]));
    // History left: the tech purchase, then buying the second Sniper.
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::TechNeedsPack,
    );
    assert!(draft.can_undo());
}

#[test]
fn a_refused_edit_leaves_the_undo_history_as_it_was() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 100, 100));
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_0, 1)], 10, 0));
    refuse(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 1)], -200, 0),
        outside_zone(),
    );
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::Frenzy),
        EditRefusal::Tech(TechFault::NotForKind),
    );
    // Undo still reverts the move, then the buy.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_0, 1)),
        Some(point(100, 100))
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(!draft.can_undo());
}

#[test]
fn the_first_unit_id_of_a_bought_pack_is_its_pack_id() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_1);
    accept(&mut draft, &state, buy(UnitKind::Sniper, 700, 100));
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_1, 1)], 5, 5));
    assert_eq!(
        pack_of(&draft, pack_id(PLAYER_1, 1)).map(|planned| planned.first_unit_id),
        Some(unit_id(PLAYER_1, 1))
    );
}
