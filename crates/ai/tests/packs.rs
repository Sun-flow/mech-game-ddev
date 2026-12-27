//! R8.33, R19.18 and R19.19: the random builder and Easy buy packs with the
//! gold left after the techs, at most the match's packs per round.
//!
//! Packs are listed by kind in the order of section 12.1. Half boxes for
//! R8.34, rounded up (section 12.2): Sentinels 45 x 20, Rangers, Strikers
//! and Interceptors 35 x 10, Scouts 28 x 18, Skirmishers 24 x 18, Dragoons
//! 72 x 15, Bruisers and Shields 34 x 15, Sniper 10 x 10, Seeders 27 x 12,
//! an Echo 12 x 12, a Summoner 15 x 15.
//! The AI's zone runs from x 1,000 to 2,000 and from y 0 to 3,500 (section
//! 12.5): the random x is 1,500 +
//! `next value % 101` - 50 and the random y is y0 + hh +
//! `next value % (3,500 - 2 x hh + 1)`: % 3,481 for hh = 10, % 3,471 for
//! 15, % 3,465 for 18 and % 3,461 for 20.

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
    // x = 1,500 + 99 - 50 = 1,549; y = 18 + d2 % 3,465 = 18 + 1,036 = 1,054.
    let d = draws(1, 1, AI, 3);
    assert_eq!((d[0] % 2, d[0] % 4), (1, 3));
    assert_eq!((d[1] % 101, d[2] % 3_465), (99, 1_036));
    let mut state = duel(1, 100);
    state.banned = vec![UnitKind::Sniper, UnitKind::Skirmisher];
    let plan = random_plan(&state, 1);
    assert_eq!(plan.packs, vec![planned(UnitKind::Chaff, 1, 1_549, 1_054)]);
}

#[test]
fn r8_33_random_at_most_3_packs_however_much_gold_is_left() {
    // Match 2, round 1, gold 5,000; all 16 packs stay affordable, the
    // Summoner's among them.
    // Pack 1: d0 % 16 = 3, Scouts (56 x 36, hh = 18): x = 1,500 + 91 -
    //   50 = 1,541, y = 18 + d2 % 3,465 = 18 + 171 = 189 (box x 1,513 to
    //   1,569, y 171 to 207). Units 1 to 6.
    // Pack 2: d3 % 16 = 12, Interceptors (70 x 20, hh = 10): x = 1,500 +
    //   24 - 50 = 1,474, y = 10 + d5 % 3,481 = 10 + 2,791 = 2,801 (y 2,791
    //   to 2,811). Units 7 to 9.
    // Pack 3: d6 % 16 = 6, Chaff (72.5 x 35, hh = 18): x = 1,500 + 36 - 50
    //   = 1,486, y = 18 + d8 % 3,465 = 18 + 1,218 = 1,236 (y 1,218.5 to
    //   1,253.5). Units 10 to 27.
    // Then 4,600 gold is left, but 3 packs is the most.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 16, d[1] % 101, d[2] % 3_465), (3, 91, 171));
    assert_eq!((d[3] % 16, d[4] % 101, d[5] % 3_481), (12, 24, 2_791));
    assert_eq!((d[6] % 16, d[7] % 101, d[8] % 3_465), (6, 36, 1_218));
    let plan = random_plan(&duel(1, 5_000), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Scout, 1, 1_541, 189),
            planned(UnitKind::Interceptor, 7, 1_474, 2_801),
            planned(UnitKind::Chaff, 10, 1_486, 1_236),
        ]
    );
}

