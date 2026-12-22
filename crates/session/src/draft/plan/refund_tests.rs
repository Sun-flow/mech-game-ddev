//! Tests of selling a tech and of taking back a level, from SPECS.md R8.25
//! (A195, Q428) and acceptance criterion AC109. Costs are those of sections
//! 12.2 and 12.4; a tech purchase for a kind costs 200 + 200 x (those
//! before it) (R8.22 step 4).

use sim::{MatchState, RoundPlan, Tech, UnitKind, WallLayoutId};

use super::test_support::{
    PLAYER_0, PLAYER_1, accept, buy, buy_level, buy_tech, open_round_one, planned, planned_tech,
    point, refund_tech, refuse, round_two_after, round_two_with_packs, take_back_level, unit_id,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal, check_edit, gold_back, gold_left};

/// The gold player 0 has left after the draft's plan.
fn gold(state: &MatchState, draft: &DraftPlan) -> u32 {
    gold_left(state, PLAYER_0, draft.plan())
}

/// What `edit` would give player 0 back now.
fn back(state: &MatchState, draft: &DraftPlan, edit: &DraftEdit) -> Option<u32> {
    gold_back(state, PLAYER_0, draft.plan(), edit)
}

/// Round 2 with `gold`, in which player 0 has Strikers of round 1 (units 1
/// to 3, cost 200) holding `xp`, and a Sniper of round 1 (unit 4, cost 100)
/// holding none.
fn round_two_with_strikers_holding(xp: u32, gold: u32) -> MatchState {
    let mut state = round_two_with_packs(
        WallLayoutId::NONE,
        gold,
        &[
            (UnitKind::Striker, point(400, 480), false),
            (UnitKind::Sniper, point(100, 100), false),
        ],
    );
    state.players[0].packs[0].xp = xp;
    state
}

// Selling a tech (R8.25, A195).

#[test]
fn ac109_selling_the_first_of_two_techs_returns_400_and_leaves_the_second_at_200() {
    // The example of R8.25: no techs for Strikers, High-Caliber (200) and
    // then Range (400).
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RangeBoost),
    );
    assert_eq!(gold(&state, &draft), 400);
    let refund = refund_tech(UnitKind::Striker, Tech::HighCaliber);
    assert_eq!(back(&state, &draft, &refund), Some(400));
    accept(&mut draft, &state, refund);
    // Range is the first purchase now: 200.
    assert_eq!(
        draft.plan().techs,
        vec![planned_tech(UnitKind::Striker, Tech::RangeBoost)]
    );
    assert_eq!(gold(&state, &draft), 800);
    // Undo puts High-Caliber back at its place in the order, with the costs
    // as they were.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(
        draft.plan().techs,
        vec![
            planned_tech(UnitKind::Striker, Tech::HighCaliber),
            planned_tech(UnitKind::Striker, Tech::RangeBoost),
        ]
    );
    assert_eq!(gold(&state, &draft), 400);
}

#[test]
fn r8_25_selling_the_last_tech_bought_returns_what_it_cost() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RangeBoost),
    );
    // Range was the second purchase, 400; High-Caliber stays at 200.
    let refund = refund_tech(UnitKind::Striker, Tech::RangeBoost);
    assert_eq!(back(&state, &draft, &refund), Some(400));
    accept(&mut draft, &state, refund);
    assert_eq!(
        draft.plan().techs,
        vec![planned_tech(UnitKind::Striker, Tech::HighCaliber)]
    );
    assert_eq!(gold(&state, &draft), 800);
}

#[test]
fn r8_25_a_sale_leaves_the_techs_of_other_kinds_at_their_costs() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Sniper, Tech::ArmourBoost),
    );
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::RangeBoost),
    );
    // 200 + 200 + 400.
    assert_eq!(gold(&state, &draft), 200);
    // Without High-Caliber: the Sniper's 200 and Range at 200.
    accept(
        &mut draft,
        &state,
        refund_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    assert_eq!(
        draft.plan().techs,
        vec![
            planned_tech(UnitKind::Sniper, Tech::ArmourBoost),
            planned_tech(UnitKind::Striker, Tech::RangeBoost),
        ]
    );
    assert_eq!(gold(&state, &draft), 600);
}

