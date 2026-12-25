//! Tests of the offer, of taking a card and of what is paid (SPECS.md rules
//! R20.2 to R20.10; AC119 to AC122 as far as `sim` holds them).

use super::offer::draw_from;
use super::{
    HeldCard, Offer, OfferedCard, can_take, card_cost, deal_offer, draw_offer, open_kinds,
};
use super::{has_offer, pool};
use crate::data::{
    Asks, Card, CardCategory, CardCost, LayoutId, Tech, UnitKind, WallLayoutId, card_row, cards,
    layout,
};
use crate::num::{Fx, Rng, Slot, UnitId, Vec2};
use crate::rules::match_state::test_support::{placed_pack, plan, planned_pack};
use crate::rules::{
    BeaconFault, LevelFault, MatchRules, MatchState, MoveFault, OwnedTech, PlanError, PlanFault,
    PlannedBeacon, PlannedDrop, PlannedMove, RoundPlan, SellFault, apply_plan, begin_round,
    check_placement_for, drops_given, new_match, new_match_with, player_for_plan, validate_plan,
};
use crate::testing::point;

mod drops;
mod gold;
mod prices;
mod veterancy;

/// A duel in `round` in which both players hold `gold` and no offer is
/// dealt yet.
fn duel(round: u32, gold: u32) -> MatchState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = round;
    for player in &mut state.players {
        player.gold = gold;
    }
    state
}

/// [`duel`] in which player 0 placed Strikers (units 1 to 3) and Chaff
/// (units 4 to 21) in round 1.
fn duel_with_packs(round: u32, gold: u32) -> MatchState {
    let mut state = duel(round, gold);
    state.players[0].packs = vec![
        placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1),
        placed_pack(UnitKind::Chaff, 0, 4, point(200, 100), 1),
    ];
    state.players[0].next_unit_counter = 22;
    state
}

/// [`duel_with_packs`] in which both players could take every card, gold
/// aside (R20.18): each has a Strikers and a Chaff pack of round 1, for
/// Drill and Battlefield Promotion, and Range at level 1 for Strikers, for
/// Mastery.
fn ready_duel(round: u32, gold: u32) -> MatchState {
    let mut state = duel_with_packs(round, gold);
    state.players[1].packs = vec![
        placed_pack(UnitKind::Striker, 1, 1, point(1_000, 480), 1),
        placed_pack(UnitKind::Chaff, 1, 4, point(1_200, 100), 1),
    ];
    state.players[1].next_unit_counter = 22;
    for player in &mut state.players {
        player.techs = vec![OwnedTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        }];
    }
    state
}

/// `plan` with an entry for every drop the cards of the player in `slot`
/// give for it (R20.14, R20.17), each placed at the first free spot of a
/// 40-unit grid over the deploy zone, with the next free unit IDs.
fn with_drops(state: &MatchState, slot: u8, plan: RoundPlan) -> RoundPlan {
    let slot = Slot(slot);
    let player = player_for_plan(state, slot, &plan).expect("step 0 accepts the plan");
    let zone = layout(state.layout)
        .seat(slot)
        .expect("a seat of the layout")
        .deploy_zone;
    let size_of = |kind: UnitKind| crate::data::pack(kind).size;
    let mut counter = plan
        .packs
        .iter()
        .map(|pack| pack.first_unit_id.counter() + size_of(pack.kind().expect("a kind")))
        .fold(player.next_unit_counter, u32::max);
    let mut others = plan.packs.clone();
    let mut filled = plan;
    for given in drops_given(state, &player, &filled.packs) {
        let centre = (0..1_000)
            .map(|step| Vec2 {
                x: zone.min.x + Fx::from_int(80 + 40 * (step % 12)),
                y: zone.min.y + Fx::from_int(40 + 40 * (step / 12)),
            })
            .find(|&centre| {
                check_placement_for(state, &player, &others, given.kind, centre, false).is_ok()
            })
            .expect("a free spot");
        let pack = planned_pack(given.kind, slot.0, counter, centre);
        counter += size_of(given.kind);
        others.push(pack);
        filled.drops.push(PlannedDrop {
            pack,
            level: given.level,
        });
    }
    filled
}

fn offered(card: Card) -> OfferedCard {
    OfferedCard { card, kind: None }
}

fn offered_with(card: Card, kind: UnitKind) -> OfferedCard {
    OfferedCard {
        card,
        kind: Some(kind),
    }
}

/// `state` with a hand-made offer of `cards`: a test of taking a card names
/// its offer, as a worked example gives its survivors.
fn with_offer(mut state: MatchState, cards: &[OfferedCard]) -> MatchState {
    state.offer = Some(Offer {
        cards: cards.to_vec(),
        wild_kinds: Vec::new(),
    });
    state
}

fn held(card: Card, kind: Option<UnitKind>, round: u32) -> HeldCard {
    HeldCard {
        card,
        kind,
        tech: None,
        round,
        used: false,
    }
}

/// A plan that takes the card at `position` and nothing else.
fn taking(position: u8) -> RoundPlan {
    RoundPlan {
        card: position,
        ..RoundPlan::default()
    }
}

fn rejected(fault: PlanFault) -> Result<u32, PlanError> {
    Err(PlanError { fault, index: None })
}

fn no_wild(_: Slot) -> u64 {
    0
}

// ---------------------------------------------------------------------
// R20.1, R20.2: when there is an offer
// ---------------------------------------------------------------------

#[test]
fn r20_2_there_is_no_offer_in_round_1_and_one_in_every_round_from_2() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    assert!(!has_offer(&state));
    deal_offer(&mut state, 7, no_wild);
    assert_eq!(state.offer, None);
    for round in 2..=9 {
        begin_round(&mut state);
        assert_eq!(state.offer, None, "a new round starts without an offer");
        assert_eq!(state.round, round);
        assert!(has_offer(&state));
        deal_offer(&mut state, u64::from(round), no_wild);
        let offer = state.offer.as_ref().expect("an offer from round 2 on");
        assert_eq!(offer.cards.len(), 4, "round {round}");
    }
}

#[test]
fn r20_1_with_the_setting_off_no_round_has_an_offer() {
    let rules = MatchRules {
        cards: false,
        ..MatchRules::standard()
    };
    let mut state = new_match_with(LayoutId::Duel, WallLayoutId::NONE, rules);
    for _ in 0..6 {
        begin_round(&mut state);
        assert!(!has_offer(&state));
        deal_offer(&mut state, 99, no_wild);
        assert_eq!(state.offer, None);
    }
    assert!(MatchRules::standard().cards, "R20.1: starting at on");
}

