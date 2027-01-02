//! Medium and Hard (SPECS.md rules R19.13 to R19.21), a test per rule on
//! boards worked by hand (AC103).
//!
//! Every test plays a duel without walls in which the AI is player 1: its
//! zone runs from x 1,000 to 2,000 and across from y 0 to 3,500, its front
//! edge is x = 1,000, and depth d is x = 1,000 + d. A wide pack is rotated
//! there, unless its box is square. A melee kind's row depth is its role's,
//! Screen 40, Front 110 or Support 180, and a kind that is not melee has
//! 110 + (r - 100) x 5/4, r being its range with the first level of Range
//! counted where it can buy it (R19.10, section 12.15). A pack placed in
//! its row draws its depth, the row depth and `value % 31` more (R19.14),
//! so every such pack takes one value of the generator; with nothing to
//! read and no pack of its own, the anchor is the middle of the zone, y =
//! 1,750.

mod common;

use ai::Opponent;
use common::{
    AI, OTHER, ban_all_but, draws, duel, give_other_packs, give_packs, placed, placed_by, plan_at,
    planned, planned_wide, tech,
};
use protocol::message::AiLevel;
use sim::rules::{MatchState, OwnedTech, PlacedPack, RoundPlan};
use sim::{Tech, UnitId, UnitKind};

fn hard(state: &MatchState, id: u8) -> RoundPlan {
    plan_at(state, id, AiLevel::Hard)
}

fn medium(state: &MatchState, id: u8) -> RoundPlan {
    plan_at(state, id, AiLevel::Medium)
}

/// A pack of the other player from round 1, at (`x`, `y`).
fn theirs(kind: UnitKind, counter: u32, x: i32, y: i32) -> PlacedPack {
    placed_by(OTHER, kind, counter, x, y)
}

/// A pack of the AI's plan lying deep in the duel: not rotated.
fn planned_deep(kind: UnitKind, counter: u32, x: i32, y: i32) -> sim::PlannedPack {
    planned(kind, counter, x, y)
}

// Choosing (R19.17, R19.18) and the rows (R19.14).

#[test]
fn r19_18_hard_buys_the_first_kind_of_the_order_into_its_row() {
    // Round 1, 300 gold, nothing to read: every kind scores 6 (its need),
    // so the dearest kinds come first, Artillery before Shields (section
    // 12.1). Artillery cannot buy Range: its row depth is 110 + 300 x 5/4
    // = 485. Match 1: d0 % 31 = 0, depth 485, x = 1,485, at the anchor
    // 1,750.
    assert_eq!(draws(1, 1, AI, 1)[0] % 31, 0);
    let plan = hard(&duel(1, 300), 1);
    assert_eq!(
        plan,
        RoundPlan {
            packs: vec![planned_wide(UnitKind::Artillery, 1, 1_485, 1_750)],
            techs: vec![],
            levels: vec![],
            ..RoundPlan::default()
        }
    );
    // The generator decides the depth alone: every match buys the
    // Artillery, d0 % 31 deeper than 485. Match 2: 5; match 3: 30.
    let d = |id| i32::try_from(draws(id, 1, AI, 1)[0] % 31).unwrap();
    assert_eq!((d(2), d(3)), (5, 30));
    for id in 2..=9 {
        assert_eq!(
            hard(&duel(1, 300), id),
            RoundPlan {
                packs: vec![planned_wide(UnitKind::Artillery, 1, 1_485 + d(id), 1_750)],
                techs: vec![],
                levels: vec![],
                ..RoundPlan::default()
            },
            "match {id}"
        );
    }
}

#[test]
fn r19_17_hard_fills_the_categories_below_their_share() {
    // Round 1, 5,000 gold, nothing to read.
    // Pack 1: Artillery (score 6, the dearest), units 1 and 2.
    // Pack 2: ranged holds 300 of 300: Artillery scores 0 - 4, the other
    //   ranged kinds 0; frontline, support and swarm kinds 6. The dearest
    //   of those is the Shields (300): Support, depth 180. Units 3 and 4.
    // Pack 3: support 100 x 300 = 30,000 < 15 x (600 + c) is false, ranged
    //   30,000 < 35 x 800 is false; frontline and swarm kinds score 6. Of
    //   the packs of 200 among them, Sentinels come first in section 12.1
    //   (before Bruisers, Dragoons and Berserkers): Front, depth 110.
    //   Units 5 and 6.
    // The depths drawn, match 1: d0 % 31 = 0, the Artillery at 485, x =
    //   1,485; d1 % 31 = 19, the Shields at 199, x = 1,199; d2 % 31 = 11,
    //   the Sentinels at 121, x = 1,121. No two boxes meet, so each stands
    //   at the anchor.
    // R19.21, with 4,200 left: no pack is from an earlier round, so none
    //   levels. Artillery, G = 300: Blast Radius 136, rate 68, is the one
    //   option: Splash, 80, has the rate 40, and the Shields' and the
    //   Sentinels' techs are below 50 (Reflective Barrier 26, Regeneration
    //   48). Splash for 400 would be a rate of 20, so 4,000 gold are kept.
    let d = draws(1, 1, AI, 3);
    assert_eq!((d[0] % 31, d[1] % 31, d[2] % 31), (0, 19, 11));
    let plan = hard(&duel(1, 5_000), 1);
    assert_eq!(
        plan.packs,
        vec![
            planned_wide(UnitKind::Artillery, 1, 1_485, 1_750),
            planned_wide(UnitKind::Shield, 3, 1_199, 1_750),
            planned_wide(UnitKind::Sentinel, 5, 1_121, 1_750),
        ]
    );
    assert_eq!(
        plan.techs,
        vec![tech(UnitKind::Artillery, Tech::BlastRadius)]
    );
    assert!(plan.levels.is_empty());
}

