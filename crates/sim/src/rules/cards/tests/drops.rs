//! Tests of the unit drops and Bulk Order (SPECS.md rules R20.14 and
//! R20.17, the drops of R8.22 steps 2 and 3; AC122 and AC123).

use super::*;
use crate::data::pack;
use crate::rules::cards::drops::check_drops;
use crate::rules::{GivenDrop, PlacedPack, PlayerState};

/// A round 7 duel of [`duel_with_packs`] whose offer is the card `row`, and
/// whose Wild Drop brings player 0 Bruisers.
fn offering(row: Card) -> MatchState {
    let mut state = with_offer(duel_with_packs(7, 1_000), &[offered(row)]);
    if let Some(offer) = &mut state.offer {
        offer.wild_kinds = vec![(Slot(0), UnitKind::Bruiser)];
    }
    state
}

/// A plan that takes the only card of the offer for `kind`.
fn taking_for(kind: UnitKind) -> RoundPlan {
    RoundPlan {
        card_kind: kind as u8,
        ..taking(1)
    }
}

/// A plan that takes the only card of the offer for `kind` with `tech`.
fn taking_with(kind: UnitKind, tech: Tech) -> RoundPlan {
    RoundPlan {
        card_tech: tech as u8,
        ..taking_for(kind)
    }
}

/// `count` packs of `kind` for player 0 in a column, their unit IDs from
/// `counter` on.
fn column(kind: UnitKind, count: i32, mut counter: u32) -> Vec<crate::rules::PlannedPack> {
    (0..count)
        .map(|n| {
            let planned = planned_pack(kind, 0, counter, point(600, 1_000 + 60 * n));
            counter += pack(kind).size;
            planned
        })
        .collect()
}

fn at_drop(index: u32) -> Result<u32, PlanError> {
    Err(PlanError {
        fault: PlanFault::Drop,
        index: Some(index),
    })
}

/// The packs `player` got with a drop: those after the two of round 1.
fn dropped(state: &MatchState) -> Vec<&PlacedPack> {
    state.players[0].packs.iter().skip(2).collect()
}

#[test]
fn ac123_each_drop_card_brings_its_packs_at_its_level() {
    use UnitKind::{Artillery, Bruiser, Chaff, Echo, Scout, Skirmisher, Sniper};
    // Card, what the plan chooses, its cost, its packs' kind, level and
    // number, and what one sells for: the kind's cost x the level.
    let heavy = taking_with(Artillery, Tech::SplashBoost);
    let rows = [
        (Card::SwarmDrop, taking(1), 0, Chaff, 1, 1, 100),
        (Card::SkirmishDrop, taking(1), 0, Skirmisher, 1, 1, 100),
        (Card::WildDrop, taking(1), 50, Bruiser, 1, 1, 200),
        (Card::ReconDrop, taking(1), 50, Scout, 2, 1, 200),
        (Card::MarksmanDrop, taking(1), 50, Sniper, 2, 1, 200),
        (Card::LineDrop, taking_for(Echo), 100, Echo, 1, 1, 200),
        (Card::TwinDrop, taking_for(Echo), 200, Echo, 1, 2, 200),
        (Card::VeteranDrop, taking_for(Echo), 200, Echo, 2, 1, 400),
        (Card::HeavyDrop, heavy, 200, Artillery, 1, 1, 300),
        (Card::EliteDrop, taking_for(Echo), 300, Echo, 3, 1, 600),
    ];
    for (card, choice, cost, kind, level, count, paid) in rows {
        let mut state = offering(card);
        let plan = with_drops(&state, 0, choice);
        assert_eq!(plan.drops.len(), count, "{card:?}");
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan),
            Ok(1_000 - cost),
            "{card:?}"
        );
        let placed = dropped(&state);
        assert_eq!(placed.len(), count, "{card:?}");
        for (placed, planned) in placed.iter().zip(&plan.drops) {
            assert_eq!(placed.kind, kind, "{card:?}");
            assert_eq!((placed.level, placed.xp), (level, 0), "{card:?}");
            assert_eq!(placed.paid, paid, "{card:?}");
            assert_eq!(placed.round, 7, "{card:?}");
            assert_eq!(placed.centre, planned.pack.centre, "{card:?}");
        }
        // The drop is given in the round its card is taken and in no other.
        state.round = 8;
        assert_eq!(drops_given(&state, &state.players[0], &[]), []);
    }
}