// ---------------------------------------------------------------------
// R20.3: the pool
// ---------------------------------------------------------------------

#[test]
fn ac121_a_card_is_in_no_pool_before_its_first_round() {
    for round in 1..=9 {
        let state = ready_duel(round, 0);
        let pool = pool(&state);
        for row in cards() {
            // Every kind is unbanned, and both players have a tier 1 and a
            // tier 2 pack and a tech with levels, so only the first round
            // and the open kinds decide.
            if row.first_round > round {
                assert!(
                    !pool.contains(&row.card),
                    "{} in round {round}",
                    row.identifier
                );
            } else if !row.is_template() {
                assert!(
                    pool.contains(&row.card),
                    "{} in round {round}",
                    row.identifier
                );
            }
        }
        // The pool is in the order of section 12.17.
        assert!(pool.windows(2).all(|pair| pair[0] < pair[1]));
    }
    // "2 for a free card or one of 50, 3 for 100, 5 for 200 and 7 for 300":
    // one card of every cost step.
    let first_seen = |card: Card| {
        (1..=9)
            .find(|&round| pool(&duel_with_packs(round, 0)).contains(&card))
            .expect("in a pool by round 9")
    };
    assert_eq!(first_seen(Card::SwarmDrop), 2);
    assert_eq!(first_seen(Card::ReconDrop), 2);
    assert_eq!(first_seen(Card::LineDrop), 3);
    assert_eq!(first_seen(Card::TwinDrop), 5);
    assert_eq!(first_seen(Card::EliteDrop), 7);
    assert_eq!(first_seen(Card::StandardizedManufacturing), 5);
}

#[test]
fn r20_3_the_pool_of_round_2_with_no_packs_placed_holds_no_template() {
    // No kind is open to a template while nobody has placed a pack, and
    // there is no pack to drill (R20.18).
    let pool = pool(&duel(2, 0));
    let expected: Vec<Card> = cards()
        .iter()
        .filter(|row| row.first_round <= 2 && !row.is_template())
        .map(|row| row.card)
        .filter(|&card| card != Card::Drill)
        .collect();
    assert_eq!(pool, expected);
    // Corrosive Darts left it for round 5 (A249); seven variants and War
    // College came to round 2 (A255): Flame Lance, Concussive Blows, Frost
    // Bolts, Shock Hammer, Cryo Rounds, Hunter's Mark and Static Barrier.
    // So: four drops, three deployment cards, three army-wide cards, nine
    // variants, Field Research and War College.
    assert_eq!(pool.len(), 21);
}

#[test]
fn r20_3_consolation_fund_is_in_no_pool_of_a_free_for_all() {
    // "Consolation Fund is left out in a free-for-all, where it gives
    // nothing"; a duel and a round robin offer it from round 3.
    for layout in [LayoutId::Duel, LayoutId::Ffa4, LayoutId::Rr8] {
        let mut state = new_match(layout, WallLayoutId::NONE);
        state.round = 3;
        assert_eq!(
            pool(&state).contains(&Card::ConsolationFund),
            layout != LayoutId::Ffa4,
            "{layout:?}"
        );
    }
}

#[test]
fn ac121_a_card_that_names_a_banned_kind_is_in_no_pool() {
    let mut state = duel_with_packs(9, 0);
    state.banned = vec![UnitKind::Chaff, UnitKind::Sniper, UnitKind::Echo];
    let pool = pool(&state);
    for banned in [
        Card::SwarmDrop,
        Card::ToxicSwarm,
        Card::MarksmanDrop,
        Card::HuntersMark,
    ] {
        assert!(!pool.contains(&banned), "{banned:?}");
    }
    assert!(!pool.contains(&Card::ToxicPulse), "the Echo's variant");
    // The other cards that name a kind stay.
    for kept in [
        Card::SkirmishDrop,
        Card::ReconDrop,
        Card::FrostBolts,
        Card::ToxicCanisters,
    ] {
        assert!(pool.contains(&kept), "{kept:?}");
    }
    // Over many seeds no offer holds one of them.
    for seed in 0..500 {
        let offer = draw_offer(&state, seed, no_wild);
        assert!(offer.cards.iter().all(|offered| {
            !matches!(
                offered.card,
                Card::SwarmDrop
                    | Card::ToxicSwarm
                    | Card::MarksmanDrop
                    | Card::HuntersMark
                    | Card::ToxicPulse
            )
        }));
        // A banned kind is open to no template either.
        assert!(
            offer
                .cards
                .iter()
                .all(|offered| offered.kind != Some(UnitKind::Chaff))
        );
    }
}

#[test]
fn r20_3_a_card_that_needs_a_tier_is_left_out_when_the_whole_tier_is_banned() {
    let mut state = duel_with_packs(9, 0);
    // Tier 3 is the Artillery, the Shield and the Summoner.
    state.banned = vec![UnitKind::Artillery, UnitKind::Shield];
    assert!(pool(&state).contains(&Card::HeavyDrop));
    state.banned.push(UnitKind::Summoner);
    let without_tier_3 = pool(&state);
    assert!(!without_tier_3.contains(&Card::HeavyDrop));
    assert!(without_tier_3.contains(&Card::LineDrop));
    assert!(without_tier_3.contains(&Card::SurplusStock));

    // Tier 1: Chaff, Skirmisher, Scout, Sniper.
    state.banned = vec![
        UnitKind::Scout,
        UnitKind::Chaff,
        UnitKind::Sniper,
        UnitKind::Skirmisher,
    ];
    let without_tier_1 = pool(&state);
    assert!(!without_tier_1.contains(&Card::SurplusStock));
    assert!(!without_tier_1.contains(&Card::BulkOrder));
    assert!(without_tier_1.contains(&Card::HeavyDrop));

    // Tier 2: the nine kinds that cost 200.
    state.banned = UnitKind::ALL
        .into_iter()
        .filter(|&kind| crate::data::pack(kind).tier == 2)
        .collect();
    let without_tier_2 = pool(&state);
    for card in [
        Card::WildDrop,
        Card::LineDrop,
        Card::TwinDrop,
        Card::VeteranDrop,
        Card::EliteDrop,
    ] {
        assert!(!without_tier_2.contains(&card), "{card:?}");
    }
    assert!(without_tier_2.contains(&Card::HeavyDrop));
}