#[test]
fn r19_18_medium_picks_one_of_the_first_three_at_random() {
    // Round 1, 300 gold, nothing to read: the order starts Artillery,
    // Shield, Summoner (score 6 each, the three packs of 300).
    // The value after a pick is the pack's depth.
    // Match 2: d0 % 3 = 0, Artillery; d1 % 31 = 14, depth 485 + 14, x =
    // 1,499. Match 1: d0 % 3 = 1, Shields; d1 % 31 = 19, depth 199, x =
    // 1,199.
    let d = draws(2, 1, AI, 2);
    assert_eq!((d[0] % 3, d[1] % 31), (0, 14));
    assert_eq!(
        medium(&duel(1, 300), 2).packs,
        vec![planned_wide(UnitKind::Artillery, 1, 1_499, 1_750)]
    );
    let d = draws(1, 1, AI, 2);
    assert_eq!((d[0] % 3, d[1] % 31), (1, 19));
    assert_eq!(
        medium(&duel(1, 300), 1).packs,
        vec![planned_wide(UnitKind::Shield, 1, 1_199, 1_750)]
    );
    // Match 3: d0 % 3 = 2, a Summoner: it is not melee and stands by its
    // range of 200, which no Range tech raises: the row depth is 110 + 100
    // x 5/4 = 235 (section 12.15); d1 % 31 = 1, depth 236, x = 1,236. Its box
    // is square, so it is not rotated. Nothing is left.
    let d = draws(3, 1, AI, 4);
    assert_eq!((d[0] % 3, d[1] % 31, d[2] % 3, d[3] % 31), (2, 1, 1, 17));
    assert_eq!(
        medium(&duel(1, 300), 3).packs,
        vec![planned(UnitKind::Summoner, 1, 1_236, 1_750)]
    );
    // With the Summoner banned the third of the order is the first pack of
    // 200, the Strikers: with Range's first level counted their range
    // reads 200, the row depth is 235 too; depth 236, x = 1,236. 100 left:
    // [Scout, Chaff, Sniper, Skirmisher]. Ranged holds 200 of 200, so the
    // Sniper's need is 0 (20,000 < 35 x 300 is false) and the three swarm
    // kinds score 6: the order is Scout, Chaff, Skirmisher, Sniper. d2 % 3
    // = 1, Chaff: Screen, depth 40; d3 % 31 = 17, depth 57, x = 1,057.
    let mut without = duel(1, 300);
    without.banned = vec![UnitKind::Summoner];
    assert_eq!(
        medium(&without, 3).packs,
        vec![
            planned_wide(UnitKind::Striker, 1, 1_236, 1_750),
            planned_wide(UnitKind::Chaff, 4, 1_057, 1_750),
        ]
    );
}

#[test]
fn r19_18_medium_picks_among_all_when_fewer_than_three_are_affordable() {
    // Only Snipers and Chaff allowed, 100 gold: the order is Chaff (swarm,
    // 12.1 before the Sniper; both score 6 and cost 100), Sniper. A value
    // is drawn for the two, and one for the depth: match 1, d0 % 2 = 1, the
    // Sniper (row depth 110 + 400 x 5/4 = 610; d1 % 31 = 19, depth 629, x
    // = 1,629, not rotated); match 4, d0 % 2 = 0, Chaff (d1 % 31 = 13,
    // depth 53, x = 1,053).
    let d = draws(1, 1, AI, 2);
    assert_eq!((d[0] % 2, d[1] % 31), (1, 19));
    let d = draws(4, 1, AI, 2);
    assert_eq!((d[0] % 2, d[1] % 31), (0, 13));
    let mut state = duel(1, 100);
    ban_all_but(&mut state, &[UnitKind::Sniper, UnitKind::Chaff]);
    assert_eq!(
        medium(&state, 1).packs,
        vec![planned_wide(UnitKind::Sniper, 1, 1_629, 1_750)]
    );
    assert_eq!(
        medium(&state, 4).packs,
        vec![planned_wide(UnitKind::Chaff, 1, 1_053, 1_750)]
    );
}

