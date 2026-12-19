//! R8.32: the AI buys techs before any pack.
//!
//! The techs of each kind are listed in the order of section 12.3; for a
//! Striker: Range, Armour, Hardened Frame, High-Caliber, Rapid Fire, Armour
//! Pierce. A tech costs 200 + 200 x the techs the AI owns for that kind.

mod common;

use common::{AI, draws, duel, give_packs, give_techs, placed, planned, random_plan, tech};
use sim::{Tech, UnitKind};

/// Out of the way of every random position of R8.34: the AI's zone runs
/// from x 720 to 1,440 (section 12.5), so x is 1,030 to 1,130, which widened
/// by the widest half box (72) stays right of 935, where this box ends.
fn strikers_out_of_the_way() -> sim::PlacedPack {
    placed(UnitKind::Striker, 1, 900, 900)
}

#[test]
fn r8_32_without_a_placed_pack_no_tech_is_bought_and_no_value_is_drawn() {
    // Match 1, round 1, gold 100: no pack, so the tech step stops at once
    // and the first value goes to the packs (R8.33). The packs affordable
    // with 100 are Scout, Chaff, Sniper, Skirmisher (section 12.1 order):
    // d0 % 4 = 3 picks the Skirmishers.
    let d = draws(1, 1, AI, 3);
    assert_eq!(d[0] % 4, 3);
    // R8.34: Skirmishers are 47.5 x 35, so hh = 18 and y = 18 +
    // d2 % (2,520 - 36 + 1) = 18 + d2 % 2,485.
    // x = 1,080 + d1 % 101 - 50 = 1,080 + 99 - 50 = 1,129;
    // y = 18 + 1,106 = 1,124.
    assert_eq!((d[1] % 101, d[2] % 2_485), (99, 1_106));
    let plan = random_plan(&duel(1, 100), 1);
    assert!(plan.techs.is_empty());
    assert_eq!(
        plan.packs,
        vec![planned(UnitKind::Skirmisher, 1, 1_129, 1_124)]
    );
}

#[test]
fn r8_32_a_value_is_drawn_for_the_kind_also_when_there_is_one_kind() {
    // Match 1, round 2: Strikers placed in the middle of the zone (units 1
    // to 3), gold 600, so the budget is 600 / 3 = 200.
    // Attempt 1: d0 picks the only kind, Striker. The cost is 200 and
    // 0 + 200 is not more than 200; d1 % 6 = 3 picks High-Caliber.
    // Attempts 2 to 5: d2 to d5 each pick Striker; the cost is 400 and
    // 200 + 400 is more than 200, so each continues.
    let d = draws(1, 2, AI, 12);
    assert_eq!(d[1] % 6, 3);
    // R8.33 with B = 400: all 13 packs are affordable; d6 % 13 = 10 picks
    // the Berserkers (105 x 30, so hh = 15).
    // R8.34: x = 1,080 + 45 - 50 = 1,075; y = 15 + d8 % 2,491 = 15 + 1,787
    // = 1,802. Their box, y 1,787 to 1,817, misses the Strikers' (y 1,250
    // to 1,270).
    assert_eq!(d[6] % 13, 10);
    assert_eq!((d[7] % 101, d[8] % 2_491), (45, 1_787));
    // B is now 200: 11 packs cost no more (not Artillery, not Shields);
    // d9 % 11 = 2 picks the Rangers (70 x 20, hh = 10).
    // x = 1,080 + 26 - 50 = 1,056; y = 10 + d11 % 2,501 = 10 + 1,679 =
    // 1,689 (y 1,679 to 1,699). Then 0 gold is left and nothing is
    // affordable.
    assert_eq!(d[9] % 11, 2);
    assert_eq!((d[10] % 101, d[11] % 2_501), (26, 1_679));

    let mut state = duel(2, 600);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 1_080, 1_260)]);
    let plan = random_plan(&state, 1);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Berserker, 4, 1_075, 1_802),
            planned(UnitKind::Ranger, 7, 1_056, 1_689),
        ]
    );
}