#[test]
fn r20_3_a_card_that_is_not_repeatable_leaves_the_pool_once_any_player_holds_it() {
    let mut state = duel_with_packs(5, 0);
    assert!(pool(&state).contains(&Card::SupplyLine));
    assert!(pool(&state).contains(&Card::SwarmDrop));
    // Q439: "Once any player holds it, it is offered to nobody again."
    state.players[1].cards = vec![
        held(Card::SupplyLine, None, 3),
        held(Card::SwarmDrop, None, 3),
    ];
    let pool_after = pool(&state);
    assert!(!pool_after.contains(&Card::SupplyLine));
    // Swarm Drop is repeatable ("Again: yes").
    assert!(pool_after.contains(&Card::SwarmDrop));
    // A player who is out still holds it.
    state.players[1].out = true;
    assert!(!pool(&state).contains(&Card::SupplyLine));
}

// ---------------------------------------------------------------------
// R20.5: template cards
// ---------------------------------------------------------------------

#[test]
fn r20_5_a_kind_is_open_when_a_player_who_is_not_out_has_placed_a_pack_of_it() {
    let mut state = duel_with_packs(3, 0);
    // Player 0 holds Strikers and Chaff; player 1 a Sentinels pack.
    state.players[1].packs = vec![placed_pack(UnitKind::Sentinel, 1, 1, point(1_200, 480), 1)];
    assert_eq!(
        open_kinds(&state, Card::Reinforced),
        [UnitKind::Striker, UnitKind::Sentinel, UnitKind::Chaff],
        "in the order of section 12.1"
    );
    // "ranged kinds but the Sniper, the Seeder, the Dragoon and the
    // Artillery": the Striker alone; "melee kinds": the Sentinel and the
    // Chaff; "has armour": the Sentinel alone; "tier 2 and tier 3 kinds":
    // not the Chaff.
    assert_eq!(open_kinds(&state, Card::Extended), [UnitKind::Striker]);
    assert_eq!(
        open_kinds(&state, Card::Swift),
        [UnitKind::Sentinel, UnitKind::Chaff]
    );
    assert_eq!(open_kinds(&state, Card::Plated), [UnitKind::Sentinel]);
    assert_eq!(
        open_kinds(&state, Card::MassProduced),
        [UnitKind::Striker, UnitKind::Sentinel]
    );
    // A banned kind is not open.
    state.banned = vec![UnitKind::Striker];
    assert_eq!(
        open_kinds(&state, Card::Reinforced),
        [UnitKind::Sentinel, UnitKind::Chaff]
    );
    assert_eq!(open_kinds(&state, Card::Extended), []);
    // "a template card ... is left out when no kind is open to it".
    assert!(!pool(&state).contains(&Card::Extended));
    assert!(pool(&state).contains(&Card::Reinforced));
    // The packs of a player who is out open nothing.
    state.players[1].out = true;
    assert_eq!(open_kinds(&state, Card::Reinforced), [UnitKind::Chaff]);
    assert_eq!(open_kinds(&state, Card::Plated), []);
    // A card that is no template has no kinds.
    assert_eq!(open_kinds(&state, Card::SupplyLine), []);
}

#[test]
fn r20_7_a_template_leaves_the_pool_only_with_the_kind_it_is_held_with() {
    // P65.3: Improved Rangers held: Improved is offered again, with
    // another kind.
    let mut state = duel_with_packs(4, 0);
    state.players[0]
        .packs
        .push(placed_pack(UnitKind::Ranger, 0, 22, point(400, 300), 2));
    assert_eq!(
        open_kinds(&state, Card::Improved),
        [UnitKind::Striker, UnitKind::Ranger, UnitKind::Chaff]
    );
    state.players[1].cards = vec![held(Card::Improved, Some(UnitKind::Ranger), 3)];
    assert_eq!(
        open_kinds(&state, Card::Improved),
        [UnitKind::Striker, UnitKind::Chaff]
    );
    assert!(pool(&state).contains(&Card::Improved));
    // Another template is still open to Rangers.
    assert!(open_kinds(&state, Card::Reinforced).contains(&UnitKind::Ranger));
    // Held with every open kind, the card leaves the pool.
    state.players[1].cards.extend([
        held(Card::Improved, Some(UnitKind::Striker), 3),
        held(Card::Improved, Some(UnitKind::Chaff), 3),
    ]);
    assert!(!pool(&state).contains(&Card::Improved));
}

// ---------------------------------------------------------------------
// R20.4: the draw
// ---------------------------------------------------------------------

/// R20.4 and R20.5 as the rules say them, step by step, from the pool and
/// the generator: what [`draw_offer`] must give.
fn drawn_by_hand(state: &MatchState, seed: u64) -> Vec<OfferedCard> {
    let mut rng = Rng::from_seed(seed);
    let mut pool = pool(state);
    let mut drawn = Vec::new();
    for _ in 0..4 {
        if pool.is_empty() {
            break;
        }
        let n = u64::try_from(pool.len()).expect("a small pool");
        let index = usize::try_from(rng.next_u64() % n).expect("below the pool's length");
        let card = pool.remove(index);
        let open = open_kinds(state, card);
        let kind = if open.is_empty() {
            None
        } else {
            let n = u64::try_from(open.len()).expect("at most 15 kinds");
            Some(open[usize::try_from(rng.next_u64() % n).expect("below 15")])
        };
        drawn.push(OfferedCard { card, kind });
    }
    drawn
}

#[test]
fn r20_4_four_cards_are_picked_from_the_pool_in_table_order_and_leave_it() {
    let state = duel_with_packs(7, 0);
    for seed in [0, 1, 2, 0xDEAD_BEEF, u64::MAX] {
        let offer = draw_offer(&state, seed, no_wild);
        assert_eq!(offer.cards, drawn_by_hand(&state, seed), "seed {seed}");
        assert_eq!(offer.cards.len(), 4);
        // No card twice: each "leaves the pool".
        for (index, one) in offer.cards.iter().enumerate() {
            assert!(
                offer.cards[..index]
                    .iter()
                    .all(|other| other.card != one.card)
            );
        }
        // The same seed gives the same offer.
        assert_eq!(draw_offer(&state, seed, no_wild), offer);
    }
    assert_ne!(
        draw_offer(&state, 1, no_wild).cards,
        draw_offer(&state, 2, no_wild).cards
    );
}

