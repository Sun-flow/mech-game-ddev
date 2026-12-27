//! Tests of the draft plan, from SPECS.md R6.19, R8.21 to R8.25 and section
//! 10.5. Pack sizes, boxes and costs are those of section 12.2; deploy zones
//! and walls those of section 12.5.

use sim::{Fx, LevelFault, PackId, PlacementFault, RoundPlan, Tech, TechFault, UnitKind, Vec2};

use super::test_support::{
    CENTRE_BLOCK, PLAYER_0, PLAYER_1, accept, buy, buy_level, buy_tech, centre_of, earlier_pack,
    open_round_one, pack_id, pack_of, place, place_rotated, planned, planned_tech, point, refund,
    refuse, rotate, round_one, round_two_after, round_two_with_packs, unit_id,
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
        levels: Vec::new(),
        ..RoundPlan::default()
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

// Buy (R8.25, section 10.5 "Buying").

#[test]
fn r8_25_a_bought_pack_drops_at_the_centre_of_the_deploy_zone() {
    // Player 0's zone is x 0 to 1,000, y 0 to 3,500: its centre is (500,
    // 1,750).
    // Both seats of the duel look along x, so the pack starts rotated (A90).
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Striker, 1, point(500, 1_750), true)]
    );
    // Player 1's zone is x 1,000 to 2,000: its centre is (1,500, 1,750).
    let mut draft = DraftPlan::new(PLAYER_1);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(
        draft.plan().packs.len(),
        1,
        "one pack: {:?}",
        draft.plan().packs
    );
    let dropped = draft.plan().packs[0];
    assert_eq!(
        (dropped.centre, dropped.rotated),
        (point(1_500, 1_750), true)
    );
}

#[test]
fn a90_a_bought_pack_is_not_rotated_for_a_seat_that_looks_along_y() {
    // Slot 0 of `test-8`: zone x 0 to 420, y 0 to 480, centre (210, 240);
    // its camera starts looking along y (section 12.5).
    let mut state = sim::rules::new_match(sim::LayoutId::Test8, sim::WallLayoutId::NONE);
    sim::rules::begin_round(&mut state);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Striker, 1, point(210, 240), false)]
    );
}

#[test]
fn r8_25_buying_appends_the_pack_with_the_next_free_counter_as_its_id() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // The Sniper (20 x 20) takes the centre: box x 490 to 510, y 1,740 to
    // 1,760.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    // A Sniper pack has 1 unit, so the next free counter is 1 + 1 = 2.
    // Rotated Strikers are 20 x 70, and keep the margin of 20 (Q322):
    // their centre must be 40 from the Sniper's in x or 65 in y. Nearest:
    // 40 to either side; the smaller x.
    accept(&mut draft, &state, buy(UnitKind::Striker));
    // Strikers have 3 units: 2 + 3 = 5. Rotated Chaff are 35 x 72.5: with
    // the margin, clear of the Sniper at 47.5 in x or 66.25 in y, of the
    // Strikers at 47.5 in x or 91.25 in y. Right of the Sniper the first
    // whole x is 500 + 48; left of the Strikers it is 460 - 48, which is 88
    // from the centre; above or below, the Strikers' margin reaches over
    // the centre's column, so a spot there is at least 91 away.
    accept(&mut draft, &state, buy(UnitKind::Chaff));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Sniper, 1, point(500, 1_750), true),
            planned(UnitKind::Striker, 2, point(460, 1_750), true),
            planned(UnitKind::Chaff, 5, point(548, 1_750), true),
        ]
    );
    assert!(draft.plan().techs.is_empty());
}

#[test]
fn r8_25_on_a_tie_the_drop_spot_has_the_smaller_y_then_the_smaller_x() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    // With the margin of 20 (Q322), four spots around the first Sniper are
    // 40 away: (500, 1,710), (460, 1,750), (540, 1,750) and (500, 1,790).
    // The smallest y wins.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    // Left: (460, 1,750), (540, 1,750) and (500, 1,790), all clear and 40
    // away.
    // The smaller y, then the smaller x.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Sniper, 1, point(500, 1_750), true),
            planned(UnitKind::Sniper, 2, point(500, 1_710), true),
            planned(UnitKind::Sniper, 3, point(460, 1_750), true),
        ]
    );
}

#[test]
fn r8_25_the_drop_spot_is_in_whole_world_units() {
    // Earlier Chaff (72.5 x 35) on the centre: box x 463.75 to 536.25,
    // y 1,732.5 to 1,767.5. With the margin of 20 (Q322) a Sniper is clear of
    // it 47.5 above or below, and the first whole y there is 48 away; the
    // smaller y.
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Chaff, 1, point(500, 1_750), false)],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let state = round_two_after(&earlier, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 19, point(500, 1_702), true)]
    );
}

