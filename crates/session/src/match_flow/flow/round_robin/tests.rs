//! Tests of the round robin's rules, from SPECS.md rules R16.4 to R16.6 and
//! R16.8. The expected values are worked out from the rules and from the
//! generator's test vectors of R6.24, not from the code under test.

use protocol::event::PairingBoard;
use protocol::hash::{board_seed, pairs_seed};
use protocol::{MatchId, Nonce};
use sim::field::build_fields;
use sim::rules::{
    MatchState, PlannedBeacon, PlannedPack, RoundPlan, apply_plan, begin_round, new_match, put_out,
};
use sim::{
    BattleState, Fx, LayoutId, LpLoss, Rng, RoundOutcome, Slot, TeamId, UnitId, UnitKind, Vec2,
    WallLayoutId,
};

use super::{PairingHistory, board_result, counted_units, create_board, half_turned, pair_with};

const MATCH: MatchId = MatchId([0x41; 16]);

/// R6.24: the first three values of the generator seeded with 1.
const SEED_1_VALUES: [u64; 3] = [
    0xCFC5_D07F_6F03_C29B,
    0xBF42_4132_963F_E08D,
    0x19A3_7D57_57AA_F520,
];

fn slots(numbers: &[u8]) -> Vec<Slot> {
    numbers.iter().map(|n| Slot(*n)).collect()
}

fn board(board: u8, seat0: u8, seat1: u8, copy: bool) -> PairingBoard {
    PairingBoard {
        board,
        seat0: Slot(seat0),
        seat1: Slot(seat1),
        copy,
    }
}

fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// One shuffle of R16.4, written out from the rule: "Fisher-Yates from the
/// last place down to place 1, drawing `next value % (i + 1)` for place i
/// (no value is drawn for place 0)".
fn shuffle_by_the_rule(rng: &mut Rng, players: &[Slot]) -> Vec<Slot> {
    let mut order = players.to_vec();
    let mut place = order.len() - 1;
    while place >= 1 {
        let drawn = (rng.next_u64() % (place as u64 + 1)) as usize;
        let (at_place, at_drawn) = (order[place], order[drawn]);
        order[place] = at_drawn;
        order[drawn] = at_place;
        place -= 1;
    }
    order
}

/// Whether two players fought each other in one of `recent`.
fn fought_recently(recent: &[Vec<(Slot, Slot)>], a: Slot, b: Slot) -> bool {
    recent
        .iter()
        .any(|round| round.contains(&(a, b)) || round.contains(&(b, a)))
}

/// R16.4 and R16.5, written out from the rules a second time, plainly: the
/// boards of `players` with the generator of `seed`.
fn boards_by_the_rule(
    seed: u64,
    players: &[Slot],
    recent: &[Vec<(Slot, Slot)>],
    unpaired_before: Option<Slot>,
) -> Vec<PairingBoard> {
    let k = players.len();
    let mut rng = Rng::from_seed(seed);
    let mut shuffles = Vec::new();
    let mut used = None;
    for _ in 0..100 {
        let order = shuffle_by_the_rule(&mut rng, players);
        let mut repeats = 0;
        let mut place = 0;
        while place + 1 < k {
            if fought_recently(recent, order[place], order[place + 1]) {
                repeats += 1;
            }
            place += 2;
        }
        let unpaired_again = k % 2 == 1 && Some(order[k - 1]) == unpaired_before;
        shuffles.push((repeats, order.clone()));
        if repeats == 0 && !unpaired_again {
            used = Some(order);
            break;
        }
    }
    let order = used.unwrap_or_else(|| {
        let fewest = shuffles.iter().map(|(repeats, _)| *repeats).min().unwrap();
        shuffles
            .iter()
            .find(|(repeats, _)| *repeats == fewest)
            .unwrap()
            .1
            .clone()
    });
    let mut boards = Vec::new();
    let mut place = 0;
    while place + 1 < k {
        let (a, b) = (order[place], order[place + 1]);
        boards.push(PairingBoard {
            board: (place / 2 + 1) as u8,
            seat0: a.min(b),
            seat1: a.max(b),
            copy: false,
        });
        place += 2;
    }
    if k % 2 == 1 {
        let unpaired = order[k - 1];
        let others: Vec<Slot> = players.iter().copied().filter(|s| *s != unpaired).collect();
        let copied = others[(rng.next_u64() % (k as u64 - 1)) as usize];
        boards.push(PairingBoard {
            board: (k / 2 + 1) as u8,
            seat0: unpaired,
            seat1: copied,
            copy: true,
        });
    }
    boards
}

/// The generator the hand-worked cases below start from.
#[test]
fn r6_24_the_generator_seeded_with_1_gives_the_values_the_cases_use() {
    let mut rng = Rng::from_seed(1);
    for value in SEED_1_VALUES {
        assert_eq!(rng.next_u64(), value);
    }
}

