//! Tests of the Build screen's previews, from SPECS.md R8.22, R8.24, R8.25
//! and section 10.5. Pack boxes and costs are those of section 12.2; deploy
//! zones and walls those of section 12.5.

use sim::{Fx, PlacementFault, RoundPlan, Tech, TechFault, UnitKind, Vec2};

use super::{can_buy, check_edit, gold_left, landing};
use crate::draft::plan::test_support::{
    CENTRE_BLOCK, PLAYER_0, PLAYER_1, buy, buy_tech, move_by, open_round_one, pack_id, planned,
    planned_tech, point, rotate, round_one, round_two_after, sell,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal, Landing};

/// A plan of player 0 bought by hand: a Sniper (unit 1) at (100, 100) and
/// Strikers (units 2 to 4) at (300, 100); 100 + 200 = 300 gold.
fn sniper_and_strikers() -> RoundPlan {
    RoundPlan {
        packs: vec![
            planned(UnitKind::Sniper, 1, point(100, 100), false),
            planned(UnitKind::Striker, 2, point(300, 100), false),
        ],
        techs: Vec::new(),
    }
}

// The gold left (R8.22 step 5).

#[test]
fn r8_22_with_an_empty_plan_the_gold_left_is_the_players_gold() {
    let state = open_round_one(450);
    assert_eq!(gold_left(&state, PLAYER_0, &RoundPlan::default()), 450);
}

#[test]
fn r8_22_the_gold_left_is_the_gold_less_every_pack_and_tech() {
    let state = open_round_one(1_000);
    let mut plan = sniper_and_strikers();
    plan.techs = vec![
        planned_tech(UnitKind::Striker, Tech::RapidFire),
        planned_tech(UnitKind::Striker, Tech::HighCaliber),
    ];
    // 1,000 - 100 - 200 - 200 - (200 + 200 x 1) = 100.
    assert_eq!(gold_left(&state, PLAYER_0, &plan), 100);
}

// Whether a pack can be bought (section 10.5, "Cannot buy").

#[test]
fn a_pack_the_player_can_afford_can_be_bought() {
    let state = open_round_one(400);
    let plan = sniper_and_strikers();
    // 400 - 300 = 100 left: a Sniper (100) but not Strikers (200).
    assert_eq!(can_buy(&state, PLAYER_0, &plan, UnitKind::Sniper), Ok(()));
    assert_eq!(
        can_buy(&state, PLAYER_0, &plan, UnitKind::Striker),
        Err(EditRefusal::NotEnoughGold)
    );
}

#[test]
fn r8_20_no_fourth_pack_can_be_bought() {
    let state = open_round_one(1_000);
    let mut plan = sniper_and_strikers();
    plan.packs
        .push(planned(UnitKind::Sniper, 5, point(100, 300), false));
    assert_eq!(
        can_buy(&state, PLAYER_0, &plan, UnitKind::Sniper),
        Err(EditRefusal::PackLimit)
    );
}

#[test]
fn r8_22_the_pack_limit_is_reported_before_the_gold() {
    // Three Snipers spend all 300 gold: both the limit and the gold fail,
    // and R8.22 checks the number of packs (step 1) before the gold (step 5).
    let state = open_round_one(300);
    let plan = RoundPlan {
        packs: vec![
            planned(UnitKind::Sniper, 1, point(100, 100), false),
            planned(UnitKind::Sniper, 2, point(200, 100), false),
            planned(UnitKind::Sniper, 3, point(300, 100), false),
        ],
        techs: Vec::new(),
    };
    assert_eq!(
        can_buy(&state, PLAYER_0, &plan, UnitKind::Sniper),
        Err(EditRefusal::PackLimit)
    );
}