/// R19.6: "Medium reads the kinds and the positions. Hard reads those and
/// the pack levels and the techs."
#[test]
fn r19_6_hard_reads_pack_levels_and_techs_and_medium_does_not() {
    // The other player has Strikers at y 1,000 and Sentinels at y 1,400:
    // their mass, and so the anchor, is (1,000 x 200 + 1,400 x 200) / 400 =
    // 1,200. The AI may buy Chaff and Bruisers with 200 gold.
    // Chaff is +2 against Strikers and -2 against Sentinels; Bruisers the
    // other way round.
    let board = |level: u32, techs: &[Tech]| {
        let mut state = duel(2, 200);
        give_other_packs(
            &mut state,
            &[
                PlacedPack {
                    level,
                    ..theirs(UnitKind::Striker, 1, 300, 1_000)
                },
                theirs(UnitKind::Sentinel, 4, 500, 1_400),
            ],
        );
        let other = state.player_mut(OTHER).unwrap();
        other.techs.extend(techs.iter().map(|&tech| OwnedTech {
            kind: UnitKind::Striker,
            tech,
        }));
        ban_all_but(&mut state, &[UnitKind::Chaff, UnitKind::Bruiser]);
        state
    };
    // Round 2, match 1: d0 % 31 = 24, d1 % 31 = 15. The Bruisers stand at
    // depth 110 + 24, x = 1,134.
    let d = draws(1, 2, AI, 2);
    assert_eq!((d[0] % 31, d[1] % 31), (24, 15));
    let bruisers = vec![planned_wide(UnitKind::Bruiser, 1, 1_134, 1_200)];
    // Chaff twice, at depths 64 and 55, x = 1,064 and 1,055: 9 apart, their
    // boxes meet in depth, so the second pack (72.5 across, and 10 clear)
    // fits 82.5 from the first; in the order 1,220, 1,180, 1,240, 1,160,
    // 1,260, 1,140, 1,280, 1,120, 1,300 the first such place is 1,300.
    let chaff_twice = vec![
        planned_wide(UnitKind::Chaff, 1, 1_064, 1_200),
        planned_wide(UnitKind::Chaff, 19, 1_055, 1_300),
    ];
    // Equal weights: both counters are 0, both needs 6: the dearer kind,
    // Bruisers, is first.
    assert_eq!(hard(&board(1, &[]), 1).packs, bruisers);
    // Strikers at level 3 weigh 200 x 3 x 2 / 2 = 600 against 200: Chaff
    // (2 x 600 - 2 x 200) x 10 / 800 = 10, Bruisers -10.
    assert_eq!(hard(&board(3, &[]), 1).packs, chaff_twice);
    // Strikers with two tech levels weigh 200 x 1 x 4 / 2 = 400: Chaff
    // (2 x 400 - 2 x 200) x 10 / 600 = 6, Bruisers -6.
    let two_techs = [Tech::RangeBoost, Tech::RangeBoost];
    assert_eq!(hard(&board(1, &two_techs), 1).packs, chaff_twice);
    // Medium's plan is the same whatever the levels and the techs.
    for id in 1..=6 {
        let plain = medium(&board(1, &[]), id);
        assert_eq!(medium(&board(3, &[]), id), plain, "match {id}");
        assert_eq!(medium(&board(1, &two_techs), id), plain, "match {id}");
    }
}

// The anchor (R19.13).

#[test]
fn r19_13_the_army_starts_opposite_the_opponents_mass() {
    // The other player's only pack, Sentinels, stands at y 1,900: the
    // target and, with no pack of the AI's, the anchor. Sentinels are not
    // long-range, so nothing is exposed. Round 2, match 1: d0 % 31 = 24,
    // depth 134, x = 1,134.
    let mut state = duel(2, 200);
    give_other_packs(&mut state, &[theirs(UnitKind::Sentinel, 1, 300, 1_900)]);
    ban_all_but(&mut state, &[UnitKind::Sentinel]);
    assert_eq!(
        hard(&state, 1).packs,
        vec![planned_wide(UnitKind::Sentinel, 1, 1_134, 1_900)]
    );
    // A mass near the end of the zone is kept 300 inside it.
    let mut state = duel(2, 200);
    give_other_packs(&mut state, &[theirs(UnitKind::Sentinel, 1, 300, 3_460)]);
    ban_all_but(&mut state, &[UnitKind::Sentinel]);
    assert_eq!(
        hard(&state, 1).packs,
        vec![planned_wide(UnitKind::Sentinel, 1, 1_134, 3_200)]
    );
}

#[test]
fn r19_13_the_army_drifts_towards_the_opponent_by_at_most_150() {
    // The AI's Chaff from round 1 stands at y 1,750, its mass. The other
    // player's Sentinels at y 2,500 are the target: the anchor is 1,750 +
    // 150 = 1,900. The depth drawn is 110 + 24, x = 1,134.
    let mut state = duel(2, 200);
    give_packs(
        &mut state,
        &[PlacedPack {
            rotated: true,
            ..placed(UnitKind::Chaff, 1, 1_040, 1_750)
        }],
    );
    give_other_packs(&mut state, &[theirs(UnitKind::Sentinel, 1, 300, 2_500)]);
    ban_all_but(&mut state, &[UnitKind::Sentinel]);
    assert_eq!(
        hard(&state, 1).packs,
        vec![planned_wide(UnitKind::Sentinel, 19, 1_134, 1_900)]
    );
    // A target 100 away is reached.
    let mut state = duel(2, 200);
    give_packs(
        &mut state,
        &[PlacedPack {
            rotated: true,
            ..placed(UnitKind::Chaff, 1, 1_040, 1_750)
        }],
    );
    give_other_packs(&mut state, &[theirs(UnitKind::Sentinel, 1, 300, 1_650)]);
    ban_all_but(&mut state, &[UnitKind::Sentinel]);
    assert_eq!(
        hard(&state, 1).packs,
        vec![planned_wide(UnitKind::Sentinel, 19, 1_134, 1_650)]
    );
}

// Flanks (R19.15).

/// A round 2 in which the AI may buy only Scouts with `gold`, against the
/// packs `theirs`.
fn scouts_against(gold: u32, theirs: &[PlacedPack]) -> MatchState {
    let mut state = duel(2, gold);
    give_other_packs(&mut state, theirs);
    ban_all_but(&mut state, &[UnitKind::Scout]);
    state
}

