//! R8.33: the AI buys packs with the gold left after the techs, chosen by
//! the random or the counter-picking builder, at most 3 per round.
//!
//! Packs are listed by kind in the order of section 12.1. Half boxes for
//! R8.34, rounded up (section 12.2): Sentinels 45 x 20, Rangers, Strikers
//! and Interceptors 35 x 10, Scouts 28 x 18, Skirmishers 24 x 18, Dragoons
//! 72 x 15, Shields 34 x 15, Sniper 10 x 10. The AI's zone runs from x 480
//! to 960 and from y 0 to 1,680 (section 12.5): the random x is 720 +
//! `next value % 101` - 50 and the random y is y0 + hh +
//! `next value % (1,680 - 2 x hh + 1)`: % 1,661 for hh = 10, % 1,651 for
//! 15, % 1,645 for 18 and % 1,641 for 20.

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
    // x = 720 + 99 - 50 = 769; y = 18 + d2 % 1,645 = 18 + 196 = 214.
    let d = draws(1, 1, AI, 3);
    assert_eq!((d[0] % 2, d[0] % 4), (1, 3));
    assert_eq!((d[1] % 101, d[2] % 1_645), (99, 196));
    let mut state = duel(1, 100);
    state.banned = vec![UnitKind::Sniper, UnitKind::Skirmisher];
    let plan = random_plan(&state, 1);
    assert_eq!(plan.packs, vec![planned(UnitKind::Chaff, 1, 769, 214)]);
}

#[test]
fn r8_33_random_at_most_3_packs_however_much_gold_is_left() {
    // Match 2, round 1, gold 5,000; all 13 packs stay affordable.
    // Pack 1: d0 % 13 = 1, Sentinels: x = 720 + 91 - 50 = 761,
    //   y = 20 + d2 % 1,641 = 20 + 1,131 = 1,151 (box x 716 to 806, y 1,131
    //   to 1,171). Units 1 and 2.
    // Pack 2: d3 % 13 = 12, Interceptors: x = 720 + 24 - 50 = 694,
    //   y = 10 + d5 % 1,661 = 10 + 1,543 = 1,553 (y 1,543 to 1,563). Units
    //   3 to 5.
    // Pack 3: d6 % 13 = 8, Skirmishers: x = 720 + 36 - 50 = 706,
    //   y = 18 + d8 % 1,645 = 18 + 1,393 = 1,411 (y 1,393.5 to 1,428.5).
    //   Units 6 to 17.
    // Then 4,500 gold is left, but 3 packs is the most.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 13, d[1] % 101, d[2] % 1_641), (1, 91, 1_131));
    assert_eq!((d[3] % 13, d[4] % 101, d[5] % 1_661), (12, 24, 1_543));
    assert_eq!((d[6] % 13, d[7] % 101, d[8] % 1_645), (8, 36, 1_393));
    let plan = random_plan(&duel(1, 5_000), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 1, 761, 1_151),
            planned(UnitKind::Interceptor, 3, 694, 1_553),
            planned(UnitKind::Skirmisher, 6, 706, 1_411),
        ]
    );
}

#[test]
fn r8_33_random_only_packs_the_remaining_gold_affords_and_stop_when_none() {
    // Match 2, round 1, gold 300: all 13 packs cost no more.
    // Pack 1: d0 % 13 = 1, Sentinels at (761, 1,151) as above; 100 left.
    // Pack 2: affordable [Scout, Chaff, Sniper, Skirmisher]; d3 % 4 = 0,
    //   Scouts (56 x 36, hh = 18): x = 720 + 24 - 50 = 694,
    //   y = 18 + d5 % 1,645 = 18 + 442 = 460 (y 442 to 478, clear of the
    //   Sentinels' 1,131 to 1,171). 0 left: nothing is affordable, stop.
    let d = draws(2, 1, AI, 6);
    assert_eq!(d[3] % 4, 0);
    assert_eq!((d[4] % 101, d[5] % 1_645), (24, 442));
    let plan = random_plan(&duel(1, 300), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 1, 761, 1_151),
            planned(UnitKind::Scout, 3, 694, 460),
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
            planned(UnitKind::Sentinel, 40, 761, 1_151),
            planned(UnitKind::Interceptor, 42, 694, 1_553),
            planned(UnitKind::Skirmisher, 45, 706, 1_411),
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
    //   Dragoons: x = 720 + 15 - 50 = 685, y = 15 + d2 % 1,651 = 15 + 244
    //   = 259 (y 244 to 274). Units 1 to 4; 400 left.
    // Pack 2: frontline 21,000 - 100 x 200 = 1,000; ranged 21,000. Ranged
    //   affordable: [Striker, Ranger, Artillery, Sniper]; d3 % 4 = 1,
    //   Rangers: x = 720 + 71 - 50 = 741, y = 10 + d5 % 1,661 = 10 + 293
    //   = 303 (y 293 to 313). Units 5 to 7; 200 left.
    // Pack 3: frontline 1,000, ranged 1,000, support 9,000, swarm 9,000:
    //   support wins the tie. Affordable support: [Interceptor] (Shields
    //   cost 300); d6 picks it although there is one.
    //   x = 720 + 56 - 50 = 726, y = 10 + d8 % 1,661 = 10 + 49 = 59 (y 49
    //   to 69). Units 8 to 10.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 1_651), (2, 15, 244));
    assert_eq!((d[3] % 4, d[4] % 101, d[5] % 1_661), (1, 71, 293));
    assert_eq!((d[7] % 101, d[8] % 1_661), (56, 49));
    let plan = counter_plan(&duel(1, 600), 3, &LastRound::default());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Dragoon, 1, 685, 259),
            planned(UnitKind::Ranger, 5, 741, 303),
            planned(UnitKind::Interceptor, 8, 726, 59),
        ]
    );
}