/// R16.4 by hand, four players, generator seeded with 1. Place 3 draws
/// 0xCFC5D07F6F03C29B % 4 = 3 (the last hex digit is B): stays. Place 2
/// draws 0xBF424132963FE08D % 3 = 2 (its hex digits sum to 110, and 16 is 1
/// modulo 3): stays. Place 1 draws 0x19A37D5757AAF520 % 2 = 0: places 1 and
/// 0 change. The shuffle is 1, 0, 2, 3: pairs (1, 0) and (2, 3) on boards 1
/// and 2, "and in each pair the lower slot takes board seat 0".
#[test]
fn r16_4_four_players_are_paired_as_worked_out_by_hand() {
    let mut rng = Rng::from_seed(1);
    let boards = pair_with(&mut rng, &slots(&[0, 1, 2, 3]), &[], None);
    assert_eq!(boards, [board(1, 0, 1, false), board(2, 2, 3, false)]);
}

/// R16.4 and R16.5 by hand, three players, generator seeded with 1. Place 2
/// draws 0xCFC5D07F6F03C29B % 3 = 2 (hex digits sum to 137): stays. Place 1
/// draws 0xBF424132963FE08D % 2 = 1: stays. The shuffle is 0, 1, 2: pair
/// (0, 1) on board 1, player 2 unpaired. The copy is drawn "from the same
/// generator, after the shuffle": 0x19A37D5757AAF520 % (3 - 1) = 0, the
/// first of the other players in ascending slot order, player 0. "The
/// unpaired player takes board seat 0 and the copy seat 1", "on the next
/// board".
#[test]
fn r16_5_the_unpaired_of_three_fights_the_copy_worked_out_by_hand() {
    let mut rng = Rng::from_seed(1);
    let boards = pair_with(&mut rng, &slots(&[0, 1, 2]), &[], None);
    assert_eq!(boards, [board(1, 0, 1, false), board(2, 2, 0, true)]);
}

/// R16.4: "the first shuffle is used in which ... the unpaired player, if
/// any, was not unpaired in round n - 1". With seed 1 the first shuffle
/// leaves player 2 unpaired (the case above); if player 2 was unpaired the
/// round before, a later shuffle is used.
#[test]
fn r16_4_the_player_unpaired_last_round_is_not_unpaired_again() {
    let players = slots(&[0, 1, 2]);
    let mut rng = Rng::from_seed(1);
    let boards = pair_with(&mut rng, &players, &[], Some(Slot(2)));
    assert_eq!(boards, boards_by_the_rule(1, &players, &[], Some(Slot(2))));
    let copy = boards.iter().find(|board| board.copy).unwrap();
    assert_ne!(copy.seat0, Slot(2));
    assert_eq!(boards.len(), 2);
}

/// R16.4: "the first shuffle is used in which no pair are each other's
/// recent opponents". Four players, of whose three ways to pair two are
/// recent: only (0, 3) with (1, 2) is left, whatever the seed.
#[test]
fn r16_4_no_pair_are_recent_opponents() {
    let recent = vec![
        vec![(Slot(0), Slot(1)), (Slot(2), Slot(3))],
        vec![(Slot(0), Slot(2)), (Slot(1), Slot(3))],
    ];
    for seed in 0..50 {
        let mut rng = Rng::from_seed(seed);
        let boards = pair_with(&mut rng, &slots(&[0, 1, 2, 3]), &recent, None);
        let mut pairs: Vec<(u8, u8)> = boards.iter().map(|b| (b.seat0.0, b.seat1.0)).collect();
        pairs.sort_unstable();
        assert_eq!(pairs, [(0, 3), (1, 2)], "seed {seed}");
        assert_eq!(
            boards,
            boards_by_the_rule(seed, &slots(&[0, 1, 2, 3]), &recent, None)
        );
    }
}

/// R16.4: "If none of the 100 is, the shuffle with the fewest pairs of
/// recent opponents is used, the earliest on a tie." Two players who are
/// each other's recent opponents: every shuffle has one such pair, so the
/// first is used, and all 100 were drawn (one value each).
#[test]
fn r16_4_when_no_shuffle_passes_the_earliest_with_the_fewest_repeats_is_used() {
    let recent = vec![vec![(Slot(0), Slot(1))]];
    let mut rng = Rng::from_seed(7);
    let boards = pair_with(&mut rng, &slots(&[0, 1]), &recent, None);
    assert_eq!(boards, [board(1, 0, 1, false)]);
    let mut drawn_100 = Rng::from_seed(7);
    for _ in 0..100 {
        drawn_100.next_u64();
    }
    assert_eq!(rng.next_u64(), drawn_100.next_u64());

    // Four players: (0, 1) with (2, 3) and (0, 2) with (1, 3) have two
    // recent pairs each, (0, 3) with (1, 2) has one. The fewest is one.
    let recent = vec![
        vec![(Slot(0), Slot(1)), (Slot(2), Slot(3))],
        vec![(Slot(0), Slot(2)), (Slot(1), Slot(3))],
        vec![(Slot(0), Slot(3))],
    ];
    for seed in 0..20 {
        let players = slots(&[0, 1, 2, 3]);
        let mut rng = Rng::from_seed(seed);
        let boards = pair_with(&mut rng, &players, &recent, None);
        let mut pairs: Vec<(u8, u8)> = boards.iter().map(|b| (b.seat0.0, b.seat1.0)).collect();
        pairs.sort_unstable();
        assert_eq!(pairs, [(0, 3), (1, 2)], "seed {seed}");
        // The earliest such shuffle gives the order of the boards.
        assert_eq!(boards, boards_by_the_rule(seed, &players, &recent, None));
    }
}

