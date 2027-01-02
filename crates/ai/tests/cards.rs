//! The AI's reinforcement cards (SPECS.md rules R20.31 to R20.34), a test
//! per rule on offers and boards worked by hand.
//!
//! Every test plays a duel without walls in which the AI is player 1: its
//! zone runs from x 1,000 to 2,000 and across from y 0 to 3,500, depth d is
//! x = 1,000 + d, and with nothing to read and no pack of its own the
//! anchor is y = 1,750 (R19.13). Whether every plan of whole matches with cards is
//! valid (AC127) is in `plans.rs`.

mod common;

use common::{
    AI, OTHER, ban_all_but, draws, duel, easy_plan, give_other_packs, give_packs, give_techs,
    placed, placed_by, plan_at, planned, planned_wide, random_plan, tech,
};
use protocol::message::AiLevel;
use sim::data::pack;
use sim::rules::{
    HeldCard, MatchState, Offer, OfferedCard, PlacedPack, PlannedDrop, PlannedPack, RoundPlan,
};
use sim::{Card, Slot, Tech, UnitId, UnitKind};

const READERS: [AiLevel; 2] = [AiLevel::Medium, AiLevel::Hard];

/// Deals the round the offer `cards`, each with its kind for a template.
fn offer(state: &mut MatchState, cards: &[(Card, Option<UnitKind>)]) {
    state.offer = Some(Offer {
        cards: cards
            .iter()
            .map(|&(card, kind)| OfferedCard { card, kind })
            .collect(),
        wild_kinds: Vec::new(),
    });
}

/// Deals the round the offer `cards`, none of them a template.
fn offer_plain(state: &mut MatchState, cards: &[Card]) {
    let cards: Vec<_> = cards.iter().map(|&card| (card, None)).collect();
    offer(state, &cards);
}

/// Gives the AI `card` from round 1, held with `kind`.
fn hold(state: &mut MatchState, card: Card, kind: Option<UnitKind>) {
    let player = state.player_mut(AI).expect("the AI has a seat");
    player.cards.push(HeldCard {
        card,
        kind,
        tech: None,
        round: 1,
        used: false,
    });
}

/// The kinds of the packs of a plan, bought or dropped.
fn kinds<'a>(packs: impl IntoIterator<Item = &'a PlannedPack>) -> Vec<UnitKind> {
    packs.into_iter().filter_map(PlannedPack::kind).collect()
}

/// The kinds and levels of a plan's drops.
fn dropped(plan: &RoundPlan) -> Vec<(UnitKind, u8)> {
    plan.drops
        .iter()
        .filter_map(|drop| Some((drop.pack.kind()?, drop.level)))
        .collect()
}

/// The first match IDs from 1 on whose first value for the AI in `round` is
/// one Easy does not skip on.
fn ids_easy_takes_on(round: u32) -> impl Iterator<Item = u8> {
    (1..=60).filter(move |&id| draws(id, round, AI, 1)[0] % 10 >= 3)
}

// The card (R20.31).

#[test]
fn r20_31_the_random_builder_skips_every_offer_and_draws_nothing_for_it() {
    // Its plan is the one of a round without an offer and with the skip's
    // 50 gold more.
    for id in 1..=10 {
        let mut with_offer = duel(3, 650);
        offer_plain(&mut with_offer, &[Card::SwarmDrop, Card::ForcedMarch]);
        assert_eq!(
            random_plan(&with_offer, id),
            random_plan(&duel(3, 700), id),
            "match {id}"
        );
    }
}

#[test]
fn r20_31_easy_skips_on_three_of_ten_and_else_takes_any_card_it_can() {
    // Four cards it can take, all with more than 200 gold to spare: d0 % 10
    // below 3 skips, else position 1 + d1 % 4.
    let mut state = duel(5, 5_000);
    offer_plain(
        &mut state,
        &[
            Card::ForcedMarch,
            Card::Munitions,
            Card::Interest,
            Card::HardenedArmy,
        ],
    );
    let mut seen = [0; 5];
    for id in 1..=60 {
        let d = draws(id, 5, AI, 2);
        let expected = if d[0] % 10 < 3 { 0 } else { 1 + d[1] % 4 };
        let plan = easy_plan(&state, id);
        assert_eq!(u64::from(plan.card), expected, "match {id}");
        seen[usize::from(plan.card)] += 1;
    }
    assert!(seen.iter().all(|&times| times > 0), "{seen:?}");
}

#[test]
fn r20_31_easy_picks_among_the_cards_it_can_take_only() {
    // 400 gold: War Chest (300) would leave 100, and Redeploy is of no use
    // to the AI. Of Swarm Drop (2nd) and Interest (4th) it picks d1 % 2.
    let mut state = duel(3, 400);
    offer_plain(
        &mut state,
        &[
            Card::WarChest,
            Card::SwarmDrop,
            Card::Redeploy,
            Card::Interest,
        ],
    );
    for id in ids_easy_takes_on(3) {
        let expected = [2, 4][usize::try_from(draws(id, 3, AI, 2)[1] % 2).unwrap()];
        assert_eq!(easy_plan(&state, id).card, expected, "match {id}");
    }
}

#[test]
fn r20_31_a_card_must_leave_200_gold() {
    // Line Drop costs 100, and is worth 200 to Medium and Hard: a gain of
    // 100.
    for (gold, card) in [(299, 0), (300, 1)] {
        let mut state = duel(3, gold);
        offer_plain(&mut state, &[Card::LineDrop]);
        for level in READERS {
            assert_eq!(plan_at(&state, 1, level).card, card, "{gold} {level:?}");
        }
        for id in ids_easy_takes_on(3) {
            assert_eq!(easy_plan(&state, id).card, card, "{gold} match {id}");
        }
    }
    // A free card must leave them too.
    let mut state = duel(3, 199);
    offer_plain(&mut state, &[Card::SwarmDrop]);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 0, "{level:?}");
    }
}

#[test]
fn r20_31_no_level_takes_a_card_it_has_no_use_for() {
    for card in [
        Card::Redeploy,
        Card::Recycler,
        Card::MobileCommand,
        Card::MobileBeacon,
        Card::CommandBeacon,
    ] {
        let mut state = duel(5, 5_000);
        // A pack from an earlier round, so that there is one to move.
        give_packs(&mut state, &[placed(UnitKind::Sentinel, 1, 1_180, 1_260)]);
        offer_plain(&mut state, &[card]);
        for level in READERS {
            assert_eq!(plan_at(&state, 1, level).card, 0, "{card:?} {level:?}");
        }
        for id in 1..=10 {
            assert_eq!(easy_plan(&state, id).card, 0, "{card:?} match {id}");
        }
    }
}

/// Gives the AI a pack of each (kind, level) of `packs`, in this purchase
/// order, 200 apart along y.
fn give_army(state: &mut MatchState, packs: &[(UnitKind, u32)]) {
    let owned: Vec<PlacedPack> = (0u32..)
        .zip(packs)
        .map(|(n, &(kind, level))| PlacedPack {
            level,
            ..placed(kind, 1 + 100 * n, 1_180, 200 + 200 * n as i32)
        })
        .collect();
    give_packs(state, &owned);
}