#[test]
fn r19_15_hard_sends_one_fast_pack_to_the_flank_of_an_exposed_pack() {
    // Rangers alone at y 400: long-range, with no Screen or Front pack
    // within 250: exposed. Their 200 stand opposite the lower half (below
    // 1,750), the upper half costs 0: the flank side is the upper half.
    // Scouts are 56 x 36: deep they are not rotated, ha = 18, hd = 28:
    // depth 48 is x = 1,048, and the first place is 60 + 18 inside the
    // end: y = 3,500 - 78 = 3,422. Units 1 to 6.
    // The second Scouts are not sent to a flank again: wide, in their row
    // (range 100 and Range's 40: 110 + 40 x 5/4 = 160; the flank drew
    // nothing, so d0 % 31 = 24: depth 184, x = 1,184), at the anchor, which
    // is the Rangers' mass, 400.
    let state = scouts_against(200, &[theirs(UnitKind::Ranger, 1, 300, 400)]);
    assert_eq!(
        hard(&state, 1).packs,
        vec![
            planned_deep(UnitKind::Scout, 1, 1_048, 3_422),
            planned_wide(UnitKind::Scout, 7, 1_184, 400),
        ]
    );
    // Rangers opposite the upper half: the flank is the lower end, y = 78.
    let state = scouts_against(100, &[theirs(UnitKind::Ranger, 1, 300, 2_000)]);
    assert_eq!(
        hard(&state, 1).packs,
        vec![planned_deep(UnitKind::Scout, 1, 1_048, 78)]
    );
}

#[test]
fn r19_15_a_covered_pack_is_not_exposed_and_nobody_flanks() {
    // Chaff of theirs at y 600 stand within 250 of the Rangers at y 400.
    // The anchor is their mass: (400 x 200 + 600 x 100) / 300 = 466. Both
    // Scouts stand in their row, from depth 160: round 2, match 1, at 184
    // and 175, x = 1,184 and 1,175. Two depths of the window are at most 30
    // apart and a Scouts' box is 36 deep, so the boxes always meet in
    // depth: the second (56 across, and 10 clear) fits 66 away: in the
    // order 486, 446, 506, 426, 526, 406, 546 the first such place is 546.
    let covered = [
        theirs(UnitKind::Ranger, 1, 300, 400),
        theirs(UnitKind::Chaff, 4, 600, 600),
    ];
    let state = scouts_against(200, &covered);
    let in_the_row = vec![
        planned_wide(UnitKind::Scout, 1, 1_184, 466),
        planned_wide(UnitKind::Scout, 7, 1_175, 546),
    ];
    assert_eq!(hard(&state, 1).packs, in_the_row);
    // Medium draws nothing for a flank then: each pack takes two values,
    // its pick of the one kind and its depth, d1 and d3.
    for id in 1..=9 {
        let d = draws(id, 2, AI, 4);
        let x = |value: u64| 1_160 + i32::try_from(value % 31).unwrap();
        assert_eq!(
            medium(&state, id).packs,
            vec![
                planned_wide(UnitKind::Scout, 1, x(d[1]), 466),
                planned_wide(UnitKind::Scout, 7, x(d[3]), 546),
            ],
            "match {id}"
        );
    }
}

#[test]
fn r19_15_medium_flanks_on_the_first_of_three() {
    // 100 gold, Scouts only, Rangers exposed at y 400. d0 picks the one
    // kind; d1 is the pick of three. Round 2, match 2: d1 % 3 = 0, the
    // flank, which draws no depth. Match 4: d1 % 3 = 2, the row: d2 % 31 =
    // 26, depth 160 + 26, x = 1,186.
    assert_eq!(draws(2, 2, AI, 2)[1] % 3, 0);
    let d = draws(4, 2, AI, 3);
    assert_eq!((d[1] % 3, d[2] % 31), (2, 26));
    let state = scouts_against(100, &[theirs(UnitKind::Ranger, 1, 300, 400)]);
    assert_eq!(
        medium(&state, 2).packs,
        vec![planned_deep(UnitKind::Scout, 1, 1_048, 3_422)]
    );
    assert_eq!(
        medium(&state, 4).packs,
        vec![planned_wide(UnitKind::Scout, 1, 1_186, 400)]
    );
}

