//! R8.33, R19.18 and R19.19: the random builder and Easy buy packs with the
//! gold left after the techs, at most the match's packs per round.
//!
//! Packs are listed by kind in the order of section 12.1. Half boxes for
//! R8.34, rounded up (section 12.2): Sentinels 45 x 20, Rangers, Strikers
//! and Interceptors 35 x 10, Scouts 28 x 18, Skirmishers 24 x 18, Dragoons
//! 72 x 15, Bruisers and Shields 34 x 15, Sniper 10 x 10, Seeders 27 x 12,
//! an Echo 12 x 12, a Summoner 15 x 15.
//! The AI's zone runs from x 720 to 1,440 and from y 0 to 2,520 (section
//! 12.5): the random x is 1,080 +
//! `next value % 101` - 50 and the random y is y0 + hh +
//! `next value % (2,520 - 2 x hh + 1)`: % 2,501 for hh = 10, % 2,491 for
//! 15, % 2,485 for 18 and % 2,481 for 20.

mod common;

use common::{
    AI, draws, duel, easy_plan, give_packs, placed, planned, planned_wide, random_plan, tech,
};
use sim::{Tech, UnitKind};

// The random builder.

#[test]
fn r8_33_random_banned_kinds_are_not_in_the_list() {
    // Match 1, round 1, gold 100, Sniper and Skirmisher banned: the
    // affordable packs are [Scout, Chaff]; d0 % 2 = 1 picks the Chaff
    // (72.5 x 35: hh = 18). Without the bans d0 % 4 = 3 would pick the
    // banned Skirmishers.
    // x = 1,080 + 99 - 50 = 1,129; y = 18 + d2 % 2,485 = 18 + 1,106 = 1,124.
    let d = draws(1, 1, AI, 3);
    assert_eq!((d[0] % 2, d[0] % 4), (1, 3));
    assert_eq!((d[1] % 101, d[2] % 2_485), (99, 1_106));
    let mut state = duel(1, 100);
    state.banned = vec![UnitKind::Sniper, UnitKind::Skirmisher];
    let plan = random_plan(&state, 1);
    assert_eq!(plan.packs, vec![planned(UnitKind::Chaff, 1, 1_129, 1_124)]);
}

#[test]
fn r8_33_random_at_most_3_packs_however_much_gold_is_left() {
    // Match 2, round 1, gold 5,000; all 16 packs stay affordable, the
    // Summoner's among them.
    // Pack 1: d0 % 16 = 3, Scouts (56 x 36, hh = 18): x = 1,080 + 91 -
    //   50 = 1,121, y = 18 + d2 % 2,485 = 18 + 626 = 644 (box x 1,093 to
    //   1,149, y 626 to 662). Units 1 to 6.
    // Pack 2: d3 % 16 = 12, Interceptors (70 x 20, hh = 10): x = 1,080 +
    //   24 - 50 = 1,054, y = 10 + d5 % 2,501 = 10 + 2,329 = 2,339 (y 2,329
    //   to 2,349). Units 7 to 9.
    // Pack 3: d6 % 16 = 6, Chaff (72.5 x 35, hh = 18): x = 1,080 + 36 - 50
    //   = 1,066, y = 18 + d8 % 2,485 = 18 + 1,778 = 1,796 (y 1,778.5 to
    //   1,813.5). Units 10 to 27.
    // Then 4,600 gold is left, but 3 packs is the most.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 16, d[1] % 101, d[2] % 2_485), (3, 91, 626));
    assert_eq!((d[3] % 16, d[4] % 101, d[5] % 2_501), (12, 24, 2_329));
    assert_eq!((d[6] % 16, d[7] % 101, d[8] % 2_485), (6, 36, 1_778));
    let plan = random_plan(&duel(1, 5_000), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Scout, 1, 1_121, 644),
            planned(UnitKind::Interceptor, 7, 1_054, 2_339),
            planned(UnitKind::Chaff, 10, 1_066, 1_796),
        ]
    );
}