/// The position of the card Medium and Hard take in `round` from the offer
/// `cards`, with 5,000 gold and the packs `army`; 0 for a skip.
fn taken(round: u32, army: &[(UnitKind, u32)], cards: &[(Card, Option<UnitKind>)]) -> u8 {
    let mut state = duel(round, 5_000);
    give_army(&mut state, army);
    offer(&mut state, cards);
    let [medium, hard] = READERS.map(|level| plan_at(&state, 1, level).card);
    assert_eq!(medium, hard, "round {round}, {cards:?}");
    hard
}

/// [`taken`] for cards that are not templates.
fn taken_plain(round: u32, army: &[(UnitKind, u32)], cards: &[Card]) -> u8 {
    let cards: Vec<_> = cards.iter().map(|&card| (card, None)).collect();
    taken(round, army, &cards)
}

#[test]
fn r20_31_medium_and_hard_take_the_highest_gain_and_the_first_on_a_tie() {
    // Round 3, no pack. Munitions (Army 7): 7 in 100 of 0 + 100 x 3 is 21,
    // less its 200. Swarm Drop: 100, free. Line Drop: 200 - 100 = 100. Recon
    // Drop: 200 - 50 = 150, the most, though Munitions costs the most.
    let cards = [
        Card::Munitions,
        Card::SwarmDrop,
        Card::LineDrop,
        Card::ReconDrop,
    ];
    assert_eq!(taken_plain(3, &[], &cards), 4);
    // Swarm Drop and Line Drop both gain 100: the first in the offer.
    assert_eq!(taken_plain(3, &[], &cards[..3]), 2);
    assert_eq!(
        taken_plain(3, &[], &[Card::LineDrop, Card::SwarmDrop, Card::Munitions]),
        1
    );
    // With 240 gold Recon Drop would leave 190 and Line Drop 140: Swarm
    // Drop.
    let mut state = duel(3, 240);
    offer_plain(&mut state, &cards);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 2, "{level:?}");
    }
}

#[test]
fn r20_31_medium_and_hard_skip_unless_the_gain_is_more_than_the_skips_50() {
    // Rapid Deployment is worth 50 and free: a gain of exactly 50, a skip.
    assert_eq!(taken_plain(3, &[], &[Card::RapidDeployment]), 0);
    // Investment (Rounds 60, cost 100) in round 5: 60 x (7 - 5) - 100 = 20,
    // a skip; in round 4: 60 x 3 - 100 = 80.
    assert_eq!(taken_plain(5, &[], &[Card::Investment]), 0);
    assert_eq!(taken_plain(4, &[], &[Card::Investment]), 1);
    // Supply Line (Rounds 40, cost 100) in round 3: 40 x 4 - 100 = 60, just
    // above; in round 4: 20.
    assert_eq!(taken_plain(3, &[], &[Card::SupplyLine]), 1);
    assert_eq!(taken_plain(4, &[], &[Card::SupplyLine]), 0);
    // Drill is worth 40 and free; Munitions (7 in 100 of 200 + 100 x 3 is
    // 35, less its 200) loses 165; Interest and Forced March are worth
    // nothing. None is worth the skip, alone or together.
    let none = [
        Card::Drill,
        Card::Munitions,
        Card::Interest,
        Card::ForcedMarch,
    ];
    let sentinels = [(UnitKind::Sentinel, 1)];
    for card in none {
        assert_eq!(taken_plain(3, &sentinels, &[card]), 0, "{card:?}");
    }
    assert_eq!(taken_plain(3, &sentinels, &none), 0);
}

#[test]
fn section_12_18_a_rounds_worth_counts_the_rounds_up_to_round_7() {
    // War Chest (Rounds 100, cost 300), Field Academy (Rounds 120, cost
    // 300) and Investment (Rounds 60, cost 100).
    let cards = [Card::WarChest, Card::FieldAcademy, Card::Investment];
    // Round 3, four rounds: 400 - 300 = 100, 480 - 300 = 180, 240 - 100 =
    // 140: Field Academy. Without it, Investment.
    assert_eq!(taken_plain(3, &[], &cards), 2);
    assert_eq!(taken_plain(3, &[], &cards[..2]), 2);
    assert_eq!(taken_plain(3, &[], &[cards[0], cards[2]]), 2);
    // Round 4, three: 0, 60 and 80.
    assert_eq!(taken_plain(4, &[], &cards), 3);
    assert_eq!(taken_plain(4, &[], &cards[..2]), 2);
    assert_eq!(taken_plain(4, &[], &[cards[0], cards[2]]), 2);
    // Round 5, two: -100, -60 and 20. Round 6, the last that counts: -200,
    // -180 and -40. From round 7 on they are worth nothing.
    for round in 5..=9 {
        assert_eq!(taken_plain(round, &[], &cards), 0, "round {round}");
    }
}

#[test]
fn section_12_18_an_army_worth_is_a_share_of_the_packs_by_level_and_of_the_round() {
    // Opening Volley (Army 4) is free. Sentinels at level 3 are 200 x 3 and
    // Snipers at level 2 100 x 2: 800. Round 4 adds 400: 4 in 100 of 1,200
    // is 48, a skip. Round 5 adds 500: 52.
    let army = [(UnitKind::Sentinel, 3), (UnitKind::Sniper, 2)];
    assert_eq!(taken_plain(4, &army, &[Card::OpeningVolley]), 0);
    assert_eq!(taken_plain(5, &army, &[Card::OpeningVolley]), 1);
    // With the Snipers at level 1 round 5 has 1,200 again.
    let lower = [(UnitKind::Sentinel, 3), (UnitKind::Sniper, 1)];
    assert_eq!(taken_plain(5, &lower, &[Card::OpeningVolley]), 0);
    // Adrenaline (Army 5) costs 100. Round 5 with 600 + 1,800 + 100 of
    // packs: 5 in 100 of 3,000 is 150, a gain of exactly 50. With the
    // Snipers at level 2: 5 in 100 of 3,100 is 155, a gain of 55.
    let army = |snipers| {
        [
            (UnitKind::Sentinel, 3),
            (UnitKind::Artillery, 6),
            (UnitKind::Sniper, snipers),
        ]
    };
    assert_eq!(taken_plain(5, &army(1), &[Card::Adrenaline]), 0);
    assert_eq!(taken_plain(5, &army(2), &[Card::Adrenaline]), 1);
    // The better of the two: Opening Volley's 4 in 100 of 3,100 is 124.
    let both = [Card::Adrenaline, Card::OpeningVolley];
    assert_eq!(taken_plain(5, &army(2), &both), 2);
}