/// R16.5: the copy's value "is drawn once the shuffle to use is known ...
/// after the hundredth when none does". Three players who all fought each
/// other: no shuffle passes, every one has one recent pair, the first is
/// used, and the copy's value is the 201st (100 shuffles of two values).
#[test]
fn r16_5_the_copy_is_drawn_after_the_hundredth_shuffle_when_none_passes() {
    let players = slots(&[0, 1, 2]);
    let recent = vec![vec![
        (Slot(0), Slot(1)),
        (Slot(0), Slot(2)),
        (Slot(1), Slot(2)),
    ]];
    for seed in 0..20 {
        let mut rng = Rng::from_seed(seed);
        let boards = pair_with(&mut rng, &players, &recent, None);

        let mut by_hand = Rng::from_seed(seed);
        let first = shuffle_by_the_rule(&mut by_hand, &players);
        for _ in 0..198 {
            by_hand.next_u64();
        }
        let unpaired = first[2];
        let others: Vec<Slot> = players.iter().copied().filter(|s| *s != unpaired).collect();
        let copied = others[(by_hand.next_u64() % 2) as usize];
        assert_eq!(
            boards,
            [
                PairingBoard {
                    board: 1,
                    seat0: first[0].min(first[1]),
                    seat1: first[0].max(first[1]),
                    copy: false,
                },
                PairingBoard {
                    board: 2,
                    seat0: unpaired,
                    seat1: copied,
                    copy: true,
                },
            ],
            "seed {seed}"
        );
    }
}

/// A round-robin match state with the players in `out` out.
fn robin_state(round: u32, out: &[u8]) -> MatchState {
    let mut state = new_match(LayoutId::Rr8, WallLayoutId::NONE);
    for _ in 0..round {
        begin_round(&mut state);
    }
    for slot in out {
        put_out(&mut state, Slot(*slot));
    }
    state
}

/// R16.4: the generator is seeded from "`mgd/pairs/1`, `match_id`, `round`",
/// and L is "the players who are not out, in ascending slot order".
#[test]
fn r16_4_a_round_is_paired_from_the_match_the_round_and_who_is_in() {
    for round in 1..=3 {
        let state = robin_state(round, &[1, 6]);
        let mut history = PairingHistory::default();
        let boards = history.pair(&MATCH, &state);
        let players = slots(&[0, 2, 3, 4, 5, 7]);
        assert_eq!(
            boards,
            boards_by_the_rule(pairs_seed(&MATCH, round), &players, &[], None),
            "round {round}"
        );
        assert_eq!(boards.len(), 3);
    }
}

/// Plays `rounds` rounds of pairing with every battle fought, the players
/// of `out_from` (slot, round) out from the start of that round, and checks
/// each round against the rules written out a second time. Returns the
/// boards of each round.
fn paired_rounds(
    match_id: &MatchId,
    rounds: u32,
    out_from: &[(u8, u32)],
) -> Vec<Vec<PairingBoard>> {
    let mut state = new_match(LayoutId::Rr8, WallLayoutId::NONE);
    let mut history = PairingHistory::default();
    // What the rules need, kept apart from the code under test: every
    // round's real pairs, and who was unpaired.
    let mut fought: Vec<Vec<(Slot, Slot)>> = Vec::new();
    let mut unpaired_before = None;
    let mut all = Vec::new();
    for round in 1..=rounds {
        begin_round(&mut state);
        for (slot, from) in out_from {
            if *from == round {
                put_out(&mut state, Slot(*slot));
            }
        }
        let players: Vec<Slot> = state
            .players
            .iter()
            .filter(|player| !player.out)
            .map(|player| player.slot)
            .collect();
        let r = 3.min(players.len().saturating_sub(2));
        let recent = &fought[fought.len().saturating_sub(r)..];
        let expected = boards_by_the_rule(
            pairs_seed(match_id, round),
            &players,
            recent,
            unpaired_before,
        );
        let boards = history.pair(match_id, &state);
        assert_eq!(boards, expected, "round {round}");
        history.fought(&state, &boards);
        fought.push(
            boards
                .iter()
                .filter(|board| !board.copy)
                .map(|board| (board.seat0, board.seat1))
                .collect(),
        );
        unpaired_before = boards.iter().find(|b| b.copy).map(|b| b.seat0);
        all.push(boards);
    }
    all
}

