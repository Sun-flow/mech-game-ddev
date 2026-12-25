//! Tests of the deployment cards outside a battle (SPECS.md R20.20 and
//! R20.23 to R20.25, with their checks in R8.22; AC122, AC123). What a
//! beacon does in battle is tested with the movement step.

use super::{has_beacon, moves_per_round, packs_per_round, sells_per_round, wall_for_a_path};
use crate::data::{Card, LayoutId, UnitKind, WallLayoutId};
use crate::num::{Fx, PackId, Slot, UnitId, Vec2};
use crate::rules::match_state::test_support::{placed_pack, planned_pack};
use crate::rules::{
    BeaconFault, GoldSpent, HeldCard, LevelFault, MatchState, MoveFault, Offer, OfferedCard,
    PlacementFault, PlanError, PlanFault, PlannedBeacon, PlannedMove, PlannedPack, RoundPlan,
    SellFault, apply_plan, begin_round, new_match, player_for_plan, validate_plan,
};
use crate::testing::{RAW_1, point};

/// The first units of player 0's three packs.
const STRIKERS: UnitId = UnitId(1);
const CHAFF: UnitId = UnitId(4);
const SNIPER: UnitId = UnitId(22);

/// A duel in `round` in which player 0 placed, in round 1, Strikers (box 70
/// x 20) at (400, 480), Chaff (72.5 x 35) at (200, 100) and a Sniper (20 x
/// 20) at (300, 300), and holds 100 gold. There is no offer.
fn duel(round: u32) -> MatchState {
    duel_on(WallLayoutId::NONE, round)
}

fn duel_on(walls: WallLayoutId, round: u32) -> MatchState {
    let mut state = new_match(LayoutId::Duel, walls);
    state.round = round;
    state.players[0].packs = vec![
        placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1),
        placed_pack(UnitKind::Chaff, 0, 4, point(200, 100), 1),
        placed_pack(UnitKind::Sniper, 0, 22, point(300, 300), 1),
    ];
    state.players[0].next_unit_counter = 23;
    state
}

/// `state` with player 0 holding `card` since `round`.
fn holding(mut state: MatchState, card: Card, round: u32) -> MatchState {
    state.players[0].cards.push(HeldCard {
        card,
        kind: None,
        tech: None,
        round,
        used: false,
    });
    state
}

/// `state` with an offer of `card` alone.
fn offering(mut state: MatchState, card: Card) -> MatchState {
    state.offer = Some(Offer {
        cards: vec![OfferedCard { card, kind: None }],
        wild_kinds: Vec::new(),
    });
    state
}

fn check(state: &MatchState, plan: &RoundPlan) -> Result<u32, PlanError> {
    validate_plan(state, Slot(0), plan)
}

fn at_entry(fault: PlanFault, index: u32) -> Result<u32, PlanError> {
    Err(PlanError {
        fault,
        index: Some(index),
    })
}

fn of_whole_plan(fault: PlanFault) -> Result<u32, PlanError> {
    Err(PlanError { fault, index: None })
}

fn selling(sells: &[UnitId]) -> RoundPlan {
    RoundPlan {
        sells: sells.to_vec(),
        ..RoundPlan::default()
    }
}

fn moving(moves: &[PlannedMove]) -> RoundPlan {
    RoundPlan {
        moves: moves.to_vec(),
        ..RoundPlan::default()
    }
}

fn to(pack: UnitId, x: i32, y: i32) -> PlannedMove {
    PlannedMove {
        first_unit_id: pack,
        centre: point(x, y),
        rotated: false,
    }
}

/// `count` Snipers (cost 100) of player 0, apart from every other pack.
fn snipers(count: u32) -> Vec<PlannedPack> {
    (0..count)
        .map(|n| {
            let y = 1_000 + 40 * i32::try_from(n).expect("a small count");
            planned_pack(UnitKind::Sniper, 0, 23 + n, point(100, y))
        })
        .collect()
}

// ---- R20.20: packs per round ----