#[test]
fn r20_4_the_first_card_is_the_one_at_the_first_value_modulo_the_pools_length() {
    // Round 2, no packs: the pool is the 21 cards of first round 2 that are
    // no template and need no pack, and the first card is at `next value %
    // 21`.
    let state = duel(2, 0);
    let pool = pool(&state);
    assert_eq!(pool.len(), 21);
    for seed in 0..50u64 {
        let first = Rng::from_seed(seed).next_u64() % 21;
        let offer = draw_offer(&state, seed, no_wild);
        assert_eq!(
            offer.cards[0],
            offered(pool[usize::try_from(first).expect("below 21")]),
            "seed {seed}"
        );
    }
}

#[test]
fn r20_5_a_templates_kind_is_drawn_straight_after_the_card() {
    let state = duel_with_packs(7, 0);
    let mut templates = 0;
    for seed in 0..200 {
        for card in draw_offer(&state, seed, no_wild).cards {
            let open = open_kinds(&state, card.card);
            match card.kind {
                Some(kind) => {
                    templates += 1;
                    assert!(open.contains(&kind));
                }
                None => assert!(open.is_empty(), "{:?} has no kind", card.card),
            }
        }
    }
    assert!(templates > 50, "templates are drawn: {templates}");
}

#[test]
fn ac121_over_1000_seeds_every_card_of_the_pool_is_drawn() {
    let state = ready_duel(7, 0);
    let pool = pool(&state);
    // Every non-template card, and the templates open to Strikers or Chaff.
    assert!(pool.len() > 60, "{}", pool.len());
    let mut seen = [false; Card::COUNT + 1];
    for seed in 0..1_000 {
        for offered in draw_offer(&state, seed, no_wild).cards {
            seen[usize::from(offered.card.number())] = true;
        }
    }
    for card in &pool {
        assert!(seen[usize::from(card.number())], "{card:?} was never drawn");
    }
    // And nothing outside the pool.
    for card in Card::ALL {
        if !pool.contains(&card) {
            assert!(!seen[usize::from(card.number())], "{card:?}");
        }
    }
}

#[test]
fn r20_3_the_smallest_pool_is_the_repeatable_cards_that_name_no_kind() {
    // Round 2, with every card that is not repeatable held by a player
    // since round 1 and every kind banned: the pool keeps Rapid
    // Deployment, Redeploy, Field Research and Drill, which are
    // repeatable and name no kind (section 8.9, "An empty pool"). Without
    // a pack of an earlier round Drill is out too (R20.18), and the three
    // left are offered whole.
    let mut state = duel(2, 0);
    state.players[1].cards = cards()
        .iter()
        .filter(|row| !row.repeatable)
        .map(|row| held(row.card, None, 1))
        .collect();
    // With Chaff and Skirmishers free the two repeatable drops that name
    // them are in it too.
    assert_eq!(
        pool(&state),
        [
            Card::SwarmDrop,
            Card::SkirmishDrop,
            Card::RapidDeployment,
            Card::Redeploy,
            Card::FieldResearch
        ]
    );
    state.banned = UnitKind::ALL.to_vec();
    for (player, theirs) in state.players.iter_mut().zip(ready_duel(2, 0).players) {
        player.packs = theirs.packs;
    }
    let four = [
        Card::RapidDeployment,
        Card::Redeploy,
        Card::FieldResearch,
        Card::Drill,
    ];
    assert_eq!(pool(&state), four);
    // From round 3 Extra Deployment, the fifth of their sort, joins them.
    for round in 3..=9 {
        state.round = round;
        assert_eq!(
            pool(&state),
            [
                Card::RapidDeployment,
                Card::Redeploy,
                Card::ExtraDeployment,
                Card::FieldResearch,
                Card::Drill
            ],
            "round {round}"
        );
    }
    // A pool of exactly four is offered whole, in the order drawn.
    state.round = 2;
    for seed in 0..20 {
        let offer = draw_offer(&state, seed, no_wild);
        let mut drawn: Vec<Card> = offer.cards.iter().map(|offered| offered.card).collect();
        drawn.sort_unstable();
        assert_eq!(drawn, four, "all four, in the order drawn");
    }
    state.players[1].packs.clear();
    assert_eq!(pool(&state), four[..3], "player 1 has no pack to drill");
    assert_eq!(draw_offer(&state, 0, no_wild).cards.len(), 3);
}

#[test]
fn r20_4_a_pool_of_fewer_than_four_cards_is_offered_whole() {
    // The draw is handed a pool with a template among its three cards,
    // which no match state has (the test above).
    let state = duel_with_packs(2, 0);
    let three = vec![Card::ReconDrop, Card::Reinforced, Card::ForcedMarch];
    let mut orders = Vec::new();
    for seed in 0..40 {
        let offer = draw_from(&state, three.clone(), seed, no_wild);
        assert_eq!(offer.cards.len(), 3, "seed {seed}");
        let order: Vec<Card> = offer.cards.iter().map(|offered| offered.card).collect();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, three, "each card once");
        // The first card is the one at the first value modulo three, as
        // from any pool.
        let first = usize::try_from(Rng::from_seed(seed).next_u64() % 3).unwrap();
        assert_eq!(order[0], three[first], "seed {seed}");
        // The template still has its kind drawn with it.
        for offered in &offer.cards {
            assert_eq!(
                offered.kind.is_some(),
                offered.card == Card::Reinforced,
                "{offered:?}"
            );
        }
        if !orders.contains(&order) {
            orders.push(order);
        }
    }
    assert_eq!(
        orders.len(),
        6,
        "every order of three is drawn by some seed"
    );
    // Fewer still: two, one, none.
    assert_eq!(
        draw_from(&state, three[..2].to_vec(), 7, no_wild)
            .cards
            .len(),
        2
    );
    assert_eq!(
        draw_from(&state, vec![Card::ForcedMarch], 7, no_wild).cards,
        [offered(Card::ForcedMarch)]
    );
    assert_eq!(draw_from(&state, Vec::new(), 7, no_wild), Offer::default());
    // And the offer of a round is the draw from its pool.
    assert_eq!(
        draw_offer(&state, 7, no_wild),
        draw_from(&state, pool(&state), 7, no_wild)
    );
}

