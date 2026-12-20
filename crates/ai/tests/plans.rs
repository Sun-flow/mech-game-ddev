//! Whole plans over a match (SPECS.md section 8.12): every plan the AI
//! makes passes R8.22, packs are never rotated and stand on whole numbers
//! (R8.34), and the same inputs give the same plan (R8.31).

mod common;

use ai::{LastRound, opposing_army, plan_round};
use common::match_id;
use protocol::message::AiBuilder;
use sim::rules::{MatchState, RoundPlan, apply_plan, begin_round, new_match, validate_plan};
use sim::state::create_battle;
use sim::{Fx, LayoutId, Slot, UnitId, UnitKind, WallLayoutId};

/// The builder of the AI in `slot`: the two alternate.
fn builder_of(slot: Slot) -> AiBuilder {
    if slot.0.is_multiple_of(2) {
        AiBuilder::Random
    } else {
        AiBuilder::CounterPicking
    }
}

fn is_whole(value: Fx) -> bool {
    value.raw() % Fx::ONE.raw() == 0
}

/// R8.34: not rotated, on whole numbers; R8.22 step 2: the IDs carry the
/// slot.
fn assert_placed_as_r8_34_says(slot: Slot, plan: &RoundPlan) {
    for planned in &plan.packs {
        assert!(!planned.rotated, "{planned:?}");
        assert!(is_whole(planned.centre.x), "{planned:?}");
        assert!(is_whole(planned.centre.y), "{planned:?}");
        assert_eq!(planned.first_unit_id.owner(), slot, "{planned:?}");
    }
}

/// Plays `rounds` build phases of a match in which every seat is an AI,
/// applying every plan; battles are only created, to read the armies, and
/// the round results alternate between won by another team and not. Returns
/// every plan, by round and then by slot.
fn play(id: u8, layout: LayoutId, walls: WallLayoutId, rounds: u32) -> Vec<Vec<RoundPlan>> {
    let mut state = new_match(layout, walls);
    let mut last = vec![LastRound::default(); state.players.len()];
    let mut all_plans = Vec::new();
    for round in 1..=rounds {
        begin_round(&mut state);
        assert_eq!(state.round, round);
        let plans = plans_of_round(&state, id, &last);
        for (player, plan) in state.players.clone().iter().zip(&plans) {
            apply_plan(&mut state, player.slot, plan).expect("the plan applies");
        }
        let battle = create_battle(&state, u64::from(round));
        for (index, player) in state.players.iter().enumerate() {
            last[index] = LastRound {
                won_by_another_team: (round + u32::from(player.slot.0)).is_multiple_of(2),
                opposing_army: opposing_army(&battle, player.team),
            };
        }
        all_plans.push(plans);
    }
    all_plans
}

/// Every player's plan for the round `state` is in, each checked against
/// R8.22, R8.34 and a second call with the same inputs.
fn plans_of_round(state: &MatchState, id: u8, last: &[LastRound]) -> Vec<RoundPlan> {
    state
        .players
        .iter()
        .zip(last)
        .map(|(player, last_round)| {
            let slot = player.slot;
            let plan = plan_round(state, &match_id(id), slot, builder_of(slot), last_round);
            let again = plan_round(state, &match_id(id), slot, builder_of(slot), last_round);
            assert_eq!(plan, again, "round {} slot {}", state.round, slot.0);
            if let Err(error) = validate_plan(state, slot, &plan) {
                panic!("round {} slot {}: {error:?}\n{plan:?}", state.round, slot.0);
            }
            assert_placed_as_r8_34_says(slot, &plan);
            plan
        })
        .collect()
}

#[test]
fn r8_22_every_plan_of_a_duel_without_walls_is_valid_and_repeatable() {
    let first = play(1, LayoutId::Duel, WallLayoutId::NONE, 12);
    assert_eq!(first, play(1, LayoutId::Duel, WallLayoutId::NONE, 12));
    let packs: usize = first.iter().flatten().map(|plan| plan.packs.len()).sum();
    let techs: usize = first.iter().flatten().map(|plan| plan.techs.len()).sum();
    assert!(packs > 0 && techs > 0, "{packs} packs, {techs} techs");
}

#[test]
fn r8_22_every_plan_of_a_duel_with_each_wall_layout_is_valid() {
    // The duel's wall layouts are 1 to 5 (section 12.5).
    for walls in 1..=5 {
        play(walls, LayoutId::Duel, WallLayoutId(walls), 10);
    }
}

#[test]
fn r8_22_every_plan_of_eight_ais_in_test_8_is_valid_and_repeatable() {
    let first = play(4, LayoutId::Test8, WallLayoutId::NONE, 10);
    assert_eq!(first, play(4, LayoutId::Test8, WallLayoutId::NONE, 10));
}

#[test]
fn r8_31_the_seed_covers_the_match_id_the_round_and_the_slot() {
    // Round 1, 5,000 gold each: all 14 packs are affordable, so the first
    // pack is kind d0 % 14 of each generator: 4 (Bruiser) for match 1 slot
    // 0, 1 (Sentinel) for match 1 slot 1, 10 (Berserker) for match 3 slot 1.
    let first_kind = |id: u8, slot: u8| {
        let d = common::draws(id, 1, Slot(slot), 1);
        d[0] % 14
    };
    assert_eq!(
        (first_kind(1, 0), first_kind(1, 1), first_kind(3, 1)),
        (4, 1, 10)
    );
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for player in &mut state.players {
        player.gold = 5_000;
    }
    let first_pack = |id: u8, slot: u8| {
        let plan = plan_round(
            &state,
            &match_id(id),
            Slot(slot),
            AiBuilder::Random,
            &LastRound::default(),
        );
        plan.packs.first().map(|planned| planned.kind)
    };
    assert_eq!(first_pack(1, 0), Some(UnitKind::Bruiser as u8));
    assert_eq!(first_pack(1, 1), Some(UnitKind::Sentinel as u8));
    assert_eq!(first_pack(3, 1), Some(UnitKind::Berserker as u8));
}

#[test]
fn a_slot_without_a_player_gets_the_empty_plan() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for builder in [AiBuilder::Random, AiBuilder::CounterPicking] {
        let plan = plan_round(
            &state,
            &match_id(1),
            Slot(5),
            builder,
            &LastRound::default(),
        );
        assert_eq!(plan, RoundPlan::default());
    }
}

#[test]
fn r8_22_the_first_unit_id_of_the_first_pack_is_the_next_free_counter() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    let plan = plan_round(
        &state,
        &match_id(1),
        Slot(0),
        AiBuilder::Random,
        &LastRound::default(),
    );
    assert_eq!(
        plan.packs.first().map(|p| p.first_unit_id),
        Some(UnitId::from_parts(Slot(0), 1))
    );
}
