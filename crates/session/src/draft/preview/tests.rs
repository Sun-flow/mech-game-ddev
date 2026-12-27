//! Tests of the Build screen's previews, from SPECS.md R8.22, R8.24, R8.25
//! and section 10.5. Pack boxes and costs are those of section 12.2; deploy
//! zones and walls those of section 12.5.

use sim::{PlacementFault, RoundPlan, Tech, TechFault, UnitKind};

use super::{can_buy, check_edit, gold_left};
use crate::draft::plan::test_support::{
    CENTRE_BLOCK, PLAYER_0, PLAYER_1, buy, buy_tech, move_by, open_round_one, pack_id, planned,
    planned_tech, point, refund, rotate, round_one, round_two_with_packs,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal};

/// A plan of player 0 bought by hand: a Sniper (unit 1) at (100, 100) and
/// Strikers (units 2 to 4) at (300, 100); 100 + 200 = 300 gold.
fn sniper_and_strikers() -> RoundPlan {
    RoundPlan {
        packs: vec![
            planned(UnitKind::Sniper, 1, point(100, 100), false),
            planned(UnitKind::Striker, 2, point(300, 100), false),
        ],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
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
        levels: Vec::new(),
        ..RoundPlan::default()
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
    // Strikers lie on the zone's centre, (500, 1,750): the Sniper drops
    // beside them, so the centre being taken is no reason.
    let state = open_round_one(1_000);
    let plan = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(500, 1_750), false)],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    assert_eq!(can_buy(&state, PLAYER_0, &plan, UnitKind::Sniper), Ok(()));
}

/// Player 0's zone in round 2, 1,000 x 3,500, tiled by hand with Strikers
/// (70 x 20), 13 across, x 0 to 910, and 175 down (units 1 to 6,825), then
/// Snipers (20 x 20), 3 across, x 910 to 970, and 175 down (units 6,826 to
/// 7,350). The strip left, x 970 to 1,000, is 30 wide.
fn zone_with_a_strip_30_wide(gold: u32) -> sim::MatchState {
    let mut packs = Vec::new();
    for row in 0..175 {
        for column in 0..13 {
            packs.push((
                UnitKind::Striker,
                point(35 + 70 * column, 10 + 20 * row),
                false,
            ));
        }
    }
    for row in 0..175 {
        for column in 0..3 {
            packs.push((
                UnitKind::Sniper,
                point(920 + 20 * column, 10 + 20 * row),
                false,
            ));
        }
    }
    round_two_with_packs(sim::WallLayoutId::NONE, gold, &packs)
}

#[test]
fn r8_25_a_pack_with_no_room_in_the_deploy_zone_cannot_be_bought() {
    let state = zone_with_a_strip_30_wide(1_000);
    let empty = RoundPlan::default();
    // Rotated Strikers are 20 wide and Dragoons 30: they fit the strip.
    // Rotated Chaff are 35 wide and Sentinels 40: they do not.
    for kind in [UnitKind::Sniper, UnitKind::Striker, UnitKind::Dragoon] {
        assert_eq!(can_buy(&state, PLAYER_0, &empty, kind), Ok(()), "{kind:?}");
    }
    for kind in [UnitKind::Chaff, UnitKind::Sentinel] {
        assert_eq!(
            can_buy(&state, PLAYER_0, &empty, kind),
            Err(EditRefusal::NoRoom),
            "{kind:?}"
        );
    }
    // The other player's zone is empty.
    assert_eq!(can_buy(&state, PLAYER_1, &empty, UnitKind::Chaff), Ok(()));
}