#[test]
fn section_12_18_an_army_by_kinds_worth_counts_six_kinds_at_most() {
    // Combined Arms (Army by kinds 2) costs 300. Seven kinds in round 7,
    // their packs 100 + 400 + 200 x 4 + 900 = 2,200: 2 in 100 of 2,900 is
    // 58, times 6 is 348, a gain of 48. Seven times would be 406.
    let seven = |snipers| {
        [
            (UnitKind::Sniper, snipers),
            (UnitKind::Striker, 2),
            (UnitKind::Sentinel, 1),
            (UnitKind::Ranger, 1),
            (UnitKind::Bruiser, 1),
            (UnitKind::Dragoon, 1),
            (UnitKind::Artillery, 3),
        ]
    };
    assert_eq!(taken_plain(7, &seven(1), &[Card::CombinedArms]), 0);
    // With the Snipers at level 2: 2 in 100 of 3,000 is 60, times 6 is 360,
    // a gain of 60.
    assert_eq!(taken_plain(7, &seven(2), &[Card::CombinedArms]), 1);
    // The same 2,300 in five kinds, two packs of them Snipers: 60 x 5 =
    // 300, no gain.
    let five = [
        (UnitKind::Sniper, 1),
        (UnitKind::Sniper, 1),
        (UnitKind::Striker, 2),
        (UnitKind::Sentinel, 1),
        (UnitKind::Ranger, 3),
        (UnitKind::Artillery, 3),
    ];
    assert_eq!(taken_plain(7, &five, &[Card::CombinedArms]), 0);
}

#[test]
fn section_12_18_a_kind_worth_is_a_share_of_the_packs_of_the_cards_kind() {
    let sentinel = Some(UnitKind::Sentinel);
    // Elite (Kind 20) costs 400. Round 5, Sentinels at levels 1 and 9: 20
    // in 100 of 2,000 + 50 x 5 is 450, a gain of exactly 50; the
    // Artillery's 1,500 are not counted, with which it would be 750. At
    // levels 1 and 10: 20 in 100 of 2,450 is 490, a gain of 90.
    let army = |level| {
        [
            (UnitKind::Sentinel, 1),
            (UnitKind::Artillery, 5),
            (UnitKind::Sentinel, level),
        ]
    };
    assert_eq!(taken(5, &army(9), &[(Card::Elite, sentinel)]), 0);
    assert_eq!(taken(5, &army(10), &[(Card::Elite, sentinel)]), 1);
    // "A division rounded down": Concussive Blows (Kind 1) is free.
    // Sentinels of 4,800 in round 5: 1 in 100 of 5,050 is 50.5, so 50 and a
    // gain of exactly 50. In round 6: 1 in 100 of 5,100 is 51.
    let two = [(UnitKind::Sentinel, 12), (UnitKind::Sentinel, 12)];
    assert_eq!(taken_plain(5, &two, &[Card::ConcussiveBlows]), 0);
    assert_eq!(taken_plain(6, &two, &[Card::ConcussiveBlows]), 1);
    // Rapid (Kind 14) costs 100. Sentinels of 800 in round 5: 14 in 100 of
    // 1,050 is 147. In round 6: 14 in 100 of 1,100 is 154.
    let two = [(UnitKind::Sentinel, 2), (UnitKind::Sentinel, 2)];
    assert_eq!(taken(5, &two, &[(Card::Rapid, sentinel)]), 0);
    assert_eq!(taken(6, &two, &[(Card::Rapid, sentinel)]), 1);
    // A variant's kind is the one it names. Corrosive Darts (Kind 8) costs
    // 200. Skirmishers of 2,800 in round 5: 8 in 100 of 3,050 is 244, a
    // gain of 44. In round 7: 8 in 100 of 3,150 is 252.
    let skirmishers = [(UnitKind::Skirmisher, 14), (UnitKind::Skirmisher, 14)];
    assert_eq!(taken_plain(5, &skirmishers, &[Card::CorrosiveDarts]), 0);
    assert_eq!(taken_plain(7, &skirmishers, &[Card::CorrosiveDarts]), 1);
}

#[test]
fn r20_31_medium_and_hard_leave_out_templates_and_variants_of_kinds_they_have_not() {
    // Round 50, so that a card for a kind without a pack would have a gain:
    // such a kind's gold is 50 x 50 = 2,500. The AI has Sentinels at level
    // 4 (800 + 2,500) and Skirmishers at level 7 (700 + 2,500); the other
    // player has all.
    // Elite (Kind 20, cost 400) for Shields: 500 - 400 = 100, left out.
    // Toxic Canisters (Kind 20, cost 100), the Seeder's: 500 - 100 = 400,
    // left out. Improved (Kind 15, cost 100) for Sentinels: 495 - 100 = 395.
    // Corrosive Darts (Kind 8, cost 200), the Skirmisher's: 256 - 200 = 56.
    let mut state = duel(50, 5_000);
    give_army(
        &mut state,
        &[(UnitKind::Sentinel, 4), (UnitKind::Skirmisher, 7)],
    );
    let cards = [
        (Card::Elite, Some(UnitKind::Shield)),
        (Card::ToxicCanisters, None),
        (Card::Improved, Some(UnitKind::Sentinel)),
        (Card::CorrosiveDarts, None),
    ];
    offer(&mut state, &cards);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 3, "{level:?}");
    }
    // The variant for its own kind is of use too.
    offer(&mut state, &[cards[0], cards[1], cards[3]]);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 3, "{level:?}");
    }
    // With neither left they skip.
    offer(&mut state, &[cards[0], cards[1]]);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 0, "{level:?}");
    }
    // Easy takes any of them.
    assert!(ids_easy_takes_on(50).all(|id| easy_plan(&state, id).card > 0));
}

#[test]
fn section_12_18_veteran_is_worth_four_thirds_of_what_it_costs_the_ai() {
    // Veteran for Sentinels costs 150 a pack (three quarters of 200). One
    // pack: worth 200, a gain of exactly 50. Two: 400 - 300 = 100. For one
    // pack of Artillery: 225, worth 300, a gain of 75.
    let veteran = |kind| [(Card::Veteran, Some(kind))];
    let sentinels = [(UnitKind::Sentinel, 1); 2];
    assert_eq!(taken(7, &sentinels[..1], &veteran(UnitKind::Sentinel)), 0);
    assert_eq!(taken(7, &sentinels, &veteran(UnitKind::Sentinel)), 1);
    let artillery = [(UnitKind::Artillery, 1)];
    assert_eq!(taken(7, &artillery, &veteran(UnitKind::Artillery)), 1);
    // Beside Swarm Drop's 100: the first of the two for two packs of
    // Sentinels, Swarm Drop for the Artillery.
    let beside = |kind| [(Card::Veteran, Some(kind)), (Card::SwarmDrop, None)];
    assert_eq!(taken(7, &sentinels, &beside(UnitKind::Sentinel)), 1);
    assert_eq!(taken(7, &artillery, &beside(UnitKind::Artillery)), 2);
}

#[test]
fn r20_31_a_round_without_an_offer_draws_nothing_for_a_card() {
    // The first value goes to Easy's first pack, as in a match without
    // cards: with all 16 kinds affordable and frontline wanted first, one
    // of the frontline kinds.
    let state = duel(3, 5_000);
    assert_eq!(state.offer, None);
    let frontline = [UnitKind::Sentinel, UnitKind::Bruiser, UnitKind::Dragoon];
    for id in 1..=10 {
        let first = usize::try_from(draws(id, 3, AI, 1)[0] % 3).unwrap();
        let plan = easy_plan(&state, id);
        assert_eq!(kinds(&plan.packs)[0], frontline[first], "match {id}");
        assert_eq!(plan.card, 0);
    }
}