#[test]
fn r8_33_random_only_packs_the_remaining_gold_affords_and_stop_when_none() {
    // Match 2, round 1, gold 300: all 16 packs cost no more.
    // Pack 1: d0 % 16 = 3, Scouts at (1,541, 189) as above; 200 left.
    // Pack 2: the three packs of 300, Artillery, Shields and the Summoner,
    //   are no longer affordable: 13 are. d3 % 13 = 12, the last of them,
    //   Seeders (54 x 24, hh = 12): x = 1,500 + 24 - 50 = 1,474,
    //   y = 12 + d5 % 3,477 = 12 + 2,390 = 2,402 (y 2,390 to 2,414, clear
    //   of the Scouts' 171 to 207). 0 left: nothing is affordable, stop.
    let d = draws(2, 1, AI, 6);
    assert_eq!((d[0] % 16, d[3] % 13), (3, 12));
    assert_eq!((d[4] % 101, d[5] % 3_477), (24, 2_390));
    let plan = random_plan(&duel(1, 300), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Scout, 1, 1_541, 189),
            planned(UnitKind::Seeder, 7, 1_474, 2_402),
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
            planned(UnitKind::Scout, 40, 1_541, 189),
            planned(UnitKind::Interceptor, 46, 1_474, 2_801),
            planned(UnitKind::Chaff, 49, 1_486, 1_236),
        ]
    );
}

// Easy.
//
// Its packs are wide (R19.12): in the duel's zone, longer along y, a pack
// is rotated unless its box is square, so R8.34's hh is half the box's
// longer side, rounded up, and the random y is hh + `next value % (3,500 -
// 2 x hh + 1)`: % 3,357 for Dragoons (72), % 3,411 for Sentinels (45),
// % 3,431 for Rangers (35), % 3,433 for Artillery (34), % 3,445 for Scouts
// (28), % 3,447 for Seeders (27), % 3,477 for an Echo (12), % 3,481 for a
// Sniper (10).

#[test]
fn r19_18_easy_follows_the_shares() {
    // Match 3, round 1, B = 600, shares 35/35/15/15.
    // Pack 1: frontline 35 x 600 = 21,000 ties ranged; frontline wins the
    //   tie. Affordable frontline: [Sentinel, Bruiser, Dragoon]; d0 % 3 = 2,
    //   Dragoons, wide: x = 1,500 + 15 - 50 = 1,465, y = 72 + d2 % 3,357 =
    //   72 + 364 = 436. Units 1 to 4; 400 left.
    // Pack 2: frontline 21,000 - 100 x 200 = 1,000; ranged 21,000. Ranged
    //   affordable: [Striker, Ranger, Artillery, Sniper, Echo]; d3 % 5 = 0,
    //   Strikers (hh = 35): x = 1,500 + 71 - 50 = 1,521, y = 35 + d5 %
    //   3,431 = 35 + 1,408 = 1,443. Units 5 to 7; 200 left.
    // Pack 3: frontline and ranged 1,000, support and swarm 9,000: support
    //   wins the tie. Affordable support: [Interceptor, Seeder] (Shields
    //   and a Summoner cost 300); d6 % 2 = 1, Seeders: x = 1,500 + 56 - 50
    //   = 1,506, y = 27 + d8 % 3,447 = 27 + 800 = 827. Units 8 and 9.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 3_357), (2, 15, 364));
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 3_431), (0, 71, 1_408));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 3_447), (1, 56, 800));
    let plan = easy_plan(&duel(1, 600), 3);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Dragoon, 1, 1_465, 436),
            planned_wide(UnitKind::Striker, 5, 1_521, 1_443),
            planned_wide(UnitKind::Seeder, 8, 1_506, 827),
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
    // Pack 1: frontline; d0 % 3 = 0, Sentinels, wide: x = 1,500 + 91 - 50
    //   = 1,541, y = 45 + d2 % 3,411 = 45 + 756 = 801. 400 left.
    // Pack 2: ranged; d3 % 5 = 1, Rangers: x = 1,500 + 24 - 50 = 1,474,
    //   y = 35 + d5 % 3,431 = 35 + 2,040 = 2,075. 200 left.
    // Pack 3: support; [Interceptor, Seeder]; d6 % 2 = 0, Interceptors
    //   (hh = 35): x = 1,500 + 36 - 50 = 1,486, y = 35 + d8 % 3,431 = 35 +
    //   2,145 = 2,180 (box x 1,476 to 1,496, clear of the Rangers' 1,464
    //   to 1,484 only by its y, 2,145 to 2,215 against 2,040 to 2,110).
    //   All the gold and all three packs of the round are used.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 3_411), (0, 91, 756));
    assert_eq!(d[3] % 4, 0);
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 3_431), (1, 24, 2_040));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 3_431), (0, 36, 2_145));
    let plan = easy_plan(&duel(1, 600), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Sentinel, 1, 1_541, 801),
            planned_wide(UnitKind::Ranger, 3, 1_474, 2_075),
            planned_wide(UnitKind::Interceptor, 6, 1_486, 2_180),
        ]
    );
}

