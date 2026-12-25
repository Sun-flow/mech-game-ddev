//! Tests of the experience, the levels and the techs that cards give
//! (SPECS.md rule R20.18; AC123).

use super::*;
use crate::data::{UnitStats, unit_stats};
use crate::rules::match_state::test_support::{battle, planned_tech, unit};
use crate::rules::{TechFault, record_experience, tech_applies_for};
use crate::state::{Unit, create_battle};

fn choosing_pack(first: u32) -> RoundPlan {
    RoundPlan {
        card_pack: UnitId(first),
        ..taking(1)
    }
}

fn choosing(kind: UnitKind, tech: Tech) -> RoundPlan {
    RoundPlan {
        card_kind: kind as u8,
        card_tech: tech as u8,
        ..taking(1)
    }
}

/// [`duel_with_packs`] in round 7 with 1,000 gold, offering `card` alone.
fn offering(card: Card) -> MatchState {
    with_offer(duel_with_packs(7, 1_000), &[offered(card)])
}

fn accepted(state: &MatchState, plan: &RoundPlan) -> bool {
    match validate_plan(state, Slot(0), plan) {
        Ok(_) => true,
        Err(error) => {
            assert_eq!(error.fault, PlanFault::Card);
            false
        }
    }
}

fn owned(kind: UnitKind, techs: &[Tech]) -> Vec<OwnedTech> {
    techs.iter().map(|&tech| OwnedTech { kind, tech }).collect()
}

#[test]
fn ac123_drill_gives_half_of_the_packs_next_threshold() {
    let mut state = offering(Card::Drill);
    state.players[0].packs[0].xp = 100;
    let before = state.clone();
    // Strikers, tier 2, at level 1: 1,440 / 2 = 720.
    assert_eq!(
        apply_plan(&mut state, Slot(0), &choosing_pack(1)),
        Ok(1_000)
    );
    assert_eq!(state.players[0].packs[0].xp, 820);
    assert_eq!(state.players[0].packs[0].level, 1);
    assert_eq!(state.players[0].packs[1], before.players[0].packs[1]);
    // At level 3: 1,440 x 9 / 2 = 6,480.
    let mut state = before;
    state.players[0].packs[0].level = 3;
    assert!(apply_plan(&mut state, Slot(0), &choosing_pack(1)).is_ok());
    assert_eq!(state.players[0].packs[0].xp, 6_580);
}

#[test]
fn r20_10_a_level_can_be_bought_with_the_experience_the_same_plans_card_gave() {
    let mut state = offering(Card::Drill);
    state.players[0].packs[0].xp = 720;
    let mut plan = choosing_pack(1);
    plan.levels = vec![UnitId(1)];
    // 720 + 720 is the threshold; the level costs 200.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(800));
    let strikers = state.players[0].packs[0];
    assert_eq!(
        (strikers.level, strikers.xp, strikers.paid),
        (2, 0, 400),
        "the experience was free, the level was not"
    );
}

#[test]
fn ac123_battlefield_promotion_gives_a_tier_1_or_2_pack_a_level() {
    let mut state = offering(Card::BattlefieldPromotion);
    state.players[0].packs[0].xp = 100;
    state.players[0]
        .packs
        .push(placed_pack(UnitKind::Artillery, 0, 22, point(300, 300), 2));
    state.players[0].next_unit_counter = 24;
    assert!(accepted(&state, &choosing_pack(1)));
    assert!(accepted(&state, &choosing_pack(4)));
    assert!(!accepted(&state, &choosing_pack(22)), "tier 3");
    // 100 gold for the card; the experience stays and `paid` too (R20.9).
    assert_eq!(apply_plan(&mut state, Slot(0), &choosing_pack(1)), Ok(900));
    let strikers = state.players[0].packs[0];
    assert_eq!((strikers.level, strikers.xp, strikers.paid), (2, 100, 200));
}