/// AC75's rules on the pairs alone, over many matches: eight players, seven
/// rounds; a player out from round 3 on. Every round follows R16.4 and
/// R16.5 as written out a second time; every player in the match is on
/// exactly one board as themselves; with seven players there is "one copy
/// per later round"; "never the same player unpaired twice running"; and no
/// pair are recent opponents (with these seeds one of the 100 shuffles
/// always passes).
#[test]
fn r16_4_seven_rounds_of_eight_with_a_player_out_from_round_3() {
    for id in 0..40u8 {
        let match_id = MatchId([id; 16]);
        let rounds = paired_rounds(&match_id, 7, &[(5, 3)]);
        let mut unpaired_before = None;
        for (index, boards) in rounds.iter().enumerate() {
            let round = index as u32 + 1;
            let in_match: Vec<u8> = (0..8).filter(|slot| round < 3 || *slot != 5).collect();
            let mut real: Vec<u8> = boards
                .iter()
                .flat_map(|board| {
                    let seat1 = (!board.copy).then_some(board.seat1.0);
                    std::iter::once(board.seat0.0).chain(seat1)
                })
                .collect();
            real.sort_unstable();
            assert_eq!(real, in_match, "match {id} round {round}");
            for (number, board) in boards.iter().enumerate() {
                assert_eq!(usize::from(board.board), number + 1);
                assert!(board.copy || board.seat0 < board.seat1);
                assert_ne!(board.seat0, board.seat1);
            }
            let copies: Vec<&PairingBoard> = boards.iter().filter(|b| b.copy).collect();
            if round < 3 {
                assert_eq!(boards.len(), 4);
                assert!(copies.is_empty());
            } else {
                assert_eq!(boards.len(), 4);
                assert_eq!(copies.len(), 1, "one copy per later round");
                assert!(in_match.contains(&copies[0].seat1.0));
                assert_eq!(copies[0].board, 4, "the copy is on the next board");
                assert_ne!(Some(copies[0].seat0), unpaired_before);
            }
            unpaired_before = copies.first().map(|copy| copy.seat0);
            // No recent repeats: r = min(3, k - 2) = 3 for eight and seven.
            for earlier in rounds[index.saturating_sub(3)..index].iter() {
                for board in boards.iter().filter(|board| !board.copy) {
                    assert!(
                        !earlier.iter().any(|old| {
                            !old.copy && (old.seat0, old.seat1) == (board.seat0, board.seat1)
                        }),
                        "match {id} round {round}: {board:?} repeats"
                    );
                }
            }
        }
    }
}

/// R16.4: "r = min(3, k - 2)". Three rounds were fought by players 0 to 3,
/// in all three ways to pair them. While all eight are in the match (k = 8,
/// r = 3) no two of those four may meet again, and each can meet one of the
/// other four; with only the four left (k = 4, r = 2) the oldest pairs may
/// be repeated, and are the only way that passes.
#[test]
fn r16_4_recent_opponents_are_those_of_the_last_min_3_k_minus_2_battles() {
    let all_in = robin_state(3, &[]);
    let mut history = PairingHistory::default();
    for round in [
        [board(1, 0, 1, false), board(2, 2, 3, false)],
        [board(1, 0, 2, false), board(2, 1, 3, false)],
        [board(1, 0, 3, false), board(2, 1, 2, false)],
    ] {
        history.fought(&all_in, &round);
    }
    for id in 0..30u8 {
        let match_id = MatchId([id; 16]);
        let four = robin_state(4, &[4, 5, 6, 7]);
        let boards = history.clone().pair(&match_id, &four);
        let mut pairs: Vec<(u8, u8)> = boards.iter().map(|b| (b.seat0.0, b.seat1.0)).collect();
        pairs.sort_unstable();
        assert_eq!(pairs, [(0, 1), (2, 3)], "match {id}");

        let eight = robin_state(4, &[]);
        let boards = history.clone().pair(&match_id, &eight);
        assert_eq!(boards.len(), 4);
        for pair in &boards {
            assert!(
                pair.seat0.0 >= 4 || pair.seat1.0 >= 4,
                "match {id}: {pair:?} repeats one of the last three battles"
            );
        }
    }
}