#[test]
fn r19_15_the_pick_of_three_is_drawn_only_against_an_exposed_pack() {
    // Round 1, match 6. The AI may buy Scouts, Chaff and Skirmishers with
    // 200 gold; every score is equal at first, so the order is Scout,
    // Chaff, Skirmisher and d0 % 3 = 0 picks Scouts. After them swarm holds
    // 100 of 100: the Scouts score 4 less, and the order is Chaff,
    // Skirmisher, Scout.
    let d = draws(6, 1, AI, 5);
    assert_eq!(d[0] % 3, 0);
    let allowed = [UnitKind::Scout, UnitKind::Chaff, UnitKind::Skirmisher];
    // Nothing to read: no value is drawn for a flank. d1 is the Scouts'
    // depth, 160 + 12, x = 1,172; d2 % 3 = 0 picks the second pack, Chaff;
    // d3 is their depth, 40 + 9, x = 1,049.
    assert_eq!((d[1] % 31, d[2] % 3, d[3] % 31), (12, 0, 9));
    let mut state = duel(1, 200);
    ban_all_but(&mut state, &allowed);
    assert_eq!(
        medium(&state, 6).packs,
        vec![
            planned_wide(UnitKind::Scout, 1, 1_172, 1_750),
            planned_wide(UnitKind::Chaff, 7, 1_049, 1_750),
        ]
    );
    // Rangers exposed at y 1,750 (the three kinds are each +2 against
    // them, so the order is as before): d1 is the pick of three, 2: no
    // flank, and d2 is the Scouts' depth, 160 + 6, x = 1,166. d3 % 3 = 2
    // picks the second pack, Scouts again; they try for a flank again
    // (P62.8): d4 is the pick of three, not 0, and d5 is their depth, 160
    // + 1, x = 1,161, 66 from the first at the anchor 1,750: 1,830.
    let d = draws(6, 1, AI, 6);
    assert_eq!((d[1] % 3, d[2] % 31, d[3] % 3), (2, 6, 2));
    assert_ne!(d[4] % 3, 0);
    assert_eq!(d[5] % 31, 1);
    let mut state = duel(1, 200);
    give_other_packs(&mut state, &[theirs(UnitKind::Ranger, 1, 300, 1_750)]);
    ban_all_but(&mut state, &allowed);
    assert_eq!(
        medium(&state, 6).packs,
        vec![
            planned_wide(UnitKind::Scout, 1, 1_166, 1_750),
            planned_wide(UnitKind::Scout, 7, 1_161, 1_830),
        ]
    );
}

#[test]
fn r19_15_a_flank_with_no_clear_place_falls_back_to_the_row() {
    // The AI's Dragoons from round 1, rotated, cover the upper flank's
    // eleven places: at x 1,048 and y 3,350 and 3,200 they span y 3,128.75
    // to 3,421.25, and the Scouts' places run from 3,422 down to 3,222.
    // R19.14 places the Scouts: the anchor is the AI's mass, 3,275, moved
    // 150 towards the Rangers' 400: 3,125. Their row is from depth 160:
    // round 2, match 1, d0 % 31 = 24 and d1 % 31 = 15, x = 1,184 and 1,175.
    let mut state = scouts_against(200, &[theirs(UnitKind::Ranger, 1, 300, 400)]);
    give_packs(
        &mut state,
        &[
            PlacedPack {
                rotated: true,
                ..placed(UnitKind::Dragoon, 1, 1_048, 3_350)
            },
            PlacedPack {
                rotated: true,
                ..placed(UnitKind::Dragoon, 5, 1_048, 3_200)
            },
        ],
    );
    // P62.8: the first Scouts were not sent to a flank, so the second try
    // again, and fail again: 66 from the first in the row, 3,205.
    assert_eq!(
        hard(&state, 1).packs,
        vec![
            planned_wide(UnitKind::Scout, 9, 1_184, 3_125),
            planned_wide(UnitKind::Scout, 15, 1_175, 3_205),
        ]
    );
}

// When no row has a place (R19.14).

/// The AI's zone filled but for the 20 x 20 square x 1,000 to 1,020, y 0 to
/// 20, as in the tests of R8.34: Sentinels from x 1,020 on (11 columns by 88
/// rows, a little past the zone's far sides) and 174 Snipers down x 1,000
/// to 1,020 from y 20. The next free counter is 2,111.
fn zone_with_one_hole() -> Vec<PlacedPack> {
    let mut counter = 1;
    let mut packs = Vec::new();
    for row in 0..88 {
        for column in 0..11 {
            packs.push(placed(
                UnitKind::Sentinel,
                counter,
                1_065 + 90 * column,
                20 + 40 * row,
            ));
            counter += 2;
        }
    }
    for row in 0..174 {
        packs.push(placed(UnitKind::Sniper, counter, 1_010, 30 + 20 * row));
        counter += 1;
    }
    packs
}

#[test]
fn r19_14_when_no_row_has_a_clear_place_r19_12_places_the_pack() {
    // The hole touches its neighbours, so no position in it is clear, and
    // no row from the Sniper's depth of 610 on has one. R19.12 then
    // places the Sniper as R8.34 does: twenty tries fail, and the scan
    // finds (1,010, 10).
    for level in [AiLevel::Medium, AiLevel::Hard] {
        let mut state = duel(2, 100);
        give_packs(&mut state, &zone_with_one_hole());
        ban_all_but(&mut state, &[UnitKind::Sniper]);
        let plan = plan_at(&state, 2, level);
        assert_eq!(
            plan.packs,
            vec![planned(UnitKind::Sniper, 2_111, 1_010, 10)],
            "{level:?}"
        );
    }
}

#[test]
fn r19_14_a_pack_with_no_position_is_not_bought_and_buying_stops() {
    // Only Strikers and Snipers allowed, 300 gold. Both are ranged, so
    // their needs are equal, and nothing is read: the Strikers, the dearer
    // kind, are first. They fit nowhere: the hole is 20 wide. They are not
    // bought and no more packs are bought, although a Sniper would fit.
    let mut state = duel(2, 300);
    give_packs(&mut state, &zone_with_one_hole());
    ban_all_but(&mut state, &[UnitKind::Striker, UnitKind::Sniper]);
    assert!(hard(&state, 2).packs.is_empty());
    // A full zone gives no pack at either level.
    let mut state = duel(2, 100);
    let mut full = zone_with_one_hole();
    full.push(placed(UnitKind::Sniper, 9_000, 1_010, 10));
    give_packs(&mut state, &full);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    assert!(hard(&state, 2).packs.is_empty());
    assert!(medium(&state, 2).packs.is_empty());
}