#[test]
fn r20_20_extra_deployment_adds_a_pack_every_round_for_each_one_held() {
    // Held once since round 5 and once since round 6: 3 + 1 + 1.
    let state = holding(
        holding(duel(7), Card::ExtraDeployment, 5),
        Card::ExtraDeployment,
        6,
    );
    let player = &state.players[0];
    assert_eq!(packs_per_round(&state, player), 5);
    assert_eq!(packs_per_round(&state, &state.players[1]), 3);
    // The match's own number is the host's setting (R4.3).
    let mut four = state.clone();
    four.rules.packs_per_round = 4;
    assert_eq!(packs_per_round(&four, player), 6);

    let mut rich = state;
    rich.players[0].gold = 600;
    let buying = |count| RoundPlan {
        packs: snipers(count),
        ..RoundPlan::default()
    };
    assert_eq!(check(&rich, &buying(5)), Ok(100));
    assert_eq!(
        check(&rich, &buying(6)),
        of_whole_plan(PlanFault::PackCount)
    );
}

#[test]
fn r20_20_rapid_deployment_adds_two_packs_in_the_round_it_is_taken_only() {
    let mut state = offering(duel(2), Card::RapidDeployment);
    state.players[0].gold = 600;
    let mut taking = RoundPlan {
        card: 1,
        packs: snipers(5),
        ..RoundPlan::default()
    };
    // The card is taken in this very plan: 3 + 2 packs, 500 gold, and the
    // card is free or costs what its row says.
    let cost = match crate::data::card_row(Card::RapidDeployment).cost {
        crate::data::CardCost::Gold(gold) => gold,
        crate::data::CardCost::PerPackOfKind { .. } => unreachable!("a fixed cost"),
    };
    assert_eq!(check(&state, &taking), Ok(600 - 500 - cost));
    taking.packs = snipers(6);
    assert_eq!(check(&state, &taking), of_whole_plan(PlanFault::PackCount));
    // Skipped, there are 3; and the round after there are 3 again.
    taking.card = 0;
    taking.packs = snipers(4);
    assert_eq!(check(&state, &taking), of_whole_plan(PlanFault::PackCount));
    let next = holding(duel(3), Card::RapidDeployment, 2);
    assert_eq!(packs_per_round(&next, &next.players[0]), 3);
}

// ---- R20.24: selling ----

#[test]
fn r20_24_a_player_sells_1_pack_a_round_and_3_with_recycler() {
    let state = duel(5);
    assert_eq!(sells_per_round(&state, &state.players[0]), 1);
    let recycling = holding(duel(9), Card::Recycler, 5);
    assert_eq!(sells_per_round(&recycling, &recycling.players[0]), 3);
    assert_eq!(sells_per_round(&recycling, &recycling.players[1]), 1);

    // Section 12.2: Strikers cost 200, Chaff 100, a Sniper 100.
    assert_eq!(check(&state, &selling(&[STRIKERS])), Ok(300));
    assert_eq!(
        check(&state, &selling(&[STRIKERS, CHAFF])),
        at_entry(PlanFault::Sell(SellFault::NoneLeft), 1)
    );
    assert_eq!(
        check(&recycling, &selling(&[SNIPER, STRIKERS, CHAFF])),
        Ok(500)
    );
    // "And 2 more with Recycler held", the round it is taken included: its
    // 200 gold are paid out of what the sells brought.
    let taking = RoundPlan {
        card: 1,
        ..selling(&[STRIKERS, CHAFF, SNIPER])
    };
    assert_eq!(check(&offering(duel(5), Card::Recycler), &taking), Ok(300));
}

#[test]
fn ac122_a_sell_returns_what_was_truly_paid_and_takes_the_pack_away() {
    // R20.9: the Strikers were bought at 150 after a discount and levelled
    // once for 200.
    let mut state = duel(4);
    state.players[0].packs[0].paid = 350;
    state.players[0].packs[0].level = 2;
    state.players[0].packs[0].xp = 77;
    state.pack_totals_mut(PackId(STRIKERS.0));
    let before = state.clone();
    assert_eq!(
        apply_plan(&mut state, Slot(0), &selling(&[STRIKERS])),
        Ok(450)
    );
    let player = &state.players[0];
    assert_eq!(player.gold, 450);
    assert_eq!(player.packs, before.players[0].packs[1..].to_vec());
    // "Its statistics stay in the match's totals", the player keeps every
    // tech, no unit ID is given out again, and nothing was spent.
    assert_eq!(state.pack_totals, before.pack_totals);
    assert_eq!(player.next_unit_counter, 23);
    assert_eq!(player.spent, GoldSpent::default());
    assert_eq!(state.players[1], before.players[1]);
}