// What a card asks for (R20.32).

/// The tier 2 kinds in the order of section 12.1.
const TIER_2: [UnitKind; 9] = [
    UnitKind::Striker,
    UnitKind::Sentinel,
    UnitKind::Ranger,
    UnitKind::Bruiser,
    UnitKind::Dragoon,
    UnitKind::Berserker,
    UnitKind::Interceptor,
    UnitKind::Echo,
    UnitKind::Seeder,
];

#[test]
fn r20_32_medium_and_hard_choose_the_first_kind_of_the_order() {
    // Line Drop asks for a tier 2 kind. With nothing to read and no pack
    // every kind scores 6 and costs 200, so the order is section 12.1's:
    // Strikers. Row depth 110 + (160 + 40 - 100) x 5/4 = 235 and d0 % 31
    // deeper: no value was drawn before. Level 1, units 1 to 3.
    let mut state = duel(3, 300);
    offer_plain(&mut state, &[Card::LineDrop]);
    for level in READERS {
        for id in 1..=5 {
            let deeper = i32::try_from(draws(id, 3, AI, 1)[0] % 31).unwrap();
            let plan = plan_at(&state, id, level);
            assert_eq!(plan.card, 1);
            assert_eq!(plan.card_kind, UnitKind::Striker as u8);
            assert_eq!(
                plan.drops,
                vec![PlannedDrop {
                    pack: planned_wide(UnitKind::Striker, 1, 1_235 + deeper, 1_750),
                    level: 1,
                }],
                "{level:?} match {id}"
            );
        }
    }
    // A banned kind is none the check accepts: the next.
    state.banned = vec![UnitKind::Striker];
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(plan.card_kind, UnitKind::Sentinel as u8);
}

#[test]
fn r20_32_medium_and_hard_choose_the_kind_by_what_they_read() {
    // Against Artillery, of the tier 2 kinds, the Sentinel, the Bruiser,
    // the Dragoon, the Berserker and the Interceptor have +2 (section
    // 12.16). With no pack of its own every kind needs its 6: 26 each, the
    // Sentinels first in section 12.1.
    let mut state = duel(3, 300);
    give_other_packs(
        &mut state,
        &[placed_by(OTHER, UnitKind::Artillery, 1, 300, 1_750)],
    );
    offer_plain(&mut state, &[Card::LineDrop]);
    let chosen = |state: &MatchState, level| plan_at(state, 1, level).card_kind;
    for level in READERS {
        assert_eq!(chosen(&state, level), UnitKind::Sentinel as u8, "{level:?}");
    }
    // With 400 gold of Sentinels, 100 x 400 < 35 x (400 + 200) is false:
    // frontline kinds have no need: Sentinels, Bruisers and Dragoons 20.
    // Berserkers (swarm) and Interceptors (support) 26, the Berserkers
    // first in section 12.1.
    give_packs(
        &mut state,
        &[
            placed(UnitKind::Sentinel, 1, 1_180, 1_000),
            placed(UnitKind::Sentinel, 3, 1_180, 1_500),
        ],
    );
    for level in READERS {
        assert_eq!(
            chosen(&state, level),
            UnitKind::Berserker as u8,
            "{level:?}"
        );
    }
}

#[test]
fn r20_32_easy_chooses_a_kind_and_a_tech_at_random() {
    // Twin Drop: d0 decides the skip, d1 the card (one of one), d2 % 9 the
    // tier 2 kind. Two drops of it.
    let mut state = duel(5, 1_000);
    offer_plain(&mut state, &[Card::TwinDrop]);
    for id in ids_easy_takes_on(5) {
        let kind = TIER_2[usize::try_from(draws(id, 5, AI, 3)[2] % 9).unwrap()];
        let plan = easy_plan(&state, id);
        assert_eq!(plan.card_kind, kind as u8, "match {id}");
        assert_eq!(dropped(&plan), vec![(kind, 1), (kind, 1)], "match {id}");
    }
    // Heavy Drop: d2 % 3 the tier 3 kind, Artillery, Shields or Summoners,
    // then d3 one of the techs section 12.3 lists for it, 6, 5 or 8.
    offer_plain(&mut state, &[Card::HeavyDrop]);
    let artillery = [
        Tech::ArmourBoost,
        Tech::SplashBoost,
        Tech::HardenedFrame,
        Tech::Overdrive,
        Tech::BlastRadius,
        Tech::SlowShells,
    ];
    let shield = [
        Tech::ArmourBoost,
        Tech::Overdrive,
        Tech::ExpandBarrier,
        Tech::FortressMode,
        Tech::ReflectiveBarrier,
    ];
    let summoner = [
        Tech::ArmourBoost,
        Tech::HardenedFrame,
        Tech::HighCaliber,
        Tech::RangedSpawns,
        Tech::Necromancy,
        Tech::AcidicRetort,
        Tech::HealingSpawns,
        Tech::SoulLink,
        Tech::SwiftSummoning,
    ];
    for id in ids_easy_takes_on(5) {
        let d = draws(id, 5, AI, 4);
        let (kind, techs) = match d[2] % 3 {
            0 => (UnitKind::Artillery, &artillery[..]),
            1 => (UnitKind::Shield, &shield[..]),
            _ => (UnitKind::Summoner, &summoner[..]),
        };
        let index = usize::try_from(d[3]).unwrap() % techs.len();
        let plan = easy_plan(&state, id);
        assert_eq!(plan.card_kind, kind as u8, "match {id}");
        assert_eq!(plan.card_tech, techs[index] as u8, "match {id}");
        assert_eq!(dropped(&plan), vec![(kind, 1)], "match {id}");
    }
}

#[test]
fn r20_32_a_kind_without_a_tech_to_choose_is_not_considered() {
    // Heavy Drop again, for an AI that owns every tech of Artillery, the
    // first of the order: the Shields. d0 % 5 is the tech.
    let mut state = duel(5, 1_000);
    offer_plain(&mut state, &[Card::HeavyDrop]);
    assert_eq!(
        plan_at(&state, 1, AiLevel::Hard).card_kind,
        UnitKind::Artillery as u8
    );
    give_techs(
        &mut state,
        &[
            (UnitKind::Artillery, Tech::ArmourBoost),
            (UnitKind::Artillery, Tech::SplashBoost),
            (UnitKind::Artillery, Tech::HardenedFrame),
            (UnitKind::Artillery, Tech::Overdrive),
            (UnitKind::Artillery, Tech::BlastRadius),
            (UnitKind::Artillery, Tech::SlowShells),
        ],
    );
    let shield = [
        Tech::ArmourBoost,
        Tech::Overdrive,
        Tech::ExpandBarrier,
        Tech::FortressMode,
        Tech::ReflectiveBarrier,
    ];
    for id in 1..=5 {
        let plan = plan_at(&state, id, AiLevel::Hard);
        assert_eq!(plan.card_kind, UnitKind::Shield as u8);
        let index = usize::try_from(draws(id, 5, AI, 1)[0] % 5).unwrap();
        assert_eq!(plan.card_tech, shield[index] as u8, "match {id}");
    }
}