#[test]
fn r8_32_the_budget_is_a_third_of_the_gold_rounded_down() {
    // Gold 599: the budget is 199 and the cheapest tech costs 200, so none
    // is bought; each of the five attempts still draws its kind (d0 to d4).
    // The packs start at d5, with B = 599. The Strikers stand at (1,080,
    // 2,424), box x 1,045 to 1,115, y 2,414 to 2,434, where the Bruisers'
    // first try below lands, so that a second try is drawn.
    let d = draws(1, 2, AI, 16);
    // d5 % 13 = 7: Sniper (20 x 20). x = 1,080 + 86 - 50 = 1,116;
    // y = 10 + d7 % 2,501 = 10 + 1,063 = 1,073 (box x 1,106 to 1,126, y
    // 1,063 to 1,083).
    assert_eq!(d[5] % 13, 7);
    assert_eq!((d[6] % 101, d[7] % 2_501), (86, 1_063));
    // 499 left: d8 % 13 = 4, Bruisers (67.5 x 30, hh = 15).
    // Try 1: x = 1,080 + 96 - 50 = 1,126, y = 15 + d10 % 2,491 = 15 +
    // 2,409 = 2,424: the box x 1,092.25 to 1,159.75, y 2,409 to 2,439
    // overlaps the Strikers' box (x 1,045 to 1,115, y 2,414 to 2,434).
    // Try 2: x = 1,080 + 94 - 50 = 1,124, y = 15 + d12 % 2,491 = 15 + 1,889
    // = 1,904: valid.
    assert_eq!(d[8] % 13, 4);
    assert_eq!((d[9] % 101, d[10] % 2_491), (96, 2_409));
    assert_eq!((d[11] % 101, d[12] % 2_491), (94, 1_889));
    // 299 left: 11 affordable packs; d13 % 11 = 2, Rangers.
    // x = 1,080 + 80 - 50 = 1,110; y = 10 + d15 % 2,501 = 10 + 432 = 442
    // (y 432 to 452). Three packs: done.
    assert_eq!(d[13] % 11, 2);
    assert_eq!((d[14] % 101, d[15] % 2_501), (80, 432));

    let mut state = duel(2, 599);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 1_080, 2_424)]);
    let plan = random_plan(&state, 1);
    assert!(plan.techs.is_empty());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sniper, 4, 1_116, 1_073),
            planned(UnitKind::Bruiser, 5, 1_124, 1_904),
            planned(UnitKind::Ranger, 7, 1_110, 442),
        ]
    );
}

#[test]
fn r8_32_at_most_five_attempts_and_each_picks_from_the_techs_not_owned() {
    // Match 2, round 2: Strikers placed, gold 30,000, budget 10,000; five
    // techs cost 200 + 400 + 600 + 800 + 1,000 = 3,000, within it.
    // Attempt 1: d1 % 6 = 3 of [Range, Armour, Hardened, High-Caliber,
    //   Rapid Fire, Armour Pierce]: High-Caliber.
    // Attempt 2: d3 % 5 = 3 of [Range, Armour, Hardened, Rapid Fire,
    //   Armour Pierce]: Rapid Fire.
    // Attempt 3: d5 % 4 = 0 of [Range, Armour, Hardened, Armour Pierce]:
    //   Range.
    // Attempt 4: d7 % 3 = 2 of [Armour, Hardened, Armour Pierce]: Armour
    //   Pierce.
    // Attempt 5: d9 % 2 = 1 of [Armour, Hardened]: Hardened Frame.
    // There is no sixth attempt, so Armour is not bought.
    let d = draws(2, 2, AI, 10);
    assert_eq!(
        (d[1] % 6, d[3] % 5, d[5] % 4, d[7] % 3, d[9] % 2),
        (3, 3, 0, 2, 1)
    );
    let mut state = duel(2, 30_000);
    give_packs(&mut state, &[strikers_out_of_the_way()]);
    let plan = random_plan(&state, 2);
    assert_eq!(
        plan.techs,
        vec![
            tech(UnitKind::Striker, Tech::HighCaliber),
            tech(UnitKind::Striker, Tech::RapidFire),
            tech(UnitKind::Striker, Tech::RangeBoost),
            tech(UnitKind::Striker, Tech::ArmourPierce),
            tech(UnitKind::Striker, Tech::HardenedFrame),
        ]
    );
}