#[test]
fn r20_14_a_drop_does_not_count_towards_the_packs_per_round() {
    let state = offering(Card::SwarmDrop);
    let three = RoundPlan {
        packs: column(UnitKind::Sniper, 3, 22),
        ..taking(1)
    };
    let plan = with_drops(&state, 0, three);
    assert_eq!((plan.packs.len(), plan.drops.len()), (3, 1));
    assert_eq!(validate_plan(&state, Slot(0), &plan), Ok(700));
    // R20.8: the next free unit counter is past the drop, whose IDs follow
    // the three Snipers' (22, 23, 24): 18 Chaff, 25 to 42.
    let mut state = state;
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(700));
    assert_eq!(state.players[0].next_unit_counter, 43);
    assert_eq!(state.players[0].packs.len(), 2 + 3 + 1);
    assert_eq!(state.players[0].packs[5].kind, UnitKind::Chaff);
}

#[test]
fn r8_22_an_entry_of_drops_the_cards_do_not_give_fails_as_drop_with_its_index() {
    let state = offering(Card::ReconDrop);
    let good = with_drops(&state, 0, taking(1));
    assert_eq!(validate_plan(&state, Slot(0), &good), Ok(950));
    // Another kind.
    let mut kind = good.clone();
    kind.drops[0].pack.kind = UnitKind::Sniper as u8;
    assert_eq!(validate_plan(&state, Slot(0), &kind), at_drop(0));
    // A kind that does not exist.
    kind.drops[0].pack.kind = 200;
    assert_eq!(validate_plan(&state, Slot(0), &kind), at_drop(0));
    // Another level: the card brings Scouts at level 2.
    for level in [0, 1, 3, 255] {
        let mut wrong = good.clone();
        wrong.drops[0].level = level;
        assert_eq!(validate_plan(&state, Slot(0), &wrong), at_drop(0));
    }
    // The same drop named twice: only one was given.
    let mut twice = good.clone();
    twice.drops.push(good.drops[0]);
    assert_eq!(validate_plan(&state, Slot(0), &twice), at_drop(1));
    // A drop without its card, in a round with an offer and in one without.
    let mut skipped = good.clone();
    skipped.card = RoundPlan::NO_CARD;
    assert_eq!(validate_plan(&state, Slot(0), &skipped), at_drop(0));
    let no_offer = duel_with_packs(1, 1_000);
    assert_eq!(validate_plan(&no_offer, Slot(0), &skipped), at_drop(0));
}

#[test]
fn r8_22_a_drop_is_placed_and_numbered_like_a_bought_pack() {
    let state = offering(Card::SwarmDrop);
    let good = with_drops(&state, 0, taking(1));
    // On the Strikers of round 1.
    let mut on_a_pack = good.clone();
    on_a_pack.drops[0].pack.centre = point(400, 480);
    assert_eq!(validate_plan(&state, Slot(0), &on_a_pack), at_drop(0));
    // Outside the deploy zone.
    let mut outside = good.clone();
    outside.drops[0].pack.centre = point(1_000, 480);
    assert_eq!(validate_plan(&state, Slot(0), &outside), at_drop(0));
    // A unit ID below the next free one.
    let mut old_id = good.clone();
    old_id.drops[0].pack.first_unit_id = UnitId(21);
    assert_eq!(validate_plan(&state, Slot(0), &old_id), at_drop(0));
}

