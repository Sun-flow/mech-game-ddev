//! R8.32: the AI buys techs before any pack.
//!
//! The techs of each kind are listed in the order of section 12.3; for a
//! Striker: Range, Armour, Hardened Frame, High-Caliber, Rapid Fire, Armour
//! Pierce. The first five can be owned three times, a level each (R8.1). A
//! tech costs 200 + 200 x the techs and tech levels the AI owns for that
//! kind.

mod common;

use common::{AI, draws, duel, give_packs, give_techs, placed, planned, random_plan, tech};
use sim::{Tech, UnitKind};

/// Out of the way of every random position of R8.34: the AI's zone runs
/// from x 1,000 to 2,000 (section 12.5), so x is 1,450 to 1,550, which
/// widened by the widest half box (72) stays right of 1,355, where this box
/// ends.
fn strikers_out_of_the_way() -> sim::PlacedPack {
    placed(UnitKind::Striker, 1, 1_320, 900)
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
    // d2 % (3,500 - 36 + 1) = 18 + d2 % 3,465.
    // x = 1,500 + d1 % 101 - 50 = 1,500 + 99 - 50 = 1,549;
    // y = 18 + 1,036 = 1,054.
    assert_eq!((d[1] % 101, d[2] % 3_465), (99, 1_036));
    let plan = random_plan(&duel(1, 100), 1);
    assert!(plan.techs.is_empty());
    assert_eq!(
        plan.packs,
        vec![planned(UnitKind::Skirmisher, 1, 1_549, 1_054)]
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
    // R8.33 with B = 400: all 16 packs are affordable; d6 % 16 = 15 picks
    // the last, the Summoner (30 x 30, so hh = 15).
    // R8.34: x = 1,500 + 45 - 50 = 1,495; y = 15 + d8 % 3,471 = 15 + 3,449
    // = 3,464. Its box, y 3,449 to 3,479, misses the Strikers' (y 1,740
    // to 1,760). Unit 4.
    assert_eq!(d[6] % 16, 15);
    assert_eq!((d[7] % 101, d[8] % 3_471), (45, 3_449));
    // B is now 100: four packs cost no more, [Scout, Chaff, Sniper,
    // Skirmisher]; d9 % 4 = 0 picks the Scouts (56 x 36, hh = 18).
    // x = 1,500 + 26 - 50 = 1,476; y = 18 + d11 % 3,465 = 18 + 2,763 =
    // 2,781 (y 2,763 to 2,799). Units 5 to 10. Then 0 gold is left and
    // nothing is affordable.
    assert_eq!(d[9] % 4, 0);
    assert_eq!((d[10] % 101, d[11] % 3_465), (26, 2_763));

    let mut state = duel(2, 600);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 1_500, 1_750)]);
    let plan = random_plan(&state, 1);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::HighCaliber)]);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Summoner, 4, 1_495, 3_464),
            planned(UnitKind::Scout, 5, 1_476, 2_781),
        ]
    );
}

#[test]
fn r8_32_the_budget_is_a_third_of_the_gold_rounded_down() {
    // Gold 599: the budget is 199 and the cheapest tech costs 200, so none
    // is bought; each of the five attempts still draws its kind (d0 to d4).
    // The packs start at d5, with B = 599. The Strikers stand at (1,500,
    // 2,154), box x 1,465 to 1,535, y 2,144 to 2,164, where the
    // Berserkers' first try below lands, so that a second try is drawn.
    let d = draws(1, 2, AI, 16);
    // d5 % 16 = 1: Sentinels (90 x 40, hh = 20). x = 1,500 + 86 - 50 =
    // 1,536; y = 20 + d7 % 3,461 = 20 + 992 = 1,012 (box x 1,491 to 1,581,
    // y 992 to 1,032). Units 4 and 5.
    assert_eq!(d[5] % 16, 1);
    assert_eq!((d[6] % 101, d[7] % 3_461), (86, 992));
    // 399 left: all 16 packs still cost no more; d8 % 16 = 10 picks the
    // Berserkers (105 x 30, hh = 15).
    // Try 1: x = 1,500 + 96 - 50 = 1,546, y = 15 + d10 % 3,471 = 15 +
    // 2,139 = 2,154: the box x 1,493.5 to 1,598.5, y 2,139 to 2,169
    // overlaps the Strikers' box (x 1,465 to 1,535, y 2,144 to 2,164).
    // Try 2: x = 1,500 + 94 - 50 = 1,544, y = 15 + d12 % 3,471 = 15 + 2,240
    // = 2,255: valid. Units 6 to 8.
    assert_eq!(d[8] % 16, 10);
    assert_eq!((d[9] % 101, d[10] % 3_471), (96, 2_139));
    assert_eq!((d[11] % 101, d[12] % 3_471), (94, 2_240));
    // 199 left: [Scout, Chaff, Sniper, Skirmisher]; d13 % 4 = 2, a Sniper
    // (20 x 20, hh = 10): x = 1,500 + 80 - 50 = 1,530, y = 10 + d15 %
    // 3,481 = 10 + 1,521 = 1,531. Unit 9. It is the third pack, and 99 is
    // left, which no pack costs.
    assert_eq!(d[13] % 4, 2);
    assert_eq!((d[14] % 101, d[15] % 3_481), (80, 1_521));

    let mut state = duel(2, 599);
    give_packs(&mut state, &[placed(UnitKind::Striker, 1, 1_500, 2_154)]);
    let plan = random_plan(&state, 1);
    assert!(plan.techs.is_empty());
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Sentinel, 4, 1_536, 1_012),
            planned(UnitKind::Berserker, 6, 1_544, 2_255),
            planned(UnitKind::Sniper, 9, 1_530, 1_531),
        ]
    );
}