#[test]
fn r20_10_a_level_a_card_gave_raises_the_threshold_of_the_same_plans_levels() {
    // Strikers at level 1 with the 1,440 experience of its threshold: with a
    // level from the card the next threshold is 1,440 x 4 = 5,760.
    let mut state = offering(Card::BattlefieldPromotion);
    state.players[0].packs[0].xp = 1_440;
    let mut plan = choosing_pack(1);
    plan.levels = vec![UnitId(1)];
    let fault = validate_plan(&state, Slot(0), &plan).map_err(|error| error.fault);
    assert!(matches!(fault, Err(PlanFault::Level(_))), "{fault:?}");
    state.players[0].packs[0].xp = 5_760;
    // 1,000 - 100 for the card - 200 for the level.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(700));
    let strikers = state.players[0].packs[0];
    assert_eq!((strikers.level, strikers.xp, strikers.paid), (3, 0, 400));
}

#[test]
fn p66_1_no_level_is_too_high_for_a_card() {
    let mut state = offering(Card::BattlefieldPromotion);
    state.players[0].packs[0].level = 40;
    assert!(apply_plan(&mut state, Slot(0), &choosing_pack(1)).is_ok());
    assert_eq!(state.players[0].packs[0].level, 41);
}

#[test]
fn ac123_war_college_gives_every_pack_of_earlier_rounds_360_experience() {
    let mut state = offering(Card::WarCollege);
    state.players[0].packs[1].xp = 5;
    let mut plan = taking(1);
    plan.packs = vec![planned_pack(UnitKind::Sniper, 0, 22, point(600, 1_000))];
    // 1,000 - 50 for the card - 100 for the Sniper.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(850));
    let xp: Vec<u32> = state.players[0].packs.iter().map(|pack| pack.xp).collect();
    assert_eq!(xp, [360, 365, 0], "not the pack bought with it");
    // Strikers that lack 360 of the 1,440 for a level can buy it in the
    // same plan: 1,000 - 50 for the card - 200.
    let mut state = offering(Card::WarCollege);
    state.players[0].packs[0].xp = 1_080;
    let mut plan = taking(1);
    plan.levels = vec![UnitId(1)];
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(750));
    assert_eq!(state.players[0].packs[0].level, 2);
    // With no pack it does nothing, and can be taken (Q448).
    let mut state = with_offer(duel(5, 200), &[offered(Card::WarCollege)]);
    assert!(can_take(
        &state,
        &state.players[0],
        &offered(Card::WarCollege)
    ));
    assert_eq!(apply_plan(&mut state, Slot(0), &taking(1)), Ok(150));
}

#[test]
fn ac123_veteran_gives_every_pack_of_its_kind_a_level_for_three_quarters_each() {
    let veteran = offered_with(Card::Veteran, UnitKind::Striker);
    let mut state = with_offer(duel_with_packs(7, 1_000), &[veteran]);
    state.players[0]
        .packs
        .push(placed_pack(UnitKind::Striker, 0, 22, point(300, 300), 2));
    state.players[0].packs[2].level = 2;
    state.players[0].next_unit_counter = 25;
    let mut plan = taking(1);
    plan.packs = vec![planned_pack(UnitKind::Striker, 0, 25, point(600, 1_000))];
    // 2 x 150 for the card and 200 for the new Strikers, which it does not
    // count and does not level.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(500));
    let packs: Vec<(UnitKind, u32, u32)> = state.players[0]
        .packs
        .iter()
        .map(|pack| (pack.kind, pack.level, pack.paid))
        .collect();
    assert_eq!(
        packs,
        [
            (UnitKind::Striker, 2, 200),
            (UnitKind::Chaff, 1, 100),
            (UnitKind::Striker, 3, 200),
            (UnitKind::Striker, 1, 200),
        ]
    );
}

#[test]
fn ac123_elite_packs_are_bought_at_level_2_from_the_plan_that_takes_it() {
    let elite = offered_with(Card::Elite, UnitKind::Striker);
    let mut state = with_offer(duel_with_packs(7, 1_000), &[elite]);
    let mut plan = taking(1);
    plan.packs = vec![
        planned_pack(UnitKind::Striker, 0, 22, point(600, 1_000)),
        planned_pack(UnitKind::Sniper, 0, 25, point(600, 1_100)),
    ];
    // 400 for the card, 200 x 7/4 = 350 for the Strikers, 100 for the
    // Sniper.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(150));
    let levels: Vec<u32> = state.players[0].packs.iter().map(|p| p.level).collect();
    assert_eq!(levels, [1, 1, 2, 1], "a pack placed before keeps its level");
}