// Gold left unspent (R19.19).

/// Round 3 with 200 gold a round: the next round's grant is 800. The AI
/// has an Echo pack, one unit, at (1,260, 1,750) from `bought_in` and `gold`,
/// may buy Shields, Echoes and Seeders, and reads `theirs`.
fn saving_board(gold: u32, bought_in: u32, theirs: &[PlacedPack]) -> MatchState {
    let mut state = duel(3, gold);
    give_packs(
        &mut state,
        &[PlacedPack {
            rotated: true,
            round: bought_in,
            ..placed(UnitKind::Echo, 1, 1_260, 1_750)
        }],
    );
    give_other_packs(&mut state, theirs);
    ban_all_but(
        &mut state,
        &[UnitKind::Shield, UnitKind::Echo, UnitKind::Seeder],
    );
    state
}

/// R19.19: "Hard may save: ... if the best of them costs more than its
/// gold, scores at least 8 above the best kind it can afford, the AI has a
/// pack from an earlier round, and it bought a pack in the round before,
/// it buys nothing this round."
#[test]
fn r19_19_hard_saves_for_a_kind_that_scores_8_above_what_it_can_afford() {
    // Against Artillery: Shields +2 (counter 20), Echoes and Seeders -2
    // (-20). The AI's 200 are ranged: Shields (support, 0 of 500) need 6:
    // 26. Seeders (support) -20 + 6 = -14. Echoes (ranged, 20,000 < 35 x
    // 400 is false) -20.
    // With 250 gold, and 800 more next round, Shields (300) are within
    // reach but not affordable; the best it can afford is Seeders at -14;
    // 26 is 40 above. It bought the Echoes in round 2.
    let artillery = [theirs(UnitKind::Artillery, 1, 300, 1_000)];
    let state = saving_board(250, 2, &artillery);
    // "it buys nothing this round": no pack, and no tech either, although
    // a tech for the Echoes costs 200.
    assert_eq!(hard(&state, 1), RoundPlan::default());
    // Medium spends all it can: one pack of the two it can afford.
    for id in 1..=6 {
        assert_eq!(medium(&state, id).packs.len(), 1, "match {id}");
    }
}

#[test]
fn r19_19_hard_does_not_save_without_a_pack_bought_in_the_round_before() {
    // The same board, but the Echoes are from round 1: Hard buys the best
    // it can afford, Seeders (-14 against the Echoes' -20). The anchor is
    // the AI's mass, 1,750, moved 150 towards the Artillery at 1,000:
    // 1,600. Seeders read 260 with Range's first level: row depth 110 +
    // 160 x 5/4 = 310; round 3, match 1, d0 % 31 = 22: depth 332, x =
    // 1,332. 50 gold is left: no tech.
    assert_eq!(draws(1, 3, AI, 1)[0] % 31, 22);
    let artillery = [theirs(UnitKind::Artillery, 1, 300, 1_000)];
    let plan = hard(&saving_board(250, 1, &artillery), 1);
    assert_eq!(
        plan,
        RoundPlan {
            packs: vec![planned_wide(UnitKind::Seeder, 2, 1_332, 1_600)],
            techs: vec![],
            levels: vec![],
            ..RoundPlan::default()
        }
    );
}

#[test]
fn r19_19_hard_does_not_save_when_it_can_afford_the_best_kind() {
    // With 300 gold the Shields are affordable: Support, depth 180 + 22, x
    // = 1,202, at the anchor 1,600.
    let artillery = [theirs(UnitKind::Artillery, 1, 300, 1_000)];
    assert_eq!(
        hard(&saving_board(300, 2, &artillery), 1).packs,
        vec![planned_wide(UnitKind::Shield, 2, 1_202, 1_600)]
    );
}

#[test]
fn r19_19_hard_does_not_save_for_less_than_8() {
    // Nothing to read: Shields 6 and Seeders 6 by their need, Echoes 0.
    // The best within reach is the dearer, Shields, which 250 gold does
    // not buy; the best it can afford, Seeders, scores the same. It buys
    // them: depth 310 + 22, x = 1,332, at the anchor 1,750: the Echo at x
    // 1,260 is clear of their box, which is 24 deep.
    let plan = hard(&saving_board(250, 2, &[]), 1);
    assert_eq!(
        plan.packs,
        vec![planned_wide(UnitKind::Seeder, 2, 1_332, 1_750)]
    );
}

#[test]
fn r19_19_hard_does_not_save_when_it_can_afford_no_kind() {
    // P62.6: with 50 gold no kind is affordable, so there is no best kind
    // it can afford: it does not save. Nothing is bought, as nothing can
    // be.
    let artillery = [theirs(UnitKind::Artillery, 1, 300, 1_000)];
    assert_eq!(
        hard(&saving_board(50, 2, &artillery), 1),
        RoundPlan::default()
    );
    // With only Shields allowed and 250 gold it does not save either, and
    // R19.21 still buys: the level its Echo can take, for 200.
    let mut state = saving_board(250, 2, &artillery);
    state.player_mut(AI).unwrap().packs[0].xp = 1_000_000;
    ban_all_but(&mut state, &[UnitKind::Shield]);
    assert_eq!(
        hard(&state, 1),
        RoundPlan {
            packs: vec![],
            techs: vec![],
            levels: vec![id(1)],
            ..RoundPlan::default()
        }
    );
}