#[test]
fn r8_32_a_kind_whose_techs_are_all_owned_continues_to_the_next_attempt() {
    // Match 2, round 3: Strikers and Skirmishers placed; the AI owns all
    // three Skirmisher techs. Kinds in section 12.1 order: [Striker,
    // Skirmisher]. Gold 3,000, budget 1,000.
    // Attempts 1 to 4: d0 to d3 % 2 = 1, Skirmisher: nothing left, continue.
    // Attempt 5: d4 % 2 = 0, Striker: cost 200; d5 % 6 = 0, Range.
    let d = draws(2, 3, AI, 6);
    assert_eq!(
        [d[0] % 2, d[1] % 2, d[2] % 2, d[3] % 2, d[4] % 2],
        [1, 1, 1, 1, 0]
    );
    assert_eq!(d[5] % 6, 0);
    let mut state = duel(3, 3_000);
    give_packs(
        &mut state,
        &[
            strikers_out_of_the_way(),
            placed(UnitKind::Skirmisher, 4, 900, 800),
        ],
    );
    give_techs(
        &mut state,
        &[
            (UnitKind::Skirmisher, Tech::RangeBoost),
            (UnitKind::Skirmisher, Tech::ArmourBoost),
            (UnitKind::Skirmisher, Tech::Entrench),
        ],
    );
    let plan = random_plan(&state, 2);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::RangeBoost)]);
}

#[test]
fn r8_32_a_tech_over_the_budget_continues_to_the_next_attempt() {
    // Match 5, round 2: Strikers (owning Range, so their next tech costs
    // 400) and a Sniper (next tech 200) placed. Gold 900, budget 300.
    // Attempt 1: d0 % 2 = 0, Striker: 0 + 400 > 300, continue.
    // Attempt 2: d1 % 2 = 1, Sniper: 200; d2 % 4 = 3 of [Armour, Hardened,
    //   Stabilizer, Armour Pierce]: Armour Pierce. Spent 200.
    // Attempt 3: d3 % 2 = 0, Striker: 200 + 400 > 300.
    // Attempts 4 and 5: d4 and d5 % 2 = 1, Sniper: 200 + 400 > 300.
    let d = draws(5, 2, AI, 6);
    assert_eq!(
        [d[0] % 2, d[1] % 2, d[3] % 2, d[4] % 2, d[5] % 2],
        [0, 1, 0, 1, 1]
    );
    assert_eq!(d[2] % 4, 3);
    let mut state = duel(2, 900);
    give_packs(
        &mut state,
        &[
            strikers_out_of_the_way(),
            placed(UnitKind::Sniper, 4, 900, 800),
        ],
    );
    give_techs(&mut state, &[(UnitKind::Striker, Tech::RangeBoost)]);
    let plan = random_plan(&state, 5);
    assert_eq!(plan.techs, vec![tech(UnitKind::Sniper, Tech::ArmourPierce)]);
}

#[test]
fn r8_32_the_cost_counts_the_techs_owned_for_that_kind_only() {
    // Match 5, round 2: Strikers (no tech) and a Sniper (owning Armour and
    // Stabilizer) placed; gold 600, budget 200. A Striker tech costs 200, a
    // Sniper tech 200 + 2 x 200 = 600.
    // Attempt 1: d0 % 2 = 0, Striker: 200 fits; d1 % 6 = 3, High-Caliber.
    // Attempt 2: d2 % 2 = 1, Sniper: 600, over.
    // Attempt 3: d3 % 2 = 0, Striker: now 400, over.
    // Attempts 4 and 5: Sniper, over.
    let d = draws(5, 2, AI, 6);
    assert_eq!(
        [d[0] % 2, d[2] % 2, d[3] % 2, d[4] % 2, d[5] % 2],
        [0, 1, 0, 1, 1]
    );
    assert_eq!(d[1] % 6, 3);
    let mut state = duel(2, 600);
    give_packs(
        &mut state,
        &[
            strikers_out_of_the_way(),
            placed(UnitKind::Sniper, 4, 900, 800),
        ],
    );
    give_techs(
        &mut state,
        &[
            (UnitKind::Sniper, Tech::ArmourBoost),
            (UnitKind::Sniper, Tech::Stabilizer),
        ],
    );
    let plan = random_plan(&state, 5);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
}