#[test]
fn r19_19_easy_buys_its_packs_per_round_when_it_has_the_gold() {
    // Match 5, round 1, B = 5,000: every pack stays affordable, and no
    // value is drawn between two packs.
    // Pack 1: frontline; d0 % 3 = 0, Sentinels: x = 1,500 + 87 - 50 =
    //   1,537, y = 45 + d2 % 3,411 = 45 + 2,235 = 2,280.
    // Pack 2: ranged 175,000 against frontline 155,000; d3 % 5 = 3, a
    //   Sniper (hh = 10): x = 1,500 + 36 - 50 = 1,486, y = 10 + d5 % 3,481
    //   = 10 + 1,738 = 1,748.
    // Pack 3: ranged 165,000 is still the largest; d6 % 5 = 2, Artillery
    //   (67.5 x 30, hh = 34): x = 1,500 + 38 - 50 = 1,488, y = 34 + d8 %
    //   3,433 = 34 + 1,169 = 1,203. Three packs are the round's most
    //   (R20.20), with 4,500 gold left.
    let d = draws(5, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 3_411), (0, 87, 2_235));
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 3_481), (3, 36, 1_738));
    assert_eq!((d[6] % 5, d[7] % 101, d[8] % 3_433), (2, 38, 1_169));
    let plan = easy_plan(&duel(1, 5_000), 5);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Sentinel, 1, 1_537, 2_280),
            planned(UnitKind::Sniper, 3, 1_486, 1_748),
            planned_wide(UnitKind::Artillery, 4, 1_488, 1_203),
        ]
    );
}

#[test]
fn r19_18_easy_buys_echoes_as_a_ranged_kind() {
    // Match 3, round 1, B = 600, with the four other ranged kinds banned.
    // Pack 1: frontline, the Dragoons at (1,465, 436) as above (box x
    //   1,450 to 1,480). Units 1 to 4; 400 left.
    // Pack 2: ranged 21,000 against frontline 1,000. Affordable ranged:
    //   [Echo]; d3 picks it although there is one. An Echo pack is one
    //   unit, 24 x 24, a square box that is not rotated, so hh = 12: x =
    //   1,500 + 71 - 50 = 1,521, y = 12 + d5 % 3,477 = 12 + 1,628 = 1,640
    //   (box x 1,509 to 1,533, clear of the Dragoons). Unit 5; 200 left.
    // Pack 3: frontline and ranged 1,000, support and swarm 9,000: support
    //   wins the tie. Affordable support: [Interceptor, Seeder] (Shields
    //   and a Summoner cost 300); d6 % 2 = 1, Seeders: x = 1,500 + 56 - 50
    //   = 1,506, y = 27 + d8 % 3,447 = 27 + 800 = 827. Units 6 and 7.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[4] % 101, d[5] % 3_477), (71, 1_628));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 3_447), (1, 56, 800));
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
            planned_wide(UnitKind::Dragoon, 1, 1_465, 436),
            planned(UnitKind::Echo, 5, 1_521, 1_640),
            planned_wide(UnitKind::Seeder, 6, 1_506, 827),
        ]
    );
}