#[test]
fn ac122_a_drop_that_is_not_in_the_plan_was_sold_for_its_kinds_cost_times_its_level() {
    // The Echo at level 3 brings 3 x 200, twice the 300 its card cost, and
    // spends the round's one sell.
    let mut state = offering(Card::EliteDrop);
    let sold = taking_for(UnitKind::Echo);
    assert_eq!(validate_plan(&state, Slot(0), &sold), Ok(1_300));
    let none_left = PlanFault::Sell(SellFault::NoneLeft);
    let with_another = RoundPlan {
        sells: vec![UnitId(1)],
        ..sold.clone()
    };
    assert_eq!(
        validate_plan(&state, Slot(0), &with_another),
        rejected(none_left)
    );
    let mut applied = state.clone();
    assert_eq!(apply_plan(&mut applied, Slot(0), &sold), Ok(1_300));
    assert_eq!(applied.players[0].packs, state.players[0].packs);
    // R18.12: "the gold a sell returns is no spending and takes none away".
    assert_eq!(applied.players[0].spent.total(), Some(300));
    // The step itself.
    let player = player_for_plan(&state, Slot(0), &sold).expect("step 0 accepts it");
    let check = |player: &mut PlayerState, plan: &RoundPlan, sells_left: u32| {
        check_drops(&state, player, plan, sells_left)
    };
    let mut credited = player.clone();
    assert_eq!(check(&mut credited, &sold, 1), Ok(Vec::new()));
    assert_eq!(credited.gold, 1_000 + 600);
    // Kept, it brings nothing.
    let kept = with_drops(&state, 0, sold.clone());
    let mut keeper = player.clone();
    assert_eq!(
        check(&mut keeper, &kept, 1).map(|placed| placed.len()),
        Ok(1)
    );
    assert_eq!(keeper.gold, 1_000);

    // Twin Drop's two are packs of their own: with one sell either may go,
    // and both only with two.
    state = offering(Card::TwinDrop);
    let both = with_drops(&state, 0, taking_for(UnitKind::Striker));
    let player = player_for_plan(&state, Slot(0), &both).expect("step 0 accepts it");
    for sold in 0..2 {
        let mut one = both.clone();
        one.drops.remove(sold);
        let mut credited = player.clone();
        let placed = check_drops(&state, &mut credited, &one, 1).expect("one sell is left");
        assert_eq!(credited.gold, 1_200);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].first_unit_id, one.drops[0].pack.first_unit_id);
    }
    let neither = taking_for(UnitKind::Striker);
    for (sells_left, expected) in [(1, false), (2, true)] {
        let mut credited = player.clone();
        let checked = check_drops(&state, &mut credited, &neither, sells_left);
        assert_eq!(checked.is_ok(), expected);
        if let Err(error) = checked {
            assert_eq!(Err(error), rejected(none_left).map(|_| ()));
            assert_eq!(credited.gold, 1_000, "nothing is credited");
        }
    }
    // So too for whole plans, Recycler giving two sells more (R20.24).
    assert_eq!(
        validate_plan(&state, Slot(0), &neither),
        rejected(none_left)
    );
    state.players[0].cards = vec![held(Card::Recycler, None, 5)];
    assert!(validate_plan(&state, Slot(0), &neither).is_ok());
    let and_one_more = RoundPlan {
        sells: vec![UnitId(1)],
        ..neither.clone()
    };
    assert!(validate_plan(&state, Slot(0), &and_one_more).is_ok());
    let and_two_more = RoundPlan {
        sells: vec![UnitId(1), UnitId(4)],
        ..neither
    };
    assert_eq!(
        validate_plan(&state, Slot(0), &and_two_more),
        rejected(none_left)
    );
}

