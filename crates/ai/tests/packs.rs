//! R8.33: the AI buys packs with the gold left after the techs, chosen by
//! the random or the counter-picking builder, at most 3 per round.
//!
//! Packs are listed by kind in the order of section 12.1. Half boxes for
//! R8.34, rounded up (section 12.2): Sentinels 45 x 20, Rangers, Strikers
//! and Interceptors 35 x 10, Scouts 28 x 18, Skirmishers 24 x 18, Dragoons
//! 72 x 15, Bruisers and Shields 34 x 15, Sniper 10 x 10, Echoes 27 x 12.
//! The AI's zone runs from x 720 to 1,440 and from y 0 to 2,520 (section
//! 12.5): the random x is 1,080 +
//! `next value % 101` - 50 and the random y is y0 + hh +
//! `next value % (2,520 - 2 x hh + 1)`: % 2,501 for hh = 10, % 2,491 for
//! 15, % 2,485 for 18 and % 2,481 for 20.

mod common;

use ai::{CategoryCounts, LastRound};
use common::{AI, counter_plan, draws, duel, give_packs, placed, planned, random_plan, tech};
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
    // Match 2, round 1, gold 5,000; all 15 packs stay affordable.
    // Pack 1: d0 % 15 = 0, Strikers (70 x 20, hh = 10): x = 1,080 + 91 -
    //   50 = 1,121, y = 10 + d2 % 2,501 = 10 + 2,495 = 2,505 (box x 1,086
    //   to 1,156, y 2,495 to 2,515). Units 1 to 3.
    // Pack 2: d3 % 15 = 1, Sentinels (90 x 40, hh = 20): x = 1,080 + 24 -
    //   50 = 1,054, y = 20 + d5 % 2,481 = 20 + 875 = 895 (y 875 to 915).
    //   Units 4 and 5.
    // Pack 3: d6 % 15 = 10, Berserkers (105 x 30, hh = 15): x = 1,080 + 36
    //   - 50 = 1,066, y = 15 + d8 % 2,491 = 15 + 1,346 = 1,361 (y 1,346 to
    //   1,376). Units 6 to 8.
    // Then 4,400 gold is left, but 3 packs is the most.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 15, d[1] % 101, d[2] % 2_501), (0, 91, 2_495));
    assert_eq!((d[3] % 15, d[4] % 101, d[5] % 2_481), (1, 24, 875));
    assert_eq!((d[6] % 15, d[7] % 101, d[8] % 2_491), (10, 36, 1_346));
    let plan = random_plan(&duel(1, 5_000), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Striker, 1, 1_121, 2_505),
            planned(UnitKind::Sentinel, 4, 1_054, 895),
            planned(UnitKind::Berserker, 6, 1_066, 1_361),
        ]
    );
}

#[test]
fn r8_33_random_only_packs_the_remaining_gold_affords_and_stop_when_none() {
    // Match 2, round 1, gold 300: all 15 packs cost no more.
    // Pack 1: d0 % 15 = 0, Strikers at (1,121, 2,505) as above; 100 left.
    // Pack 2: affordable [Scout, Chaff, Sniper, Skirmisher]; d3 % 4 = 0,
    //   Scouts (56 x 36, hh = 18): x = 1,080 + 24 - 50 = 1,054,
    //   y = 18 + d5 % 2,485 = 18 + 302 = 320 (y 302 to 338, clear of the
    //   Strikers' 2,495 to 2,515). 0 left: nothing is affordable, stop.
    let d = draws(2, 1, AI, 6);
    assert_eq!(d[3] % 4, 0);
    assert_eq!((d[4] % 101, d[5] % 2_485), (24, 302));
    let plan = random_plan(&duel(1, 300), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Striker, 1, 1_121, 2_505),
            planned(UnitKind::Scout, 4, 1_054, 320),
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
            planned(UnitKind::Striker, 40, 1_121, 2_505),
            planned(UnitKind::Sentinel, 43, 1_054, 895),
            planned(UnitKind::Berserker, 45, 1_066, 1_361),
        ]
    );
}

// The counter-picking builder.

/// What the AI saw in a round another team won against `army`.
fn lost_to(army: CategoryCounts) -> LastRound {
    LastRound {
        won_by_another_team: true,
        opposing_army: army,
    }
}

/// An army of 3 ranged units and 1 frontline unit: ranged x 5 = 15 >
/// N x 2 = 8; frontline x 5 = 5 is not.
fn ranged_heavy() -> CategoryCounts {
    CategoryCounts {
        frontline: 1,
        ranged: 3,
        support: 0,
        swarm: 0,
    }
}