#[test]
fn r8_32_at_most_five_attempts_and_each_picks_from_the_techs_it_can_still_buy_a_level_of() {
    // Match 2, round 2: Strikers placed, gold 30,000, budget 10,000; five
    // purchases cost 200 + 400 + 600 + 800 + 1,000 = 3,000, within it.
    // Attempt 1: d1 % 6 = 3 of [Range, Armour, Hardened, High-Caliber,
    //   Rapid Fire, Armour Pierce]: High-Caliber.
    // Attempts 2 to 4: d3, d5 and d7 % 6 = 2 of the same six, each of which
    //   still has a level to buy: Hardened Frame, three times.
    // Attempt 5: Hardened Frame has its three levels and leaves the list;
    //   d9 % 5 = 3 of [Range, Armour, High-Caliber, Rapid Fire, Armour
    //   Pierce]: Rapid Fire.
    // There is no sixth attempt.
    let d = draws(2, 2, AI, 10);
    assert_eq!(
        (d[1] % 6, d[3] % 6, d[5] % 6, d[7] % 6, d[9] % 5),
        (3, 2, 2, 2, 3)
    );
    let mut state = duel(2, 30_000);
    give_packs(&mut state, &[strikers_out_of_the_way()]);
    let plan = random_plan(&state, 2);
    assert_eq!(
        plan.techs,
        vec![
            tech(UnitKind::Striker, Tech::HighCaliber),
            tech(UnitKind::Striker, Tech::HardenedFrame),
            tech(UnitKind::Striker, Tech::HardenedFrame),
            tech(UnitKind::Striker, Tech::HardenedFrame),
            tech(UnitKind::Striker, Tech::RapidFire),
        ]
    );
}

#[test]
fn r8_32_a_tech_with_one_level_leaves_the_list_once_owned() {
    // Match 2, round 2 again, the AI owning Armour Pierce, which has one
    // level, and Range at its three: the list is [Armour, Hardened,
    // High-Caliber, Rapid Fire] and the first purchase costs 200 + 200 x 4.
    // d1 % 4 = 3: Rapid Fire. d3 % 4 = 0, d5 % 4 = 0: Armour, twice.
    // d7 % 4 = 0: Armour's third level. d9 % 3 = 1 of [Hardened,
    // High-Caliber, Rapid Fire]: High-Caliber.
    // 1,000 + 1,200 + 1,400 + 1,600 + 1,800 = 7,000, within 10,000.
    let d = draws(2, 2, AI, 10);
    assert_eq!(
        (d[1] % 4, d[3] % 4, d[5] % 4, d[7] % 4, d[9] % 3),
        (3, 0, 0, 0, 1)
    );
    let mut state = duel(2, 30_000);
    give_packs(&mut state, &[strikers_out_of_the_way()]);
    give_techs(
        &mut state,
        &[
            (UnitKind::Striker, Tech::RangeBoost),
            (UnitKind::Striker, Tech::ArmourPierce),
            (UnitKind::Striker, Tech::RangeBoost),
            (UnitKind::Striker, Tech::RangeBoost),
        ],
    );
    let plan = random_plan(&state, 2);
    assert_eq!(
        plan.techs,
        vec![
            tech(UnitKind::Striker, Tech::RapidFire),
            tech(UnitKind::Striker, Tech::ArmourBoost),
            tech(UnitKind::Striker, Tech::ArmourBoost),
            tech(UnitKind::Striker, Tech::ArmourBoost),
            tech(UnitKind::Striker, Tech::HighCaliber),
        ]
    );
}