#[test]
fn ac109_selling_a_level_2_bought_this_phase_leaves_level_1() {
    // High-Caliber has levels (R8.1): 200 and then 400.
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    let high_caliber = || buy_tech(UnitKind::Striker, Tech::HighCaliber);
    accept(&mut draft, &state, high_caliber());
    accept(&mut draft, &state, high_caliber());
    assert_eq!(gold(&state, &draft), 400);
    let refund = refund_tech(UnitKind::Striker, Tech::HighCaliber);
    assert_eq!(back(&state, &draft, &refund), Some(400));
    accept(&mut draft, &state, refund.clone());
    assert_eq!(
        draft.plan().techs,
        vec![planned_tech(UnitKind::Striker, Tech::HighCaliber)]
    );
    assert_eq!(gold(&state, &draft), 800);
    // Undo restores level 2.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().techs.len(), 2);
    assert_eq!(gold(&state, &draft), 400);
    // Sold twice, both levels of this phase are gone, the later first.
    accept(&mut draft, &state, refund.clone());
    assert_eq!(back(&state, &draft, &refund), Some(200));
    accept(&mut draft, &state, refund.clone());
    assert!(draft.plan().techs.is_empty());
    assert_eq!(gold(&state, &draft), 1_000);
    refuse(&mut draft, &state, refund, EditRefusal::NothingToRefund);
}

#[test]
fn ac109_a_level_2_bought_over_a_level_1_of_an_earlier_round_is_sold_and_level_1_stays() {
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(400, 480), false)],
        techs: vec![planned_tech(UnitKind::Striker, Tech::HighCaliber)],
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let state = round_two_after(&earlier, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // The second purchase for Strikers: 400.
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    assert_eq!(gold(&state, &draft), 600);
    let refund = refund_tech(UnitKind::Striker, Tech::HighCaliber);
    accept(&mut draft, &state, refund.clone());
    assert!(draft.plan().techs.is_empty());
    assert_eq!(gold(&state, &draft), 1_000);
    // Level 1 is the match state's, and is never sold.
    assert_eq!(state.players[0].techs.len(), 1);
    assert_eq!(back(&state, &draft, &refund), None);
    refuse(&mut draft, &state, refund, EditRefusal::NothingToRefund);
}