#[test]
fn r20_14_drops_of_two_levels_are_told_apart_and_the_one_left_out_is_sold() {
    // A231: Bulk Order's copy of Scouts beside Recon Drop's at level 2. The
    // player sells the one they pick, for its own value.
    let mut state = offering(Card::ReconDrop);
    state.players[0].cards = vec![held(Card::BulkOrder, None, 5)];
    let buying = RoundPlan {
        packs: column(UnitKind::Scout, 3, 22),
        ..taking(1)
    };
    let player = player_for_plan(&state, Slot(0), &buying).expect("step 0 accepts it");
    let scouts = |level, copy_of| GivenDrop {
        kind: UnitKind::Scout,
        level,
        copy_of,
    };
    let third = buying.packs[2].first_unit_id;
    assert_eq!(
        drops_given(&state, &player, &buying.packs),
        [scouts(2, None), scouts(1, Some(third))]
    );
    let both = with_drops(&state, 0, buying);
    assert!(validate_plan(&state, Slot(0), &both).is_ok());
    for (sold, gold) in [(0, 200), (1, 100)] {
        let mut one = both.clone();
        one.drops.remove(sold);
        let mut credited = player.clone();
        let placed = check_drops(&state, &mut credited, &one, 1).expect("one sell is left");
        assert_eq!(credited.gold - player.gold, gold);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].level, u32::from(one.drops[0].level));
    }
    // The order of the entries is free.
    let mut swapped = both.clone();
    swapped.drops.swap(0, 1);
    let first = swapped.drops[0].pack.first_unit_id;
    swapped.drops[0].pack.first_unit_id = swapped.drops[1].pack.first_unit_id;
    swapped.drops[1].pack.first_unit_id = first;
    assert!(validate_plan(&state, Slot(0), &swapped).is_ok());
}

#[test]
fn r20_14_a_drop_card_takes_a_kind_of_its_tier_that_is_not_banned() {
    for card in [
        Card::LineDrop,
        Card::TwinDrop,
        Card::VeteranDrop,
        Card::EliteDrop,
    ] {
        let mut state = offering(card);
        for kind in UnitKind::ALL {
            assert_eq!(
                player_for_plan(&state, Slot(0), &taking_for(kind)).is_ok(),
                pack(kind).tier == 2,
                "{card:?} {kind:?}"
            );
        }
        state.banned = vec![UnitKind::Echo];
        assert_eq!(
            validate_plan(&state, Slot(0), &taking_for(UnitKind::Echo)),
            rejected(PlanFault::Card)
        );
    }
}

#[test]
fn r20_14_heavy_drops_tech_is_new_for_its_kind_free_and_counts_as_owned() {
    let mut state = offering(Card::HeavyDrop);
    let (artillery, shield) = (UnitKind::Artillery, UnitKind::Shield);
    let accepted = |state: &MatchState, kind, tech| {
        player_for_plan(state, Slot(0), &taking_with(kind, tech)).is_ok()
    };
    assert!(accepted(&state, artillery, Tech::ArmourBoost));
    assert!(accepted(&state, shield, Tech::ArmourBoost));
    assert!(!accepted(&state, UnitKind::Striker, Tech::ArmourBoost));
    // Section 12.3 does not list the Shield for Splash.
    assert!(!accepted(&state, shield, Tech::SplashBoost));
    // One the player owns at any level is not new.
    state.players[0].techs = vec![OwnedTech {
        kind: artillery,
        tech: Tech::ArmourBoost,
    }];
    assert!(!accepted(&state, artillery, Tech::ArmourBoost));
    assert!(accepted(&state, artillery, Tech::SplashBoost));
    // "whose price for the player ... is 400 or less": with two techs
    // owned the Artillery's next would cost 600, so none of its techs can
    // be chosen, and the Shield's still can.
    let one_tech = state.players[0].techs.clone();
    state.players[0].techs.push(OwnedTech {
        kind: artillery,
        tech: Tech::Overdrive,
    });
    assert!(!accepted(&state, artillery, Tech::SplashBoost));
    assert!(accepted(&state, shield, Tech::ArmourBoost));
    state.players[0].techs = one_tech;

    // Splash arrives with the pack; the Artillery's third tech then costs
    // 200 + 200 x 2 = 600, and the card 200.
    let mut plan = with_drops(&state, 0, taking_with(artillery, Tech::SplashBoost));
    plan.techs = vec![crate::rules::PlannedTech {
        kind: artillery as u8,
        tech: Tech::ArmourBoost as u8,
    }];
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(200));
    let owned: Vec<Tech> = state.players[0]
        .techs
        .iter()
        .map(|tech| tech.tech)
        .collect();
    assert_eq!(
        owned,
        [Tech::ArmourBoost, Tech::SplashBoost, Tech::ArmourBoost]
    );
}