#[test]
fn r20_24_a_sell_names_a_pack_of_an_earlier_round_that_is_still_there() {
    let recycling = holding(duel(9), Card::Recycler, 5);
    let no_such_pack = PlanFault::Sell(SellFault::NoSuchPack);
    // A unit that is not a pack's first; no unit; a unit of the other
    // player; and a pack sold twice.
    for stranger in [UnitId(2), UnitId(0), UnitId::from_parts(Slot(1), 1)] {
        assert_eq!(
            check(&recycling, &selling(&[CHAFF, stranger])),
            at_entry(no_such_pack, 1)
        );
    }
    assert_eq!(
        check(&recycling, &selling(&[CHAFF, CHAFF])),
        at_entry(no_such_pack, 1)
    );
    // A pack this plan buys is no pack of an earlier round: selling it
    // leaves no trace in the plan (R8.25).
    let bought_and_sold = RoundPlan {
        packs: snipers(1),
        ..selling(&[UnitId(23)])
    };
    assert_eq!(
        check(&recycling, &bought_and_sold),
        at_entry(no_such_pack, 0)
    );
}

#[test]
fn p69_1_selling_needs_no_card_no_offer_and_not_the_setting() {
    let mut state = duel(3);
    state.rules.cards = false;
    assert_eq!(check(&state, &selling(&[CHAFF])), Ok(200));
}

#[test]
fn r8_22_the_steps_after_the_sells_read_the_player_they_leave() {
    // Sold Strikers cannot be levelled, their place is free and their gold
    // buys the pack that takes it: 100 + 200 - 200.
    let mut state = duel(4);
    state.players[0].packs[0].xp = 10_000;
    let levelling = RoundPlan {
        levels: vec![STRIKERS],
        ..selling(&[STRIKERS])
    };
    assert_eq!(
        check(&state, &levelling),
        at_entry(PlanFault::Level(LevelFault::NoSuchPack), 0)
    );
    let replacing = RoundPlan {
        packs: vec![planned_pack(UnitKind::Striker, 0, 23, point(400, 480))],
        ..selling(&[STRIKERS])
    };
    assert_eq!(check(&state, &replacing), Ok(100));
    assert_eq!(
        player_for_plan(&state, Slot(0), &replacing)
            .expect("a valid step 0")
            .gold,
        300
    );
}

// ---- R20.23: moving ----

#[test]
fn r20_23_redeploy_moves_two_packs_in_its_round_and_mobile_command_one_in_every_round() {
    let moves = |state: &MatchState| moves_per_round(state, &state.players[0]);
    assert_eq!(moves(&duel(4)), 0);
    assert_eq!(moves(&holding(duel(4), Card::Redeploy, 4)), 2);
    assert_eq!(moves(&holding(duel(4), Card::Redeploy, 3)), 0);
    assert_eq!(moves(&holding(duel(9), Card::MobileCommand, 3)), 1);
    let both = holding(holding(duel(6), Card::MobileCommand, 3), Card::Redeploy, 6);
    assert_eq!(moves(&both), 3);

    let all = [
        to(STRIKERS, 400, 700),
        to(CHAFF, 200, 700),
        to(SNIPER, 300, 700),
    ];
    assert_eq!(check(&both, &moving(&all)), Ok(100));
    assert_eq!(
        check(&holding(duel(9), Card::MobileCommand, 3), &moving(&all)),
        at_entry(PlanFault::Move(MoveFault::NoneLeft), 1)
    );
    assert_eq!(
        check(&duel(4), &moving(&all)),
        at_entry(PlanFault::Move(MoveFault::NoneLeft), 0)
    );
    // The card is taken in this very plan.
    let taking = RoundPlan {
        card: 1,
        ..moving(&all[..2])
    };
    assert!(check(&offering(duel(4), Card::Redeploy), &taking).is_ok());
}