#[test]
fn r8_33_random_only_packs_the_remaining_gold_affords_and_stop_when_none() {
    // Match 2, round 1, gold 300: all 16 packs cost no more.
    // Pack 1: d0 % 16 = 3, Scouts at (1,121, 644) as above; 200 left.
    // Pack 2: the three packs of 300, Artillery, Shields and the Summoner,
    //   are no longer affordable: 13 are. d3 % 13 = 12, the last of them,
    //   Seeders (54 x 24, hh = 12): x = 1,080 + 24 - 50 = 1,054,
    //   y = 12 + d5 % 2,497 = 12 + 773 = 785 (y 773 to 797, clear of the
    //   Scouts' 626 to 662). 0 left: nothing is affordable, stop.
    let d = draws(2, 1, AI, 6);
    assert_eq!((d[0] % 16, d[3] % 13), (3, 12));
    assert_eq!((d[4] % 101, d[5] % 2_497), (24, 773));
    let plan = random_plan(&duel(1, 300), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Scout, 1, 1_121, 644),
            planned(UnitKind::Seeder, 7, 1_054, 785),
        ]
    );
}

#[test]
fn r8_33_with_less_gold_than_the_cheapest_pack_nothing_is_bought() {
    for gold in [0, 99] {
        let plan = random_plan(&duel(1, gold), 1);
        assert!(plan.packs.is_empty(), "gold {gold}");
        assert!(plan.techs.is_empty(), "gold {gold}");
    }
}

#[test]
fn r8_33_unit_ids_continue_from_the_players_next_free_counter() {
    // R8.22 step 2 and R8.25: the first pack takes the next free counter,
    // each later one the counter after the pack before it. The draws are
    // those of the 3-pack test above.
    let mut state = duel(1, 5_000);
    state
        .player_mut(AI)
        .expect("the AI has a seat")
        .next_unit_counter = 40;
    let plan = random_plan(&state, 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Scout, 40, 1_121, 644),
            planned(UnitKind::Interceptor, 46, 1_054, 2_339),
            planned(UnitKind::Chaff, 49, 1_066, 1_796),
        ]
    );
}

// Easy.
//
// Its packs are wide (R19.12): in the duel's zone, longer along y, a pack
// is rotated unless its box is square, so R8.34's hh is half the box's
// longer side, rounded up, and the random y is hh + `next value % (2,520 -
// 2 x hh + 1)`: % 2,377 for Dragoons (72), % 2,431 for Sentinels (45),
// % 2,451 for Rangers (35), % 2,453 for Artillery (34), % 2,465 for Scouts
// (28), % 2,467 for Seeders (27), % 2,497 for an Echo (12), % 2,501 for a
// Sniper (10).

#[test]
fn r19_18_easy_follows_the_shares() {
    // Match 3, round 1, B = 600, shares 35/35/15/15.
    // Pack 1: frontline 35 x 600 = 21,000 ties ranged; frontline wins the
    //   tie. Affordable frontline: [Sentinel, Bruiser, Dragoon]; d0 % 3 = 2,
    //   Dragoons, wide: x = 1,080 + 15 - 50 = 1,045, y = 72 + d2 % 2,377 =
    //   72 + 1,814 = 1,886. Units 1 to 4; 400 left.
    // Pack 2: frontline 21,000 - 100 x 200 = 1,000; ranged 21,000. Ranged
    //   affordable: [Striker, Ranger, Artillery, Sniper, Echo]; d3 % 5 = 0,
    //   Strikers (hh = 35): x = 1,080 + 71 - 50 = 1,101, y = 35 + d5 %
    //   2,451 = 35 + 1,514 = 1,549. Units 5 to 7; 200 left.
    // Pack 3: frontline and ranged 1,000, support and swarm 9,000: support
    //   wins the tie. Affordable support: [Interceptor, Seeder] (Shields
    //   and a Summoner cost 300); d6 % 2 = 1, Seeders: x = 1,080 + 56 - 50
    //   = 1,086, y = 27 + d8 % 2,467 = 27 + 1,032 = 1,059. Units 8 and 9.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 2_377), (2, 15, 1_814));
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 2_451), (0, 71, 1_514));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 2_467), (1, 56, 1_032));
    let plan = easy_plan(&duel(1, 600), 3);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Dragoon, 1, 1_045, 1_886),
            planned_wide(UnitKind::Striker, 5, 1_101, 1_549),
            planned_wide(UnitKind::Seeder, 8, 1_086, 1_059),
        ]
    );
    // R19.12: every one of them is rotated to lie wide.
    let rotated: Vec<bool> = plan.packs.iter().map(|pack| pack.rotated).collect();
    assert_eq!(rotated, [true, true, true]);
}