#[test]
fn r20_32_a_pack_is_the_dearest_kinds_highest_level_or_easys_random_one() {
    // Battlefield Promotion takes a tier 1 or tier 2 pack: not the
    // Artillery, though it costs the most and is at level 5. Sentinels
    // (200) come before the Snipers (100), though those are at level 4. Of
    // the Sentinels at levels 1, 3 and 3 the first at 3 is the second,
    // whose first unit is 3.
    let mut state = duel(3, 1_000);
    let at_level = |kind, counter, y, level| PlacedPack {
        level,
        ..placed(kind, counter, 1_180, y)
    };
    give_packs(
        &mut state,
        &[
            at_level(UnitKind::Sentinel, 1, 400, 1),
            at_level(UnitKind::Sentinel, 3, 800, 3),
            at_level(UnitKind::Artillery, 5, 1_200, 5),
            at_level(UnitKind::Sniper, 7, 1_600, 4),
            at_level(UnitKind::Sentinel, 9, 2_000, 3),
        ],
    );
    offer_plain(&mut state, &[Card::BattlefieldPromotion]);
    for level in READERS {
        let plan = plan_at(&state, 1, level);
        assert_eq!(plan.card_pack, UnitId::from_parts(AI, 3), "{level:?}");
    }
    // Without Sentinels it is the Snipers at the highest level, the third.
    let mut snipers = duel(3, 1_000);
    give_packs(
        &mut snipers,
        &[
            at_level(UnitKind::Sniper, 1, 400, 2),
            at_level(UnitKind::Artillery, 3, 800, 5),
            at_level(UnitKind::Sniper, 5, 1_200, 4),
        ],
    );
    offer_plain(&mut snipers, &[Card::BattlefieldPromotion]);
    for level in READERS {
        let plan = plan_at(&snipers, 1, level);
        assert_eq!(plan.card_pack, UnitId::from_parts(AI, 5), "{level:?}");
    }
    // Easy: d2 % 4 of the four it may name.
    for id in ids_easy_takes_on(3) {
        let index = usize::try_from(draws(id, 3, AI, 3)[2] % 4).unwrap();
        let expected = UnitId::from_parts(AI, [1, 3, 7, 9][index]);
        assert_eq!(easy_plan(&state, id).card_pack, expected, "match {id}");
    }
}

// Drops and free copies (R20.33).

/// Covers the AI's zone, and a little past its far sides, with Sentinels of
/// round 1 (90 x 40, in 12 columns from x 1,000 and 88 rows from y 0) but
/// for the places `free`, (column, row).
fn cover_the_zone(state: &mut MatchState, free: &[(i32, i32)]) {
    let blocks: Vec<PlacedPack> = (0..88)
        .flat_map(|row| (0..12).map(move |column| (column, row)))
        .filter(|place| !free.contains(place))
        .zip(0u32..)
        .map(|((column, row), n)| {
            placed(
                UnitKind::Sentinel,
                1 + 2 * n,
                1_045 + 90 * column,
                20 + 40 * row,
            )
        })
        .collect();
    give_packs(state, &blocks);
}

#[test]
fn r20_33_a_drop_comes_before_the_packs_and_takes_the_first_ids() {
    // 300 gold, Swarm Drop, Hard: the Chaff first, a Screen at depth 40 and
    // d0 % 31 more, units 1 to 18. Then the best kind for 300: with swarm
    // at its share the dearest of the others, Artillery at depth 485 and d1
    // % 31 more, from unit 19 on.
    let mut state = duel(3, 300);
    offer_plain(&mut state, &[Card::SwarmDrop]);
    for id in 1..=5 {
        let d = draws(id, 3, AI, 2);
        let deeper = |value: u64| i32::try_from(value % 31).unwrap();
        let plan = plan_at(&state, id, AiLevel::Hard);
        let expected = RoundPlan {
            card: 1,
            drops: vec![PlannedDrop {
                pack: planned_wide(UnitKind::Chaff, 1, 1_040 + deeper(d[0]), 1_750),
                level: 1,
            }],
            packs: vec![planned_wide(
                UnitKind::Artillery,
                19,
                1_485 + deeper(d[1]),
                1_750,
            )],
            ..RoundPlan::default()
        };
        assert_eq!(plan, expected, "match {id}");
    }
}

#[test]
fn r20_33_easy_places_a_drop_by_r8_34() {
    // d0 the skip, d1 the card, d2 and d3 the position of the Chaff, wide
    // (35 x 72.5, hh = 37): x = 1,450 + d2 % 101, y = 37 + d3 % (3,500 - 74
    // + 1).
    let mut state = duel(3, 300);
    offer_plain(&mut state, &[Card::SwarmDrop]);
    for id in ids_easy_takes_on(3) {
        let d = draws(id, 3, AI, 4);
        let x = 1_450 + i32::try_from(d[2] % 101).unwrap();
        let y = 37 + i32::try_from(d[3] % 3_427).unwrap();
        let expected = planned_wide(UnitKind::Chaff, 1, x, y);
        assert_eq!(easy_plan(&state, id).drops[0].pack, expected, "match {id}");
    }
}

#[test]
fn r20_33_a_flanking_drop_is_the_rounds_one_pack_there() {
    // Rangers of theirs at y 400, alone: exposed, and the flank side is the
    // upper half (the test of R19.15). The Scouts of Recon Drop, at level
    // 2, go there, at (1,048, 3,422) and not rotated; the Scouts bought after
    // them stand wide in their row.
    let mut state = duel(2, 350);
    ban_all_but(&mut state, &[UnitKind::Scout]);
    give_other_packs(
        &mut state,
        &[placed_by(OTHER, UnitKind::Ranger, 1, 300, 400)],
    );
    offer_plain(&mut state, &[Card::ReconDrop]);
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(
        plan.drops,
        vec![PlannedDrop {
            pack: planned(UnitKind::Scout, 1, 1_048, 3_422),
            level: 2,
        }]
    );
    assert_eq!(kinds(&plan.packs), vec![UnitKind::Scout; 3]);
    assert!(plan.packs.iter().all(|bought| bought.rotated), "{plan:?}");
}

#[test]
fn r20_33_a_drop_without_a_place_leaves_the_card_and_skips() {
    // The zone is full: no card, though Forced March is there to take, and
    // the skip's 50 gold.
    for level in [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard] {
        let mut state = duel(3, 300);
        cover_the_zone(&mut state, &[]);
        offer_plain(&mut state, &[Card::SwarmDrop]);
        for id in 1..=10 {
            let plan = plan_at(&state, id, level);
            assert_eq!(plan.card, 0, "{level:?} match {id}");
            assert_eq!(plan.drops, vec![]);
        }
    }
    let mut state = duel(3, 300);
    cover_the_zone(&mut state, &[]);
    offer_plain(&mut state, &[Card::ReconDrop, Card::ForcedMarch]);
    // Recon Drop gains 200 - 50, Forced March nothing: Hard goes for the
    // first, and "tries no other card".
    assert_eq!(plan_at(&state, 1, AiLevel::Hard).card, 0);
}