/// A unit of the pack of player `owner` whose first unit is `pack`, that
/// earned `xp`.
fn earner(owner: u8, counter: u32, pack: u32, xp: u32) -> Unit {
    Unit {
        pack_id: crate::num::PackId(UnitId::from_parts(Slot(owner), pack).0),
        xp_earned: xp,
        ..unit(owner, owner, counter, UnitKind::Striker, true)
    }
}

#[test]
fn ac123_drilled_crews_multiply_what_a_pack_receives_in_all_by_5_4() {
    let mut state = duel_with_packs(4, 0);
    state.players[1].packs = vec![placed_pack(UnitKind::Striker, 1, 1, point(1_000, 480), 1)];
    let fought = battle(
        900,
        &[0, 1],
        vec![
            earner(0, 1, 1, 33),
            earner(0, 2, 1, 33),
            earner(0, 3, 1, 33),
            earner(0, 4, 4, 7),
            earner(1, 1, 1, 99),
        ],
    );
    state.players[0].cards = vec![held(Card::DrilledCrews, None, 4)];
    record_experience(&mut state, &fought);
    let xp = |slot: usize| -> Vec<u32> {
        let packs = &state.players[slot].packs;
        packs.iter().map(|pack| pack.xp).collect()
    };
    // 99 x 5/4 = 123.75; unit by unit it would be 3 x 41 = 123 as well, and
    // 7 x 5/4 = 8.75.
    assert_eq!(xp(0), [123, 8]);
    assert_eq!(xp(1), [99], "player 1 does not hold it");
    // The sum is multiplied, not each unit's part: 3 + 3 + 3 = 9 gives 11,
    // where 3 x 5/4 rounded down three times gives 9.
    let small = battle(
        900,
        &[0, 1],
        vec![earner(0, 1, 1, 3), earner(0, 2, 1, 3), earner(0, 3, 1, 3)],
    );
    record_experience(&mut state, &small);
    assert_eq!(state.players[0].packs[0].xp, 123 + 11);
}

#[test]
fn ac123_prototype_adds_a_tech_that_would_cost_400_or_less() {
    use UnitKind::{Sniper, Striker};
    let mut state = offering(Card::Prototype);
    // A tech section 12.3 lists for the kind, and not one owned.
    assert!(accepted(&state, &choosing(Striker, Tech::RangeBoost)));
    assert!(!accepted(&state, &choosing(Sniper, Tech::RangeBoost)));
    state.players[0].techs = owned(Striker, &[Tech::RangeBoost]);
    assert!(!accepted(&state, &choosing(Striker, Tech::RangeBoost)));
    // The Strikers' second tech costs 400, their third 600.
    assert!(accepted(&state, &choosing(Striker, Tech::HighCaliber)));
    let mut two = state.clone();
    two.players[0].techs = owned(Striker, &[Tech::RangeBoost, Tech::RangeBoost]);
    assert!(!accepted(&two, &choosing(Striker, Tech::HighCaliber)));
    // An unused Field Research does not bring 600 down to 500, nor is a
    // price of 500 or 425 low enough; with Standardized Manufacturing the
    // third costs 400.
    two.players[0].cards = vec![
        held(Card::FieldResearch, None, 3),
        held(Card::FieldResearch, None, 4),
    ];
    assert!(!accepted(&two, &choosing(Striker, Tech::HighCaliber)));
    two.players[0].cards = vec![held(Card::StandardizedManufacturing, None, 5)];
    assert!(accepted(&two, &choosing(Striker, Tech::HighCaliber)));
    // P66.2: not for a banned kind.
    two.banned = vec![Striker];
    assert!(!accepted(&two, &choosing(Striker, Tech::HighCaliber)));

    // It is free but for the card's 100, counts as owned for the next, and
    // leaves Field Research unused: that is taken by Armour, the third,
    // for 600 - 100.
    state.players[0].cards = vec![held(Card::FieldResearch, None, 3)];
    let mut plan = choosing(Striker, Tech::HighCaliber);
    assert!(accepted(&state, &plan));
    let mut only = state.clone();
    assert_eq!(apply_plan(&mut only, Slot(0), &plan), Ok(900));
    assert!(!only.players[0].cards[0].used);
    plan.techs = vec![planned_tech(Striker, Tech::ArmourBoost)];
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(400));
    assert_eq!(
        state.players[0].techs,
        owned(
            Striker,
            &[Tech::RangeBoost, Tech::HighCaliber, Tech::ArmourBoost]
        )
    );
}

