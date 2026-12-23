//! Tests of the spending of sections 10.7 and 10.8 (R18.12, R18.13): the
//! gold spent on a pack that is sold later, and "Spent this round" as the difference of
//! two rounds' entries, in the first round, for a round that is replayed
//! and for a player who is out.

use sim::data::{Card, CardCost, SKIP_GOLD, card_row, pack};
use sim::rules::{
    MatchState, OwnedTech, PlacedPack, apply_plan, begin_round, new_match, tech_cost,
};
use sim::{
    Fx, LayoutId, Offer, OfferedCard, PlannedPack, RoundPlan, Slot, UnitId, UnitKind, Vec2,
    WallLayoutId,
};

use super::{at_battle_start, round_spending};
use crate::match_flow::flow::fight::put_round;
use crate::view::{RoundSpending, RoundStatistics};

/// A duel's match state before any plan.
fn duel() -> MatchState {
    new_match(LayoutId::Duel, WallLayoutId::NONE)
}

/// The player in `slot` buys and places a pack of `kind`, as applying a
/// plan leaves it.
fn place(state: &mut MatchState, slot: usize, kind: UnitKind) {
    let player = &mut state.players[slot];
    player.spent.units += pack(kind).cost;
    let counter = player.next_unit_counter;
    player.next_unit_counter += pack(kind).size;
    player.packs.push(PlacedPack {
        kind,
        centre: Vec2::default(),
        rotated: false,
        first_unit_id: UnitId::from_parts(player.slot, counter),
        round: 1,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    });
}

/// The player in `slot` buys one more tech for `kind`, the only kind the
/// player has techs for.
fn own(state: &mut MatchState, slot: usize, kind: UnitKind) {
    let player = &mut state.players[slot];
    let owned = &mut player.techs;
    player.spent.techs += tech_cost(owned.len() as u32);
    let tech = sim::data::techs_for(kind)[owned.len() % 2];
    owned.push(OwnedTech { kind, tech });
}

fn spent(slot: u8, units: u32, techs: u32, levels: u32) -> RoundSpending {
    RoundSpending {
        slot: Slot(slot),
        units,
        techs,
        levels,
        cards: 0,
        from_cards: 0,
    }
}

/// The statistics as a match keeps them: one entry per round, a replayed
/// round's entry put in the place of its first.
fn begin_battle(statistics: &mut Vec<RoundStatistics>, state: &MatchState, round: u32) {
    put_round(
        statistics,
        |entry| entry.round,
        at_battle_start(state, round),
    );
}

/// R18.12: "units, the price of every pack bought, that of a pack sold in a
/// later round included, so it is more than the army value once a pack was
/// sold"; "the gold a sell returns is no spending and takes none away".
#[test]
fn r18_12_a_pack_sold_in_a_later_round_stays_in_the_spending_and_leaves_the_army_value() {
    let mut state = duel();
    let mut statistics = Vec::new();
    let buying = |kind: UnitKind, counter, y| PlannedPack {
        kind: kind as u8,
        centre: Vec2 {
            x: Fx::from_int(300),
            y: Fx::from_int(y),
        },
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(0), counter),
    };
    // Round 1, 300 gold: Strikers (units 1 to 3) for 200.
    begin_round(&mut state);
    let first = RoundPlan {
        packs: vec![buying(UnitKind::Striker, 1, 300)],
        ..RoundPlan::default()
    };
    apply_plan(&mut state, Slot(0), &first).expect("a valid plan");
    begin_battle(&mut statistics, &state, 1);
    // Round 2, 100 + 400 gold: the Strikers are sold for their 200, and a
    // Sniper is bought for 100.
    begin_round(&mut state);
    let second = RoundPlan {
        packs: vec![buying(UnitKind::Sniper, 4, 500)],
        sells: vec![UnitId::from_parts(Slot(0), 1)],
        ..RoundPlan::default()
    };
    let gold = apply_plan(&mut state, Slot(0), &second).expect("a valid plan");
    assert_eq!(gold, 100 + 400 + 200 - 100);
    begin_battle(&mut statistics, &state, 2);
    let points: Vec<(u32, u32)> = statistics
        .iter()
        .map(|entry| (entry.players[0].army_value, entry.players[0].unit_gold))
        .collect();
    assert_eq!(points, [(200, 200), (100, 300)]);
    assert_eq!(
        round_spending(&state, &statistics),
        [spent(0, 100, 0, 0), spent(1, 0, 0, 0)]
    );
}