#[test]
fn r20_33_a_card_is_not_taken_when_only_one_of_its_two_drops_has_a_place() {
    // One place of 90 x 40 is free, x 1,000 to 1,090, and every kind but
    // the Echo (24 x 24, so one row of them) is banned: two fit in it. With
    // a Sniper at x 1,055 (1,045 to 1,065) one fits left of it, in 45, and
    // 25 are free on its right: the scan's steps of 10 from x 1,012 reach
    // 1,072 (1,060 to 1,084), over the Sniper, and 1,082 (1,070 to 1,094),
    // over the next pack.
    let twin = |blocker: Option<PlacedPack>| {
        let mut state = duel(5, 400);
        ban_all_but(&mut state, &[UnitKind::Echo]);
        cover_the_zone(&mut state, &[(0, 0)]);
        give_packs(&mut state, blocker.as_slice());
        offer_plain(&mut state, &[Card::TwinDrop]);
        plan_at(&state, 1, AiLevel::Hard)
    };
    assert_eq!(dropped(&twin(None)), vec![(UnitKind::Echo, 1); 2]);
    let plan = twin(Some(placed(UnitKind::Sniper, 5_000, 1_055, 20)));
    assert_eq!((plan.card, plan.drops.len()), (0, 0));
    // The skip's gold is there to spend, and the one place for a pack.
    assert_eq!(kinds(&plan.packs), vec![UnitKind::Echo]);
}

#[test]
fn r20_33_bulk_orders_copy_is_placed_straight_after_the_pack_that_brings_it() {
    // Bulk Order held, two tier 1 packs counted: the first pack of the
    // round brings a copy, with the unit IDs after it, and a second one
    // comes with the fourth, which a round of 3 packs does not reach.
    for level in [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard] {
        let mut state = duel(3, 5_000);
        ban_all_but(&mut state, &[UnitKind::Sniper]);
        hold(&mut state, Card::BulkOrder, None);
        state.player_mut(AI).unwrap().bulk_count = 2;
        for id in 1..=5 {
            let plan = plan_at(&state, id, level);
            assert_eq!(dropped(&plan), vec![(UnitKind::Sniper, 1)]);
            let counter = |planned: &PlannedPack| planned.first_unit_id.counter();
            let ids: Vec<u32> = plan.packs.iter().map(counter).collect();
            assert_eq!(ids[0], 1, "{level:?} match {id}");
            assert_eq!(counter(&plan.drops[0].pack), 2, "{level:?} match {id}");
            assert!(ids[1..].iter().all(|&n| n > 2), "{level:?} match {id}");
            // "A free copy is not a purchase": three are bought beside it.
            if level != AiLevel::Easy {
                assert_eq!(ids, vec![1, 3, 4], "{level:?} match {id}");
            }
        }
    }
}

#[test]
fn r20_33_a_pack_whose_free_copy_has_no_place_is_not_bought() {
    // One place of 90 x 80 is free: two packs of Scouts, wide (36 x 56),
    // fit in it, at x 1,018 and 1,058. With one tier 1 pack counted the round's
    // second pack brings a copy, which would be the third there: that pack
    // is not bought, and no more are this round.
    let buy = |bulk: bool| {
        let mut state = duel(3, 5_000);
        ban_all_but(&mut state, &[UnitKind::Scout]);
        cover_the_zone(&mut state, &[(0, 0), (0, 1)]);
        if bulk {
            hold(&mut state, Card::BulkOrder, None);
            state.player_mut(AI).unwrap().bulk_count = 1;
        }
        plan_at(&state, 1, AiLevel::Hard)
    };
    let without = buy(false);
    assert_eq!((without.packs.len(), without.drops.len()), (2, 0));
    let with = buy(true);
    assert_eq!((with.packs.len(), with.drops.len()), (1, 0));
    assert_eq!(with.packs[0], without.packs[0]);
}

// What the other rules read with cards (R20.34).

#[test]
fn r20_34_the_gold_is_what_the_card_leaves_or_the_skips_50_more() {
    // 250 gold and nothing to take: 300 with the skip's, Artillery.
    let mut state = duel(3, 250);
    offer_plain(&mut state, &[Card::WarChest]);
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(
        (plan.card, kinds(&plan.packs)),
        (0, vec![UnitKind::Artillery])
    );
    // 300 gold and Supply Line for 100, which gains 40 x 4 - 100 = 60: 200
    // left, the first kind of 200.
    let mut state = duel(3, 300);
    offer_plain(&mut state, &[Card::SupplyLine]);
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(
        (plan.card, kinds(&plan.packs)),
        (1, vec![UnitKind::Striker])
    );
}

#[test]
fn r20_34_packs_are_bought_at_the_ais_prices() {
    let bought = |gold, only: UnitKind, card, kind| {
        let mut state = duel(3, gold);
        ban_all_but(&mut state, &[only]);
        hold(&mut state, card, kind);
        // Techs would take the gold left.
        plan_at(&state, 1, AiLevel::Hard).packs.len()
    };
    // Surplus Stock: tier 1 packs cost 75, three for 225; not Strikers.
    let stock = |gold, kind| bought(gold, kind, Card::SurplusStock, None);
    assert_eq!(stock(224, UnitKind::Sniper), 2);
    assert_eq!(stock(225, UnitKind::Sniper), 3);
    assert_eq!(stock(199, UnitKind::Striker), 0);
    // Elite: x 7/4, 350 for Strikers.
    let elite = |gold| {
        let kind = UnitKind::Striker;
        bought(gold, kind, Card::Elite, Some(kind))
    };
    assert_eq!((elite(349), elite(350), elite(699)), (0, 1, 1));
    assert_eq!(elite(700), 2);
    // Mass-Produced: 100 less, 100 for Strikers.
    let massed = |gold| {
        let kind = UnitKind::Striker;
        bought(gold, kind, Card::MassProduced, Some(kind))
    };
    assert_eq!((massed(99), massed(100), massed(200)), (0, 1, 2));
    // Easy lists the same kinds: 75 gold buys one Sniper.
    let mut state = duel(3, 75);
    hold(&mut state, Card::SurplusStock, None);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    assert_eq!(kinds(&easy_plan(&state, 1).packs), vec![UnitKind::Sniper]);
}

/// R19.17 step 4: "The card taken this round counts, because the packs are
/// chosen by the player as the card leaves them (R20.34)."
#[test]
fn r19_17_the_card_taken_this_round_counts_for_its_kind() {
    // Round 5, nothing to read: two packs of Strikers, at levels 5 and 6,
    // and three of Sentinels, 1,000 in all by section 12.2. Ranged holds 400 and is
    // below its share for Strikers (40,000 < 35 x 1,200 = 42,000) and for
    // Artillery (35 x 1,300); support and swarm hold nothing; frontline
    // holds 600. So the best score is 6, and the dearest kinds that have it
    // are Artillery and Shields, Artillery first in section 12.1.
    let army = [
        (UnitKind::Striker, 5),
        (UnitKind::Striker, 6),
        (UnitKind::Sentinel, 1),
        (UnitKind::Sentinel, 1),
        (UnitKind::Sentinel, 1),
    ];
    let mut without = duel(5, 350);
    give_army(&mut without, &army);
    let plan = plan_at(&without, 1, AiLevel::Hard);
    assert_eq!(kinds(&plan.packs), vec![UnitKind::Artillery]);
    // Elite for Strikers (Kind 20, cost 400): 20 in 100 of 200 x 5 + 200 x
    // 6 + 50 x 5 = 2,450 is 490, a gain of 90: taken, which leaves 350 of
    // 750. Strikers now score 6 + 4 = 10 and come before Artillery, which
    // 350 would buy too; they cost 350 with Elite (R20.16).
    let mut with = duel(5, 750);
    give_army(&mut with, &army);
    offer(&mut with, &[(Card::Elite, Some(UnitKind::Striker))]);
    let plan = plan_at(&with, 1, AiLevel::Hard);
    assert_eq!(
        (plan.card, kinds(&plan.packs)),
        (1, vec![UnitKind::Striker])
    );
}