#[test]
fn r20_18_heavy_drop_is_in_no_pool_without_a_tier_3_kind_that_has_a_tech_to_give() {
    let mut state = duel_with_packs(7, 0);
    assert!(pool(&state).contains(&Card::HeavyDrop));
    // Player 1 owns every tech of the Artillery, the Summoner and the
    // Shield, the three kinds of tier 3.
    let every_tech_of = |kind: UnitKind| {
        crate::data::techs_for(kind)
            .iter()
            .map(move |&tech| OwnedTech { kind, tech })
            .collect::<Vec<_>>()
    };
    state.players[1].techs = every_tech_of(UnitKind::Artillery);
    state.banned = vec![UnitKind::Shield];
    assert!(
        pool(&state).contains(&Card::HeavyDrop),
        "the Summoner is left"
    );
    state.banned.clear();
    state.players[1]
        .techs
        .extend(every_tech_of(UnitKind::Summoner));
    assert!(
        pool(&state).contains(&Card::HeavyDrop),
        "the Shield is left"
    );
    state.banned = vec![UnitKind::Shield];
    assert!(!pool(&state).contains(&Card::HeavyDrop));
    state.banned.clear();
    state.players[1]
        .techs
        .extend(every_tech_of(UnitKind::Shield));
    assert!(!pool(&state).contains(&Card::HeavyDrop));
    // Two techs of each tier 3 kind are enough: the next would cost 600,
    // over the 400 of R20.14.
    let tier_3 = || {
        UnitKind::ALL
            .into_iter()
            .filter(|&kind| crate::data::pack(kind).tier == 3)
    };
    state.players[1].techs = tier_3()
        .flat_map(|kind| every_tech_of(kind).into_iter().take(2))
        .collect();
    assert!(!pool(&state).contains(&Card::HeavyDrop));
    state.players[1].techs.pop();
    assert!(
        pool(&state).contains(&Card::HeavyDrop),
        "the second tech of the last tier 3 kind costs 400"
    );
}

/// [`duel_with_packs`] in round 5 with Bulk Order held since round 4 and
/// `count` tier 1 packs bought since, in a match of five packs a round.
fn bulk_order(count: u32) -> MatchState {
    let mut state = duel_with_packs(5, 1_000);
    state.rules.packs_per_round = 5;
    state.players[0].cards = vec![held(Card::BulkOrder, None, 4)];
    state.players[0].bulk_count = count;
    state
}

fn copies(state: &MatchState, packs: &[crate::rules::PlannedPack]) -> Vec<(UnitKind, u8)> {
    drops_given(state, &state.players[0], packs)
        .iter()
        .map(|given| (given.kind, given.level))
        .collect()
}