#[test]
fn r8_33_counter_picking_follows_the_target_shares() {
    // Match 3, round 1, B = 600, shares 35/35/15/15.
    // Pack 1: frontline 35 x 600 = 21,000 ties ranged; frontline wins the
    //   tie. Affordable frontline: [Sentinel, Bruiser, Dragoon]; d0 % 3 = 2,
    //   Dragoons: x = 1,080 + 15 - 50 = 1,045, y = 15 + d2 % 2,491 = 15 +
    //   2,100 = 2,115 (y 2,100 to 2,130). Units 1 to 4; 400 left.
    // Pack 2: frontline 21,000 - 100 x 200 = 1,000; ranged 21,000. Ranged
    //   affordable: [Striker, Ranger, Artillery, Sniper, Echo]; d3 % 5 = 0,
    //   Strikers: x = 1,080 + 71 - 50 = 1,101, y = 10 + d5 % 2,501 = 10 +
    //   2,482 = 2,492 (y 2,482 to 2,502). Units 5 to 7; 200 left.
    // Pack 3: frontline 1,000, ranged 1,000, support 9,000, swarm 9,000:
    //   support wins the tie. Affordable support: [Interceptor, Seeder]
    //   (Shields cost 300); d6 % 2 = 1, Seeders (54 x 24, hh = 12):
    //   x = 1,080 + 56 - 50 = 1,086, y = 12 + d8 % 2,497 = 12 + 1,655 =
    //   1,667 (y 1,655 to 1,679). Units 8 and 9.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 2_491), (2, 15, 2_100));
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 2_501), (0, 71, 2_482));
    assert_eq!((d[6] % 2, d[7] % 101, d[8] % 2_497), (1, 56, 1_655));
    let plan = counter_plan(&duel(1, 600), 3, &LastRound::default());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Dragoon, 1, 1_045, 2_115),
            planned(UnitKind::Striker, 5, 1_101, 2_492),
            planned(UnitKind::Seeder, 8, 1_086, 1_667),
        ]
    );
}

#[test]
fn r8_33_counter_picking_buys_echoes_as_a_ranged_kind() {
    // Match 3, round 1, B = 600, with the four other ranged kinds banned.
    // Pack 1: frontline, the Dragoons at (1,045, 2,115) as above. Units 1
    //   to 4; 400 left.
    // Pack 2: ranged 21,000 against frontline 1,000. Affordable ranged:
    //   [Echo]; d3 picks it although there is one. Echoes are 54 x 24, so
    //   hh = 12: x = 1,080 + 71 - 50 = 1,101, y = 12 + d5 % 2,497 = 12 +
    //   128 = 140 (box x 1,074 to 1,128, y 128 to 152). Units 5 and 6; 200
    //   left.
    // Pack 3: support, the Seeders at (1,086, 1,667) as above (y 1,655 to
    //   1,679, clear of the Echoes). Units 7 and 8.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[4] % 101, d[5] % 2_497), (71, 128));
    let mut state = duel(1, 600);
    state.banned = vec![
        UnitKind::Striker,
        UnitKind::Ranger,
        UnitKind::Artillery,
        UnitKind::Sniper,
    ];
    let plan = counter_plan(&state, 3, &LastRound::default());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Dragoon, 1, 1_045, 2_115),
            planned(UnitKind::Echo, 5, 1_101, 140),
            planned(UnitKind::Seeder, 7, 1_086, 1_667),
        ]
    );
}

#[test]
fn r8_33_counter_picking_falls_back_to_every_affordable_pack() {
    // Match 3, round 1, B = 100: frontline wins (3,500 ties ranged) but no
    // frontline pack costs 100 or less, so the pick is among every
    // affordable pack: [Scout, Chaff, Sniper, Skirmisher]; d0 % 4 = 0,
    // Scouts: x = 1,080 + 15 - 50 = 1,045, y = 18 + d2 % 2,485 = 18 + 2,401
    // = 2,419.
    let d = draws(3, 1, AI, 3);
    assert_eq!((d[0] % 4, d[1] % 101, d[2] % 2_485), (0, 15, 2_401));
    let plan = counter_plan(&duel(1, 100), 3, &LastRound::default());
    assert_eq!(plan.packs, vec![planned(UnitKind::Scout, 1, 1_045, 2_419)]);
}