#[test]
fn r20_23_a_moved_pack_stands_there_from_then_on() {
    let mut state = holding(duel(9), Card::MobileCommand, 3);
    let mut turned = to(STRIKERS, 100, 600);
    turned.rotated = true;
    let before = state.clone();
    assert_eq!(apply_plan(&mut state, Slot(0), &moving(&[turned])), Ok(100));
    let mut expected = before.players[0].packs.clone();
    expected[0].centre = point(100, 600);
    expected[0].rotated = true;
    assert_eq!(state.players[0].packs, expected);
    begin_round(&mut state);
    assert_eq!(state.players[0].packs, expected);
}

#[test]
fn r20_23_two_packs_can_change_places() {
    let state = holding(duel(4), Card::Redeploy, 4);
    let swap = [to(STRIKERS, 200, 100), to(CHAFF, 400, 480)];
    assert_eq!(check(&state, &moving(&swap)), Ok(100));
    // One of the two alone would stand on the other.
    assert_eq!(
        check(&state, &moving(&swap[..1])),
        at_entry(
            PlanFault::Move(MoveFault::Placement(PlacementFault::OverlapsPack)),
            0
        )
    );
}

#[test]
fn r20_23_the_board_after_the_moves_must_be_valid() {
    // The centre block's blocked rectangle is x 900 to 1,100, y 1,570 to
    // 1,930.
    let state = holding(duel_on(WallLayoutId(1), 4), Card::Redeploy, 4);
    for (x, y, fault) in [
        (995, 700, PlacementFault::OutsideDeployZone),
        (910, 1_750, PlacementFault::OverlapsWall),
        (400, 490, PlacementFault::OverlapsPack),
    ] {
        assert_eq!(
            check(&state, &moving(&[to(CHAFF, 200, 700), to(SNIPER, x, y)])),
            at_entry(PlanFault::Move(MoveFault::Placement(fault)), 1)
        );
    }
    // Touching its own old place is no overlap with itself.
    assert_eq!(check(&state, &moving(&[to(STRIKERS, 405, 480)])), Ok(100));
    // The packs bought are checked against the board after the moves: the
    // Strikers' old place is free, the new one taken.
    let buying_at = |x, y| RoundPlan {
        packs: vec![planned_pack(UnitKind::Sniper, 0, 23, point(x, y))],
        ..moving(&[to(STRIKERS, 400, 700)])
    };
    assert_eq!(check(&state, &buying_at(400, 480)), Ok(0));
    assert_eq!(
        check(&state, &buying_at(400, 700)),
        at_entry(PlanFault::Placement(PlacementFault::OverlapsPack), 0)
    );
}

#[test]
fn r20_23_a_move_names_a_pack_that_is_there_and_no_pack_twice() {
    let state = holding(duel(4), Card::Redeploy, 4);
    let no_such_pack = PlanFault::Move(MoveFault::NoSuchPack);
    for stranger in [UnitId(2), UnitId::from_parts(Slot(1), 1)] {
        assert_eq!(
            check(&state, &moving(&[to(stranger, 400, 700)])),
            at_entry(no_such_pack, 0)
        );
    }
    let sold = RoundPlan {
        sells: vec![CHAFF],
        ..moving(&[to(STRIKERS, 400, 700), to(CHAFF, 200, 700)])
    };
    assert_eq!(check(&state, &sold), at_entry(no_such_pack, 1));
    assert_eq!(
        check(&state, &moving(&[to(CHAFF, 200, 700), to(CHAFF, 200, 800)])),
        at_entry(PlanFault::Move(MoveFault::MovedTwice), 1)
    );
}

// ---- R20.25: the beacon ----

fn beacon(centre: Vec2, bend: Vec2, end: Vec2) -> PlannedBeacon {
    PlannedBeacon { centre, bend, end }
}