/// R16.4: "a battle against a copy, or on a board whose other player had
/// gone out, is one of the last r and adds no recent opponent". Three
/// players, r = 1: after a round in which 0 fought 1 and 2 fought a copy of
/// 0, players 2 and 0 are not recent opponents, and 0 and 1 are. After a
/// further round whose only real pair had a player who was out, nobody is
/// anybody's recent opponent: that battle is the last one.
#[test]
fn r16_4_a_copy_and_an_absent_opponent_add_no_recent_opponent() {
    let state = robin_state(1, &[3, 4, 5, 6, 7]);
    let mut history = PairingHistory::default();
    history.fought(&state, &[board(1, 0, 1, false), board(2, 2, 0, true)]);
    assert_eq!(history.recent_rounds(3), [vec![(Slot(0), Slot(1))]]);

    // Player 1 went out after the pairs were worked out.
    let mut later = state.clone();
    put_out(&mut later, Slot(1));
    history.fought(&later, &[board(1, 1, 2, false), board(2, 0, 2, true)]);
    assert_eq!(history.recent_rounds(3), [Vec::new()]);
    // "One of the last r": with r = 2 both battles are looked at.
    assert_eq!(
        history.recent_rounds(4),
        [vec![(Slot(0), Slot(1))], Vec::new()]
    );
}

/// R16.4: "'Unpaired in round n - 1' goes by that round's pairs, fought or
/// not". The pairs of round 1 are worked out and its battle is not fought
/// (R7.11); in round 2 the same player is not unpaired again.
#[test]
fn r16_4_unpaired_goes_by_the_pairs_of_the_round_before_fought_or_not() {
    for id in 0..40u8 {
        let match_id = MatchId([id; 16]);
        let mut state = robin_state(1, &[3, 4, 5, 6, 7]);
        let mut history = PairingHistory::default();
        let first = history.pair(&match_id, &state);
        let unpaired = first.iter().find(|board| board.copy).unwrap().seat0;
        begin_round(&mut state);
        let second = history.pair(&match_id, &state);
        assert_eq!(
            second,
            boards_by_the_rule(
                pairs_seed(&match_id, 2),
                &slots(&[0, 1, 2]),
                &[],
                Some(unpaired)
            )
        );
        assert_ne!(
            second.iter().find(|board| board.copy).unwrap().seat0,
            unpaired,
            "match {id}"
        );
    }
}

/// With fewer than two players in the match there is nobody to pair.
#[test]
fn r16_4_one_player_has_no_board() {
    let state = robin_state(1, &[1, 2, 3, 4, 5, 6, 7]);
    assert!(PairingHistory::default().pair(&MATCH, &state).is_empty());
}

/// R16.6: (x, y) goes to (2,000 - x, 3,500 - y) on the duel arena.
#[test]
fn r16_6_the_half_turn_is_about_the_arena_centre() {
    let (width, height) = (Fx::from_int(2000), Fx::from_int(3500));
    assert_eq!(half_turned(width, height, point(0, 0)), point(2000, 3500));
    assert_eq!(
        half_turned(width, height, point(300, 800)),
        point(1700, 2700)
    );
    assert_eq!(
        half_turned(width, height, point(1000, 1750)),
        point(1000, 1750)
    );
    let half = Vec2 {
        x: Fx::from_decimal(1255, 10),
        y: Fx::from_decimal(25, 10),
    };
    assert_eq!(
        half_turned(width, height, half),
        Vec2 {
            x: Fx::from_decimal(18745, 10),
            y: Fx::from_decimal(34975, 10),
        }
    );
}

/// The nonce of the plan of `slot`.
fn nonce(slot: u8) -> Nonce {
    Nonce([0xA0 + slot; 32])
}