#[test]
fn r8_25_can_buy_checks_the_limit_then_the_ban_then_the_gold_then_the_room() {
    // Chaff have no room, and 50 gold do not buy them: the gold is named.
    let mut state = zone_with_a_strip_30_wide(50);
    let empty = RoundPlan::default();
    assert_eq!(
        can_buy(&state, PLAYER_0, &empty, UnitKind::Chaff),
        Err(EditRefusal::NotEnoughGold)
    );
    // Banned as well: the ban is named.
    sim::rules::apply_bans(&mut state, &[UnitKind::Chaff]);
    assert_eq!(
        can_buy(&state, PLAYER_0, &empty, UnitKind::Chaff),
        Err(EditRefusal::KindBanned)
    );
    // With three packs bought as well (rotated Dragoons, 30 x 142.5, down
    // the strip): the limit is named.
    let plan = RoundPlan {
        packs: vec![
            planned(UnitKind::Dragoon, 7_351, point(985, 1_550), true),
            planned(UnitKind::Dragoon, 7_355, point(985, 1_750), true),
            planned(UnitKind::Dragoon, 7_359, point(985, 1_950), true),
        ],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    assert_eq!(
        can_buy(&state, PLAYER_0, &plan, UnitKind::Chaff),
        Err(EditRefusal::PackLimit)
    );
}

#[test]
fn can_buy_answers_as_the_buy_does() {
    let state = zone_with_a_strip_30_wide(250);
    let mut draft = DraftPlan::new(PLAYER_0);
    for kind in [
        UnitKind::Chaff,
        UnitKind::Artillery,
        UnitKind::Dragoon,
        UnitKind::Sniper,
        UnitKind::Sniper,
    ] {
        let preview = can_buy(&state, PLAYER_0, draft.plan(), kind);
        assert_eq!(
            preview,
            check_edit(&state, PLAYER_0, draft.plan(), &buy(kind))
        );
        assert_eq!(preview, draft.apply(&state, &buy(kind)), "{kind:?}");
    }
    // No room; 300 against 250 gold; bought (50 left); no gold; no gold.
    assert_eq!(
        draft.plan().packs,
        vec![planned(UnitKind::Dragoon, 7_351, point(985, 1_750), true)]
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
        (buy(UnitKind::Striker), Err(EditRefusal::NotEnoughGold)),
        (buy(UnitKind::Sniper), Ok(())),
        (
            move_by(&[pack_id(PLAYER_0, 1)], -100, 0),
            Err(EditRefusal::Placement(PlacementFault::OutsideDeployZone)),
        ),
        (move_by(&[pack_id(PLAYER_0, 1)], 0, 100), Ok(())),
        (rotate(&[pack_id(PLAYER_0, 2)]), Ok(())),
        (refund(&[pack_id(PLAYER_0, 2)]), Ok(())),
        (refund(&[pack_id(PLAYER_1, 1)]), Err(EditRefusal::NoOwnPack)),
        (
            buy_tech(UnitKind::Sniper, Tech::ArmourPierce),
            Err(EditRefusal::NotEnoughGold),
        ),
        (
            buy_tech(UnitKind::Sniper, Tech::Frenzy),
            Err(EditRefusal::Tech(TechFault::NotForKind)),
        ),
        (
            move_by(&[pack_id(PLAYER_0, 2)], -190, 0),
            Err(EditRefusal::Placement(PlacementFault::OverlapsPack)),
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
        buy(UnitKind::Sniper),
        buy(UnitKind::Sniper),
        // Onto the second Sniper, 40 above the first (Q322).
        move_by(&[pack_id(PLAYER_0, 1)], 0, -30),
        // Rotated Strikers drop left of the first Sniper; turned, they
        // would lie on it.
        buy(UnitKind::Striker),
        rotate(&[pack_id(PLAYER_0, 3)]),
        // To the wall's blocked rectangle, which starts at x 900, and on.
        move_by(&[pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)], 390, 0),
        move_by(&[pack_id(PLAYER_0, 1), pack_id(PLAYER_0, 2)], 1, 0),
        move_by(&[pack_id(PLAYER_0, 1)], 0, 200),
        buy(UnitKind::Chaff),
        buy_tech(UnitKind::Sniper, Tech::Stabilizer),
        buy_tech(UnitKind::Sniper, Tech::HardenedFrame),
        refund(&[pack_id(PLAYER_0, 1)]),
        buy(UnitKind::Chaff),
        buy(UnitKind::Sniper),
        refund(&[pack_id(PLAYER_0, 2), pack_id(PLAYER_0, 6)]),
        refund(&[pack_id(PLAYER_0, 1)]),
        buy(UnitKind::Sniper),
        buy_tech(UnitKind::Chaff, Tech::Frenzy),
    ];
    let mut refused = 0;
    for edit in edits {
        let preview = check_edit(&state, PLAYER_0, draft.plan(), &edit);
        assert_eq!(preview, draft.apply(&state, &edit), "{edit:?}");
        refused += u32::from(preview.is_err());
    }
    // Both answers were given. Refused: the move onto a pack, the rotation
    // onto a pack, the move onto the wall, a fourth pack twice, a tech for
    // want of gold, and the sale of a pack already sold.
    assert_eq!(refused, 7);
}
