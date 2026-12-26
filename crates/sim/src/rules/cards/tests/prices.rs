//! Tests of what a pack, a level and a tech cost (SPECS.md rule R20.16;
//! AC122 and AC123).

use super::*;
use crate::data::pack;
use crate::rules::match_state::test_support::planned_tech;
use crate::rules::{PlayerState, drop_paid, level_price, next_tech_price, pack_price, techs_price};

/// Player 0 of round 5 with `cards` held since round 3 and the techs
/// `techs`.
fn holding(cards: &[HeldCard], techs: &[OwnedTech]) -> PlayerState {
    let mut player = duel_with_packs(5, 1_000).players.remove(0);
    player.cards = cards.to_vec();
    player.techs = techs.to_vec();
    player
}

fn since_3(card: Card) -> HeldCard {
    held(card, None, 3)
}

fn since_3_for(card: Card, kind: UnitKind) -> HeldCard {
    held(card, Some(kind), 3)
}

fn striker(tech: Tech) -> OwnedTech {
    OwnedTech {
        kind: UnitKind::Striker,
        tech,
    }
}

#[test]
fn r20_16_without_a_card_a_price_is_that_of_section_12() {
    let player = holding(&[], &[]);
    for kind in UnitKind::ALL {
        assert_eq!(pack_price(&player, kind), pack(kind).cost);
        assert_eq!(level_price(&player, kind), pack(kind).cost);
        assert_eq!(next_tech_price(&player, &[], kind), 200);
    }
}

#[test]
fn ac123_a_packs_price_with_surplus_stock_mass_produced_and_elite() {
    use UnitKind::{Artillery, Chaff, Striker};
    let price = |cards: &[HeldCard], kind| pack_price(&holding(cards, &[]), kind);
    let surplus = since_3(Card::SurplusStock);
    assert_eq!(price(&[surplus], Chaff), 75);
    assert_eq!(price(&[surplus], Striker), 200, "tier 1 only");
    let mass = |kind| since_3_for(Card::MassProduced, kind);
    assert_eq!(price(&[mass(Striker)], Striker), 100);
    assert_eq!(price(&[mass(Artillery)], Artillery), 200);
    assert_eq!(price(&[mass(Striker)], Artillery), 300, "its kind only");
    let elite = |kind| since_3_for(Card::Elite, kind);
    // "then x 7/4 with Elite for its kind": 200 x 7/4 = 350, and for the
    // other tiers 100 x 7/4 = 175 and 300 x 7/4 = 525.
    assert_eq!(price(&[elite(Striker)], Striker), 350);
    assert_eq!(price(&[elite(Striker)], Chaff), 100);
    assert_eq!(price(&[elite(Chaff)], Chaff), 175);
    assert_eq!(price(&[elite(Artillery)], Artillery), 525);
    // "175 when it is Mass-Produced as well", whichever was taken first:
    // (200 - 100) x 7/4.
    assert_eq!(price(&[elite(Striker), mass(Striker)], Striker), 175);
    assert_eq!(price(&[mass(Striker), elite(Striker)], Striker), 175);
    // "a tier 1 Elite pack with Surplus Stock costs 131": 75 x 7/4 =
    // 131.25.
    assert_eq!(price(&[elite(Chaff), surplus], Chaff), 131);
}

#[test]
fn ac123_a_level_costs_half_with_field_academy() {
    let player = holding(&[since_3(Card::FieldAcademy)], &[]);
    assert_eq!(level_price(&player, UnitKind::Chaff), 50);
    assert_eq!(level_price(&player, UnitKind::Striker), 100);
    assert_eq!(level_price(&player, UnitKind::Artillery), 150);
    // Elite and Mass-Produced change what a pack costs, not a level.
    let player = holding(
        &[
            since_3_for(Card::Elite, UnitKind::Striker),
            since_3_for(Card::MassProduced, UnitKind::Striker),
        ],
        &[],
    );
    assert_eq!(level_price(&player, UnitKind::Striker), 200);
}

#[test]
fn ac123_a_techs_price_with_each_card_that_changes_it() {
    let two = [striker(Tech::RangeBoost), striker(Tech::ArmourBoost)];
    let price = |cards: &[HeldCard], techs: &[OwnedTech]| {
        next_tech_price(&holding(cards, techs), &[], UnitKind::Striker)
    };
    // 200 + 200 x 2; with Standardized Manufacturing 200 + 100 x 2.
    assert_eq!(price(&[], &two), 600);
    let standardized = since_3(Card::StandardizedManufacturing);
    assert_eq!(price(&[standardized], &two), 400);
    assert_eq!(price(&[standardized], &[]), 200);
    // Research Grant: 75 less.
    let grant = since_3(Card::ResearchGrant);
    assert_eq!(price(&[grant], &two), 525);
    assert_eq!(price(&[grant], &[]), 125);
    // Field Research: 100 less with an unused one, and one tech takes one
    // card.
    let research = since_3(Card::FieldResearch);
    let used = HeldCard {
        used: true,
        ..research
    };
    assert_eq!(price(&[research], &two), 500);
    assert_eq!(price(&[research, research], &two), 500);
    assert_eq!(price(&[research, used], &two), 500);
    // "never below 100": 200 - 75 - 100 = 25.
    assert_eq!(price(&[grant, research], &[]), 100);
    assert_eq!(price(&[research, research], &[]), 100);
    // All of them: 200 + 100 x 2 - 75 - 100 = 225.
    assert_eq!(price(&[standardized, grant, research], &two), 225);
    // Another kind's techs do not count.
    let player = holding(&[], &two);
    assert_eq!(next_tech_price(&player, &[], UnitKind::Ranger), 200);
}