/// R19.19 (A251): "Easy buys packs while R19.18 lets it." Until A251 the
/// value d3 of this match, whose `% 4` is 0, stopped it after one pack.
#[test]
fn r19_19_easy_does_not_stop_buying_early() {
    // Match 2, round 1, B = 600.
    // Pack 1: frontline; d0 % 3 = 0, Sentinels, wide: x = 1,080 + 91 - 50
    //   = 1,121, y = 45 + d2 % 2,431 = 45 + 2,217 = 2,262. 400 left.
    // Pack 2: ranged; d3 % 5 = 1, Rangers: x = 1,080 + 24 - 50 = 1,054,
    //   y = 35 + d5 % 2,451 = 35 + 680 = 715. 200 left.
    // Pack 3: support; [Interceptor, Seeder]; d6 % 2 = 0, Interceptors
    //   (hh = 35): x = 1,080 + 36 - 50 = 1,066, y = 35 + d8 % 2,451 = 35 +
    //   405 = 440. All the gold and all three packs of the round are used.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 2_431), (0, 91, 2_217));
    assert_eq!(d[3] % 4, 0);
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 2_451), (1, 24, 680));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 2_451), (0, 36, 405));
    let plan = easy_plan(&duel(1, 600), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Sentinel, 1, 1_121, 2_262),
            planned_wide(UnitKind::Ranger, 3, 1_054, 715),
            planned_wide(UnitKind::Interceptor, 6, 1_066, 440),
        ]
    );
}

#[test]
fn r19_19_easy_buys_its_packs_per_round_when_it_has_the_gold() {
    // Match 5, round 1, B = 5,000: every pack stays affordable, and no
    // value is drawn between two packs.
    // Pack 1: frontline; d0 % 3 = 0, Sentinels: x = 1,080 + 87 - 50 =
    //   1,117, y = 45 + d2 % 2,431 = 45 + 446 = 491.
    // Pack 2: ranged 175,000 against frontline 155,000; d3 % 5 = 3, a
    //   Sniper (hh = 10): x = 1,080 + 36 - 50 = 1,066, y = 10 + d5 % 2,501
    //   = 10 + 2,325 = 2,335.
    // Pack 3: ranged 165,000 is still the largest; d6 % 5 = 2, Artillery
    //   (67.5 x 30, hh = 34): x = 1,080 + 38 - 50 = 1,068, y = 34 + d8 %
    //   2,453 = 34 + 1,666 = 1,700. Three packs are the round's most
    //   (R20.20), with 4,500 gold left.
    let d = draws(5, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 2_431), (0, 87, 446));
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 2_501), (3, 36, 2_325));
    assert_eq!((d[6] % 5, d[7] % 101, d[8] % 2_453), (2, 38, 1_666));
    let plan = easy_plan(&duel(1, 5_000), 5);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Sentinel, 1, 1_117, 491),
            planned(UnitKind::Sniper, 3, 1_066, 2_335),
            planned_wide(UnitKind::Artillery, 4, 1_068, 1_700),
        ]
    );
}

#[test]
fn r19_18_easy_buys_echoes_as_a_ranged_kind() {
    // Match 3, round 1, B = 600, with the four other ranged kinds banned.
    // Pack 1: frontline, the Dragoons at (1,045, 1,886) as above (box x
    //   1,030 to 1,060). Units 1 to 4; 400 left.
    // Pack 2: ranged 21,000 against frontline 1,000. Affordable ranged:
    //   [Echo]; d3 picks it although there is one. An Echo pack is one
    //   unit, 24 x 24, a square box that is not rotated, so hh = 12: x =
    //   1,080 + 71 - 50 = 1,101, y = 12 + d5 % 2,497 = 12 + 128 = 140 (box
    //   x 1,089 to 1,113, clear of the Dragoons). Unit 5; 200 left.
    // Pack 3: frontline and ranged 1,000, support and swarm 9,000: support
    //   wins the tie. Affordable support: [Interceptor, Seeder] (Shields
    //   and a Summoner cost 300); d6 % 2 = 1, Seeders: x = 1,080 + 56 - 50
    //   = 1,086, y = 27 + d8 % 2,467 = 27 + 1,032 = 1,059. Units 6 and 7.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[4] % 101, d[5] % 2_497), (71, 128));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 2_467), (1, 56, 1_032));
    let mut state = duel(1, 600);
    state.banned = vec![
        UnitKind::Striker,
        UnitKind::Ranger,
        UnitKind::Artillery,
        UnitKind::Sniper,
    ];
    let plan = easy_plan(&state, 3);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Dragoon, 1, 1_045, 1_886),
            planned(UnitKind::Echo, 5, 1_101, 140),
            planned_wide(UnitKind::Seeder, 6, 1_086, 1_059),
        ]
    );
}