#[test]
fn r20_34_the_dearer_kind_first_reads_the_cost_of_section_12_2() {
    // With Mass-Produced Artillery costs 200, but it is worth 300: it still
    // comes before every kind of 200, and Shields (300) are out of reach.
    let mut state = duel(3, 200);
    hold(&mut state, Card::MassProduced, Some(UnitKind::Artillery));
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(kinds(&plan.packs), vec![UnitKind::Artillery]);
}

/// The AI with one pack of `kind` from round 1 that can level, nothing
/// else to buy a pack of, and `gold`.
fn pack_that_can_level(kind: UnitKind, gold: u32) -> MatchState {
    let mut state = duel(3, gold);
    let pack = PlacedPack {
        xp: 1_000_000,
        ..placed(kind, 1, 1_180, 1_260)
    };
    give_packs(&mut state, &[pack]);
    ban_all_but(&mut state, &[]);
    state
}

fn sentinels_that_can_level(gold: u32) -> MatchState {
    pack_that_can_level(UnitKind::Sentinel, gold)
}

#[test]
fn r20_34_levels_and_techs_are_bought_at_the_ais_prices() {
    let hard = |state: &MatchState| {
        let plan = plan_at(state, 1, AiLevel::Hard);
        (plan.levels.len(), plan.techs.len())
    };
    // A level of Echoes costs 200 and is the one option: with G = 200,
    // and 400 once the level is bought, Aftershock, their best tech, is
    // worth 18 x 400 / 75 = 96, a rate of 48 at 200 gold.
    let echoes_that_can_level = |gold: u32| pack_that_can_level(UnitKind::Echo, gold);
    assert_eq!(hard(&echoes_that_can_level(199)), (0, 0));
    assert_eq!(hard(&echoes_that_can_level(5_000)), (1, 0));
    // Field Academy: the level costs 100.
    let mut state = echoes_that_can_level(100);
    hold(&mut state, Card::FieldAcademy, None);
    assert_eq!(hard(&state), (1, 0));
    // Research Grant: a tech at 125 after the level's 200, where
    // Aftershock (85 x 100 / 125 = 68) alone is worth it, and not before
    // the level (42 x 100 / 125 = 33); the second, at 325, is not.
    for (gold, techs) in [(324, 0), (325, 1), (5_000, 1)] {
        let mut state = echoes_that_can_level(gold);
        hold(&mut state, Card::ResearchGrant, None);
        assert_eq!(hard(&state), (1, techs), "{gold} gold");
    }
    // Field Research, unused: 100 less for the first tech alone, where
    // Aftershock (85) and High-Caliber (53) are worth it after the level.
    for (gold, techs) in [(299, 0), (300, 1), (5_000, 1)] {
        let mut state = echoes_that_can_level(gold);
        hold(&mut state, Card::FieldResearch, None);
        assert_eq!(hard(&state), (1, techs), "{gold} gold");
    }
}

#[test]
fn r20_34_easys_levels_and_techs_read_the_same_prices() {
    // The level costs 100 with Field Academy: with 100 gold d0 % 2 decides,
    // the first of the two buying it.
    let mut state = sentinels_that_can_level(100);
    hold(&mut state, Card::FieldAcademy, None);
    for id in 1..=10 {
        let buys = draws(id, 3, AI, 1)[0].is_multiple_of(2);
        let levels = easy_plan(&state, id).levels.len();
        assert_eq!(levels, usize::from(buys), "match {id}");
    }
    // Research Grant: a tech costs 125, within a third of 375; without it
    // 200 is not.
    let techs = |granted: bool| -> usize {
        let mut state = duel(3, 375);
        give_packs(&mut state, &[placed(UnitKind::Sentinel, 1, 1_180, 1_260)]);
        if granted {
            hold(&mut state, Card::ResearchGrant, None);
        }
        easy_plan(&state, 1).techs.len()
    };
    assert_eq!((techs(false), techs(true)), (0, 1));
}

#[test]
fn r20_34_a_tech_of_the_card_counts_as_owned_and_a_level_of_it_as_gained() {
    // Prototype (100): the first kind of the order that has a tech, for
    // which one is owned then: the next costs 400, not 200.
    // Everything is banned but the AI's Sentinels, so it chooses for them;
    // at level 8 their G is 1,600, with which Armour (320, rate 80),
    // Barrier (405, rate 101) and Regeneration (768, rate 192) are worth
    // 400, so two of them at least whichever tech is given.
    for (gold, techs) in [(499, 0), (500, 1)] {
        let mut state = duel(3, gold);
        let sentinels = PlacedPack {
            level: 8,
            ..placed(UnitKind::Sentinel, 1, 1_180, 1_260)
        };
        give_packs(&mut state, &[sentinels]);
        ban_all_but(&mut state, &[UnitKind::Sentinel]);
        state.rules.packs_per_round = 0;
        offer_plain(&mut state, &[Card::Prototype]);
        let plan = plan_at(&state, 1, AiLevel::Hard);
        assert_eq!(plan.card_kind, UnitKind::Sentinel as u8, "{gold} gold");
        assert_eq!(plan.techs.len(), techs, "{gold} gold");
        // None bought is the one given.
        let given = plan.card_tech;
        assert!(
            plan.techs.iter().all(|bought| bought.tech != given
                || Tech::from_number(given).is_some_and(|tech| tech.levels() > 1)),
            "{plan:?}"
        );
    }
}

#[test]
fn r20_34_rapid_deployment_lets_the_ai_buy_two_more_packs() {
    for level in READERS {
        let mut state = duel(3, 5_000);
        ban_all_but(&mut state, &[UnitKind::Sniper]);
        assert_eq!(plan_at(&state, 1, level).packs.len(), 3, "{level:?}");
        // Medium and Hard do not take it from an offer: it is worth the
        // skip's 50 and no more (section 12.18). One taken this round is
        // written by hand.
        offer_plain(&mut state, &[Card::RapidDeployment]);
        let plan = plan_at(&state, 1, level);
        assert_eq!((plan.card, plan.packs.len()), (0, 3), "{level:?}");
        state.offer = None;
        hold(&mut state, Card::RapidDeployment, None);
        state.player_mut(AI).unwrap().cards[0].round = 3;
        assert_eq!(plan_at(&state, 1, level).packs.len(), 5, "{level:?}");
    }
    // Easy takes it from the offer, and then buys up to five.
    let mut state = duel(3, 5_000);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    offer_plain(&mut state, &[Card::RapidDeployment]);
    let most = ids_easy_takes_on(3).map(|id| easy_plan(&state, id).packs.len());
    assert_eq!(most.max(), Some(5));
}