#[test]
fn r20_16_each_tech_of_a_plan_takes_one_unused_field_research() {
    let research = since_3(Card::FieldResearch);
    let player = holding(&[research, research], &[striker(Tech::RangeBoost)]);
    // The Strikers' second tech, 400, takes one: 300. The third, 600,
    // takes the other: 500. The Rangers' first finds none: 200.
    let bought = [
        striker(Tech::ArmourBoost),
        striker(Tech::HighCaliber),
        OwnedTech {
            kind: UnitKind::Ranger,
            tech: Tech::RangeBoost,
        },
    ];
    assert_eq!(techs_price(&player, &bought[..1]), Some(300));
    assert_eq!(techs_price(&player, &bought[..2]), Some(800));
    assert_eq!(techs_price(&player, &bought), Some(1_000));
    // In the other order the Rangers' tech takes the first, down to 100,
    // and the Strikers' the second.
    let ranger_first = [bought[2], bought[0]];
    assert_eq!(techs_price(&player, &ranger_first), Some(100 + 300));
}

#[test]
fn r20_16_a_field_research_no_tech_took_waits_for_a_later_round() {
    // Two unused cards and a plan of one tech: 200 - 100, and only the
    // card taken first is used up.
    let mut state = duel_with_packs(3, 1_000);
    state.players[0].cards = vec![
        HeldCard {
            round: 2,
            ..since_3(Card::FieldResearch)
        },
        since_3(Card::FieldResearch),
    ];
    let one_tech = RoundPlan {
        techs: vec![planned_tech(UnitKind::Striker, Tech::RangeBoost)],
        ..RoundPlan::default()
    };
    assert_eq!(apply_plan(&mut state, Slot(0), &one_tech), Ok(900));
    let used = |state: &MatchState| -> Vec<bool> {
        state.players[0]
            .cards
            .iter()
            .map(|held| held.used)
            .collect()
    };
    assert_eq!(used(&state), [true, false]);
    // The next round's tech, 400, takes the second; the one after pays
    // the whole 600.
    state.round = 4;
    let two_techs = RoundPlan {
        techs: vec![
            planned_tech(UnitKind::Striker, Tech::ArmourBoost),
            planned_tech(UnitKind::Striker, Tech::HighCaliber),
        ],
        ..RoundPlan::default()
    };
    assert_eq!(
        apply_plan(&mut state, Slot(0), &two_techs),
        Ok(900 - 300 - 600)
    );
    assert_eq!(used(&state), [true, true]);
}

#[test]
fn r20_16_a_tech_bought_uses_field_research_up() {
    let mut state = with_offer(duel_with_packs(2, 1_000), &[offered(Card::FieldResearch)]);
    // Taken and used by the same plan: Range costs 100, Armour 400.
    let mut plan = taking(1);
    plan.techs = vec![
        planned_tech(UnitKind::Striker, Tech::RangeBoost),
        planned_tech(UnitKind::Striker, Tech::ArmourBoost),
    ];
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(500));
    assert!(state.players[0].cards[0].used);
    // Taken by a plan without a tech, it waits for the next one.
    let mut state = with_offer(duel_with_packs(2, 1_000), &[offered(Card::FieldResearch)]);
    assert_eq!(apply_plan(&mut state, Slot(0), &taking(1)), Ok(1_000));
    assert!(!state.players[0].cards[0].used);
    state.round = 3;
    state.offer = None;
    let later = RoundPlan {
        techs: plan.techs[..1].to_vec(),
        ..RoundPlan::default()
    };
    assert_eq!(apply_plan(&mut state, Slot(0), &later), Ok(900));
    assert!(state.players[0].cards[0].used);
}

#[test]
fn ac122_a_pack_and_its_levels_have_what_was_paid_for_them_as_paid() {
    // Surplus Stock, Field Academy and Elite Strikers held; the Strikers of
    // round 1, bought for 200 before the cards, can level once.
    let mut state = duel_with_packs(5, 1_000);
    state.players[0].cards = vec![
        since_3(Card::SurplusStock),
        since_3(Card::FieldAcademy),
        since_3_for(Card::Elite, UnitKind::Striker),
    ];
    state.players[0].packs[0].xp = 1_440;
    let mut buying = plan(
        &[
            planned_pack(UnitKind::Sniper, 0, 22, point(600, 1_000)),
            planned_pack(UnitKind::Striker, 0, 23, point(600, 1_100)),
        ],
        &[],
    );
    buying.levels = vec![UnitId(1)];
    // 75 + 350 + a level at 100.
    assert_eq!(apply_plan(&mut state, Slot(0), &buying), Ok(475));
    let packs = &state.players[0].packs;
    let of = |index: usize| (packs[index].level, packs[index].paid);
    assert_eq!(of(0), (2, 300), "200 in round 1 and 100 for the level");
    assert_eq!(of(1), (1, 100), "bought before Surplus Stock was held");
    assert_eq!(of(2), (1, 75));
    // R20.18: an Elite pack is bought at level 2.
    assert_eq!(of(3), (2, 350));
}

#[test]
fn r20_9_a_drop_has_its_kinds_cost_times_its_level_as_paid() {
    assert_eq!(drop_paid(UnitKind::Scout, 2), 200);
    assert_eq!(drop_paid(UnitKind::Echo, 1), 200);
    assert_eq!(drop_paid(UnitKind::Echo, 3), 600);
    assert_eq!(drop_paid(UnitKind::Artillery, 1), 300);
    assert_eq!(drop_paid(UnitKind::Artillery, u32::MAX), u32::MAX);
}