#[test]
fn r19_18_easy_falls_back_to_every_affordable_kind() {
    // Match 3, round 1, B = 100: frontline wins (3,500 ties ranged) but no
    // frontline pack costs 100 or less, so the pick is among every
    // affordable kind: [Scout, Chaff, Sniper, Skirmisher]; d0 % 4 = 0,
    // Scouts (56 x 36, hh = 28): x = 1,500 + 15 - 50 = 1,465, y = 28 +
    // d2 % 3,445 = 28 + 881 = 909. Nothing is affordable after it.
    let d = draws(3, 1, AI, 3);
    assert_eq!((d[0] % 4, d[1] % 101, d[2] % 3_445), (0, 15, 881));
    let plan = easy_plan(&duel(1, 100), 3);
    assert_eq!(
        plan.packs,
        vec![planned_wide(UnitKind::Scout, 1, 1_465, 909)]
    );
}

#[test]
fn r19_18_easy_scores_with_the_gold_it_has_when_the_pack_buying_starts() {
    // Match 7, round 2: Strikers placed (units 1 to 3, out of the way at
    // (1,320, 900): their box ends at x 1,355, and no box of a random try
    // reaches below 1,450 - 20 = 1,430), gold 1,100, budget 366. R19.20:
    // the Strikers cannot level, so no value is drawn for them; R8.32:
    // d1 % 6 = 3 buys High-Caliber for 200; the second tech would cost 400
    // (d2 to d5 continue). B = 900.
    // Pack 1: 31,500 each for frontline and ranged: frontline.
    //   d6 % 3 = 0, Sentinels: x = 1,500 + 97 - 50 = 1,547,
    //   y = 45 + d8 % 3,411 = 45 + 3,134 = 3,179. Units 4 and 5; 700 left.
    // Pack 2: frontline 31,500 - 20,000 = 11,500; ranged 31,500.
    //   d9 % 5 = 1, Rangers: x = 1,500 + 23 - 50 = 1,473,
    //   y = 35 + d11 % 3,431 = 35 + 3,144 = 3,179, beside the Sentinels:
    //   its box ends at x 1,483 and theirs starts at 1,527. Units 6 to 8;
    //   500 left.
    // Pack 3: frontline 11,500, ranged 11,500, support 15 x 900 = 13,500,
    //   swarm 13,500: support. [Shield, Interceptor, Seeder, Summoner];
    //   d12 % 4 = 2, Seeders (hh = 27): x = 1,500 + 50 - 50 = 1,500,
    //   y = 27 + d14 % 3,447 = 27 + 1,793 = 1,820. Units 9 and 10.
    // (With B = 1,100, frontline's 18,500 would beat support's 16,500.)
    let d = draws(7, 2, AI, 15);
    assert_eq!(d[1] % 6, 3);
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 3_411), (0, 97, 3_134));
    assert_eq!((d[9] % 5, d[10] % 101, d[11] % 3_431), (1, 23, 3_144));
    assert_eq!((d[12] % 4, d[13] % 101, d[14] % 3_447), (2, 50, 1_793));
    let mut state = duel(2, 1_100);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 1_320, 900)]);
    let plan = easy_plan(&state, 7);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Sentinel, 4, 1_547, 3_179),
            planned_wide(UnitKind::Ranger, 6, 1_473, 3_179),
            planned_wide(UnitKind::Seeder, 9, 1_500, 1_820),
        ]
    );
}

#[test]
fn r19_18_easy_never_buys_a_banned_kind() {
    // Match 3, round 1, B = 600, frontline first, but Dragoons (which d0
    // would pick, d0 % 3 = 2) are banned with the Bruisers: the frontline
    // list is [Sentinel] and d0 picks it.
    // x = 1,500 + 15 - 50 = 1,465; y = 45 + d2 % 3,411 = 45 + 3,208 = 3,253.
    let d = draws(3, 1, AI, 3);
    assert_eq!(d[2] % 3_411, 3_208);
    let mut state = duel(1, 600);
    state.banned = vec![UnitKind::Bruiser, UnitKind::Dragoon];
    let plan = easy_plan(&state, 3);
    assert_eq!(
        plan.packs[0],
        planned_wide(UnitKind::Sentinel, 1, 1_465, 3_253)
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