// Levels and techs (R19.21).

/// A round 2 in which no kind can be bought, so that the gold is what
/// R19.21 has left: the AI holds `gold` and the packs `own`.
fn upgrades_board(gold: u32, own: &[PlacedPack]) -> MatchState {
    let mut state = duel(2, gold);
    give_packs(&mut state, own);
    ban_all_but(&mut state, &[]);
    state
}

/// Strikers of the AI from round 1 with `xp`; 1,440 is their threshold at
/// level 1 (R17.10).
fn strikers(counter: u32, y: i32, xp: u32) -> PlacedPack {
    PlacedPack {
        xp,
        ..placed(UnitKind::Striker, counter, 1_260, y)
    }
}

fn id(counter: u32) -> UnitId {
    UnitId::from_parts(AI, counter)
}

/// Packs of Rangers of the AI from round 1, `count` of them, that cannot
/// level, on a board where no pack can be bought.
fn rangers_board(gold: u32, count: u32) -> MatchState {
    let own: Vec<PlacedPack> = (0..count)
        .map(|n| placed(UnitKind::Ranger, 1 + 3 * n, 1_260, 300 + 200 * n as i32))
        .collect();
    upgrades_board(gold, &own)
}

/// R19.21: "Medium picks one of the first five at random (of all, if
/// fewer), Hard one of the first three; a value is drawn also when there is
/// one option."
#[test]
fn r19_21_hard_picks_among_the_best_three_and_medium_among_the_best_five() {
    // Five packs of Rangers, G = 1,000, 200 gold: Entrench has the rate
    // 186, then High-Caliber and Toxin 86, in the order of section 12.3,
    // and Armour 53; the others are below 50 (Range and Pierce 40). Nothing
    // else draws a value: no pack can be bought, and no level.
    let best = [
        Tech::Entrench,
        Tech::HighCaliber,
        Tech::Toxin,
        Tech::ArmourBoost,
    ];
    let state = rangers_board(200, 5);
    let (mut hard_took, mut medium_took) = (Vec::new(), Vec::new());
    for match_number in 1..=12 {
        let d0 = draws(match_number, 2, AI, 1)[0];
        let pick = |among: u64| best[usize::try_from(d0 % among).unwrap()];
        let plan = hard(&state, match_number);
        assert_eq!(plan.techs, vec![tech(UnitKind::Ranger, pick(3))]);
        assert!(plan.levels.is_empty() && plan.packs.is_empty());
        hard_took.push(pick(3));
        // Medium has four options, fewer than its five.
        let plan = medium(&state, match_number);
        assert_eq!(plan.techs, vec![tech(UnitKind::Ranger, pick(4))]);
        medium_took.push(pick(4));
    }
    // "there should be some variance in which it does": over the matches
    // each level takes every one of its options, and Hard never the fourth.
    assert!(best[..3].iter().all(|tech| hard_took.contains(tech)));
    assert!(!hard_took.contains(&Tech::ArmourBoost));
    assert!(best.iter().all(|tech| medium_took.contains(tech)));
}

/// R19.21: "Medium picks one of the first five at random".
#[test]
fn r19_21_medium_picks_among_five_when_there_are_more() {
    // A Summoner at level 4, G = 1,200, 200 gold: eight techs are worth it,
    // the best by worth Acidic Retort (1,152), Healing Spawns (1,104), Soul
    // Link (864), Hardened Frame (576) and Armour (368), then Ranged Spawns
    // (352).
    let best = [
        Tech::AcidicRetort,
        Tech::HealingSpawns,
        Tech::SoulLink,
        Tech::HardenedFrame,
        Tech::ArmourBoost,
    ];
    let summoner = PlacedPack {
        level: 4,
        ..placed(UnitKind::Summoner, 1, 1_260, 1_750)
    };
    let state = upgrades_board(200, &[summoner]);
    let mut took = Vec::new();
    for match_number in 1..=20 {
        let d0 = draws(match_number, 2, AI, 1)[0];
        let pick = |among: u64| best[usize::try_from(d0 % among).unwrap()];
        let plan = medium(&state, match_number);
        assert_eq!(plan.techs, vec![tech(UnitKind::Summoner, pick(5))]);
        took.push(pick(5));
        let plan = hard(&state, match_number);
        assert_eq!(plan.techs, vec![tech(UnitKind::Summoner, pick(3))]);
    }
    assert!(best.iter().all(|tech| took.contains(tech)));
}

/// R19.21: "An option ... whose rate is below 50, is left out: the gold is
/// worth more as next round's packs."
#[test]
fn r19_21_gold_is_kept_when_nothing_is_worth_half_its_price() {
    for level in [AiLevel::Medium, AiLevel::Hard] {
        // One pack of Rangers, G = 200: Entrench's rate is 45.
        let plan = plan_at(&rangers_board(5_000, 1), 1, level);
        assert_eq!(plan, RoundPlan::default(), "{level:?}");
        // Two packs, G = 400: Entrench 181 for 200, rate 90, alone above
        // 50; the second tech costs 400, and Toxin's 85 is a rate of 21.
        let plan = plan_at(&rangers_board(5_000, 2), 1, level);
        assert_eq!(plan.techs, vec![tech(UnitKind::Ranger, Tech::Entrench)]);
    }
}