#[test]
fn r8_24_a_bought_pack_keeps_the_margin_from_a_pack_of_an_earlier_round() {
    // Earlier Strikers (70 x 20) on the centre: box x 465 to 535, y 1,740
    // to 1,760. A Sniper is clear of it, with the margin of 20 (Q322), 40
    // above or below: box y 1,700 to 1,720.
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(500, 1_750), false)],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let state = round_two_after(&earlier, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 4, point(500, 1_710), true)]
    );
}

/// Player 0's zone in round 2 with the Centre block, filled by hand so that
/// the nearest free spots lie beside the wall. Chaff (72.5 x 35) in eight
/// columns, x 0 to 580, and Skirmishers (47.5 x 35) in eight more, x 580 to
/// 960, in 100 rows, y 0 to 3,500, leave a strip from x 960 to 1,000. The
/// wall's blocked rectangle is x 900 to 1,100, y 1,570 to 1,930.
fn zone_filled_up_to_the_wall(gold: u32) -> sim::MatchState {
    let mut packs = Vec::new();
    for row in 0..100_i64 {
        let y = Fx::from_decimal(1_750 + 3_500 * row, 100);
        for column in 0..8_i64 {
            let x = Fx::from_decimal(3_625 + 7_250 * column, 100);
            packs.push((UnitKind::Chaff, Vec2 { x, y }, false));
        }
        for column in 0..8_i64 {
            let x = Fx::from_decimal(60_375 + 4_750 * column, 100);
            packs.push((UnitKind::Skirmisher, Vec2 { x, y }, false));
        }
    }
    round_two_with_packs(CENTRE_BLOCK, gold, &packs)
}

#[test]
fn r8_24_a_bought_pack_drops_clear_of_packs_and_of_a_walls_blocked_rectangle() {
    let state = zone_filled_up_to_the_wall(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // With the margin of 20 (Q322) a Sniper fits only in the strip, from
    // x 960 + 20 + 10 to the zone's 1,000 - 10, so at x 990. In the strip
    // its box would lie on the blocked rectangle (from x 900) anywhere from
    // y 1,561 to 1,939. Clear of the wall are (990, 1,560), box y 1,550 to
    // 1,570, and (990, 1,940), box y 1,930 to 1,950: both 190 from the
    // centre's y. The smaller y.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    let dropped = draft.plan().packs[0];
    assert_eq!((dropped.centre, dropped.rotated), (point(990, 1_560), true));
    // The next one takes the other.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(draft.plan().packs[1].centre, point(990, 1_940));
}

/// Player 0's zone in round 2, tiled by hand with Snipers (20 x 20), 50
/// across and 175 down, but for the one at the corner (990, 10).
fn zone_full_but_for_one_corner(gold: u32) -> sim::MatchState {
    let mut packs = Vec::new();
    for row in 0..175 {
        for column in 0..50 {
            if (column, row) != (49, 0) {
                packs.push((
                    UnitKind::Sniper,
                    point(10 + 20 * column, 10 + 20 * row),
                    false,
                ));
            }
        }
    }
    round_two_with_packs(sim::WallLayoutId::NONE, gold, &packs)
}

#[test]
fn r8_25_a_pack_with_no_free_spot_cannot_be_bought() {
    let state = zone_full_but_for_one_corner(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // The hole is 20 x 20: Strikers (20 x 70) have no room either way round.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker),
        EditRefusal::NoRoom,
    );
    // A Sniper drops into the hole, far from the centre as it is.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(
        centre_of(&draft, pack_id(PLAYER_0, 8_750)),
        Some(point(990, 10))
    );
    // Now the zone is full.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper),
        EditRefusal::NoRoom,
    );
    // Selling makes room again.
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 8_750)]));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 8_751, point(990, 10), true)]
    );
}

#[test]
fn r8_25_a_buy_is_checked_for_the_limit_then_the_ban_then_the_gold_then_the_room() {
    // Room and gold both fail: the gold is named.
    let mut state = zone_full_but_for_one_corner(150);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker),
        EditRefusal::NotEnoughGold,
    );
    // Gold and ban both fail: the ban is named.
    sim::rules::apply_bans(&mut state, &[UnitKind::Striker]);
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker),
        EditRefusal::KindBanned,
    );
    // Ban and limit both fail: the limit is named.
    let state = {
        let mut state = open_round_one(300);
        sim::rules::apply_bans(&mut state, &[UnitKind::Striker]);
        state
    };
    let mut draft = DraftPlan::new(PLAYER_0);
    for _ in 0..3 {
        accept(&mut draft, &state, buy(UnitKind::Sniper));
    }
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker),
        EditRefusal::PackLimit,
    );
}

