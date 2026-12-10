//! R8.33: the AI buys packs with the gold left after the techs, chosen by
//! the random or the counter-picking builder, at most 3 per round.
//!
//! Packs are listed by kind in the order of section 12.1. Half boxes for
//! R8.34, rounded up (section 12.2): Sentinels 45 x 20, Rangers, Strikers
//! and Interceptors 35 x 10, Scouts 28 x 18, Skirmishers 24 x 18, Dragoons
//! 72 x 15, Shields 34 x 15, Sniper 10 x 10. The random y is y0 + hh +
//! `next value % (960 - 2 x hh + 1)`.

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
    // x = 1,260 + 99 - 50 = 1,309; y = 18 + 291 = 309.
    let d = draws(1, 1, AI, 3);
    assert_eq!((d[0] % 2, d[0] % 4), (1, 3));
    assert_eq!((d[1] % 101, d[2] % 925), (99, 291));
    let mut state = duel(1, 100);
    state.banned = vec![UnitKind::Sniper, UnitKind::Skirmisher];
    let plan = random_plan(&state, 1);
    assert_eq!(plan.packs, vec![planned(UnitKind::Chaff, 1, 1_309, 309)]);
}

#[test]
fn r8_33_random_at_most_3_packs_however_much_gold_is_left() {
    // Match 2, round 1, gold 5,000; all 13 packs stay affordable.
    // Pack 1: d0 % 13 = 1, Sentinels: x = 1,260 + 91 - 50 = 1,301,
    //   y = 20 + d2 % 921 = 20 + 360 = 380 (box x 1,256 to 1,346, y 360 to
    //   400). Units 1 and 2.
    // Pack 2: d3 % 13 = 12, Interceptors: x = 1,260 + 24 - 50 = 1,234,
    //   y = 10 + 84 = 94 (y 84 to 104). Units 3 to 5.
    // Pack 3: d6 % 13 = 8, Skirmishers: x = 1,260 + 36 - 50 = 1,246,
    //   y = 18 + 813 = 831 (y 813.5 to 848.5). Units 6 to 17.
    // Then 4,500 gold is left, but 3 packs is the most.
    let d = draws(2, 1, AI, 9);
    assert_eq!((d[0] % 13, d[1] % 101, d[2] % 921), (1, 91, 360));
    assert_eq!((d[3] % 13, d[4] % 101, d[5] % 941), (12, 24, 84));
    assert_eq!((d[6] % 13, d[7] % 101, d[8] % 925), (8, 36, 813));
    let plan = random_plan(&duel(1, 5_000), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 1, 1_301, 380),
            planned(UnitKind::Interceptor, 3, 1_234, 94),
            planned(UnitKind::Skirmisher, 6, 1_246, 831),
        ]
    );
}

#[test]
fn r8_33_random_only_packs_the_remaining_gold_affords_and_stop_when_none() {
    // Match 2, round 1, gold 300: all 13 packs cost no more.
    // Pack 1: d0 % 13 = 1, Sentinels at (1,301, 380) as above; 100 left.
    // Pack 2: affordable [Scout, Chaff, Sniper, Skirmisher]; d3 % 4 = 0,
    //   Scouts (56 x 36, hh = 18): x = 1,260 + 24 - 50 = 1,234,
    //   y = 18 + d5 % 925 = 18 + 417 = 435 (y 417 to 453, clear of the
    //   Sentinels' 360 to 400). 0 left: nothing is affordable, stop.
    let d = draws(2, 1, AI, 6);
    assert_eq!(d[3] % 4, 0);
    assert_eq!((d[4] % 101, d[5] % 925), (24, 417));
    let plan = random_plan(&duel(1, 300), 2);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 1, 1_301, 380),
            planned(UnitKind::Scout, 3, 1_234, 435),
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
            planned(UnitKind::Sentinel, 40, 1_301, 380),
            planned(UnitKind::Interceptor, 42, 1_234, 94),
            planned(UnitKind::Skirmisher, 45, 1_246, 831),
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
    //   Dragoons: x = 1,260 + 15 - 50 = 1,225, y = 15 + 574 = 589.
    //   Units 1 to 4; 400 left.
    // Pack 2: frontline 21,000 - 100 x 200 = 1,000; ranged 21,000. Ranged
    //   affordable: [Striker, Ranger, Artillery, Sniper]; d3 % 4 = 1,
    //   Rangers: x = 1,260 + 71 - 50 = 1,281, y = 10 + 695 = 705.
    //   Units 5 to 7; 200 left.
    // Pack 3: frontline 1,000, ranged 1,000, support 9,000, swarm 9,000:
    //   support wins the tie. Affordable support: [Interceptor] (Shields
    //   cost 300); d6 picks it although there is one.
    //   x = 1,260 + 56 - 50 = 1,266, y = 10 + 411 = 421. Units 8 to 10.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 3, d[1] % 101, d[2] % 931), (2, 15, 574));
    assert_eq!((d[3] % 4, d[4] % 101, d[5] % 941), (1, 71, 695));
    assert_eq!((d[7] % 101, d[8] % 941), (56, 411));
    let plan = counter_plan(&duel(1, 600), 3, &LastRound::default());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Dragoon, 1, 1_225, 589),
            planned(UnitKind::Ranger, 5, 1_281, 705),
            planned(UnitKind::Interceptor, 8, 1_266, 421),
        ]
    );
}

