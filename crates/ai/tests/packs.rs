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
    // Match 2, round 1, gold 5,000; all 14 packs stay affordable.
    // Pack 1: d0 % 14 = 1, Sentinels: x = 1,080 + 91 - 50 = 1,121,
    //   y = 20 + d2 % 2,481 = 20 + 1,497 = 1,517 (box x 1,076 to 1,166, y
    //   1,497 to 1,537). Units 1 and 2.
    // Pack 2: d3 % 14 = 4, Bruisers (67.5 x 30, hh = 15): x = 1,080 + 24 -
    //   50 = 1,054, y = 15 + d5 % 2,491 = 15 + 1,241 = 1,256 (y 1,241 to
    //   1,271). Units 3 and 4.
    // Pack 3: d6 % 14 = 2, Rangers: x = 1,080 + 36 - 50 = 1,066,
    //   y = 10 + d8 % 2,501 = 10 + 601 = 611 (y 601 to 621). Units 5 to 7.
    // Then 4,400 gold is left, but 3 packs is the most.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 14, d[1] % 101, d[2] % 2_481), (1, 91, 1_497));
    assert_eq!((d[3] % 14, d[4] % 101, d[5] % 2_491), (4, 24, 1_241));
    assert_eq!((d[6] % 14, d[7] % 101, d[8] % 2_501), (2, 36, 601));
    let plan = random_plan(&duel(1, 5_000), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 1, 1_121, 1_517),
            planned(UnitKind::Bruiser, 3, 1_054, 1_256),
            planned(UnitKind::Ranger, 5, 1_066, 611),
        ]
    );
}

#[test]
fn r8_33_random_only_packs_the_remaining_gold_affords_and_stop_when_none() {
    // Match 2, round 1, gold 300: all 14 packs cost no more.
    // Pack 1: d0 % 14 = 1, Sentinels at (1,121, 1,517) as above; 100 left.
    // Pack 2: affordable [Scout, Chaff, Sniper, Skirmisher]; d3 % 4 = 0,
    //   Scouts (56 x 36, hh = 18): x = 1,080 + 24 - 50 = 1,054,
    //   y = 18 + d5 % 2,485 = 18 + 302 = 320 (y 302 to 338, clear of the
    //   Sentinels' 1,497 to 1,537). 0 left: nothing is affordable, stop.
    let d = draws(2, 1, AI, 6);
    assert_eq!(d[3] % 4, 0);
    assert_eq!((d[4] % 101, d[5] % 2_485), (24, 302));
    let plan = random_plan(&duel(1, 300), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 1, 1_121, 1_517),
            planned(UnitKind::Scout, 3, 1_054, 320),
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
            planned(UnitKind::Sentinel, 40, 1_121, 1_517),
            planned(UnitKind::Bruiser, 42, 1_054, 1_256),
            planned(UnitKind::Ranger, 44, 1_066, 611),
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
    //   support wins the tie. Affordable support: [Interceptor] (Shields
    //   cost 300); d6 picks it although there is one.
    //   x = 1,080 + 56 - 50 = 1,086, y = 10 + d8 % 2,501 = 10 + 204 = 214
    //   (y 204 to 224). Units 8 to 10.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 2_491), (2, 15, 2_100));
    assert_eq!((d[3] % 5, d[4] % 101, d[5] % 2_501), (0, 71, 2_482));
    assert_eq!((d[7] % 101, d[8] % 2_501), (56, 204));
    let plan = counter_plan(&duel(1, 600), 3, &LastRound::default());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Dragoon, 1, 1_045, 2_115),
            planned(UnitKind::Striker, 5, 1_101, 2_492),
            planned(UnitKind::Interceptor, 8, 1_086, 214),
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
    // Pack 3: support, the Interceptors at (1,086, 214) as above (y 204 to
    //   224, clear of the Echoes). Units 7 to 9.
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
            planned(UnitKind::Interceptor, 7, 1_086, 214),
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
    //   Interceptor]; d0 % 2 = 0, Shields: x = 1,080 + 15 - 50 = 1,045,
    //   y = 15 + d2 % 2,491 = 15 + 2,100 = 2,115. Units 1 and 2; 300 left.
    // Pack 2: support 18,000 - 30,000 = -12,000; frontline 15,000 ties
    //   swarm and wins. [Sentinel, Bruiser, Dragoon]; d3 % 3 = 0,
    //   Sentinels: x = 1,080 + 71 - 50 = 1,101, y = 20 + d5 % 2,481 = 20 +
    //   938 = 958. Units 3 and 4; 100 left.
    // Pack 3: frontline -5,000, ranged 12,000, swarm 15,000: swarm.
    //   [Scout, Chaff, Skirmisher] (Berserkers cost 200); d6 % 3 = 2,
    //   Skirmishers: x = 1,080 + 56 - 50 = 1,086, y = 18 + d8 % 2,485 = 18
    //   + 1,556 = 1,574. Units 5 to 16.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 2, d[1] % 101, d[2] % 2_491), (0, 15, 2_100));
    assert_eq!((d[3] % 3, d[4] % 101, d[5] % 2_481), (0, 71, 938));
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 2_485), (2, 56, 1_556));
    let plan = counter_plan(&duel(1, 600), 3, &lost_to(ranged_heavy()));
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Shield, 1, 1_045, 2_115),
            planned(UnitKind::Sentinel, 3, 1_101, 958),
            planned(UnitKind::Skirmisher, 5, 1_086, 1_574),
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
    //   swarm 13,500: support. [Shield, Interceptor]; d12 % 2 = 1,
    //   Interceptors: x = 1,080 + 82 - 50 = 1,112, y = 10 + d14 % 2,501 =
    //   10 + 73 = 83.
    // (With B = 1,100, frontline's 18,500 would beat support's 16,500.)
    let d = draws(1, 2, AI, 15);
    assert_eq!(d[1] % 6, 3);
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 2_481), (0, 45, 437));
    assert_eq!((d[9] % 5, d[10] % 101, d[11] % 2_501), (0, 26, 1_679));
    assert_eq!((d[12] % 2, d[13] % 101, d[14] % 2_501), (1, 82, 73));
    let mut state = duel(2, 1_100);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 900, 900)]);
    let plan = counter_plan(&state, 1, &LastRound::default());
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 4, 1_075, 457),
            planned(UnitKind::Striker, 6, 1_056, 1_689),
            planned(UnitKind::Interceptor, 9, 1_112, 83),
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