#[test]
fn r6_19_a_packs_id_carries_the_slot_in_its_top_8_bits() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_1);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    // Slot 1 in the top 8 bits, counter 1: 1 x 2^24 + 1 = 16,777,217.
    assert_eq!(draft.plan().packs[0].first_unit_id.0, 16_777_217);
}

#[test]
fn r8_22_the_first_counter_of_a_round_is_the_players_next_free_counter() {
    // Round 1 used units 1 to 3, so the player's next free counter is 4.
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![4]);
}

#[test]
fn r8_25_a_buy_for_which_the_counters_are_used_up_is_refused_as_the_pack_limit_is() {
    // Counters of bought packs end at 8,388,607 (R6.19). With 8,388,606
    // next, a Sniper (1 unit) can take it and Strikers (3 units) cannot.
    let mut state = open_round_one(150);
    state.players[0].next_unit_counter = 8_388_606;
    sim::rules::apply_bans(&mut state, &[UnitKind::Striker]);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Banned and not affordable too: the limit comes first.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker),
        EditRefusal::PackLimit,
    );
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![8_388_606]);
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 8_388_606)]));
    // 8,388,607 is the last; after it none is left, also once it is sold.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![8_388_607]);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.apply(&state, &buy(UnitKind::Sniper)),
        Err(EditRefusal::PackLimit)
    );
}

#[test]
fn r8_22_buying_needs_the_gold() {
    let state = open_round_one(150);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Striker),
        EditRefusal::NotEnoughGold,
    );
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    // 150 - 100 = 50 left, a Sniper costs 100.
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper),
        EditRefusal::NotEnoughGold,
    );
}

#[test]
fn r8_22_exactly_enough_gold_is_enough() {
    let state = open_round_one(200);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 0);
}

#[test]
fn r8_20_at_most_3_packs_a_round() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    refuse(
        &mut draft,
        &state,
        buy(UnitKind::Sniper),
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
        buy(UnitKind::Sniper),
        EditRefusal::KindBanned,
    );
    accept(&mut draft, &state, buy(UnitKind::Striker));
}

// Move (section 10.5).

#[test]
fn moving_one_pack_adds_the_offset_to_its_centre() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Striker, 200, 100);
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    accept(&mut draft, &state, move_by(&both, 10, 10));
    assert_eq!(centre_of(&draft, both[0]), Some(point(110, 110)));
    assert_eq!(centre_of(&draft, both[1]), Some(point(210, 110)));
}

#[test]
fn a_move_of_several_packs_applies_to_all_or_to_none() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Sniper, 960, 100);
    // The second Sniper's box would run to x 1,020, past the zone's 1,000.
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)];
    refuse(&mut draft, &state, move_by(&both, 50, 0), outside_zone());
    assert_eq!(centre_of(&draft, both[0]), Some(point(100, 100)));
}

#[test]
fn a_move_out_of_the_zone_is_refused_not_clamped() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Sniper, 130, 100);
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
    // First pack: box x 880 to 900, y 1,510 to 1,530. Second: y 1,550 to
    // 1,570. Both lie left of the blocked rectangle's corner at (900,
    // 1,570), and the second touches it.
    place(&mut draft, &state, UnitKind::Sniper, 890, 1_520);
    place(&mut draft, &state, UnitKind::Sniper, 890, 1_560);
    // The first moves to (895, 1,575): box x 885 to 905, y 1,565 to 1,585.
    // It overlaps the second pack (x 885 to 900, y 1,565 to 1,570) and the
    // blocked rectangle (x 900 to 905, y 1,570 to 1,585).
    refuse(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 1)], 5, 55),
        overlaps_pack(),
    );
}

#[test]
fn r8_24_a_move_of_several_reports_the_zone_before_an_overlap() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Sniper, 130, 300);
    place(&mut draft, &state, UnitKind::Sniper, 415, 100);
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
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
        refuse(&mut draft, &state, refund(packs), EditRefusal::NoOwnPack);
    }
}

// Rotate (R8.25).