#[test]
fn r20_4_the_offer_follows_from_the_pool_and_the_seed_and_from_nothing_else() {
    // "Every client works the offer out itself: nothing of it is sent":
    // the draw reads the pool and the seed. Gold, life points and where a
    // pack stands do not change it; the seed does.
    let state = duel_with_packs(4, 300);
    let offer = draw_offer(&state, 0x1234_5678, no_wild);
    assert_eq!(offer.cards.len(), 4);
    let mut richer = state.clone();
    richer.players[0].gold = 9_000;
    richer.players[1].lp = 1;
    richer.players[0].packs[0].centre = point(300, 300);
    assert_eq!(pool(&richer), pool(&state));
    assert_eq!(draw_offer(&richer, 0x1234_5678, no_wild), offer);
    let others = (0..50u64)
        .filter(|&seed| draw_offer(&state, seed, no_wild) != offer)
        .count();
    assert!(others >= 49, "another seed gives another offer: {others}");
    // That the clients of a live match hold the same offer, and a replay
    // of its file too (AC119), is tested where there are clients:
    // `session`'s tests `leavers` and `match_flow`.
}

#[test]
fn r20_4_every_player_is_offered_the_same_four_a_position_names_one_card_for_all() {
    // "Every player of the match is offered the same four (A203)": the
    // match state holds one offer, and position n of a plan's `card` is
    // the same card whoever names it. A free-for-all of four, with an
    // offer whose cards all ask for nothing.
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    state.round = 3;
    for player in &mut state.players {
        player.gold = 1_000;
    }
    let asks_nothing = |offer: &Offer| {
        offer
            .cards
            .iter()
            .all(|offered| card_row(offered.card).asks == Asks::NONE)
    };
    let seed = (0..1_000u64)
        .find(|&seed| asks_nothing(&draw_offer(&state, seed, no_wild)))
        .expect("a seed whose four cards ask for nothing");
    deal_offer(&mut state, seed, |slot| u64::from(slot.0));
    let offer = state.offer.clone().expect("round 3 has an offer");
    assert_eq!(offer.cards.len(), 4);
    for position in 1..=4u8 {
        let offered = offer.at(position).expect("four cards");
        // All four players take the card at this position in the same
        // round (R20.7), each from the one offer.
        let mut taken = state.clone();
        for slot in 0..4u8 {
            let plan = with_drops(&taken, slot, taking(position));
            apply_plan(&mut taken, Slot(slot), &plan).expect("a valid plan");
        }
        for player in &taken.players {
            let held: Vec<Card> = player.cards.iter().map(|held| held.card).collect();
            assert_eq!(held, [offered.card], "slot {:?}", player.slot);
            if offered.card != Card::WildDrop {
                assert_eq!(player.cards[0].kind, offered.kind);
            }
        }
    }
}

#[test]
fn r20_15_wild_drops_kind_is_picked_for_each_player_with_their_own_seed() {
    let state = duel_with_packs(3, 0);
    // A seed whose offer holds Wild Drop.
    let seed = (0..10_000u64)
        .find(|&seed| {
            draw_offer(&state, seed, no_wild)
                .cards
                .iter()
                .any(|offered| offered.card == Card::WildDrop)
        })
        .expect("Wild Drop is drawn by some seed");
    let wild_seed = |slot: Slot| 1_000 + u64::from(slot.0);
    let offer = draw_offer(&state, seed, wild_seed);
    // "one of the tier 2 kinds that are not banned, in the order of
    // section 12.1".
    let tier_2 = [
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
    let expected = |slot: u8| {
        let value = Rng::from_seed(1_000 + u64::from(slot)).next_u64() % 9;
        tier_2[usize::try_from(value).expect("below 9")]
    };
    assert_eq!(
        offer.wild_kinds,
        [(Slot(0), expected(0)), (Slot(1), expected(1))]
    );
    assert_eq!(offer.wild_kind(Slot(1)), Some(expected(1)));
    assert_eq!(offer.wild_kind(Slot(5)), None);
    // The card itself is offered without a kind: "The offer shows each
    // player their own kind."
    assert!(offer.cards.contains(&offered(Card::WildDrop)));

    // An offer without Wild Drop holds no such kinds.
    let other = (0..10_000u64)
        .map(|seed| draw_offer(&state, seed, wild_seed))
        .find(|offer| {
            offer
                .cards
                .iter()
                .all(|offered| offered.card != Card::WildDrop)
        })
        .expect("some offer has no Wild Drop");
    assert_eq!(other.wild_kinds, []);
}

// ---------------------------------------------------------------------
// R20.6, R20.8, R20.10 step 0a: taking a card, or skipping
// ---------------------------------------------------------------------

#[test]
fn r20_8_in_a_round_with_no_offer_every_card_field_must_hold_none() {
    for state in [duel_with_packs(1, 500), {
        // The setting off, in a later round.
        let mut off = duel_with_packs(4, 500);
        off.rules.cards = false;
        off
    }] {
        assert_eq!(state.offer, None);
        // "`card` 0 is then not a skip and gives no gold."
        assert_eq!(
            validate_plan(&state, Slot(0), &RoundPlan::default()),
            Ok(500)
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &taking(1)),
            rejected(PlanFault::Card)
        );
        let with = |change: fn(&mut RoundPlan)| {
            let mut plan = RoundPlan::default();
            change(&mut plan);
            validate_plan(&state, Slot(0), &plan)
        };
        assert_eq!(with(|plan| plan.card_kind = 0), rejected(PlanFault::Card));
        assert_eq!(with(|plan| plan.card_tech = 1), rejected(PlanFault::Card));
        assert_eq!(
            with(|plan| plan.card_pack = UnitId(1)),
            rejected(PlanFault::Card)
        );
    }
}

#[test]
fn ac120_a_plan_that_takes_no_card_gains_50_gold() {
    let state = with_offer(duel_with_packs(2, 500), &[offered(Card::ForcedMarch)]);
    assert_eq!(
        validate_plan(&state, Slot(0), &RoundPlan::default()),
        Ok(550)
    );
    // "the skip's 50 ... included": it can be spent in the same plan.
    let mut state = with_offer(duel_with_packs(2, 150), &[offered(Card::ForcedMarch)]);
    let strikers = plan(
        &[planned_pack(UnitKind::Striker, 0, 22, point(400, 300))],
        &[],
    );
    assert_eq!(validate_plan(&state, Slot(0), &strikers), Ok(0));
    assert_eq!(apply_plan(&mut state, Slot(0), &strikers), Ok(0));
    assert_eq!(state.players[0].gold, 0);
    assert_eq!(state.players[0].cards, []);
    // A skip chooses nothing.
    let choosing = RoundPlan {
        card_kind: UnitKind::Striker as u8,
        ..RoundPlan::default()
    };
    assert_eq!(
        validate_plan(&state, Slot(1), &choosing),
        rejected(PlanFault::Card)
    );
}