fn drawing(beacons: &[PlannedBeacon]) -> RoundPlan {
    RoundPlan {
        beacon: beacons.to_vec(),
        ..RoundPlan::default()
    }
}

#[test]
fn r20_25_mobile_beacon_draws_one_in_its_round_and_command_beacon_in_every_round() {
    let drawn = drawing(&[beacon(point(400, 480), point(700, 480), point(1_000, 700))]);
    let ask = |state: &MatchState| {
        let result = check(state, &drawn);
        assert_eq!(has_beacon(state, &state.players[0]), result.is_ok());
        result
    };
    let no_card = of_whole_plan(PlanFault::Beacon(BeaconFault::NoCard));
    assert_eq!(ask(&duel(4)), no_card);
    assert_eq!(ask(&holding(duel(4), Card::MobileBeacon, 4)), Ok(100));
    assert_eq!(ask(&holding(duel(4), Card::MobileBeacon, 3)), no_card);
    assert_eq!(ask(&holding(duel(9), Card::CommandBeacon, 3)), Ok(100));
    let two = drawing(&[drawn.beacon[0], drawn.beacon[0]]);
    assert_eq!(
        check(&holding(duel(9), Card::CommandBeacon, 3), &two),
        of_whole_plan(PlanFault::Beacon(BeaconFault::TooMany))
    );
}

#[test]
fn r20_25_the_beacon_is_kept_for_the_battle_of_its_round() {
    let mut state = holding(duel(9), Card::CommandBeacon, 3);
    let drawn = beacon(point(400, 480), point(700, 480), point(1_000, 700));
    apply_plan(&mut state, Slot(0), &drawing(&[drawn])).expect("a valid plan");
    assert_eq!(state.players[0].beacon, Some(drawn));
    assert_eq!(state.players[1].beacon, None);
    begin_round(&mut state);
    assert_eq!(state.players[0].beacon, None);
}

#[test]
fn r20_25_the_centre_lies_in_the_zone_and_the_path_in_the_arena_edges_included() {
    // Player 0's zone is x 0 to 1,000, y 0 to 3,500; the arena 2,000 wide.
    let state = holding(duel(9), Card::CommandBeacon, 3);
    let raw = |p: Vec2, dx: Fx, dy: Fx| Vec2 {
        x: p.x + dx,
        y: p.y + dy,
    };
    let minus_1 = Fx::ZERO - RAW_1;
    let on_the_edges = beacon(point(1_000, 3_500), point(2_000, 0), point(0, 0));
    assert_eq!(check(&state, &drawing(&[on_the_edges])), Ok(100));
    let zone = BeaconFault::OutsideDeployZone;
    let arena = BeaconFault::OutsideArena;
    for (x, y, dx, dy) in [
        (1_000, 480, RAW_1, Fx::ZERO),
        (400, 0, Fx::ZERO, minus_1),
        (0, 480, minus_1, Fx::ZERO),
        (400, 3_500, Fx::ZERO, RAW_1),
    ] {
        let off = PlannedBeacon {
            centre: raw(point(x, y), dx, dy),
            ..on_the_edges
        };
        assert_eq!(
            check(&state, &drawing(&[off])),
            of_whole_plan(PlanFault::Beacon(zone))
        );
    }
    let far = Vec2 {
        x: Fx::from_raw(i32::MAX),
        y: Fx::from_raw(i32::MIN),
    };
    for outside in [
        raw(point(2_000, 0), RAW_1, Fx::ZERO),
        raw(point(0, 3_500), Fx::ZERO, RAW_1),
        raw(point(0, 0), minus_1, Fx::ZERO),
        far,
    ] {
        for off in [
            PlannedBeacon {
                bend: outside,
                ..on_the_edges
            },
            PlannedBeacon {
                end: outside,
                ..on_the_edges
            },
        ] {
            assert_eq!(
                check(&state, &drawing(&[off])),
                of_whole_plan(PlanFault::Beacon(arena))
            );
        }
    }
}