#[test]
fn r8_33_counter_picking_falls_back_to_every_affordable_pack() {
    // Match 3, round 1, B = 100: frontline wins (3,500 ties ranged) but no
    // frontline pack costs 100 or less, so the pick is among every
    // affordable pack: [Scout, Chaff, Sniper, Skirmisher]; d0 % 4 = 0,
    // Scouts: x = 720 + 15 - 50 = 685, y = 18 + d2 % 1,645 = 18 + 126 = 144.
    let d = draws(3, 1, AI, 3);
    assert_eq!((d[0] % 4, d[1] % 101, d[2] % 1_645), (0, 15, 126));
    let plan = counter_plan(&duel(1, 100), 3, &LastRound::default());
    assert_eq!(plan.packs, vec![planned(UnitKind::Scout, 1, 685, 144)]);
}

#[test]
fn r8_33_counter_picking_adjusts_the_shares_after_a_round_another_team_won() {
    // Ranged-heavy army: shares frontline 25, ranged 20, support 30,
    // swarm 25. Match 3, round 1, B = 600.
    // Pack 1: 15,000 / 12,000 / 18,000 / 15,000: support. [Shield,
    //   Interceptor]; d0 % 2 = 0, Shields: x = 720 + 15 - 50 = 685,
    //   y = 15 + d2 % 1,651 = 15 + 244 = 259. Units 1 and 2; 300 left.
    // Pack 2: support 18,000 - 30,000 = -12,000; frontline 15,000 ties
    //   swarm and wins. [Sentinel, Bruiser, Dragoon]; d3 % 3 = 0,
    //   Sentinels: x = 720 + 71 - 50 = 741, y = 20 + d5 % 1,641 = 20 +
    //   1,556 = 1,576. Units 3 and 4; 100 left.
    // Pack 3: frontline -5,000, ranged 12,000, swarm 15,000: swarm.
    //   [Scout, Chaff, Skirmisher] (Berserkers cost 200); d6 % 3 = 2,
    //   Skirmishers: x = 720 + 56 - 50 = 726, y = 18 + d8 % 1,645 = 18 +
    //   716 = 734. Units 5 to 16.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 2, d[1] % 101, d[2] % 1_651), (0, 15, 244));
    assert_eq!((d[3] % 3, d[4] % 101, d[5] % 1_641), (0, 71, 1_556));
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 1_645), (2, 56, 716));
    let plan = counter_plan(&duel(1, 600), 3, &lost_to(ranged_heavy()));
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Shield, 1, 685, 259),
            planned(UnitKind::Sentinel, 3, 741, 1_576),
            planned(UnitKind::Skirmisher, 5, 726, 734),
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
        planned(UnitKind::Dragoon, 1, 685, 259)
    );
}

#[test]
fn r8_33_counter_picking_scores_with_the_gold_left_after_the_techs() {
    // Match 1, round 2: Strikers placed (units 1 to 3, out of the way at
    // (900, 900): their box starts at x 865, and no box of a random try
    // reaches past 770 + 72 = 842), gold 1,100, budget 366. R8.32:
    // d1 % 6 = 3 buys High-Caliber for 200; the second tech would cost 400
    // (d2 to d5 continue). B = 900.
    // Pack 1: 31,500 each for frontline and ranged: frontline.
    //   d6 % 3 = 0, Sentinels: x = 720 + 45 - 50 = 715,
    //   y = 20 + d8 % 1,641 = 20 + 1,271 = 1,291. Units 4 and 5; 700 left.
    // Pack 2: frontline 31,500 - 20,000 = 11,500; ranged 31,500.
    //   d9 % 4 = 0, Strikers: x = 720 + 26 - 50 = 696, y = 10 +
    //   d11 % 1,661 = 10 + 651 = 661. Units 6 to 8; 500 left.
    // Pack 3: frontline 11,500, ranged 11,500, support 15 x 900 = 13,500,
    //   swarm 13,500: support. [Shield, Interceptor]; d12 % 2 = 1,
    //   Interceptors: x = 720 + 82 - 50 = 752, y = 10 + d14 % 1,661 = 10 +
    //   417 = 427.
    // (With B = 1,100, frontline's 18,500 would beat support's 16,500.)
    let d = draws(1, 2, AI, 15);
    assert_eq!(d[1] % 6, 3);
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 1_641), (0, 45, 1_271));
    assert_eq!((d[9] % 4, d[10] % 101, d[11] % 1_661), (0, 26, 651));
    assert_eq!((d[12] % 2, d[13] % 101, d[14] % 1_661), (1, 82, 417));
    let mut state = duel(2, 1_100);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 900, 900)]);
    let plan = counter_plan(&state, 1, &LastRound::default());
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 4, 715, 1_291),
            planned(UnitKind::Striker, 6, 696, 661),
            planned(UnitKind::Interceptor, 9, 752, 427),
        ]
    );
}

#[test]
fn r8_33_counter_picking_never_buys_a_banned_kind() {
    // Match 3, round 1, B = 600, frontline first, but Dragoons (which d0
    // would pick, d0 % 3 = 2) are banned with the Bruisers: the frontline
    // list is [Sentinel] and d0 picks it.
    // x = 720 + 15 - 50 = 685; y = 20 + d2 % 1,641 = 20 + 940 = 960.
    let d = draws(3, 1, AI, 3);
    assert_eq!(d[2] % 1_641, 940);
    let mut state = duel(1, 600);
    state.banned = vec![UnitKind::Bruiser, UnitKind::Dragoon];
    let plan = counter_plan(&state, 3, &LastRound::default());
    assert_eq!(plan.packs[0], planned(UnitKind::Sentinel, 1, 685, 960));
}