#[test]
fn ac120_a_plan_that_takes_a_card_pays_its_cost_and_holds_it() {
    let offer = [
        offered(Card::ForcedMarch),  // free
        offered(Card::DrilledCrews), // 50
        offered(Card::SupplyLine),   // 100
        offered(Card::HardenedArmy), // 200
    ];
    for (position, cost) in [(1u8, 0u32), (2, 50), (3, 100), (4, 200)] {
        let mut state = with_offer(duel_with_packs(5, 500), &offer);
        assert_eq!(
            validate_plan(&state, Slot(0), &taking(position)),
            Ok(500 - cost),
            "no skip gold with a card"
        );
        assert_eq!(
            apply_plan(&mut state, Slot(0), &taking(position)),
            Ok(500 - cost)
        );
        let card = offer[usize::from(position) - 1].card;
        assert_eq!(state.players[0].cards, [held(card, None, 5)]);
        assert_eq!(state.players[0].gold, 500 - cost);
        // The other player holds nothing and the offer stands.
        assert_eq!(state.players[1].cards, []);
        assert_eq!(state.offer.as_ref().map(|offer| offer.cards.len()), Some(4));
    }
}

#[test]
fn r8_22_step_5_the_cards_cost_is_added_to_the_plans() {
    // 300 gold: War Chest costs 300, a Sniper pack 100.
    let state = with_offer(duel_with_packs(3, 300), &[offered(Card::WarChest)]);
    assert_eq!(validate_plan(&state, Slot(0), &taking(1)), Ok(0));
    let mut both = plan(
        &[planned_pack(UnitKind::Sniper, 0, 22, point(300, 300))],
        &[],
    );
    both.card = 1;
    assert_eq!(
        validate_plan(&state, Slot(0), &both),
        rejected(PlanFault::Gold)
    );
    // With a skip the pack is paid for, with 50 on top.
    both.card = 0;
    assert_eq!(validate_plan(&state, Slot(0), &both), Ok(250));
    // One gold short of the card alone.
    let short = with_offer(duel_with_packs(3, 299), &[offered(Card::WarChest)]);
    assert_eq!(
        validate_plan(&short, Slot(0), &taking(1)),
        rejected(PlanFault::Gold)
    );
}

#[test]
fn r20_10_step_0a_card_is_no_more_than_the_offers_length() {
    let state = with_offer(
        duel_with_packs(2, 500),
        &[offered(Card::ForcedMarch), offered(Card::OpeningVolley)],
    );
    assert!(validate_plan(&state, Slot(0), &taking(2)).is_ok());
    for position in [3, 4, 5, 72, 255] {
        assert_eq!(
            validate_plan(&state, Slot(0), &taking(position)),
            rejected(PlanFault::Card),
            "position {position}"
        );
    }
    // Section 8.9, "An empty pool": an offer that holds no card is still
    // an offer: a skip gives 50.
    let empty = with_offer(duel_with_packs(2, 500), &[]);
    assert_eq!(
        validate_plan(&empty, Slot(0), &RoundPlan::default()),
        Ok(550)
    );
    assert_eq!(
        validate_plan(&empty, Slot(0), &taking(1)),
        rejected(PlanFault::Card)
    );
}

#[test]
fn ac120_a_card_that_cannot_be_taken_is_rejected_with_the_reason_card() {
    // Supply Line is not repeatable, and player 1 has held it since round
    // 3: it is in no drawn offer any more, and a plan that names it in a
    // hand-made one is rejected.
    let mut state = with_offer(duel_with_packs(5, 500), &[offered(Card::SupplyLine)]);
    state.players[1].cards = vec![held(Card::SupplyLine, None, 3)];
    assert!(!can_take(
        &state,
        &state.players[0],
        &offered(Card::SupplyLine)
    ));
    assert_eq!(
        validate_plan(&state, Slot(0), &taking(1)),
        rejected(PlanFault::Card)
    );
    // The step comes before every other: a fourth pack is not looked at.
    let mut too_many = taking(1);
    too_many.packs = vec![planned_pack(UnitKind::Sniper, 0, 22, point(300, 300)); 4];
    assert_eq!(
        validate_plan(&state, Slot(0), &too_many),
        rejected(PlanFault::Card)
    );
}

#[test]
fn r20_7_two_players_may_take_the_same_card_in_the_same_round() {
    let mut state = with_offer(duel_with_packs(3, 500), &[offered(Card::SupplyLine)]);
    assert_eq!(apply_plan(&mut state, Slot(0), &taking(1)), Ok(400));
    // Player 1's plan is checked after player 0's was applied (R7.9).
    assert_eq!(apply_plan(&mut state, Slot(1), &taking(1)), Ok(400));
    assert_eq!(state.players[0].cards, [held(Card::SupplyLine, None, 3)]);
    assert_eq!(state.players[1].cards, [held(Card::SupplyLine, None, 3)]);
    // From the next round on it is offered to nobody.
    begin_round(&mut state);
    assert!(!pool(&state).contains(&Card::SupplyLine));
}

#[test]
fn r20_7_a_repeatable_card_is_held_once_for_each_time_it_was_taken() {
    let mut state = with_offer(duel_with_packs(3, 500), &[offered(Card::ExtraDeployment)]);
    assert_eq!(apply_plan(&mut state, Slot(0), &taking(1)), Ok(400));
    state.round = 4;
    assert!(can_take(
        &state,
        &state.players[0],
        &offered(Card::ExtraDeployment)
    ));
    assert_eq!(apply_plan(&mut state, Slot(0), &taking(1)), Ok(300));
    assert_eq!(
        state.players[0].cards,
        [
            held(Card::ExtraDeployment, None, 3),
            held(Card::ExtraDeployment, None, 4)
        ],
        "in the order taken"
    );
}