/// Match 2, round 3: Strikers and Skirmishers placed. Kinds in section 12.1
/// order: [Striker, Skirmisher].
fn strikers_and_skirmishers(gold: u32) -> sim::MatchState {
    let mut state = duel(3, gold);
    give_packs(
        &mut state,
        &[
            strikers_out_of_the_way(),
            placed(UnitKind::Skirmisher, 4, 1_320, 800),
        ],
    );
    state
}

#[test]
fn r8_32_a_kind_with_no_level_left_to_buy_continues_to_the_next_attempt() {
    // The AI owns every level of all three Skirmisher techs: Range and
    // Armour three times, Entrench once. Gold 3,000, budget 1,000.
    // Attempts 1 to 4: d0 to d3 % 2 = 1, Skirmisher: nothing left, continue.
    // Attempt 5: d4 % 2 = 0, Striker: cost 200; d5 % 6 = 0, Range.
    let d = draws(2, 3, AI, 6);
    assert_eq!(
        [d[0] % 2, d[1] % 2, d[2] % 2, d[3] % 2, d[4] % 2],
        [1, 1, 1, 1, 0]
    );
    assert_eq!(d[5] % 6, 0);
    let mut state = strikers_and_skirmishers(3_000);
    give_techs(
        &mut state,
        &[
            (UnitKind::Skirmisher, Tech::RangeBoost),
            (UnitKind::Skirmisher, Tech::ArmourBoost),
            (UnitKind::Skirmisher, Tech::Entrench),
            (UnitKind::Skirmisher, Tech::RangeBoost),
            (UnitKind::Skirmisher, Tech::ArmourBoost),
            (UnitKind::Skirmisher, Tech::ArmourBoost),
            (UnitKind::Skirmisher, Tech::RangeBoost),
        ],
    );
    let plan = random_plan(&state, 2);
    assert_eq!(plan.techs, vec![tech(UnitKind::Striker, Tech::RangeBoost)]);
}

#[test]
fn r8_32_a_tech_owned_once_is_listed_while_it_has_a_level_to_buy() {
    // The AI owns three Skirmisher techs once: Range and Armour have levels
    // left, Entrench has none; Incendiary Rounds is not owned. Gold 3,000,
    // budget 1,000.
    // Attempt 1: d0 % 2 = 1, Skirmisher: [Range, Armour, Incendiary
    //   Rounds], cost 200 + 200 x 3 = 800; d1 % 3 = 0: Range, its second
    //   level. Spent 800.
    // Attempts 2 and 3: d2 and d3 % 2 = 1, Skirmisher: 800 + 1,000 > 1,000,
    //   continue; no tech is drawn.
    // Attempt 4: d4 % 2 = 0, Striker: 800 + 200 is not more than 1,000;
    //   d5 % 6 = 0: Range. Spent 1,000.
    // Attempt 5: d6 % 2 = 1, Skirmisher: over the budget.
    let d = draws(2, 3, AI, 7);
    assert_eq!(
        [d[0] % 2, d[2] % 2, d[3] % 2, d[4] % 2, d[6] % 2],
        [1, 1, 1, 0, 1]
    );
    assert_eq!(d[1] % 3, 0);
    assert_eq!(d[5] % 6, 0);
    let mut state = strikers_and_skirmishers(3_000);
    give_techs(
        &mut state,
        &[
            (UnitKind::Skirmisher, Tech::RangeBoost),
            (UnitKind::Skirmisher, Tech::ArmourBoost),
            (UnitKind::Skirmisher, Tech::Entrench),
        ],
    );
    let plan = random_plan(&state, 2);
    assert_eq!(
        plan.techs,
        vec![
            tech(UnitKind::Skirmisher, Tech::RangeBoost),
            tech(UnitKind::Striker, Tech::RangeBoost),
        ]
    );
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
            placed(UnitKind::Sniper, 4, 1_320, 800),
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
            placed(UnitKind::Sniper, 4, 1_320, 800),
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
