//! The AI's reinforcement cards (SPECS.md rules R20.31 to R20.34), a test
//! per rule on offers and boards worked by hand.
//!
//! Every test plays a duel without walls in which the AI is player 1: its
//! zone runs from x 720 to 1,440 and across from y 0 to 2,520, depth d is
//! x = 720 + d, and with nothing to read and no pack of its own the anchor
//! is y = 1,260 (R19.13). Whether every plan of whole matches with cards is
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
    for (gold, card) in [(299, 0), (300, 1)] {
        let mut state = duel(3, gold);
        offer_plain(&mut state, &[Card::Interest]);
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
        give_packs(&mut state, &[placed(UnitKind::Sentinel, 1, 900, 1_260)]);
        offer_plain(&mut state, &[card]);
        for level in READERS {
            assert_eq!(plan_at(&state, 1, level).card, 0, "{card:?} {level:?}");
        }
        for id in 1..=10 {
            assert_eq!(easy_plan(&state, id).card, 0, "{card:?} match {id}");
        }
    }
}

#[test]
fn r20_31_medium_and_hard_take_the_highest_cost_and_the_first_on_a_tie() {
    // Costs 100, 200, 0 and 200: the second.
    let mut state = duel(5, 5_000);
    offer_plain(
        &mut state,
        &[
            Card::Interest,
            Card::Munitions,
            Card::SwarmDrop,
            Card::HardenedArmy,
        ],
    );
    for level in READERS {
        for id in 1..=5 {
            assert_eq!(plan_at(&state, id, level).card, 2, "{level:?} match {id}");
        }
    }
    // With 350 gold the cards of 200 would leave 150: Interest.
    state.player_mut(AI).unwrap().gold = 350;
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 1, "{level:?}");
    }
}

#[test]
fn r20_31_medium_and_hard_leave_out_templates_and_variants_of_kinds_they_have_not() {
    // Elite (300) for Shields, Improved (100) for Sentinels, Flame Lance
    // (100, the Dragoon's) and Concussive Blows (100, the Sentinel's): the
    // AI has placed Sentinels alone, the other player all three. So the
    // second, the first of the two of 100 it has a use for.
    let mut state = duel(5, 5_000);
    give_packs(&mut state, &[placed(UnitKind::Sentinel, 1, 900, 1_260)]);
    let cards = [
        (Card::Elite, Some(UnitKind::Shield)),
        (Card::Improved, Some(UnitKind::Sentinel)),
        (Card::FlameLance, None),
        (Card::ConcussiveBlows, None),
    ];
    offer(&mut state, &cards);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 2, "{level:?}");
    }
    // The variant for its own kind is of use too.
    offer(&mut state, &[cards[0], cards[2], cards[3]]);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 3, "{level:?}");
    }
    // With neither left they skip.
    offer(&mut state, &[cards[0], cards[2]]);
    for level in READERS {
        assert_eq!(plan_at(&state, 1, level).card, 0, "{level:?}");
    }
    // Easy takes any of them.
    assert!(ids_easy_takes_on(5).all(|id| easy_plan(&state, id).card > 0));
}

#[test]
fn r20_31_veterans_cost_is_that_of_the_ais_packs() {
    // Veteran for Sentinels costs 150 a pack (three quarters of 200): 300
    // for two, more than Munitions' 200; 150 for one, less.
    for (packs, card) in [(1u32, 1), (2, 2)] {
        let mut state = duel(7, 5_000);
        let owned: Vec<PlacedPack> = (0..packs)
            .map(|n| placed(UnitKind::Sentinel, 1 + 2 * n, 900, 1_000 + 200 * n as i32))
            .collect();
        give_packs(&mut state, &owned);
        offer(
            &mut state,
            &[
                (Card::Munitions, None),
                (Card::Veteran, Some(UnitKind::Sentinel)),
            ],
        );
        for level in READERS {
            assert_eq!(plan_at(&state, 1, level).card, card, "{packs} {level:?}");
        }
    }
}