/// Buys one pack of `kind` for `slot`, centred at (`x`, `y`) of the
/// planning frame.
fn buy(state: &mut MatchState, slot: u8, kind: UnitKind, x: i32, y: i32) {
    let counter = state.player(Slot(slot)).unwrap().next_unit_counter;
    let plan = RoundPlan {
        packs: vec![PlannedPack {
            kind: kind as u8,
            centre: point(x, y),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(slot), counter),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    apply_plan(state, Slot(slot), &plan).expect("a valid plan");
}

/// A round robin in round 2 with wall layout 2: players 2 and 5 hold a
/// Sniper bought in round 1; in round 2 player 2 bought Strikers and player
/// 5 a second Sniper.
fn two_armies() -> MatchState {
    let mut state = new_match(LayoutId::Rr8, WallLayoutId(2));
    begin_round(&mut state);
    buy(&mut state, 2, UnitKind::Sniper, 300, 800);
    buy(&mut state, 5, UnitKind::Sniper, 100, 200);
    begin_round(&mut state);
    buy(&mut state, 2, UnitKind::Striker, 400, 1000);
    buy(&mut state, 5, UnitKind::Sniper, 440, 1600);
    state
}

fn positions(battle: &BattleState, owner: u8) -> Vec<(UnitKind, Vec2)> {
    battle
        .units
        .iter()
        .filter(|unit| unit.owner == Slot(owner))
        .map(|unit| (unit.kind, unit.pos))
        .collect()
}

/// R16.6: "from that pair's two players only"; the player in board seat 0
/// stands as planned and "the player in board seat 1 has their army turned
/// a half turn about the arena's centre: every unit that R8.23 places at
/// (x, y) in that player's plans stands at (2,000 - x, 3,500 - y)"; "on the
/// duel arena with the round's walls". A Striker pack is one row of three,
/// 25 apart (section 12.1): centred on (400, 1,000) its units stand at x =
/// 375, 400 and 425.
#[test]
fn r16_6_a_board_is_the_pair_alone_with_seat_1_turned_a_half_turn() {
    let state = two_armies();
    let pair = board(3, 2, 5, false);
    let nonces = [
        (Slot(2), nonce(2)),
        (Slot(5), nonce(5)),
        (Slot(0), nonce(0)),
    ];
    let (seed, battle) = create_board(&state, &MATCH, 0, &pair, &nonces);

    let players: Vec<(Slot, TeamId)> = battle.players.iter().map(|p| (p.slot, p.team)).collect();
    assert_eq!(players, [(Slot(2), TeamId(2)), (Slot(5), TeamId(5))]);
    assert_eq!(battle.arena_width, Fx::from_int(2000));
    assert_eq!(battle.arena_height, Fx::from_int(3500));
    assert_eq!(
        battle.walls,
        sim::data::wall_layout(WallLayoutId(2)).unwrap().walls
    );
    assert_eq!(battle.tick, 0);

    // Seat 0: as planned.
    assert_eq!(
        positions(&battle, 2),
        [
            (UnitKind::Sniper, point(300, 800)),
            (UnitKind::Striker, point(375, 1000)),
            (UnitKind::Striker, point(400, 1000)),
            (UnitKind::Striker, point(425, 1000)),
        ]
    );
    // Seat 1: (100, 200) -> (1,900, 3,300); (440, 1,600) -> (1,560, 1,900).
    assert_eq!(
        positions(&battle, 5),
        [
            (UnitKind::Sniper, point(1900, 3300)),
            (UnitKind::Sniper, point(1560, 1900)),
        ]
    );
    for unit in &battle.units {
        assert_eq!(unit.start_pos, unit.pos);
        assert_eq!(unit.anchor, unit.pos);
        assert!(unit.alive);
    }
    // The unit list stays in ID order (section 6.5).
    assert!(battle.units.windows(2).all(|pair| pair[0].id < pair[1].id));
    // "Every team's distance field is built" (R8.14) from where the units
    // stand after the turn.
    let mut again = battle.clone();
    build_fields(&mut again);
    assert_eq!(battle.fields, again.fields);
    assert!(!battle.fields.is_empty());

    // "The N of the pair's two players in slot order".
    assert_eq!(seed, board_seed(&MATCH, 2, 0, 3, &[nonce(2), nonce(5)]));
    assert_eq!(battle.rng, Rng::from_seed(seed));

    // The attempt and the board are part of the seed.
    let (replayed, again) = create_board(&state, &MATCH, 1, &pair, &nonces);
    assert_eq!(replayed, board_seed(&MATCH, 2, 1, 3, &[nonce(2), nonce(5)]));
    assert_ne!(replayed, seed);
    assert_eq!(again.units, battle.units);
}

/// R16.6 for two packs of several units: turning every unit a half turn is
/// the same set of places as the pack centred on the turned centre (R8.23:
/// a pack is symmetric about its centre). Chaff: three rows of six.
#[test]
fn r16_6_a_turned_pack_stands_about_its_turned_centre() {
    let mut state = new_match(LayoutId::Rr8, WallLayoutId::NONE);
    begin_round(&mut state);
    buy(&mut state, 1, UnitKind::Chaff, 200, 300);
    let (_, battle) = create_board(&state, &MATCH, 0, &board(1, 0, 1, false), &[]);
    let mut turned: Vec<Vec2> = positions(&battle, 1).iter().map(|(_, pos)| *pos).collect();
    let mut expected = sim::state::pack_unit_positions(UnitKind::Chaff, point(1800, 3200), false);
    let key = |pos: &Vec2| (pos.x.raw(), pos.y.raw());
    turned.sort_by_key(key);
    expected.sort_by_key(key);
    assert_eq!(turned.len(), 18);
    assert_eq!(turned, expected);
}

/// R16.6 with R20.25: "the three points of that player's beacon are turned
/// the same way, and so are the paths of its followers: each `route_offset`
/// changes sign". So a follower's own path is the one it was planned with,
/// turned a half turn. Seat 0's beacon and followers stand as planned.
#[test]
fn r16_6_the_beacon_of_seat_1_is_turned_with_its_army() {
    let mut state = two_armies();
    // Player 2's Strikers stand at (375 | 400 | 425, 1,000), 30 above the
    // centre; player 5's Sniper of round 2 at (440, 1,600), 40 left of it.
    let beacon = |x, y| PlannedBeacon {
        centre: point(x, y),
        bend: point(x, y + 200),
        end: point(x + 100, y + 300),
    };
    state.players[2].beacon = Some(beacon(400, 1030));
    state.players[5].beacon = Some(beacon(480, 1600));
    for copy in [false, true] {
        let (_, battle) = create_board(&state, &MATCH, 0, &board(1, 2, 5, copy), &[]);
        assert_eq!(battle.players[0].beacon, Some(beacon(400, 1030)));
        // (480, 1,600) -> (1,520, 1,900); (480, 1,800) -> (1,520, 1,700);
        // (580, 1,900) -> (1,420, 1,600).
        assert_eq!(
            battle.players[1].beacon,
            Some(PlannedBeacon {
                centre: point(1520, 1900),
                bend: point(1520, 1700),
                end: point(1420, 1600),
            })
        );
        let routes = |owner: u8| -> Vec<(u8, Vec2)> {
            battle
                .units
                .iter()
                .filter(|unit| unit.owner == Slot(owner))
                .map(|unit| (unit.route_left, unit.route_offset))
                .collect()
        };
        assert_eq!(
            routes(2),
            [
                (0, Vec2::ZERO),
                (2, point(-25, -30)),
                (2, point(0, -30)),
                (2, point(25, -30)),
            ]
        );
        assert_eq!(routes(5), [(0, Vec2::ZERO), (2, point(40, 0))]);
    }
}

/// R16.5: "the unpaired player takes board seat 0 and the copy seat 1, with
/// the copied player's slot and team"; the copy is "every pack they have
/// placed, this round's included, their techs and the cards they hold"; the
/// seed takes "for a copy the N of the real player and then that of the copied player",
/// whatever their slots.
#[test]
fn r16_5_a_copy_is_the_copied_players_army_turned_and_seeded_real_player_first() {
    let mut state = two_armies();
    state.players[2].cards.push(sim::rules::HeldCard {
        card: sim::data::Card::HardenedArmy,
        kind: None,
        tech: None,
        round: 2,
        used: false,
    });
    // Player 5 is unpaired and fights a copy of player 2.
    let pair = board(4, 5, 2, true);
    let nonces = [(Slot(2), nonce(2)), (Slot(5), nonce(5))];
    let (seed, battle) = create_board(&state, &MATCH, 0, &pair, &nonces);
    assert_eq!(seed, board_seed(&MATCH, 2, 0, 4, &[nonce(5), nonce(2)]));
    assert_ne!(seed, board_seed(&MATCH, 2, 0, 4, &[nonce(2), nonce(5)]));

    // The real player, seat 0, stands as planned.
    assert_eq!(
        positions(&battle, 5),
        [
            (UnitKind::Sniper, point(100, 200)),
            (UnitKind::Sniper, point(440, 1600)),
        ]
    );
    // The copy: (300, 800) -> (1,700, 2,700); the Strikers of this round
    // at (375 | 400 | 425, 1,000) -> (1,625 | 1,600 | 1,575, 2,500).
    assert_eq!(
        positions(&battle, 2),
        [
            (UnitKind::Sniper, point(1700, 2700)),
            (UnitKind::Striker, point(1625, 2500)),
            (UnitKind::Striker, point(1600, 2500)),
            (UnitKind::Striker, point(1575, 2500)),
        ]
    );
    assert!(
        battle
            .units
            .iter()
            .filter(|unit| unit.owner == Slot(2))
            .all(|unit| unit.team == TeamId(2))
    );
    // Its card is with it: the Sniper's 650 HP x 11/10.
    let sniper = |slot| {
        let mut units = battle.units.iter();
        units
            .find(|unit| unit.owner == Slot(slot) && unit.kind == UnitKind::Sniper)
            .expect("a Sniper")
            .hp
    };
    assert_eq!(
        (sniper(2), sniper(5)),
        (Fx::from_int(715), Fx::from_int(650))
    );
}

/// R16.6: "a player who goes out after [the pairs] were worked out has no
/// units on their board (R8.14), which is fought all the same, and a copy
/// of such a player is still their army as it stood"; "a player with no
/// plan applied this round adds no N".
#[test]
fn r16_6_a_player_who_went_out_has_no_units_and_their_copy_still_fights() {
    let mut state = two_armies();
    put_out(&mut state, Slot(2));
    // Player 2 revealed no plan this round: only player 5's N.
    let nonces = [(Slot(5), nonce(5))];

    let (seed, battle) = create_board(&state, &MATCH, 0, &board(1, 2, 5, false), &nonces);
    assert_eq!(seed, board_seed(&MATCH, 2, 0, 1, &[nonce(5)]));
    assert!(positions(&battle, 2).is_empty());
    assert_eq!(positions(&battle, 5).len(), 2);
    let players: Vec<Slot> = battle.players.iter().map(|player| player.slot).collect();
    assert_eq!(players, [Slot(5)]);
    // The board is fought all the same: its only team wins, nobody loses
    // life points.
    let result = board_result(&board(1, 2, 5, false), &battle);
    assert_eq!(result.outcome, RoundOutcome::Win);
    assert_eq!(result.winner_team, Some(TeamId(5)));
    assert_eq!(
        result.lp_losses,
        [LpLoss {
            slot: Slot(5),
            loss: 0
        }]
    );

    let (seed, battle) = create_board(&state, &MATCH, 0, &board(2, 5, 2, true), &nonces);
    assert_eq!(seed, board_seed(&MATCH, 2, 0, 2, &[nonce(5)]));
    assert_eq!(positions(&battle, 2).len(), 4);
    assert_eq!(positions(&battle, 5).len(), 2);
}

/// R16.6: "A board is fought under the match's settings (section 4.4), as
/// the one battle of the other modes is: it ends at the match's longest
/// battle (R8.15), not always at 5,400 ticks" (A174). The host's choices are
/// 5,400, 7,200 and 10,800 ticks (section 4.4).
#[test]
fn r16_6_a_board_ends_at_the_matchs_longest_battle() {
    for ticks in [5_400, 7_200, 10_800] {
        let mut state = two_armies();
        state.rules.longest_battle_ticks = ticks;
        let (_, battle) = create_board(&state, &MATCH, 0, &board(3, 2, 5, false), &[]);
        assert_eq!(battle.longest_battle_ticks, ticks);
        let (_, against_a_copy) = create_board(&state, &MATCH, 0, &board(4, 5, 2, true), &[]);
        assert_eq!(against_a_copy.longest_battle_ticks, ticks);
    }
}

/// Marks every unit of `owner` dead.
fn kill_all_of(battle: &mut BattleState, owner: u8) {
    for unit in battle
        .units
        .iter_mut()
        .filter(|unit| unit.owner == Slot(owner))
    {
        unit.alive = false;
    }
}

/// R16.5: "Only the real player's LP can change: if the copy wins the
/// board, the real player loses the value of the copy's survivors as R8.16
/// says; if the real player wins, nobody else loses LP; a timeout costs the
/// real player 1 LP per living unit of the copy."
///
/// The copy of player 2 is a Sniper (unit value 100) and three Strikers
/// (unit value 66, section 12.1): 298 when all four live.
#[test]
fn r16_5_only_the_real_players_life_points_can_change() {
    let state = two_armies();
    let pair = board(4, 5, 2, true);
    let (_, fresh) = create_board(&state, &MATCH, 0, &pair, &[]);
    let loss_of_5 = |loss| {
        vec![LpLoss {
            slot: Slot(5),
            loss,
        }]
    };

    // The copy wins.
    let mut battle = fresh.clone();
    kill_all_of(&mut battle, 5);
    let result = board_result(&pair, &battle);
    assert_eq!(result.outcome, RoundOutcome::Win);
    assert_eq!(result.winner_team, Some(TeamId(2)));
    assert_eq!(result.lp_losses, loss_of_5(298));

    // The real player wins: the copied player loses nothing.
    let mut battle = fresh.clone();
    kill_all_of(&mut battle, 2);
    let result = board_result(&pair, &battle);
    assert_eq!(result.winner_team, Some(TeamId(5)));
    assert_eq!(result.lp_losses, loss_of_5(0));

    // A timeout: units of both live.
    let result = board_result(&pair, &fresh);
    assert_eq!(result.outcome, RoundOutcome::Timeout);
    assert_eq!(result.winner_team, None);
    assert_eq!(result.lp_losses, loss_of_5(4));

    // Between two real players R8.16 holds for both (R16.8).
    let real = board(1, 2, 5, false);
    let (_, battle) = create_board(&state, &MATCH, 0, &real, &[]);
    let result = board_result(&real, &battle);
    assert_eq!(
        result.lp_losses,
        [
            LpLoss {
                slot: Slot(2),
                loss: 2
            },
            LpLoss {
                slot: Slot(5),
                loss: 4
            },
        ]
    );
}

/// Section 16.3: "each pack's statistics come from the board it fought on",
/// and "the copy's statistics count for nobody" (R16.5): the units whose
/// statistics count are those of every board's real players.
#[test]
fn r16_5_a_copys_units_are_not_counted() {
    let state = two_armies();
    let real = board(1, 2, 5, false);
    let copy = board(2, 0, 2, true);
    let (_, mut on_real) = create_board(&state, &MATCH, 0, &real, &[]);
    let (_, mut on_copy) = create_board(&state, &MATCH, 0, &copy, &[]);
    for unit in &mut on_real.units {
        unit.damage_dealt = 7;
    }
    for unit in &mut on_copy.units {
        unit.damage_dealt = 1_000;
    }
    on_real.tick = 40;
    on_copy.tick = 90;
    let counted = counted_units([(&real, &on_real), (&copy, &on_copy)]);
    assert_eq!(counted.units.len(), 6);
    assert!(counted.units.iter().all(|unit| unit.damage_dealt == 7));
    assert_eq!(counted.units, on_real.units);
    assert_eq!(counted.tick, 90);
}