#[test]
fn ac123_bulk_order_gives_a_copy_of_every_third_tier_1_pack() {
    use UnitKind::{Chaff, Scout, Sniper, Striker};
    let mut state = bulk_order(0);
    let buys = |kinds: &[UnitKind]| -> Vec<crate::rules::PlannedPack> {
        let mut counter = 22;
        let mut packs = Vec::new();
        for (n, &kind) in (0i32..).zip(kinds) {
            packs.push(planned_pack(kind, 0, counter, point(600, 1_000 + 60 * n)));
            counter += pack(kind).size;
        }
        packs
    };
    assert_eq!(copies(&state, &buys(&[Chaff, Sniper])), []);
    // The third is the Scouts; the Strikers, tier 2, are not counted.
    let third_is_scouts = buys(&[Chaff, Striker, Sniper, Scout]);
    assert_eq!(copies(&state, &third_is_scouts), [(Scout, 1)]);
    // From a count of 2 the first and the fourth bring a copy.
    let four = buys(&[Sniper, Scout, Scout, Chaff]);
    assert_eq!(copies(&bulk_order(2), &four), [(Sniper, 1), (Chaff, 1)]);
    let mut twice = bulk_order(2);
    let plan = with_drops(&twice, 0, plan_of(four.clone()));
    assert_eq!(plan.drops.len(), 2);
    assert_eq!(apply_plan(&mut twice, Slot(0), &plan), Ok(600));
    assert_eq!(twice.players[0].bulk_count, 6);
    assert_eq!(twice.players[0].packs.len(), 2 + 4 + 2);
    // Without the card there is none.
    let mut without = bulk_order(2);
    without.players[0].cards.clear();
    assert_eq!(copies(&without, &four), []);

    // The plan: 100 + 200 + 100 + 100 gold for the four bought, nothing for
    // the copy, which is not counted and could be sold for 100.
    let buying = RoundPlan {
        packs: third_is_scouts,
        ..RoundPlan::default()
    };
    assert_eq!(
        validate_plan(&state, Slot(0), &buying),
        Ok(600),
        "the copy is given, so a plan without it sold it for 100"
    );
    let plan = with_drops(&state, 0, buying);
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(500));
    assert_eq!(state.players[0].bulk_count, 3);
    let copy = state.players[0].packs.last().expect("the copy");
    assert_eq!((copy.kind, copy.level, copy.paid), (Scout, 1, 100));
    // The count goes on in the next round: two more bring none.
    state.round = 6;
    let next = state.players[0].next_unit_counter;
    let two = RoundPlan {
        packs: vec![
            planned_pack(Sniper, 0, next, point(60, 2_000)),
            planned_pack(Sniper, 0, next + 1, point(60, 2_100)),
        ],
        ..RoundPlan::default()
    };
    assert_eq!(apply_plan(&mut state, Slot(0), &two), Ok(300));
    assert_eq!(state.players[0].bulk_count, 5);
}

#[test]
fn r20_17_the_plan_that_takes_bulk_order_counts_its_own_packs() {
    let mut state = with_offer(duel_with_packs(3, 1_000), &[offered(Card::BulkOrder)]);
    let plan = with_drops(
        &state,
        0,
        RoundPlan {
            packs: column(UnitKind::Sniper, 3, 22),
            ..taking(1)
        },
    );
    assert_eq!(plan.drops.len(), 1);
    // 200 for the card, 300 for three Snipers.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(500));
    assert_eq!(state.players[0].bulk_count, 3);
    // Packs bought without the card are not counted.
    let mut other = duel_with_packs(3, 1_000);
    let bought = plan_of(column(UnitKind::Sniper, 3, 22));
    assert_eq!(apply_plan(&mut other, Slot(0), &bought), Ok(700));
    assert_eq!(other.players[0].bulk_count, 0);
}

fn plan_of(packs: Vec<crate::rules::PlannedPack>) -> RoundPlan {
    RoundPlan {
        packs,
        ..RoundPlan::default()
    }
}

#[test]
fn r20_17_the_copy_of_an_elite_kind_is_at_level_1() {
    let mut state = bulk_order(2);
    let elite = held(Card::Elite, Some(UnitKind::Scout), 5);
    state.players[0].cards.push(HeldCard { round: 4, ..elite });
    let plan = with_drops(&state, 0, plan_of(column(UnitKind::Scout, 1, 22)));
    // An Elite tier 1 pack costs 100 x 7/4 = 175.
    assert_eq!(apply_plan(&mut state, Slot(0), &plan), Ok(825));
    let levels: Vec<(u32, u32)> = dropped(&state)
        .iter()
        .map(|placed| (placed.level, placed.paid))
        .collect();
    assert_eq!(levels, [(2, 175), (1, 100)]);
}