#[test]
fn r19_18_easy_falls_back_to_every_affordable_kind() {
    // Match 3, round 1, B = 100: frontline wins (3,500 ties ranged) but no
    // frontline pack costs 100 or less, so the pick is among every
    // affordable kind: [Scout, Chaff, Sniper, Skirmisher]; d0 % 4 = 0,
    // Scouts (56 x 36, hh = 28): x = 1,080 + 15 - 50 = 1,045, y = 28 +
    // d2 % 2,465 = 28 + 1,136 = 1,164. Nothing is affordable after it.
    let d = draws(3, 1, AI, 3);
    assert_eq!((d[0] % 4, d[1] % 101, d[2] % 2_465), (0, 15, 1_136));
    let plan = easy_plan(&duel(1, 100), 3);
    assert_eq!(
        plan.packs,
        vec![planned_wide(UnitKind::Scout, 1, 1_045, 1_164)]
    );
}

#[test]
fn r19_18_easy_scores_with_the_gold_it_has_when_the_pack_buying_starts() {
    // Match 7, round 2: Strikers placed (units 1 to 3, out of the way at
    // (900, 900): their box ends at x 935, and no box of a random try
    // reaches below 1,030 - 20 = 1,010), gold 1,100, budget 366. R19.20:
    // the Strikers cannot level, so no value is drawn for them; R8.32:
    // d1 % 6 = 3 buys High-Caliber for 200; the second tech would cost 400
    // (d2 to d5 continue). B = 900.
    // Pack 1: 31,500 each for frontline and ranged: frontline.
    //   d6 % 3 = 0, Sentinels: x = 1,080 + 97 - 50 = 1,127,
    //   y = 45 + d8 % 2,431 = 45 + 830 = 875. Units 4 and 5; 700 left.
    // Pack 2: frontline 31,500 - 20,000 = 11,500; ranged 31,500.
    //   d9 % 5 = 1, Rangers: x = 1,080 + 23 - 50 = 1,053,
    //   y = 35 + d11 % 2,451 = 35 + 2,434 = 2,469. Units 6 to 8; 500 left.
    // Pack 3: frontline 11,500, ranged 11,500, support 15 x 900 = 13,500,
    //   swarm 13,500: support. [Shield, Interceptor, Seeder, Summoner];
    //   d12 % 4 = 2, Seeders (hh = 27): x = 1,080 + 50 - 50 = 1,080,
    //   y = 27 + d14 % 2,467 = 27 + 1,578 = 1,605. Units 9 and 10.
    // (With B = 1,100, frontline's 18,500 would beat support's 16,500.)
    let d = draws(7, 2, AI, 15);
    assert_eq!(d[1] % 6, 3);
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 2_431), (0, 97, 830));
    assert_eq!((d[9] % 5, d[10] % 101, d[11] % 2_451), (1, 23, 2_434));
    assert_eq!((d[12] % 4, d[13] % 101, d[14] % 2_467), (2, 50, 1_578));
    let mut state = duel(2, 1_100);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 900, 900)]);
    let plan = easy_plan(&state, 7);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Sentinel, 4, 1_127, 875),
            planned_wide(UnitKind::Ranger, 6, 1_053, 2_469),
            planned_wide(UnitKind::Seeder, 9, 1_080, 1_605),
        ]
    );
}

#[test]
fn r19_18_easy_never_buys_a_banned_kind() {
    // Match 3, round 1, B = 600, frontline first, but Dragoons (which d0
    // would pick, d0 % 3 = 2) are banned with the Bruisers: the frontline
    // list is [Sentinel] and d0 picks it.
    // x = 1,080 + 15 - 50 = 1,045; y = 45 + d2 % 2,431 = 45 + 1,102 = 1,147.
    let d = draws(3, 1, AI, 3);
    assert_eq!(d[2] % 2_431, 1_102);
    let mut state = duel(1, 600);
    state.banned = vec![UnitKind::Bruiser, UnitKind::Dragoon];
    let plan = easy_plan(&state, 3);
    assert_eq!(
        plan.packs[0],
        planned_wide(UnitKind::Sentinel, 1, 1_045, 1_147)
    );
}

#[test]
fn r19_18_easy_buys_at_most_the_matchs_packs_per_round() {
    // With 5 packs per round and 5,000 gold, a match in which no pick of
    // R19.19 is the first of four buys five packs and no more.
    let most = (1..=60u8)
        .map(|id| {
            let mut state = duel(1, 5_000);
            state.rules.packs_per_round = 5;
            easy_plan(&state, id).packs.len()
        })
        .max();
    assert_eq!(most, Some(5));
}