#[test]
fn r20_10_step_0a_the_choices_hold_what_the_cards_row_asks_for_and_none_otherwise() {
    let offer = [
        offered(Card::ForcedMarch), // asks for nothing
        offered(Card::LineDrop),    // a kind
        offered(Card::Prototype),   // a kind and a tech
        offered(Card::Drill),       // a pack
    ];
    let state = with_offer(duel_with_packs(3, 1_000), &offer);
    let check = |card: u8, kind: u8, tech: u8, pack: u32| {
        let plan = RoundPlan {
            card,
            card_kind: kind,
            card_tech: tech,
            card_pack: UnitId(pack),
            ..RoundPlan::default()
        };
        if player_for_plan(&state, Slot(0), &plan).is_err() {
            return false;
        }
        let plan = with_drops(&state, 0, plan);
        assert!(validate_plan(&state, Slot(0), &plan).is_ok());
        true
    };
    let striker = UnitKind::Striker as u8;
    let range = Tech::RangeBoost as u8;
    // Nothing asked: every choice is "none".
    assert!(check(1, 255, 255, 0));
    assert!(!check(1, striker, 255, 0));
    assert!(!check(1, 255, range, 0));
    assert!(!check(1, 255, 255, 1));
    // A kind: one that can be bought, of the tier the card names (Line Drop
    // tier 1, the Summoner tier 3), and nothing else.
    assert!(check(2, striker, 255, 0));
    assert!(!check(2, 255, 255, 0));
    assert!(!check(2, UnitKind::Summoner as u8, 255, 0));
    assert!(!check(2, UnitKind::Thrall as u8, 255, 0));
    assert!(!check(2, 17, 255, 0));
    assert!(!check(2, striker, range, 0));
    assert!(!check(2, striker, 255, 1));
    // A kind and a tech: both, with numbers that exist.
    assert!(check(3, striker, range, 0));
    assert!(!check(3, striker, 255, 0));
    assert!(!check(3, 255, range, 0));
    assert!(!check(3, striker, 0, 0));
    // Tech 47 is the Bruiser's last, 48 to 52 are the Summoner's, and 52 is
    // the last of all (section 12.3).
    let (bruiser, summoner) = (UnitKind::Bruiser as u8, UnitKind::Summoner as u8);
    assert!(check(3, bruiser, 47, 0));
    assert!(!check(3, bruiser, 48, 0));
    for own in 48..=52 {
        assert!(check(3, summoner, own, 0), "{own}");
    }
    assert!(!check(3, summoner, 53, 0));
    // A pack: one the player placed in an earlier round.
    assert!(check(4, 255, 255, 1));
    assert!(check(4, 255, 255, 4));
    assert!(!check(4, 255, 255, 0));
    assert!(!check(4, 255, 255, 2), "unit 2 is no pack's first unit");
    assert!(!check(4, 255, 255, 22), "no such pack");
    assert!(!check(4, striker, 255, 1));
}

#[test]
fn r20_7_a_held_card_records_its_kind_and_its_tech() {
    let offer = [
        offered_with(Card::Improved, UnitKind::Ranger), // a template's kind
        offered(Card::LineDrop),                        // the kind chosen
        offered(Card::Prototype),                       // a kind and a tech
        offered(Card::WildDrop),                        // the kind drawn
    ];
    let mut state = with_offer(duel_with_packs(3, 1_000), &offer);
    if let Some(offer) = &mut state.offer {
        offer.wild_kinds = vec![(Slot(0), UnitKind::Bruiser), (Slot(1), UnitKind::Echo)];
    }
    let held_after = |plan: RoundPlan, slot: u8| {
        let mut state = state.clone();
        let plan = with_drops(&state, slot, plan);
        apply_plan(&mut state, Slot(slot), &plan).expect("the card can be taken");
        state.players[usize::from(slot)].cards[0]
    };
    assert_eq!(
        held_after(taking(1), 0),
        held(Card::Improved, Some(UnitKind::Ranger), 3)
    );
    let line_drop = RoundPlan {
        card_kind: UnitKind::Sentinel as u8,
        ..taking(2)
    };
    assert_eq!(
        held_after(line_drop, 0),
        held(Card::LineDrop, Some(UnitKind::Sentinel), 3)
    );
    let prototype = RoundPlan {
        card_kind: UnitKind::Striker as u8,
        card_tech: Tech::RangeBoost as u8,
        ..taking(3)
    };
    assert_eq!(
        held_after(prototype, 0),
        HeldCard {
            tech: Some(Tech::RangeBoost),
            ..held(Card::Prototype, Some(UnitKind::Striker), 3)
        }
    );
    // Each player holds Wild Drop with their own kind.
    assert_eq!(
        held_after(taking(4), 0),
        held(Card::WildDrop, Some(UnitKind::Bruiser), 3)
    );
    assert_eq!(
        held_after(taking(4), 1),
        held(Card::WildDrop, Some(UnitKind::Echo), 3)
    );
}

#[test]
fn r20_18_veteran_costs_three_quarters_of_the_packs_cost_for_each_pack_of_the_kind() {
    let mut state = duel_with_packs(7, 1_000);
    let player = &state.players[0];
    // One Strikers pack (200): 150. One Chaff pack (100): 75.
    assert_eq!(
        card_cost(player, &offered_with(Card::Veteran, UnitKind::Striker)),
        150
    );
    assert_eq!(
        card_cost(player, &offered_with(Card::Veteran, UnitKind::Chaff)),
        75
    );
    // "with none it costs nothing" (Q448).
    assert_eq!(
        card_cost(player, &offered_with(Card::Veteran, UnitKind::Artillery)),
        0
    );
    assert_eq!(
        card_cost(
            &state.players[1],
            &offered_with(Card::Veteran, UnitKind::Striker)
        ),
        0
    );
    // Two Artillery packs (300 each): 2 x 225.
    state.players[0].packs.extend([
        placed_pack(UnitKind::Artillery, 0, 22, point(300, 300), 2),
        placed_pack(UnitKind::Artillery, 0, 24, point(300, 400), 3),
    ]);
    assert_eq!(
        card_cost(
            &state.players[0],
            &offered_with(Card::Veteran, UnitKind::Artillery)
        ),
        450
    );
    // The plan pays it.
    let state = with_offer(state, &[offered_with(Card::Veteran, UnitKind::Artillery)]);
    assert_eq!(validate_plan(&state, Slot(0), &taking(1)), Ok(550));
    // Every other card costs its row's gold.
    for row in cards() {
        if let CardCost::Gold(gold) = row.cost {
            assert_eq!(card_cost(&state.players[0], &offered(row.card)), gold);
        }
    }
}