#[test]
fn r8_25_rotating_keeps_the_centre() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Striker, 400, 480);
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
    place(&mut draft, &state, UnitKind::Striker, 400, 10);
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
    place(&mut draft, &state, UnitKind::Striker, 400, 480);
    place(&mut draft, &state, UnitKind::Sniper, 400, 510);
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
    // Rotated Strikers at (890, 1,750): box x 880 to 900, y 1,715 to 1,785,
    // touching the blocked rectangle. Unrotated, the box is x 855 to 925, y
    // 1,740 to 1,760: over it, and inside the zone, so the centre is not
    // moved.
    place_rotated(&mut draft, &state, UnitKind::Striker, 890, 1_750);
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
    place(&mut draft, &state, UnitKind::Striker, 400, 480);
    place(&mut draft, &state, UnitKind::Striker, 200, 480);
    // Turned about (300, 480) the Strikers stand at (300, 580) and
    // (300, 380): the Sniper is in the way of the first only.
    place(&mut draft, &state, UnitKind::Sniper, 300, 600);
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    refuse(&mut draft, &state, rotate(&both), overlaps_pack());
    assert!(!pack_of(&draft, both[0]).is_some_and(|planned| planned.rotated));
}

/// R8.25 (A230): several packs turn as one block, clockwise, about the
/// centre of the box around them.
#[test]
fn r8_25_several_packs_turn_as_one_block() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Boxes 70 x 20 about (400, 480) and (200, 480): the block is x 165 to
    // 435, y 470 to 490, its centre (300, 480).
    place(&mut draft, &state, UnitKind::Striker, 400, 480);
    place(&mut draft, &state, UnitKind::Striker, 200, 480);
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    let stands = |first: Vec2, second: Vec2, rotated: bool| {
        vec![
            planned(UnitKind::Striker, 1, first, rotated),
            planned(UnitKind::Striker, 4, second, rotated),
        ]
    };
    // Clockwise with y downward: the pack at the right goes below.
    for expected in [
        stands(point(300, 580), point(300, 380), true),
        stands(point(200, 480), point(400, 480), false),
        stands(point(300, 380), point(300, 580), true),
        stands(point(400, 480), point(200, 480), false),
    ] {
        accept(&mut draft, &state, rotate(&both));
        assert_eq!(draft.plan().packs, expected);
    }
    // One turn is one step for Undo.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        stands(point(300, 380), point(300, 580), true)
    );
}

/// R8.25 (A230): the block turns about the centre of the box around the
/// packs, not about the mean of their centres; packs of unlike size show
/// it, and stand on fractions of a unit exactly.
#[test]
fn r8_25_a_block_of_unlike_packs_turns_about_its_boxs_centre() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Boxes x 365 to 435 and x 190 to 210: the block's centre is
    // (312.5, 480), and the packs stand 87.5 and -112.5 from it.
    place(&mut draft, &state, UnitKind::Striker, 400, 480);
    place(&mut draft, &state, UnitKind::Sniper, 200, 480);
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    let before = draft.plan().packs.clone();
    let half = |n: i32| Fx::from_int(n).div_int(2);
    accept(&mut draft, &state, rotate(&both));
    let centres: Vec<Vec2> = draft.plan().packs.iter().map(|pack| pack.centre).collect();
    assert_eq!(
        centres,
        [
            Vec2 {
                x: half(625),
                y: half(1_135)
            },
            Vec2 {
                x: half(625),
                y: half(735)
            }
        ]
    );
    for _ in 0..3 {
        accept(&mut draft, &state, rotate(&both));
    }
    assert_eq!(draft.plan().packs, before, "four turns bring it back");
}

/// R8.25 (A230): the three packs of Chaff of a first round, side by side as
/// they are bought, turn together; the example of the rule.
#[test]
fn r8_25_three_chaff_as_bought_turn_together() {
    let state = open_round_one(300);
    let mut draft = DraftPlan::new(PLAYER_0);
    for _ in 0..3 {
        accept(&mut draft, &state, buy(UnitKind::Chaff));
    }
    let all: Vec<PackId> = [1, 19, 37].map(|n| pack_id(PLAYER_0, n)).to_vec();
    let at = |draft: &DraftPlan| -> Vec<(Vec2, bool)> {
        draft
            .plan()
            .packs
            .iter()
            .map(|pack| (pack.centre, pack.rotated))
            .collect()
    };
    let bought = at(&draft);
    assert_eq!(
        bought,
        [
            (point(500, 1_750), true),
            (point(445, 1_750), true),
            (point(555, 1_750), true)
        ]
    );
    accept(&mut draft, &state, rotate(&all));
    assert_eq!(
        at(&draft),
        [
            (point(500, 1_750), false),
            (point(500, 1_695), false),
            (point(500, 1_805), false)
        ]
    );
    for _ in 0..3 {
        accept(&mut draft, &state, rotate(&all));
    }
    assert_eq!(at(&draft), bought, "four turns bring it back");
}