#[test]
fn r20_31_a_round_without_an_offer_draws_nothing_for_a_card() {
    // The first value goes to Easy's first pack, as in a match without
    // cards: with all 15 kinds affordable and frontline wanted first, one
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
                    pack: planned_wide(UnitKind::Striker, 1, 955 + deeper, 1_260),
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
    // Against Rangers, of the tier 2 kinds, the Dragoon and the Berserker
    // have +2 (section 12.16). With no pack of its own every kind needs its 6: 26
    // each, the Dragoons first in section 12.1.
    let mut state = duel(3, 300);
    give_other_packs(
        &mut state,
        &[placed_by(OTHER, UnitKind::Ranger, 1, 300, 1_260)],
    );
    offer_plain(&mut state, &[Card::LineDrop]);
    let chosen = |state: &MatchState, level| plan_at(state, 1, level).card_kind;
    for level in READERS {
        assert_eq!(chosen(&state, level), UnitKind::Dragoon as u8, "{level:?}");
    }
    // With 400 gold of Sentinels, 100 x 400 < 35 x (400 + 200) is false:
    // frontline kinds have no need. Dragoons 20, Berserkers (swarm) 26.
    give_packs(
        &mut state,
        &[
            placed(UnitKind::Sentinel, 1, 900, 1_000),
            placed(UnitKind::Sentinel, 3, 900, 1_500),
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
fn r20_32_a_pack_is_the_highest_level_or_easys_random_one() {
    // Battlefield Promotion takes a tier 1 or tier 2 pack: not the
    // Artillery, though it is at level 5. Of the levels 1, 3, 3 the first
    // at 3 is the second Sentinels, whose first unit is 3.
    let mut state = duel(3, 1_000);
    let at_level = |kind, counter, y, level| PlacedPack {
        level,
        ..placed(kind, counter, 900, y)
    };
    give_packs(
        &mut state,
        &[
            at_level(UnitKind::Sentinel, 1, 400, 1),
            at_level(UnitKind::Sentinel, 3, 800, 3),
            at_level(UnitKind::Artillery, 5, 1_200, 5),
            at_level(UnitKind::Sniper, 7, 1_600, 3),
        ],
    );
    offer_plain(&mut state, &[Card::BattlefieldPromotion]);
    for level in READERS {
        let plan = plan_at(&state, 1, level);
        assert_eq!(plan.card_pack, UnitId::from_parts(AI, 3), "{level:?}");
    }
    // Easy: d2 % 3 of the three it may name.
    for id in ids_easy_takes_on(3) {
        let index = usize::try_from(draws(id, 3, AI, 3)[2] % 3).unwrap();
        let expected = UnitId::from_parts(AI, [1, 3, 7][index]);
        assert_eq!(easy_plan(&state, id).card_pack, expected, "match {id}");
    }
}

// Drops and free copies (R20.33).

/// Covers the AI's zone with Sentinels of round 1 (90 x 40, in 8 columns
/// from x 720 and 63 rows from y 0) but for the places `free`, (column,
/// row).
fn cover_the_zone(state: &mut MatchState, free: &[(i32, i32)]) {
    let blocks: Vec<PlacedPack> = (0..63)
        .flat_map(|row| (0..8).map(move |column| (column, row)))
        .filter(|place| !free.contains(place))
        .zip(0u32..)
        .map(|((column, row), n)| {
            placed(
                UnitKind::Sentinel,
                1 + 2 * n,
                765 + 90 * column,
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
                pack: planned_wide(UnitKind::Chaff, 1, 760 + deeper(d[0]), 1_260),
                level: 1,
            }],
            packs: vec![planned_wide(
                UnitKind::Artillery,
                19,
                1_205 + deeper(d[1]),
                1_260,
            )],
            ..RoundPlan::default()
        };
        assert_eq!(plan, expected, "match {id}");
    }
}

#[test]
fn r20_33_easy_places_a_drop_by_r8_34() {
    // d0 the skip, d1 the card, d2 and d3 the position of the Chaff, wide
    // (35 x 72.5, hh = 37): x = 1,030 + d2 % 101, y = 37 + d3 % (2,520 - 74
    // + 1).
    let mut state = duel(3, 300);
    offer_plain(&mut state, &[Card::SwarmDrop]);
    for id in ids_easy_takes_on(3) {
        let d = draws(id, 3, AI, 4);
        let x = 1_030 + i32::try_from(d[2] % 101).unwrap();
        let y = 37 + i32::try_from(d[3] % 2_447).unwrap();
        let expected = planned_wide(UnitKind::Chaff, 1, x, y);
        assert_eq!(easy_plan(&state, id).drops[0].pack, expected, "match {id}");
    }
}

#[test]
fn r20_33_a_flanking_drop_is_the_rounds_one_pack_there() {
    // Rangers of theirs at y 400, alone: exposed, and the flank side is the
    // upper half (the test of R19.15). The Scouts of Recon Drop, at level
    // 2, go there, at (768, 2,442) and not rotated; the Scouts bought after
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
            pack: planned(UnitKind::Scout, 1, 768, 2_442),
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
    // Recon Drop costs 50, Forced March nothing: Hard goes for the first,
    // and "tries no other card".
    assert_eq!(plan_at(&state, 1, AiLevel::Hard).card, 0);
}

#[test]
fn r20_33_a_card_is_not_taken_when_only_one_of_its_two_drops_has_a_place() {
    // One place of 90 x 40 is free, x 720 to 810, and every kind but the
    // Echo (24 x 24, so one row of them) is banned: two fit in it. With a
    // Sniper at x 775 (765 to 785) one fits left of it, in 45, and 25 are
    // free on its right: the scan's steps of 10 from x 732 reach 792 (780
    // to 804), over the Sniper, and 802 (790 to 814), over the next pack.
    let twin = |blocker: Option<PlacedPack>| {
        let mut state = duel(5, 400);
        ban_all_but(&mut state, &[UnitKind::Echo]);
        cover_the_zone(&mut state, &[(0, 0)]);
        give_packs(&mut state, blocker.as_slice());
        offer_plain(&mut state, &[Card::TwinDrop]);
        plan_at(&state, 1, AiLevel::Hard)
    };
    assert_eq!(dropped(&twin(None)), vec![(UnitKind::Echo, 1); 2]);
    let plan = twin(Some(placed(UnitKind::Sniper, 5_000, 775, 20)));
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
    // fit in it, at x 738 and 778. With one tier 1 pack counted the round's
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
    // 300 gold and Interest for 100: 200 left, the first kind of 200.
    let mut state = duel(3, 300);
    offer_plain(&mut state, &[Card::Interest]);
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
    // Elite: half as much again, 300 for Strikers.
    let elite = |gold| {
        let kind = UnitKind::Striker;
        bought(gold, kind, Card::Elite, Some(kind))
    };
    assert_eq!((elite(299), elite(300), elite(599)), (0, 1, 1));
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

#[test]
fn r20_34_the_dearer_kind_first_reads_the_cost_of_section_12_2() {
    // With Mass-Produced Artillery costs 200, but it is worth 300: it still
    // comes before every kind of 200, and Shields (300) are out of reach.
    let mut state = duel(3, 200);
    hold(&mut state, Card::MassProduced, Some(UnitKind::Artillery));
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(kinds(&plan.packs), vec![UnitKind::Artillery]);
}

/// The AI with one pack of Sentinels from round 1 that can level, nothing
/// else to buy a pack of, and `gold`.
fn sentinels_that_can_level(gold: u32) -> MatchState {
    let mut state = duel(3, gold);
    let sentinels = PlacedPack {
        xp: 1_000_000,
        ..placed(UnitKind::Sentinel, 1, 900, 1_260)
    };
    give_packs(&mut state, &[sentinels]);
    ban_all_but(&mut state, &[]);
    state
}

#[test]
fn r20_34_levels_and_techs_are_bought_at_the_ais_prices() {
    let hard = |state: &MatchState| {
        let plan = plan_at(state, 1, AiLevel::Hard);
        (plan.levels.len(), plan.techs.len())
    };
    // A level of Sentinels costs 200, their techs 200 and 400.
    assert_eq!(hard(&sentinels_that_can_level(399)), (1, 0));
    // Field Academy: the level 100, so 300 buys it and a tech.
    let mut state = sentinels_that_can_level(300);
    hold(&mut state, Card::FieldAcademy, None);
    assert_eq!(hard(&state), (1, 1));
    // Research Grant: techs at 125 and 325 after the level's 200.
    for (gold, techs) in [(324, 0), (325, 1), (649, 1), (650, 2)] {
        let mut state = sentinels_that_can_level(gold);
        hold(&mut state, Card::ResearchGrant, None);
        assert_eq!(hard(&state), (1, techs), "{gold} gold");
    }
    // Field Research, unused: 100 less for the first tech alone.
    for (gold, techs) in [(299, 0), (300, 1), (699, 1), (700, 2)] {
        let mut state = sentinels_that_can_level(gold);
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
        give_packs(&mut state, &[placed(UnitKind::Sentinel, 1, 900, 1_260)]);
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
    // which one is owned then: the next costs 400 and the third 600.
    // Everything is banned but the AI's Sentinels, so it chooses for them.
    for (gold, techs) in [(499, 0), (500, 1), (1_099, 1), (1_100, 2)] {
        let mut state = duel(3, gold);
        give_packs(&mut state, &[placed(UnitKind::Sentinel, 1, 900, 1_260)]);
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
        offer_plain(&mut state, &[Card::RapidDeployment]);
        assert_eq!(plan_at(&state, 1, level).packs.len(), 5, "{level:?}");
    }
}

#[test]
fn r20_34_a_tech_that_cross_training_opened_is_bought_in_its_place() {
    // Range (tech 1 of section 12.3) for Artillery, which cannot normally
    // have it: it comes before Armour and Splash.
    let mut state = duel(3, 200);
    give_packs(&mut state, &[placed(UnitKind::Artillery, 1, 1_205, 1_260)]);
    ban_all_but(&mut state, &[]);
    let first_tech = |state: &MatchState| plan_at(state, 1, AiLevel::Hard).techs;
    let armour = tech(UnitKind::Artillery, Tech::ArmourBoost);
    assert_eq!(first_tech(&state), vec![armour]);
    state.player_mut(AI).unwrap().cards.push(HeldCard {
        card: Card::CrossTraining,
        kind: Some(UnitKind::Artillery),
        tech: Some(Tech::RangeBoost),
        round: 1,
        used: false,
    });
    let range = tech(UnitKind::Artillery, Tech::RangeBoost);
    assert_eq!(first_tech(&state), vec![range]);
}

#[test]
fn r20_34_the_range_read_includes_extendeds_30() {
    // Snipers read 500: row depth 110 + 400 x 5/4 = 610. With Extended 530:
    // 647 (647.5 rounded down). d0 % 31 deeper, at most depth 710, where
    // the box (hd 10) ends at the zone's back edge.
    let mut state = duel(3, 100);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    for (held, row) in [(false, 610), (true, 647)] {
        if held {
            hold(&mut state, Card::Extended, Some(UnitKind::Sniper));
        }
        for id in 1..=5 {
            let deeper = i32::try_from(draws(id, 3, AI, 1)[0] % 31).unwrap();
            let expected = planned(UnitKind::Sniper, 1, 720 + row + deeper, 1_260);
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
        ..placed(UnitKind::Echo, 1, 1_005, 1_260)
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
fn r20_34_a_dropped_kind_is_among_the_kinds_that_get_techs() {
    // Nothing can be bought, and the AI has no pack but the Chaff dropped:
    // 600 gold are Chaff's first two techs, 200 and 400 (R19.21).
    let mut state = duel(3, 600);
    ban_all_but(&mut state, &[]);
    offer_plain(&mut state, &[Card::SwarmDrop]);
    let plan = plan_at(&state, 1, AiLevel::Hard);
    assert_eq!(
        plan.techs,
        vec![
            tech(UnitKind::Chaff, Tech::HardenedFrame),
            tech(UnitKind::Chaff, Tech::Overdrive),
        ]
    );
}

#[test]
fn r20_34_easy_does_not_count_a_drop_as_the_rounds_first_pack() {
    // Swarm Drop, then the packs: before its first bought pack Easy draws
    // no "one of four" (R19.19). So with gold for a pack it always buys
    // one: 100 gold would be under the floor, 200 buys one or two Snipers.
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
    offer_plain(&mut state, &[Card::Munitions, Card::HardenedArmy]);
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
    assert!(TIER_2.iter().all(|&kind| cost(kind) == 200));
    assert_eq!(cost(UnitKind::Artillery), 300);
}