#[test]
fn r8_29_a_banned_kind_cannot_be_bought() {
    let mut state = open_round_one(1_000);
    sim::rules::apply_bans(&mut state, &[UnitKind::Chaff]);
    assert_eq!(
        can_buy(&state, PLAYER_0, &RoundPlan::default(), UnitKind::Chaff),
        Err(EditRefusal::KindBanned)
    );
    assert_eq!(
        can_buy(&state, PLAYER_0, &RoundPlan::default(), UnitKind::Scout),
        Ok(())
    );
}

#[test]
fn can_buy_never_answers_with_a_placement_fault() {
    // A Sniper placed at the zone's centre, (240, 840), would land on the
    // Strikers, but whether it can be bought is a question of the shop, not
    // of the field.
    let state = open_round_one(1_000);
    let plan = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(240, 840), false)],
        techs: Vec::new(),
    };
    assert_eq!(
        landing(
            &state,
            PLAYER_0,
            &plan,
            UnitKind::Sniper,
            point(240, 840),
            false
        )
        .fault,
        Some(PlacementFault::OverlapsPack)
    );
    assert_eq!(can_buy(&state, PLAYER_0, &plan, UnitKind::Sniper), Ok(()));
}

// Where a pack would land (section 10.5, "Place").

#[test]
fn place_a_spot_inside_the_zone_lands_where_it_is_wanted() {
    let state = open_round_one(1_000);
    assert_eq!(
        landing(
            &state,
            PLAYER_0,
            &RoundPlan::default(),
            UnitKind::Striker,
            point(420, 480),
            false
        ),
        Landing {
            centre: point(420, 480),
            fault: None,
        }
    );
}

#[test]
fn place_a_spot_outside_the_zone_is_moved_the_least_distance_into_it() {
    let state = open_round_one(1_000);
    let empty = RoundPlan::default();
    // Dragoons are 142.5 x 30 (half 71.25 x 15). Player 1's zone is x 480 to
    // 960, y 0 to 1,680: the centre must lie in x 551.25 to 888.75, y 15 to
    // 1,665. The spot wanted is 140 short of the zone in x and 40 past it in
    // y.
    let wanted = point(340, 1_720);
    assert_eq!(
        landing(&state, PLAYER_1, &empty, UnitKind::Dragoon, wanted, false),
        Landing {
            centre: Vec2 {
                x: Fx::from_decimal(55_125, 100),
                y: Fx::from_int(1_665),
            },
            fault: None,
        }
    );
    // Rotated they are 30 x 142.5: x 495 to 945, y 71.25 to 1,608.75.
    assert_eq!(
        landing(&state, PLAYER_1, &empty, UnitKind::Dragoon, wanted, true),
        Landing {
            centre: Vec2 {
                x: Fx::from_int(495),
                y: Fx::from_decimal(160_875, 100),
            },
            fault: None,
        }
    );
}

#[test]
fn place_a_spot_on_an_own_pack_carries_the_fault() {
    let state = open_round_one(1_000);
    let plan = sniper_and_strikers();
    // The Strikers' box is x 265 to 335, y 90 to 110.
    assert_eq!(
        landing(
            &state,
            PLAYER_0,
            &plan,
            UnitKind::Sniper,
            point(330, 110),
            false
        ),
        Landing {
            centre: point(330, 110),
            fault: Some(PlacementFault::OverlapsPack),
        }
    );
}

#[test]
fn place_a_spot_on_an_earlier_rounds_pack_carries_the_fault() {
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(400, 480), false)],
        techs: Vec::new(),
    };
    let state = round_two_after(&earlier, 1_000);
    assert_eq!(
        landing(
            &state,
            PLAYER_0,
            &RoundPlan::default(),
            UnitKind::Sniper,
            point(440, 480),
            false
        )
        .fault,
        Some(PlacementFault::OverlapsPack)
    );
}