/// R8.25 (A230): at the zone's edge the whole block moves by one offset; a
/// block longer than the zone is deep does not turn at all.
#[test]
fn r8_25_a_block_is_kept_in_the_zone_or_refused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // The block is y 0 to 220, x 365 to 435, its centre (400, 110). Turned
    // it is 220 wide and 70 high: y 75 to 145, in the zone. The other way,
    // at the left edge: x 0 to 20, y 865 to 1,135, turned 270 wide.
    place(&mut draft, &state, UnitKind::Striker, 400, 10);
    place(&mut draft, &state, UnitKind::Striker, 400, 210);
    let both = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 4)];
    accept(&mut draft, &state, rotate(&both));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Striker, 1, point(500, 110), true),
            planned(UnitKind::Striker, 4, point(300, 110), true),
        ]
    );

    let mut draft = DraftPlan::new(PLAYER_0);
    place_rotated(&mut draft, &state, UnitKind::Striker, 10, 900);
    place_rotated(&mut draft, &state, UnitKind::Striker, 10, 1_100);
    // Turned about (10, 1,000): centres (110, 1,000) and (-90, 1,000), the
    // left box from x = -125, so both move 125 to the right.
    accept(&mut draft, &state, rotate(&both));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Striker, 1, point(235, 1_000), false),
            planned(UnitKind::Striker, 4, point(35, 1_000), false),
        ]
    );

    let mut draft = DraftPlan::new(PLAYER_0);
    place_rotated(&mut draft, &state, UnitKind::Striker, 300, 200);
    place_rotated(&mut draft, &state, UnitKind::Striker, 300, 1_600);
    let refused = draft.apply(&state, &rotate(&both));
    assert!(matches!(refused, Err(EditRefusal::Placement(_))));
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Striker, 1, point(300, 200), true),
            planned(UnitKind::Striker, 4, point(300, 1_600), true),
        ]
    );
}

// Sell (R8.25, section 10.5).

#[test]
fn r8_25_selling_refunds_the_full_cost() {
    let state = open_round_one(300);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Striker, 400, 480);
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 100);
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 1)]));
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 300);
}

#[test]
fn r6_19_the_counters_of_a_sold_pack_are_not_given_out_again() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 1)]));
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    assert_eq!(counters(&draft), vec![2]);
}

#[test]
fn r6_19_selling_a_pack_in_the_middle_keeps_the_plan_valid_and_the_counters_unused() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Counters 1, then 2 to 4, then 5.
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Striker, 300, 100);
    place(&mut draft, &state, UnitKind::Sniper, 100, 300);
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 2)]));
    assert_eq!(counters(&draft), vec![1, 5]);
    place(&mut draft, &state, UnitKind::Sniper, 300, 300);
    assert_eq!(counters(&draft), vec![1, 5, 6]);
}

#[test]
fn selling_several_packs_sells_each() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Striker, 300, 100);
    place(&mut draft, &state, UnitKind::Sniper, 100, 300);
    let first_and_last = [pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 5)];
    accept(&mut draft, &state, refund(&first_and_last));
    assert_eq!(counters(&draft), vec![2]);
    // 1,000 - 200 for the Strikers.
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 800);
}

#[test]
fn q151_selling_the_last_pack_of_a_kind_keeps_its_techs() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    let sniper = place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    accept(&mut draft, &state, refund(&[sniper]));
    assert_eq!(
        draft.plan(),
        &RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Sniper, Tech::ArmourBoost)],
            levels: Vec::new(),
            ..RoundPlan::default()
        }
    );
    // The Sniper's 100 came back; the tech's 200 stay spent.
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 800);
    // The next tech of the kind is its second: 200 + 200 x 1 = 400.
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::HardenedFrame),
    );
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 400);
}

#[test]
fn q151_selling_every_pack_of_a_kind_at_once_keeps_its_techs() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    let first = place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    let second = place(&mut draft, &state, UnitKind::Sniper, 200, 100);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    accept(&mut draft, &state, refund(&[first, second]));
    assert_eq!(
        draft.plan(),
        &RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Sniper, Tech::ArmourBoost)],
            levels: Vec::new(),
            ..RoundPlan::default()
        }
    );
}

#[test]
fn q151_selling_a_pack_keeps_a_tech_of_a_kind_placed_in_an_earlier_round() {
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Striker, 100, 100);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RapidFire),
    );
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 4)]));
    assert_eq!(
        draft.plan(),
        &RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Striker, Tech::RapidFire)],
            levels: Vec::new(),
            ..RoundPlan::default()
        }
    );
}