#[test]
fn r8_33_counter_picking_adjusts_the_shares_after_a_round_another_team_won() {
    // Ranged-heavy army: shares frontline 25, ranged 20, support 30,
    // swarm 25. Match 3, round 1, B = 600.
    // Pack 1: 15,000 / 12,000 / 18,000 / 15,000: support. [Shield,
    //   Interceptor, Seeder]; d0 % 3 = 2, Seeders (54 x 24, hh = 12):
    //   x = 1,080 + 15 - 50 = 1,045, y = 12 + d2 % 2,497 = 12 + 981 = 993.
    //   Units 1 and 2; 400 left.
    // Pack 2: support 18,000 - 20,000 = -2,000; frontline 15,000 ties
    //   swarm and wins. [Sentinel, Bruiser, Dragoon]; d3 % 3 = 0,
    //   Sentinels: x = 1,080 + 71 - 50 = 1,101, y = 20 + d5 % 2,481 = 20 +
    //   938 = 958 (box x 1,056 to 1,146, y 938 to 978; the Seeders' ends at
    //   x 1,072). Units 3 and 4; 200 left.
    // Pack 3: frontline -5,000, ranged 12,000, swarm 15,000: swarm.
    //   [Scout, Chaff, Skirmisher, Berserker]; d6 % 4 = 1, Chaff (72.5 x
    //   35, hh = 18): x = 1,080 + 56 - 50 = 1,086, y = 18 + d8 % 2,485 = 18
    //   + 1,556 = 1,574. Units 5 to 22.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 2_497), (2, 15, 981));
    assert_eq!((d[3] % 3, d[4] % 101, d[5] % 2_481), (0, 71, 938));
    assert_eq!((d[6] % 4, d[7] % 101, d[8] % 2_485), (1, 56, 1_556));
    let plan = counter_plan(&duel(1, 600), 3, &lost_to(ranged_heavy()));
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Seeder, 1, 1_045, 993),
            planned(UnitKind::Sentinel, 3, 1_101, 958),
            planned(UnitKind::Chaff, 5, 1_086, 1_574),
        ]
    );
}

#[test]
fn r8_33_counter_picking_keeps_the_target_shares_when_no_other_team_won() {
    // A draw, a timeout or a round the AI won: the same army changes
    // nothing, and the plan is that of the target shares above.
    let not_lost = LastRound {
        won_by_another_team: false,
        opposing_army: ranged_heavy(),
    };
    let state = duel(1, 600);
    assert_eq!(
        counter_plan(&state, 3, &not_lost),
        counter_plan(&state, 3, &LastRound::default())
    );
    assert_eq!(
        counter_plan(&state, 3, &not_lost).packs[0],
        planned(UnitKind::Dragoon, 1, 1_045, 2_115)
    );
}

#[test]
fn r8_33_counter_picking_scores_with_the_gold_left_after_the_techs() {
    // Match 1, round 2: Strikers placed (units 1 to 3, out of the way at
    // (900, 900): their box ends at x 935, and no box of a random try
    // reaches below 1,030 - 72 = 958), gold 1,100, budget 366. R8.32:
    // d1 % 6 = 3 buys High-Caliber for 200; the second tech would cost 400
    // (d2 to d5 continue). B = 900.
    // Pack 1: 31,500 each for frontline and ranged: frontline.
    //   d6 % 3 = 0, Sentinels: x = 1,080 + 45 - 50 = 1,075,
    //   y = 20 + d8 % 2,481 = 20 + 437 = 457. Units 4 and 5; 700 left.
    // Pack 2: frontline 31,500 - 20,000 = 11,500; ranged 31,500.
    //   [Striker, Ranger, Artillery, Sniper, Echo]; d9 % 5 = 0, Strikers:
    //   x = 1,080 + 26 - 50 = 1,056, y = 10 +
    //   d11 % 2,501 = 10 + 1,679 = 1,689. Units 6 to 8; 500 left.
    // Pack 3: frontline 11,500, ranged 11,500, support 15 x 900 = 13,500,
    //   swarm 13,500: support. [Shield, Interceptor, Seeder]; d12 % 3 = 2,
    //   Seeders (54 x 24, hh = 12): x = 1,080 + 82 - 50 = 1,112,
    //   y = 12 + d14 % 2,497 = 12 + 1,242 = 1,254.
    // (With B = 1,100, frontline's 18,500 would beat support's 16,500.)
    let d = draws(1, 2, AI, 15);
    assert_eq!(d[1] % 6, 3);
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 2_481), (0, 45, 437));
    assert_eq!((d[9] % 5, d[10] % 101, d[11] % 2_501), (0, 26, 1_679));
    assert_eq!((d[12] % 3, d[13] % 101, d[14] % 2_497), (2, 82, 1_242));
    let mut state = duel(2, 1_100);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 900, 900)]);
    let plan = counter_plan(&state, 1, &LastRound::default());
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 4, 1_075, 457),
            planned(UnitKind::Striker, 6, 1_056, 1_689),
            planned(UnitKind::Seeder, 9, 1_112, 1_254),
        ]
    );
}

#[test]
fn r8_33_counter_picking_never_buys_a_banned_kind() {
    // Match 3, round 1, B = 600, frontline first, but Dragoons (which d0
    // would pick, d0 % 3 = 2) are banned with the Bruisers: the frontline
    // list is [Sentinel] and d0 picks it.
    // x = 1,080 + 15 - 50 = 1,045; y = 20 + d2 % 2,481 = 20 + 1,429 = 1,449.
    let d = draws(3, 1, AI, 3);
    assert_eq!(d[2] % 2_481, 1_429);
    let mut state = duel(1, 600);
    state.banned = vec![UnitKind::Bruiser, UnitKind::Dragoon];
    let plan = counter_plan(&state, 3, &LastRound::default());
    assert_eq!(plan.packs[0], planned(UnitKind::Sentinel, 1, 1_045, 1_449));
}