#[test]
fn ac123_mastery_raises_an_owned_tech_to_level_3() {
    use UnitKind::Striker;
    let mut state = offering(Card::Mastery);
    // Range at level 1, bought before High-Caliber.
    state.players[0].techs = owned(Striker, &[Tech::RangeBoost, Tech::HighCaliber]);
    assert!(accepted(&state, &choosing(Striker, Tech::RangeBoost)));
    assert!(!accepted(&state, &choosing(Striker, Tech::ArmourBoost)));
    assert!(!accepted(
        &state,
        &choosing(UnitKind::Ranger, Tech::RangeBoost)
    ));
    let mut plan = choosing(Striker, Tech::RangeBoost);
    plan.techs = vec![planned_tech(Striker, Tech::ArmourBoost)];
    // Four techs and levels owned: the fifth would cost 1,000, which with
    // the card's 300 is too much.
    assert_eq!(
        validate_plan(&state, Slot(0), &plan),
        rejected(PlanFault::Gold)
    );
    plan.techs.clear();
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(700));
    assert_eq!(
        state.players[0].techs,
        owned(
            Striker,
            &[
                Tech::RangeBoost,
                Tech::HighCaliber,
                Tech::RangeBoost,
                Tech::RangeBoost
            ]
        ),
        "the levels it adds stand at the end of the purchase order"
    );
    // At level 3 there is nothing left to raise.
    let mut at_three = offering(Card::Mastery);
    at_three.players[0].techs = owned(Striker, &[Tech::RangeBoost; 3]);
    assert!(!accepted(&at_three, &choosing(Striker, Tech::RangeBoost)));
    // From level 2 it adds one.
    at_three.players[0].techs = owned(Striker, &[Tech::RangeBoost; 2]);
    let plan = choosing(Striker, Tech::RangeBoost);
    assert!(apply_plan(&mut at_three, Slot(0), &plan).is_ok());
    assert_eq!(at_three.players[0].techs.len(), 3);
}

#[test]
fn r20_18_mastery_needs_a_tech_with_levels() {
    use UnitKind::Striker;
    let single = *crate::data::techs_for(Striker)
        .iter()
        .find(|tech| tech.levels() == 1)
        .expect("a tech of one level");
    let mut state = offering(Card::Mastery);
    state.players[0].techs = owned(Striker, &[single]);
    assert!(!accepted(&state, &choosing(Striker, single)));
    assert!(!can_take(
        &state,
        &state.players[0],
        &offered(Card::Mastery)
    ));
    state.players[0].techs = owned(Striker, &[single, Tech::RangeBoost]);
    assert!(can_take(&state, &state.players[0], &offered(Card::Mastery)));
}

#[test]
fn ac123_cross_training_opens_one_of_five_techs_to_a_kind_that_cannot_have_it() {
    let state = offering(Card::CrossTraining);
    let five = [
        Tech::RangeBoost,
        Tech::ArmourBoost,
        Tech::HardenedFrame,
        Tech::Overdrive,
        Tech::HighCaliber,
    ];
    let melee = |stats: &UnitStats| stats.projectile.is_none();
    let mut opened = 0;
    for kind in UnitKind::ALL {
        for tech in Tech::ALL {
            let expected = five.contains(&tech)
                && !crate::data::techs_for(kind).contains(&tech)
                && !(tech == Tech::RangeBoost && melee(unit_stats(kind)))
                // P66.4: the Seeder's attack has no damage to raise.
                && !(tech == Tech::HighCaliber && kind == UnitKind::Seeder);
            assert_eq!(
                accepted(&state, &choosing(kind, tech)),
                expected,
                "{kind:?} {tech:?}"
            );
            opened += usize::from(expected);
        }
    }
    assert!(opened > 0);
    let mut banned = state.clone();
    let sniper_range = choosing(UnitKind::Sniper, Tech::RangeBoost);
    assert!(accepted(&banned, &sniper_range));
    banned.banned = vec![UnitKind::Sniper];
    assert!(!accepted(&banned, &sniper_range), "P66.2");
}