#[test]
fn r8_25_an_undone_sale_puts_the_pack_back_with_its_id_and_its_place_in_the_order() {
    let state = open_round_one(450);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Counters 1, then 2 to 4, then 5; 100 + 200 + 100 = 400 gold.
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    let strikers = place_rotated(&mut draft, &state, UnitKind::Striker, 300, 100);
    place(&mut draft, &state, UnitKind::Sniper, 100, 300);
    let before = draft.plan().clone();
    assert_eq!(gold_left(&state, PLAYER_0, &before), 50);
    accept(&mut draft, &state, refund(&[strikers]));
    assert_eq!(counters(&draft), vec![1, 5]);
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 250);
    accept(&mut draft, &state, DraftEdit::Undo);
    // Back in the middle, rotated at (300, 100), as unit 2; its 200 taken.
    assert_eq!(draft.plan(), &before);
    assert_eq!(
        draft.plan().packs[1],
        planned(UnitKind::Striker, 2, point(300, 100), true)
    );
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 50);
}

#[test]
fn r8_25_a_sale_of_several_packs_is_one_step_for_undo() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    let first = place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Striker, 300, 100);
    let last = place(&mut draft, &state, UnitKind::Sniper, 100, 300);
    let before = draft.plan().clone();
    accept(&mut draft, &state, refund(&[first, last]));
    assert_eq!(counters(&draft), vec![2]);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &before);
}

#[test]
fn r8_25_undo_goes_on_past_a_sale_to_the_packs_earlier_steps() {
    // A sale does not take the pack's earlier steps out of the history.
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    let first = pack_id(PLAYER_0, 1);
    accept(&mut draft, &state, move_by(&[first], -140, 60));
    accept(&mut draft, &state, refund(&[first]));
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 2, point(500, 1_710), true)]
    );
    // The sale: the first Sniper is back where it was moved to.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![
            planned(UnitKind::Sniper, 1, point(360, 1_810), true),
            planned(UnitKind::Sniper, 2, point(500, 1_710), true),
        ]
    );
    // The move.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(centre_of(&draft, first), Some(point(500, 1_750)));
    // The second buy, then the first.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(counters(&draft), vec![1]);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

#[test]
fn r6_19_the_counters_of_a_sold_pack_stay_used_after_the_sale_is_undone() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 1)]));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![4]);
    // Undo the buy, then the sale: the Strikers are units 1 to 3 again, and
    // the Sniper's 4 is not given out again.
    accept(&mut draft, &state, DraftEdit::Undo);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(counters(&draft), vec![1]);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![1, 5]);
}

// Buy a tech (R8.22 step 4).

#[test]
fn r8_22_a_tech_costs_200_plus_200_for_each_tech_owned_for_the_kind() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
        levels: Vec::new(),
        ..RoundPlan::default()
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
    // Rapid Fire has levels (R8.1): its second is the third Striker
    // purchase, 600, which is all the gold left.
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RapidFire),
    );
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 0);
}

#[test]
fn r8_22_a_tech_with_one_level_owned_from_an_earlier_round_is_refused() {
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(400, 480), false)],
        techs: vec![planned_tech(UnitKind::Striker, Tech::ArmourPierce)],
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let state = round_two_after(&earlier, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::ArmourPierce),
        EditRefusal::Tech(TechFault::AlreadyOwned),
    );
}

#[test]
fn r8_22_a_tech_needs_no_pack_of_its_kind() {
    // Q151: the draft follows the plan rules, which ask for no pack.
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    // 1,000 - 200 for the Strikers - 200 for the first Sniper tech.
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 600);
}

#[test]
fn r8_22_a_tech_must_apply_to_the_kind() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    // Frenzy is a Chaff tech (section 12.3).
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::Frenzy),
        EditRefusal::Tech(TechFault::NotForKind),
    );
}

#[test]
fn r8_22_a_tech_with_one_level_cannot_be_bought_twice() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::Stabilizer),
    );
    refuse(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::Stabilizer),
        EditRefusal::Tech(TechFault::AlreadyOwned),
    );
}