#[test]
fn r8_33_counter_picking_falls_back_to_every_affordable_pack() {
    // Match 3, round 1, B = 100: frontline wins (3,500 ties ranged) but no
    // frontline pack costs 100 or less, so the pick is among every
    // affordable pack: [Scout, Chaff, Sniper, Skirmisher]; d0 % 4 = 0,
    // Scouts: x = 1,260 + 15 - 50 = 1,225, y = 18 + 451 = 469.
    let d = draws(3, 1, AI, 3);
    assert_eq!((d[0] % 4, d[1] % 101, d[2] % 925), (0, 15, 451));
    let plan = counter_plan(&duel(1, 100), 3, &LastRound::default());
    assert_eq!(plan.packs, vec![planned(UnitKind::Scout, 1, 1_225, 469)]);
}

#[test]
fn r8_33_counter_picking_adjusts_the_shares_after_a_round_another_team_won() {
    // Ranged-heavy army: shares frontline 25, ranged 20, support 30,
    // swarm 25. Match 3, round 1, B = 600.
    // Pack 1: 15,000 / 12,000 / 18,000 / 15,000: support. [Shield,
    //   Interceptor]; d0 % 2 = 0, Shields: x = 1,225, y = 15 + 574 = 589.
    //   Units 1 and 2; 300 left.
    // Pack 2: support 18,000 - 30,000 = -12,000; frontline 15,000 ties
    //   swarm and wins. [Sentinel, Bruiser, Dragoon]; d3 % 3 = 0,
    //   Sentinels: x = 1,260 + 71 - 50 = 1,281, y = 20 + 746 = 766.
    //   Units 3 and 4; 100 left.
    // Pack 3: frontline -5,000, ranged 12,000, swarm 15,000: swarm.
    //   [Scout, Chaff, Skirmisher] (Berserkers cost 200); d6 % 3 = 2,
    //   Skirmishers: x = 1,260 + 56 - 50 = 1,266, y = 18 + 391 = 409.
    //   Units 5 to 16.
    let d = draws(3, 1, AI, 9);
    assert_eq!((d[0] % 2, d[1] % 101, d[2] % 931), (0, 15, 574));
    assert_eq!((d[3] % 3, d[4] % 101, d[5] % 921), (0, 71, 746));
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 925), (2, 56, 391));
    let plan = counter_plan(&duel(1, 600), 3, &lost_to(ranged_heavy()));
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Shield, 1, 1_225, 589),
            planned(UnitKind::Sentinel, 3, 1_281, 766),
            planned(UnitKind::Skirmisher, 5, 1_266, 409),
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
        planned(UnitKind::Dragoon, 1, 1_225, 589)
    );
}

#[test]
fn r8_33_counter_picking_scores_with_the_gold_left_after_the_techs() {
    // Match 1, round 2: Strikers placed (units 1 to 3, out of the way),
    // gold 1,100, budget 366. R8.32: d1 % 6 = 3 buys High-Caliber for 200;
    // the second tech would cost 400 (d2 to d5 continue). B = 900.
    // Pack 1: 31,500 each for frontline and ranged: frontline.
    //   d6 % 3 = 0, Sentinels: x = 1,260 + 45 - 50 = 1,255,
    //   y = 20 + 356 = 376. Units 4 and 5; 700 left.
    // Pack 2: frontline 31,500 - 20,000 = 11,500; ranged 31,500.
    //   d9 % 4 = 0, Strikers: x = 1,260 + 26 - 50 = 1,236, y = 10 + 101
    //   = 111. Units 6 to 8; 500 left.
    // Pack 3: frontline 11,500, ranged 11,500, support 15 x 900 = 13,500,
    //   swarm 13,500: support. [Shield, Interceptor]; d12 % 2 = 1,
    //   Interceptors: x = 1,260 + 82 - 50 = 1,292, y = 10 + 502 = 512.
    // (With B = 1,100, frontline's 18,500 would beat support's 16,500.)
    let d = draws(1, 2, AI, 15);
    assert_eq!(d[1] % 6, 3);
    assert_eq!((d[6] % 3, d[7] % 101, d[8] % 921), (0, 45, 356));
    assert_eq!((d[9] % 4, d[10] % 101, d[11] % 941), (0, 26, 101));
    assert_eq!((d[12] % 2, d[13] % 101, d[14] % 941), (1, 82, 502));
    let mut state = duel(2, 1_100);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 1_600, 900)]);
    let plan = counter_plan(&state, 1, &LastRound::default());
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 4, 1_255, 376),
            planned(UnitKind::Striker, 6, 1_236, 111),
            planned(UnitKind::Interceptor, 9, 1_292, 512),
        ]
    );
}

#[test]
fn r8_33_counter_picking_never_buys_a_banned_kind() {
    // Match 3, round 1, B = 600, frontline first, but Dragoons (which d0
    // would pick, d0 % 3 = 2) are banned with the Bruisers: the frontline
    // list is [Sentinel] and d0 picks it.
    // x = 1,260 + 15 - 50 = 1,225; y = 20 + d2 % 921 = 20 + 283 = 303.
    let d = draws(3, 1, AI, 3);
    assert_eq!(d[2] % 921, 283);
    let mut state = duel(1, 600);
    state.banned = vec![UnitKind::Bruiser, UnitKind::Dragoon];
    let plan = counter_plan(&state, 3, &LastRound::default());
    assert_eq!(plan.packs[0], planned(UnitKind::Sentinel, 1, 1_225, 303));
}