#[test]
fn ac109_a_tech_owned_before_the_phase_cannot_be_sold() {
    let earlier = RoundPlan {
        packs: vec![planned(UnitKind::Striker, 1, point(400, 480), false)],
        techs: vec![planned_tech(UnitKind::Striker, Tech::ArmourPierce)],
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let state = round_two_after(&earlier, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    let refund = refund_tech(UnitKind::Striker, Tech::ArmourPierce);
    assert_eq!(back(&state, &draft, &refund), None);
    refuse(&mut draft, &state, refund, EditRefusal::NothingToRefund);
    assert_eq!(gold(&state, &draft), 1_000);
}

#[test]
fn r8_25_with_no_such_purchase_there_is_nothing_to_sell() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    // Another tech of the kind, the tech for another kind, and a tech that
    // is not the kind's at all.
    for refund in [
        refund_tech(UnitKind::Striker, Tech::RangeBoost),
        refund_tech(UnitKind::Sniper, Tech::HighCaliber),
        refund_tech(UnitKind::Sniper, Tech::Frenzy),
    ] {
        refuse(&mut draft, &state, refund, EditRefusal::NothingToRefund);
    }
    assert_eq!(draft.plan().techs.len(), 1);
    // Another player's draft holds no purchase of this one's.
    let mut other = DraftPlan::new(PLAYER_1);
    refuse(
        &mut other,
        &state,
        refund_tech(UnitKind::Striker, Tech::HighCaliber),
        EditRefusal::NothingToRefund,
    );
}

#[test]
fn r8_25_selling_a_tech_keeps_the_packs_and_the_levels_of_the_plan() {
    let state = round_two_with_strikers_holding(1_440, 2_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Chaff));
    accept(&mut draft, &state, buy_level(1));
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    let before = draft.plan().clone();
    accept(
        &mut draft,
        &state,
        refund_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    assert_eq!(draft.plan().packs, before.packs);
    assert_eq!(draft.plan().levels, before.levels);
    assert!(draft.plan().techs.is_empty());
}

// Taking back a level (R8.25, Q428).

#[test]
fn ac109_a_level_bought_this_phase_is_taken_back_for_the_packs_cost() {
    // Section 12.4: Strikers at level 1 need 1,440; the level costs the
    // pack's cost, 200.
    let state = round_two_with_strikers_holding(1_440, 500);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    assert_eq!(gold(&state, &draft), 300);
    assert_eq!(back(&state, &draft, &take_back_level(1)), Some(200));
    accept(&mut draft, &state, take_back_level(1));
    assert!(draft.plan().levels.is_empty());
    assert_eq!(gold(&state, &draft), 500);
    // Undo restores the level and takes its cost again.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().levels, vec![unit_id(PLAYER_0, 1)]);
    assert_eq!(gold(&state, &draft), 300);
    // A second Undo reverts the purchase itself.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.plan().levels.is_empty());
    assert!(!draft.can_undo());
}

#[test]
fn r8_25_of_two_levels_bought_for_a_pack_the_last_is_taken_back() {
    // Level 1 takes 1,440, level 2 takes 5,760.
    let state = round_two_with_strikers_holding(1_440 + 5_760, 1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    accept(&mut draft, &state, buy_level(1));
    assert_eq!(gold(&state, &draft), 600);
    accept(&mut draft, &state, take_back_level(1));
    assert_eq!(draft.plan().levels, vec![unit_id(PLAYER_0, 1)]);
    assert_eq!(gold(&state, &draft), 800);
    accept(&mut draft, &state, take_back_level(1));
    assert!(draft.plan().levels.is_empty());
    assert_eq!(gold(&state, &draft), 1_000);
    refuse(
        &mut draft,
        &state,
        take_back_level(1),
        EditRefusal::NothingToRefund,
    );
}

#[test]
fn r8_25_a_level_is_taken_back_only_from_the_pack_it_was_bought_for() {
    let mut state = round_two_with_strikers_holding(1_440, 1_000);
    // The Sniper, tier 1, needs 720 (section 12.4).
    state.players[0].packs[1].xp = 720;
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy_level(1));
    accept(&mut draft, &state, buy_level(4));
    accept(&mut draft, &state, take_back_level(1));
    // The Sniper's level stays, at its place.
    assert_eq!(draft.plan().levels, vec![unit_id(PLAYER_0, 4)]);
    assert_eq!(gold(&state, &draft), 900);
    refuse(
        &mut draft,
        &state,
        take_back_level(1),
        EditRefusal::NothingToRefund,
    );
}

#[test]
fn r8_25_a_level_of_an_earlier_round_is_never_taken_back() {
    let mut state = round_two_with_strikers_holding(0, 1_000);
    state.players[0].packs[0].level = 2;
    let mut draft = DraftPlan::new(PLAYER_0);
    assert_eq!(back(&state, &draft, &take_back_level(1)), None);
    refuse(
        &mut draft,
        &state,
        take_back_level(1),
        EditRefusal::NothingToRefund,
    );
    // A pack nobody has.
    refuse(
        &mut draft,
        &state,
        take_back_level(90),
        EditRefusal::NothingToRefund,
    );
}

// Undo and the previews.

#[test]
fn r8_25_a_refused_sale_is_no_step_for_undo() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    refuse(
        &mut draft,
        &state,
        refund_tech(UnitKind::Striker, Tech::HighCaliber),
        EditRefusal::NothingToRefund,
    );
    assert!(!draft.can_undo());
    refuse(
        &mut draft,
        &state,
        DraftEdit::Undo,
        EditRefusal::NothingToUndo,
    );
}

#[test]
fn r8_25_a_sale_of_a_tech_and_a_level_taken_back_are_each_one_step_for_undo() {
    let state = round_two_with_strikers_holding(1_440, 2_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(
        &mut draft,
        &state,
        buy_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    accept(&mut draft, &state, buy_level(1));
    let bought = draft.plan().clone();
    accept(
        &mut draft,
        &state,
        refund_tech(UnitKind::Striker, Tech::HighCaliber),
    );
    let tech_sold = draft.plan().clone();
    accept(&mut draft, &state, take_back_level(1));
    assert_eq!(draft.plan(), &RoundPlan::default());
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &tech_sold);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan(), &bought);
}

#[test]
fn gold_back_is_none_for_undo_and_nothing_for_an_edit_that_returns_no_gold() {
    let state = open_round_one(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(back(&state, &draft, &DraftEdit::Undo), None);
    // A buy takes gold; it gives none back.
    assert_eq!(back(&state, &draft, &buy(UnitKind::Sniper)), Some(0));
    // A refund of nothing is refused in the preview too.
    let refund = refund_tech(UnitKind::Striker, Tech::HighCaliber);
    assert_eq!(
        check_edit(&state, PLAYER_0, draft.plan(), &refund),
        Err(EditRefusal::NothingToRefund)
    );
}