#[test]
fn r8_22_a_tech_with_levels_is_bought_three_times_and_undone_a_level_at_a_time() {
    // Armour for the Sniper has three levels (R8.1): 200, 400 and 600.
    let state = open_round_one(1_500);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    let armour = || buy_tech(UnitKind::Sniper, Tech::ArmourBoost);
    let after_pack = gold_left(&state, PLAYER_0, draft.plan());
    for (level, cost_so_far) in [(1, 200), (2, 600), (3, 1_200)] {
        accept(&mut draft, &state, armour());
        assert_eq!(draft.plan().techs.len(), level);
        assert_eq!(
            gold_left(&state, PLAYER_0, draft.plan()),
            after_pack - cost_so_far
        );
    }
    refuse(
        &mut draft,
        &state,
        armour(),
        EditRefusal::Tech(TechFault::AlreadyOwned),
    );
    // Undo takes back the third level only; it can then be bought again.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().techs.len(), 2);
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), after_pack - 600);
    accept(&mut draft, &state, armour());
    assert_eq!(draft.plan().techs.len(), 3);
}

#[test]
fn r8_22_a_tech_needs_the_gold() {
    let state = open_round_one(250);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert!(draft.can_undo());
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 1_000);
    // Units 1 to 3 stay used.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![4]);
}

#[test]
fn r8_25_undo_reverts_the_most_recent_step_first() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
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
            packs: vec![planned(UnitKind::Sniper, 1, point(520, 1_750), true)],
            techs: Vec::new(),
            levels: Vec::new(),
            ..RoundPlan::default()
        }
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 1, point(500, 1_750), true)]
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

#[test]
fn r8_25_undo_reverts_a_group_move_as_one_step() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
    place(&mut draft, &state, UnitKind::Striker, 300, 100);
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
    place(&mut draft, &state, UnitKind::Striker, 400, 10);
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
    place(&mut draft, &state, UnitKind::Striker, 400, 10);
    place(&mut draft, &state, UnitKind::Striker, 200, 480);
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
    place(&mut draft, &state, UnitKind::Sniper, 100, 100);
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
fn q143_undo_of_a_buy_is_not_refused_when_it_leaves_a_tech_without_a_pack() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    accept(&mut draft, &state, refund(&[pack_id(PLAYER_0, 1)]));
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    assert_eq!(counters(&draft), vec![2]);
    // Without the second Sniper the tech has no pack of its kind, as
    // before that buy.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan(),
        &RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Sniper, Tech::ArmourBoost)],
            levels: Vec::new(),
            ..RoundPlan::default()
        }
    );
    // The sale: the first Sniper is back at the centre, where it dropped.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Sniper, 1, point(500, 1_750), true)]
    );
    // The tech purchase, then the first buy.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.plan().techs.is_empty());
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

#[test]
fn q143_undo_retraces_every_edit_of_the_build_phase_backwards() {
    let state = round_two_after(&earlier_strikers(), 2_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    let first = pack_id(PLAYER_0, 4);
    let second = pack_id(PLAYER_0, 5);
    let third = pack_id(PLAYER_0, 8);
    let fourth = pack_id(PLAYER_0, 26);
    let edits = [
        buy(UnitKind::Sniper),
        buy(UnitKind::Striker),
        move_by(&[first], -100, -300),
        rotate(&[second]),
        buy_tech(UnitKind::Striker, Tech::RapidFire),
        move_by(&[first, second], 30, 200),
        buy(UnitKind::Chaff),
        refund(&[second]),
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
        rotate(&[first, third]),
        refund(&[first, third]),
        buy(UnitKind::Sniper),
        buy_tech(UnitKind::Chaff, Tech::Frenzy),
        move_by(&[fourth], 7, -3),
    ];
    // The plan before each edit, and whether Undo had a step then.
    let mut trace = Vec::new();
    for edit in edits {
        trace.push((draft.plan().clone(), draft.can_undo()));
        accept(&mut draft, &state, edit);
        assert!(draft.can_undo());
    }
    assert_eq!(trace.len(), 14);
    while let Some((plan_before, could_undo)) = trace.pop() {
        accept(&mut draft, &state, DraftEdit::Undo);
        assert_eq!(draft.plan(), &plan_before, "{} edits left", trace.len());
        assert_eq!(draft.can_undo(), could_undo);
    }
    assert_eq!(draft.plan(), &RoundPlan::default());
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::NothingToUndo,
    );
}

#[test]
fn q143_an_undone_edit_is_not_undone_twice_and_new_edits_follow_it() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    let sniper = pack_id(PLAYER_0, 1);
    accept(&mut draft, &state, move_by(&[sniper], 10, 0));
    accept(&mut draft, &state, move_by(&[sniper], 0, 10));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(centre_of(&draft, sniper), Some(point(510, 1_750)));
    // A new edit after the Undo; the next Undo takes it, then the first
    // move: the undone move is not met again.
    accept(&mut draft, &state, move_by(&[sniper], 0, -50));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(centre_of(&draft, sniper), Some(point(510, 1_750)));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(centre_of(&draft, sniper), Some(point(500, 1_750)));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert!(!draft.can_undo());
}