/// R19.21: "while it has bought fewer than two techs this round";
/// treemom: "techs dont need to infinitely repeat".
#[test]
fn r19_21_at_most_two_techs_are_bought_in_a_round() {
    // Six packs of Rangers, G = 1,200: for 400 Entrench has the rate 136,
    // Toxin 64, High-Caliber 56 and Range 52, so a second tech is always
    // worth it, and a third would be for 600 (Entrench 90).
    for match_number in 1..=8 {
        for level in [AiLevel::Medium, AiLevel::Hard] {
            let plan = plan_at(&rangers_board(5_000, 6), match_number, level);
            assert_eq!(plan.techs.len(), 2, "match {match_number}, {level:?}");
            assert_ne!(plan.techs[0], plan.techs[1]);
        }
    }
}

/// R19.21: a level "is worth the pack's cost and costs the level's price",
/// for "each pack of the AI from an earlier round that can level and has
/// not been given one this round".
#[test]
fn r19_21_levels_are_bought_while_there_is_gold_for_them() {
    // Strikers, G = 200 a pack: no tech of theirs reaches a rate of 50
    // before both packs have their level (Rapid Fire, 9 x 600 / 75 = 72
    // with one pack at level 2, is 36).
    let own = [strikers(1, 900, 1_440)];
    assert_eq!(hard(&upgrades_board(199, &own), 1), RoundPlan::default());
    assert_eq!(hard(&upgrades_board(200, &own), 1).levels, vec![id(1)]);
    // Two packs that can level: one with 200 gold, both with 400, and no
    // pack twice.
    let two = [strikers(1, 900, 1_440), strikers(4, 1_100, 1_440)];
    for match_number in 1..=6 {
        for level in [AiLevel::Medium, AiLevel::Hard] {
            let plan = plan_at(&upgrades_board(399, &two), match_number, level);
            assert_eq!(plan.levels.len(), 1);
            assert!(plan.techs.is_empty());
            let mut levels = plan_at(&upgrades_board(5_000, &two), match_number, level).levels;
            levels.sort();
            assert_eq!(levels, vec![id(1), id(4)]);
        }
    }
    // A pack below its threshold does not level.
    let short = [strikers(1, 900, 1_439)];
    assert!(hard(&upgrades_board(200, &short), 1).levels.is_empty());
}

/// R19.21: the choice is made "one at a time ... until there is none":
/// levels and techs share the gold left.
#[test]
fn r19_21_levels_and_techs_share_the_gold_left() {
    // Three packs of Rangers, one of which can level, and 400 gold: the
    // options are Entrench (136), the level (100), Toxin (64),
    // High-Caliber (56) and Range (52). Whatever is picked, all 400 gold are spent on two
    // of them, and across the matches both a level and a tech are bought.
    let mut state = rangers_board(400, 3);
    state.player_mut(AI).unwrap().packs[0].xp = 1_000_000;
    let (mut levels, mut techs) = (0, 0);
    for match_number in 1..=12 {
        let plan = medium(&state, match_number);
        assert_eq!(plan.levels.len() + plan.techs.len(), 2);
        levels += plan.levels.len();
        techs += plan.techs.len();
    }
    assert!(levels > 0 && techs > 0, "{levels} levels, {techs} techs");
}

#[test]
fn r19_21_comes_after_the_packs_with_the_gold_left() {
    // Round 2, 800 gold, Interceptors only, the AI's Interceptors from
    // round 1 can level. Hard buys three packs of Interceptors (600) first;
    // 200 is left for the level, the one option (with G = 800 their best
    // tech, High-Caliber, 5 x 800 / 75 = 53, has the rate 26).
    // With 600 gold nothing is left for the level either. (Before the
    // packs, as Easy does it, the level would have come first.)
    let board = |gold: u32| {
        let mut state = duel(2, gold);
        let interceptors = PlacedPack {
            xp: 1_000_000,
            ..placed(UnitKind::Interceptor, 1, 1_260, 900)
        };
        give_packs(&mut state, &[interceptors]);
        ban_all_but(&mut state, &[UnitKind::Interceptor]);
        state
    };
    let plan = hard(&board(800), 1);
    assert_eq!(plan.packs.len(), 3);
    assert_eq!(plan.levels, vec![id(1)]);
    assert!(plan.techs.is_empty());
    let plan = hard(&board(600), 1);
    assert_eq!(plan.packs.len(), 3);
    assert!(plan.levels.is_empty() && plan.techs.is_empty());
}

/// R19.5: what a level reads is the `Opponent` it is given.
#[test]
fn r19_5_what_medium_and_hard_read_comes_from_the_opponent_given() {
    // The plan follows the `Opponent` it is given: with nothing to read,
    // the board's packs change nothing.
    let state = scouts_against(100, &[theirs(UnitKind::Ranger, 1, 300, 400)]);
    let blind = common::ai_plan(&state, 1, AiLevel::Hard, &Opponent::nothing());
    // Scouts in their row, from depth 160: round 2, match 1, 160 + 24.
    assert_eq!(
        blind.packs,
        vec![planned_wide(UnitKind::Scout, 1, 1_184, 1_750)]
    );
}