#[test]
fn place_a_spot_by_a_wall_carries_the_fault_after_the_move_into_the_zone() {
    let state = round_one(CENTRE_BLOCK, 1_000);
    // Wanted at x 540: moved to x 470 (box 460 to 480), which lies on the
    // blocked rectangle (x 420 to 540, y 740 to 940).
    assert_eq!(
        landing(
            &state,
            PLAYER_0,
            &RoundPlan::default(),
            UnitKind::Sniper,
            point(540, 840),
            false
        ),
        Landing {
            centre: point(470, 840),
            fault: Some(PlacementFault::OverlapsWall),
        }
    );
}

#[test]
fn place_the_landing_ignores_the_gold() {
    let state = open_round_one(0);
    assert_eq!(
        landing(
            &state,
            PLAYER_0,
            &RoundPlan::default(),
            UnitKind::Artillery,
            point(400, 400),
            false
        )
        .fault,
        None
    );
}

// Whether an edit would be accepted.

#[test]
fn undo_is_always_accepted_by_the_preview() {
    let state = open_round_one(1_000);
    assert_eq!(
        check_edit(&state, PLAYER_0, &RoundPlan::default(), &DraftEdit::Undo),
        Ok(())
    );
}

#[test]
fn check_edit_names_the_reasons_of_the_screen() {
    let state = open_round_one(400);
    let plan = sniper_and_strikers();
    let cases = [
        (
            buy(UnitKind::Striker, 400, 100),
            Err(EditRefusal::NotEnoughGold),
        ),
        (buy(UnitKind::Sniper, 400, 100), Ok(())),
        (
            buy(UnitKind::Sniper, 110, 100),
            Err(EditRefusal::Placement(PlacementFault::OverlapsPack)),
        ),
        (
            move_by(&[pack_id(PLAYER_0, 1)], -100, 0),
            Err(EditRefusal::Placement(PlacementFault::OutsideDeployZone)),
        ),
        (move_by(&[pack_id(PLAYER_0, 1)], 0, 100), Ok(())),
        (rotate(&[pack_id(PLAYER_0, 2)]), Ok(())),
        (sell(&[pack_id(PLAYER_0, 2)]), Ok(())),
        (sell(&[pack_id(PLAYER_1, 1)]), Err(EditRefusal::NoOwnPack)),
        (
            buy_tech(UnitKind::Sniper, Tech::ArmourPierce),
            Err(EditRefusal::NotEnoughGold),
        ),
        (
            buy_tech(UnitKind::Chaff, Tech::Frenzy),
            Err(EditRefusal::Tech(TechFault::NoPackOfKind)),
        ),
    ];
    for (edit, expected) in cases {
        assert_eq!(
            check_edit(&state, PLAYER_0, &plan, &edit),
            expected,
            "{edit:?}"
        );
    }
}

#[test]
fn check_edit_answers_as_apply_does() {
    let state = round_one(CENTRE_BLOCK, 700);
    let mut draft = DraftPlan::new(PLAYER_0);
    let edits = [
        buy(UnitKind::Sniper, 410, 840),
        buy(UnitKind::Sniper, 415, 840),
        buy(UnitKind::Striker, 400, 10),
        rotate(&[pack_id(PLAYER_0, 2)]),
        move_by(&[pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)], 0, -10),
        move_by(&[pack_id(PLAYER_0, 1)], 20, 0),
        buy_tech(UnitKind::Sniper, Tech::Stabilizer),
        buy_tech(UnitKind::Sniper, Tech::HardenedFrame),
        sell(&[pack_id(PLAYER_0, 1)]),
        buy(UnitKind::Chaff, 100, 900),
        buy(UnitKind::Sniper, 100, 700),
        sell(&[pack_id(PLAYER_0, 2), pack_id(PLAYER_0, 5)]),
        buy(UnitKind::Sniper, 100, 700),
    ];
    for edit in edits {
        let preview = check_edit(&state, PLAYER_0, draft.plan(), &edit);
        assert_eq!(preview, draft.apply(&state, &edit), "{edit:?}");
    }
}