#[test]
fn q143_undo_never_reaches_an_earlier_build_phase() {
    // Round 1's Strikers were bought in another build phase, with another
    // draft: this round's draft has no step for them.
    let state = round_two_after(&earlier_strikers(), 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    assert!(!draft.can_undo());
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::NothingToUndo,
    );
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(!draft.can_undo());
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::NothingToUndo,
    );
    assert_eq!(
        state.players[0].packs,
        vec![earlier_pack(UnitKind::Striker, 1, point(400, 480), false)]
    );
}

#[test]
fn a_refused_edit_leaves_the_undo_history_as_it_was() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_0, 1)], 10, 0));
    refuse(
        &mut draft,
        &state,
        move_by(&[pack_id(PLAYER_0, 1)], -600, 0),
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
        Some(point(500, 1_750))
    );
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(!draft.can_undo());
}

#[test]
fn the_first_unit_id_of_a_bought_pack_is_its_pack_id() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_1);
    place(&mut draft, &state, UnitKind::Sniper, 1_400, 100);
    accept(&mut draft, &state, move_by(&[pack_id(PLAYER_1, 1)], 5, 5));
    assert_eq!(
        pack_of(&draft, pack_id(PLAYER_1, 1)).map(|planned| planned.first_unit_id),
        Some(unit_id(PLAYER_1, 1))
    );
}

// Levels (R17.10; R8.22, the step between 4 and 5).

/// Round 2 with `gold`, in which player 0 has Strikers of round 1 (units 1
/// to 3, tier 2, cost 200: section 12.2) holding `xp`.
fn round_two_with_strikers_holding(xp: u32, gold: u32) -> sim::MatchState {
    let mut state = round_two_with_packs(
        sim::WallLayoutId::NONE,
        gold,
        &[(UnitKind::Striker, point(400, 480), false)],
    );
    state.players[0].packs[0].xp = xp;
    state
}

#[test]
fn r17_10_a_pack_with_the_experience_levels_for_its_packs_cost() {
    // Section 12.4: a tier 2 pack at level 1 needs 720 x 2 = 1,440.
    let state = round_two_with_strikers_holding(1_440, 500);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    assert_eq!(draft.plan().levels, vec![unit_id(PLAYER_0, 1)]);
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 300);
    // Undo takes the level back, and the gold with it.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.plan().levels.is_empty());
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 500);
}

#[test]
fn r17_10_a_pack_short_of_its_threshold_cannot_level() {
    let state = round_two_with_strikers_holding(1_439, 500);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        buy_level(1),
        EditRefusal::Level(LevelFault::NotEnoughXp),
    );
}

#[test]
fn r17_10_a_second_level_in_one_round_needs_the_next_threshold_too() {
    // Level 1 takes 1,440, level 2 takes 1,440 x 2 x 2 = 5,760.
    let state = round_two_with_strikers_holding(1_440 + 5_759, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    refuse(
        &mut draft,
        &state,
        buy_level(1),
        EditRefusal::Level(LevelFault::NotEnoughXp),
    );
    let state = round_two_with_strikers_holding(1_440 + 5_760, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    accept(&mut draft, &state, buy_level(1));
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 600);
}

#[test]
fn r17_10_a_level_needs_the_gold() {
    let state = round_two_with_strikers_holding(1_440, 199);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(&mut draft, &state, buy_level(1), EditRefusal::NotEnoughGold);
    let state = round_two_with_strikers_holding(1_440, 200);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    assert_eq!(gold_left(&state, PLAYER_0, draft.plan()), 0);
}

#[test]
fn r8_22_only_a_pack_of_an_earlier_round_levels() {
    let state = round_two_with_strikers_holding(1_440, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // A pack bought this round: units 4 on.
    accept(&mut draft, &state, buy(UnitKind::Sniper));
    refuse(
        &mut draft,
        &state,
        buy_level(4),
        EditRefusal::Level(LevelFault::NoSuchPack),
    );
    // A pack nobody has.
    refuse(
        &mut draft,
        &state,
        buy_level(90),
        EditRefusal::Level(LevelFault::NoSuchPack),
    );
    // Another player's pack is not this player's to level.
    let mut other = DraftPlan::new(PLAYER_1);
    refuse(
        &mut other,
        &state,
        buy_level(1),
        EditRefusal::Level(LevelFault::NoSuchPack),
    );
}