/// R18.13: "the costs of that player's plan of the round": all of the
/// round's entry in round 1, and after that what it holds more than the
/// entry of the round before.
#[test]
fn r18_13_the_round_s_spending_is_what_the_round_added() {
    let mut state = duel();
    let mut statistics = Vec::new();
    assert_eq!(round_spending(&state, &statistics), []);

    // Round 1: Kestrel places Strikers (200); Halcyon Chaff (100) and a
    // tech for them (200).
    place(&mut state, 0, UnitKind::Striker);
    place(&mut state, 1, UnitKind::Chaff);
    own(&mut state, 1, UnitKind::Chaff);
    begin_battle(&mut statistics, &state, 1);
    assert_eq!(
        round_spending(&state, &statistics),
        [spent(0, 200, 0, 0), spent(1, 100, 200, 0)]
    );

    // Round 2: Kestrel buys nothing; Halcyon a second tech for the Chaff
    // (400) and a level for them (100).
    own(&mut state, 1, UnitKind::Chaff);
    state.players[1].packs[0].level = 2;
    state.players[1].spent.levels += 100;
    begin_battle(&mut statistics, &state, 2);
    assert_eq!(
        round_spending(&state, &statistics),
        [spent(0, 0, 0, 0), spent(1, 0, 400, 100)]
    );
}

/// R18.13 with R7.12: a round's plans are applied once, and a round that
/// is replayed after "not verified" keeps one entry in the statistics, so
/// its second attempt shows the same spending as its first, in round 1 and
/// in a later round.
#[test]
fn r18_13_a_replayed_round_shows_the_same_spending() {
    let mut state = duel();
    let mut statistics = Vec::new();
    place(&mut state, 0, UnitKind::Striker);
    for _attempt in 0..2 {
        begin_battle(&mut statistics, &state, 1);
        assert_eq!(statistics.len(), 1);
        assert_eq!(
            round_spending(&state, &statistics),
            [spent(0, 200, 0, 0), spent(1, 0, 0, 0)]
        );
    }
    place(&mut state, 1, UnitKind::Artillery);
    own(&mut state, 0, UnitKind::Striker);
    for _attempt in 0..2 {
        begin_battle(&mut statistics, &state, 2);
        assert_eq!(statistics.len(), 2);
        assert_eq!(
            round_spending(&state, &statistics),
            [spent(0, 0, 200, 0), spent(1, 300, 0, 0)]
        );
    }
}

/// Section 10.7 (P59.2): "A player who was out when the battle started made
/// no plan and has no such line"; the others keep theirs.
#[test]
fn p59_2_a_player_who_is_out_has_no_spending() {
    let mut state = duel();
    let mut statistics = Vec::new();
    place(&mut state, 0, UnitKind::Striker);
    place(&mut state, 1, UnitKind::Chaff);
    begin_battle(&mut statistics, &state, 1);
    state.players[1].out = true;
    place(&mut state, 0, UnitKind::Sniper);
    begin_battle(&mut statistics, &state, 2);
    assert_eq!(round_spending(&state, &statistics), [spent(0, 100, 0, 0)]);
}

/// Section 20.10, "Statistics" (P71.15): a round's cards are the cost of the
/// card its plan took; the gold from reinforcements is the skip's 50 and
/// what cards give at the start of a round and after a battle, each in the
/// round whose battle starts next.
#[test]
fn section_20_10_what_cards_cost_and_gave() {
    let offer = Offer {
        cards: vec![OfferedCard {
            card: Card::SupplyLine,
            kind: None,
        }],
        wild_kinds: Vec::new(),
    };
    let cost = match card_row(Card::SupplyLine).cost {
        CardCost::Gold(gold) => gold,
        CardCost::PerPackOfKind { .. } => unreachable!("a bare cost"),
    };
    let mut state = duel();
    let mut statistics = Vec::new();
    begin_round(&mut state);
    begin_battle(&mut statistics, &state, 1);
    assert_eq!(round_spending(&state, &statistics)[0], spent(0, 0, 0, 0));

    // Round 2: Kestrel takes Supply Line, Halcyon skips.
    begin_round(&mut state);
    state.players[0].gold = 1_000;
    state.offer = Some(offer);
    let take = RoundPlan {
        card: 1,
        ..RoundPlan::default()
    };
    apply_plan(&mut state, Slot(0), &take).expect("a valid plan");
    apply_plan(&mut state, Slot(1), &RoundPlan::default()).expect("a valid skip");
    begin_battle(&mut statistics, &state, 2);
    let took = RoundSpending {
        cards: cost,
        ..spent(0, 0, 0, 0)
    };
    let skipped = RoundSpending {
        from_cards: SKIP_GOLD,
        ..spent(1, 0, 0, 0)
    };
    assert_eq!(round_spending(&state, &statistics), [took, skipped]);

    // Round 3: Supply Line gives its gold, and no more than that is counted
    // of what the round gives.
    let before = state.players[0].gold;
    begin_round(&mut state);
    let given = state.players[0].gold - before - state.rules.gold_per_round * state.round;
    assert!(given > 0);
    begin_battle(&mut statistics, &state, 3);
    let gave = RoundSpending {
        from_cards: given,
        ..spent(0, 0, 0, 0)
    };
    assert_eq!(
        round_spending(&state, &statistics),
        [gave, spent(1, 0, 0, 0)]
    );
    let last = &statistics[2].players[0];
    assert_eq!((last.card_gold, last.gold_from_cards), (cost, given));
}