#[test]
fn r20_3_gold_aside_every_card_of_an_offer_can_be_taken_until_a_player_holds_it() {
    let state = ready_duel(9, 0);
    for row in cards() {
        let offered = OfferedCard {
            card: row.card,
            kind: row.is_template().then_some(UnitKind::Striker),
        };
        assert!(
            can_take(&state, &state.players[1], &offered),
            "{}",
            row.identifier
        );
    }
    // Every category is asked: a card of each can be held.
    for category in [
        CardCategory::UnitDrop,
        CardCategory::KindUpgrade,
        CardCategory::Economy,
        CardCategory::Deployment,
        CardCategory::ArmyWide,
        CardCategory::Variant,
        CardCategory::TechAndVeterancy,
    ] {
        let row = cards()
            .iter()
            .find(|row| row.category == category && row.asks == crate::data::Asks::NONE)
            .expect("a card of the category that asks for nothing");
        let offered = OfferedCard {
            card: row.card,
            kind: row.is_template().then_some(UnitKind::Striker),
        };
        let mut taken = with_offer(duel_with_packs(9, 1_000), &[offered]);
        let plan = with_drops(&taken, 0, taking(1));
        assert!(
            apply_plan(&mut taken, Slot(0), &plan).is_ok(),
            "{}",
            row.identifier
        );
        assert_eq!(taken.players[0].cards.len(), 1);
    }
}

// ---------------------------------------------------------------------
// R8.22: the lists of R20.8
// ---------------------------------------------------------------------

/// The deployment lists are tested in `deployment/tests.rs` and the drops in
/// `tests/drops.rs`; here is the order in which they are checked: "the first
/// failure of R8.22": the card, the sells, the moves, the pack
/// count, the drops, the levels, the beacon, the gold.
#[test]
fn r8_22_the_lists_of_the_cards_are_checked_in_the_rules_order() {
    let state = with_offer(duel_with_packs(3, 100), &[offered(Card::Redeploy)]);
    let pack = planned_pack(UnitKind::Striker, 0, 22, point(300, 300));
    let mut all = RoundPlan {
        card: 2,
        packs: vec![pack; 4],
        levels: vec![UnitId(99)],
        drops: vec![PlannedDrop { pack, level: 1 }],
        moves: vec![PlannedMove {
            first_unit_id: UnitId(99),
            centre: point(400, 500),
            rotated: false,
        }],
        sells: vec![UnitId(99)],
        beacon: vec![PlannedBeacon {
            centre: point(400, 480),
            bend: point(600, 480),
            end: point(800, 300),
        }],
        ..RoundPlan::default()
    };
    let fault = |plan: &RoundPlan| {
        validate_plan(&state, Slot(0), plan)
            .expect_err("a plan at fault")
            .fault
    };
    assert_eq!(fault(&all), PlanFault::Card);
    all.card = 0;
    assert_eq!(fault(&all), PlanFault::Sell(SellFault::NoSuchPack));
    all.sells.clear();
    assert_eq!(fault(&all), PlanFault::Move(MoveFault::NoneLeft));
    all.moves.clear();
    assert_eq!(fault(&all), PlanFault::PackCount);
    all.packs = vec![pack];
    assert_eq!(fault(&all), PlanFault::Drop);
    all.drops.clear();
    assert_eq!(fault(&all), PlanFault::Level(LevelFault::NoSuchPack));
    all.levels.clear();
    assert_eq!(fault(&all), PlanFault::Beacon(BeaconFault::NoCard));
    all.beacon.clear();
    // 100 and the skip's 50 do not pay for Strikers at 200.
    assert_eq!(fault(&all), PlanFault::Gold);
}

// ---------------------------------------------------------------------
// R20.9: what is paid
// ---------------------------------------------------------------------

#[test]
fn r20_9_a_pack_is_placed_with_what_the_plan_paid_for_it() {
    for cards_on in [true, false] {
        let mut state = duel(1, 1_000);
        state.rules.cards = cards_on;
        let bought = plan(
            &[
                planned_pack(UnitKind::Chaff, 0, 1, point(200, 100)),
                planned_pack(UnitKind::Striker, 0, 19, point(400, 480)),
                planned_pack(UnitKind::Artillery, 0, 22, point(300, 300)),
            ],
            &[],
        );
        assert_eq!(apply_plan(&mut state, Slot(0), &bought), Ok(400));
        let paid: Vec<u32> = state.players[0]
            .packs
            .iter()
            .map(|pack| pack.paid)
            .collect();
        assert_eq!(paid, [100, 200, 300], "the costs of section 12.2");
    }
}

#[test]
fn r20_9_a_level_adds_the_gold_paid_for_it_to_its_packs_paid() {
    for cards_on in [true, false] {
        let mut state = duel_with_packs(2, 1_000);
        state.rules.cards = cards_on;
        // Strikers are tier 2: 1,440 for level 2 and 5,760 for level 3.
        state.players[0].packs[0].xp = 1_440 + 5_760;
        let levels = RoundPlan {
            levels: vec![UnitId(1), UnitId(1)],
            ..RoundPlan::default()
        };
        // R17.10: each level costs the pack's cost, 200.
        assert_eq!(apply_plan(&mut state, Slot(0), &levels), Ok(600));
        let strikers = state.players[0].packs[0];
        assert_eq!((strikers.level, strikers.xp), (3, 0));
        assert_eq!(strikers.paid, 200 + 200 + 200);
        // The Chaff pack, not levelled, keeps what was paid for it.
        assert_eq!(state.players[0].packs[1].paid, 100);
    }
}

#[test]
fn r20_9_a_placed_pack_new_has_its_kinds_cost_as_paid() {
    for kind in UnitKind::ALL {
        let placed = crate::rules::PlacedPack::new(kind, Vec2::ZERO, false, UnitId(1), 1);
        assert_eq!(placed.paid, crate::data::pack(kind).cost);
        assert_eq!((placed.level, placed.xp), (1, 0));
    }
}

#[test]
fn r8_22_a_plan_that_fails_after_the_card_leaves_the_state_unchanged() {
    let mut state = with_offer(duel_with_packs(3, 100), &[offered(Card::SupplyLine)]);
    let before = state.clone();
    // The card is taken (100), then the pack cannot be paid for.
    let mut plan = plan(
        &[planned_pack(UnitKind::Sniper, 0, 22, point(300, 300))],
        &[],
    );
    plan.card = 1;
    assert_eq!(
        apply_plan(&mut state, Slot(0), &plan),
        rejected(PlanFault::Gold)
    );
    assert_eq!(state, before, "no card held, no gold spent");
    // Validating changes nothing either, a skip's gold included.
    assert_eq!(
        validate_plan(&state, Slot(0), &RoundPlan::default()),
        Ok(150)
    );
    assert_eq!(state, before);
}