#[test]
fn r20_34_a_tech_that_cross_training_opened_is_worth_nothing_to_the_ai() {
    // Range (tech 1 of section 12.3) for Artillery, which cannot normally
    // have it: it is an option of the kind, but one with no number in
    // section 12.19, so it is worth 0 and never bought. Artillery at
    // level 2, G = 600: Blast Radius 320 (rate 160) and Splash 144 (rate
    // 72).
    let mut state = duel(3, 200);
    let artillery = PlacedPack {
        level: 2,
        ..placed(UnitKind::Artillery, 1, 1_485, 1_750)
    };
    give_packs(&mut state, &[artillery]);
    ban_all_but(&mut state, &[]);
    let worth_it = [
        tech(UnitKind::Artillery, Tech::BlastRadius),
        tech(UnitKind::Artillery, Tech::SplashBoost),
    ];
    let first_tech = |state: &MatchState, id: u8| plan_at(state, id, AiLevel::Hard).techs;
    let without: Vec<_> = (1..=8).map(|id| first_tech(&state, id)).collect();
    state.player_mut(AI).unwrap().cards.push(HeldCard {
        card: Card::CrossTraining,
        kind: Some(UnitKind::Artillery),
        tech: Some(Tech::RangeBoost),
        round: 1,
        used: false,
    });
    for id in 1..=8 {
        let techs = first_tech(&state, id);
        assert_eq!(techs.len(), 1);
        assert!(worth_it.contains(&techs[0]), "{techs:?}");
        assert_eq!(techs, without[usize::from(id) - 1]);
    }
}

#[test]
fn r20_34_the_range_read_includes_extendeds_60() {
    // Echoes, a kind Extended is open to (section 12.17), read 240, their
    // 200 and the first level of Range (R19.10): row depth 110 + 140 x 5/4
    // = 285. With Extended 300: 110 + 200 x 5/4 = 360. d0 % 31 deeper.
    // Their box is square, so the pack is not rotated.
    let mut state = duel(3, 200);
    ban_all_but(&mut state, &[UnitKind::Echo]);
    for (held, row) in [(false, 285), (true, 360)] {
        if held {
            hold(&mut state, Card::Extended, Some(UnitKind::Echo));
        }
        for id in 1..=5 {
            let deeper = i32::try_from(draws(id, 3, AI, 1)[0] % 31).unwrap();
            let expected = planned(UnitKind::Echo, 1, 1_000 + row + deeper, 1_750);
            let plan = plan_at(&state, id, AiLevel::Hard);
            assert_eq!(plan.packs, vec![expected], "match {id}");
        }
    }
}

#[test]
fn r20_34_a_round_hard_saves_in_keeps_its_card_and_its_drops() {
    // The board on which Hard saves (R19.19, `medium_hard.rs`): 250 gold,
    // Echoes from the round before, Artillery against it, for which it
    // wants Shields. Swarm Drop is free: the Chaff come and nothing is
    // bought.
    let mut state = duel(3, 250);
    let echo = PlacedPack {
        round: 2,
        ..placed(UnitKind::Echo, 1, 1_285, 1_750)
    };
    give_packs(&mut state, &[echo]);
    give_other_packs(
        &mut state,
        &[placed_by(OTHER, UnitKind::Artillery, 1, 300, 1_000)],
    );
    ban_all_but(
        &mut state,
        &[UnitKind::Echo, UnitKind::Seeder, UnitKind::Shield],
    );
    offer_plain(&mut state, &[Card::SwarmDrop]);
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(plan.card, 1);
    assert_eq!(dropped(&plan), vec![(UnitKind::Chaff, 1)]);
    assert_eq!(kinds(&plan.packs), vec![]);
    assert_eq!((plan.techs.len(), plan.levels.len()), (0, 0));
    // Without the offer it saves too, and buys nothing.
    state.offer = None;
    assert_eq!(plan_at(&state, 1, AiLevel::Hard), RoundPlan::default());
}

#[test]
fn r20_34_a_dropped_pack_counts_for_its_kinds_gold() {
    // Nothing can be bought. One pack of Chaff of level 3 from round 1,
    // G = 300: Scavenge is worth 22 x 300 / 75 = 88, a rate of 44. With
    // the pack Swarm Drop gives, G = 400: 117, a rate of 58, and it is
    // bought.
    let mut state = duel(3, 600);
    let chaff = PlacedPack {
        level: 3,
        ..placed(UnitKind::Chaff, 1, 1_040, 300)
    };
    give_packs(&mut state, &[chaff]);
    ban_all_but(&mut state, &[]);
    assert!(plan_at(&state, 1, AiLevel::Hard).techs.is_empty());
    offer_plain(&mut state, &[Card::SwarmDrop]);
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(dropped(&plan), vec![(UnitKind::Chaff, 1)]);
    assert_eq!(plan.techs, vec![tech(UnitKind::Chaff, Tech::Scavenge)]);
}

#[test]
fn r20_34_a_drop_is_no_purchase_of_easys() {
    // Swarm Drop, then the packs: the drop is no purchase, so with gold for
    // a pack Easy always buys one: 100 gold would be under the floor, 200
    // buys one or two Snipers.
    let mut state = duel(3, 200);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    offer_plain(&mut state, &[Card::SkirmishDrop]);
    // The dropped kind is banned here, which the offer of a match never
    // holds (R20.3); this offer is written by hand.
    for id in ids_easy_takes_on(3) {
        let plan = easy_plan(&state, id);
        assert_eq!(dropped(&plan), vec![(UnitKind::Skirmisher, 1)]);
        assert!(!plan.packs.is_empty(), "match {id}");
    }
}

/// R20.31: "No level reads the cards an opponent holds."
#[test]
fn r20_31_no_level_reads_the_cards_of_the_opponent() {
    let mut state = duel(5, 1_000);
    give_other_packs(
        &mut state,
        &[placed_by(OTHER, UnitKind::Ranger, 1, 300, 400)],
    );
    // Twin Drop gains 400 - 200, and its kind is chosen by what is read.
    offer_plain(&mut state, &[Card::TwinDrop, Card::HardenedArmy]);
    let mut holding = state.clone();
    let other = holding.player_mut(Slot(0)).unwrap();
    other.cards.push(HeldCard {
        card: Card::Interest,
        kind: None,
        tech: None,
        round: 2,
        used: false,
    });
    for level in [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard] {
        for id in 1..=5 {
            let (without, with) = (plan_at(&state, id, level), plan_at(&holding, id, level));
            assert_eq!(without, with, "{level:?} match {id}");
        }
    }
}

/// The packs these tests lean on cost what their comments say.
#[test]
fn the_costs_of_section_12_2_these_tests_use() {
    let cost = |kind| pack(kind).cost;
    assert_eq!(cost(UnitKind::Sniper), 100);
    assert_eq!(cost(UnitKind::Skirmisher), 100);
    assert!(TIER_2.iter().all(|&kind| cost(kind) == 200));
    assert_eq!(cost(UnitKind::Artillery), 300);
}