#[test]
fn r20_18_a_cross_trained_kind_buys_the_tech_at_the_usual_price_and_fights_with_it() {
    use UnitKind::Sniper;
    let mut state = offering(Card::CrossTraining);
    state.players[0]
        .packs
        .push(placed_pack(Sniper, 0, 22, point(300, 300), 2));
    state.players[0].next_unit_counter = 23;
    let range = planned_tech(Sniper, Tech::RangeBoost);
    let mut plan = choosing(Sniper, Tech::RangeBoost);
    plan.techs = vec![range, range];
    // 200 for the card, 200 and 400 for two levels of Range.
    let without = RoundPlan {
        techs: vec![range],
        ..RoundPlan::default()
    };
    assert_eq!(
        validate_plan(&state, Slot(0), &without),
        Err(PlanError {
            fault: PlanFault::Tech(TechFault::NotForKind),
            index: Some(0)
        })
    );
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(200));
    let player = &state.players[0];
    assert!(tech_applies_for(player, Sniper, Tech::RangeBoost));
    assert!(!tech_applies_for(
        &state.players[1],
        Sniper,
        Tech::RangeBoost
    ));
    // Three levels at most, as for any kind.
    let third = RoundPlan {
        techs: vec![range, range],
        ..RoundPlan::default()
    };
    state.offer = None;
    state.players[0].gold = 9_000;
    assert_eq!(
        validate_plan(&state, Slot(0), &third),
        Err(PlanError {
            fault: PlanFault::Tech(TechFault::AlreadyOwned),
            index: Some(1)
        })
    );
    // R8.1: +40 range for the first level and +20 for the second.
    let fought = create_battle(&state, 1);
    let range_of = |slot: usize| fought.players[slot].stats[Sniper as usize].attack_range;
    assert_eq!(range_of(0), range_of(1) + Fx::from_int(60));
}

#[test]
fn r20_18_a_card_is_in_no_pool_while_a_player_could_not_take_it() {
    // One need of each card at a time, taken from player 1.
    let whole = ready_duel(9, 0);
    let has = |state: &MatchState, card| pool(state).contains(&card);
    for card in [
        Card::Drill,
        Card::BattlefieldPromotion,
        Card::Prototype,
        Card::CrossTraining,
        Card::Mastery,
    ] {
        assert!(has(&whole, card), "{card:?}");
    }
    let mut no_packs = whole.clone();
    no_packs.players[1].packs.clear();
    assert!(!has(&no_packs, Card::Drill));
    assert!(!has(&no_packs, Card::BattlefieldPromotion));
    assert!(has(&no_packs, Card::WarCollege));
    // Out, the player no longer counts.
    no_packs.players[1].out = true;
    assert!(has(&no_packs, Card::Drill));
    let mut only_tier_3 = whole.clone();
    only_tier_3.players[1].packs = vec![placed_pack(UnitKind::Shield, 1, 1, point(1_000, 480), 1)];
    assert!(has(&only_tier_3, Card::Drill));
    assert!(!has(&only_tier_3, Card::BattlefieldPromotion));
    let mut no_techs = whole.clone();
    no_techs.players[1].techs.clear();
    assert!(!has(&no_techs, Card::Mastery));
    assert!(has(&no_techs, Card::Prototype));
    // Every kind banned leaves nothing for Prototype and Cross-Training.
    let mut banned = whole.clone();
    banned.banned = UnitKind::ALL.to_vec();
    assert!(!has(&banned, Card::Prototype));
    assert!(!has(&banned, Card::CrossTraining));
    assert!(has(&banned, Card::Mastery));
}