#[test]
fn r20_25_neither_leg_may_touch_a_walls_blocked_rectangle() {
    // The centre block's blocked rectangle is x 900 to 1,100 less raw 1, y
    // 1,570 to 1,930 less raw 1. Every first leg below rises from (400,
    // 1,750) steeply enough to pass above its corner at (900, 1,570).
    let state = holding(duel_on(WallLayoutId(1), 9), Card::CommandBeacon, 3);
    let meets = of_whole_plan(PlanFault::Beacon(BeaconFault::MeetsWall));
    let ask = |bend, end| check(&state, &drawing(&[beacon(point(400, 1_750), bend, end)]));
    // Straight through it by the first leg, and by the second.
    assert_eq!(ask(point(1_500, 1_750), point(1_500, 1_300)), meets);
    assert_eq!(ask(point(1_000, 1_300), point(1_000, 2_200)), meets);
    // Along its left edge touches; raw 1 beside it does not.
    assert_eq!(ask(point(900, 1_300), point(900, 2_200)), meets);
    let beside = |y| Vec2 {
        x: point(900, 0).x - RAW_1,
        y: point(0, y).y,
    };
    assert_eq!(ask(beside(1_300), beside(2_200)), Ok(100));
    // Its right edge is as closed as its left one: at x = 1,100, raw 1 past
    // the blocked cells, a path is refused, and raw 1 further it is not.
    let right_of = |raw: i32, y| Vec2 {
        x: point(1_100, 0).x + Fx::from_raw(raw),
        y: point(0, y).y,
    };
    assert_eq!(ask(point(1_100, 1_400), point(1_100, 2_200)), meets);
    assert_eq!(ask(right_of(1, 1_400), right_of(1, 2_200)), Ok(100));
    // Round it.
    assert_eq!(ask(point(1_000, 1_400), point(1_500, 1_750)), Ok(100));
}

/// R16.6: a round robin turns the path of the player in board seat 1 a half
/// turn about the arena's centre. The rectangles a path is checked against
/// are the same set after the turn, on every wall layout of the duel arena,
/// so a path that is allowed is clear on either side.
#[test]
fn r20_25_a_path_that_is_allowed_is_clear_after_the_half_turn_of_a_round_robin() {
    let arena = point(2_000, 3_500);
    for number in 1..=5 {
        let row = crate::data::wall_layout(WallLayoutId(number)).expect("a wall layout");
        let rects: Vec<_> = row.walls.iter().map(wall_for_a_path).collect();
        for rect in &rects {
            let turned = crate::num::Rect {
                min: arena - rect.max,
                max: arena - rect.min,
            };
            assert!(rects.contains(&turned), "wall layout {number}: {rect:?}");
        }
    }
}

// ---- R18.12: the gold spent ----

#[test]
fn r18_12_the_gold_spent_adds_up_plan_by_plan_and_a_sell_takes_none_away() {
    let mut state = duel(4);
    state.players[0].gold = 1_000;
    state.players[0].packs[0].xp = 10_000;
    // Two Snipers at 100, a tech at 200, a level of the Strikers at 200.
    let first = RoundPlan {
        packs: snipers(2),
        techs: vec![crate::rules::PlannedTech {
            kind: UnitKind::Striker as u8,
            tech: crate::data::techs_for(UnitKind::Striker)[0] as u8,
        }],
        levels: vec![STRIKERS],
        ..RoundPlan::default()
    };
    assert_eq!(apply_plan(&mut state, Slot(0), &first), Ok(400));
    let spent = GoldSpent {
        units: 200,
        techs: 200,
        levels: 200,
        cards: 0,
    };
    assert_eq!(state.players[0].spent, spent);
    // The next round: Recycler at 200, and the levelled Strikers sold for
    // 200 + 200.
    state.round = 5;
    let mut state = offering(state, Card::Recycler);
    let second = RoundPlan {
        card: 1,
        ..selling(&[STRIKERS])
    };
    assert_eq!(apply_plan(&mut state, Slot(0), &second), Ok(600));
    assert_eq!(
        state.players[0].spent,
        GoldSpent {
            cards: 200,
            ..spent
        }
    );
}
