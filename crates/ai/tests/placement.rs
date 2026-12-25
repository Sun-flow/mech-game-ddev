//! R8.34: where the AI places a pack, and what happens when nothing fits.

mod common;

use common::{AI, ban_all_but, draws, duel, give_packs, placed, planned, random_plan};
use sim::{PlacedPack, UnitKind};

/// 117 Dragoons of the AI stacked at x 1,500 (box x 1,428.75 to 1,571.25):
/// 116 rows 30 high from y 0 to 3,480 and one more over the last 20, from y
/// 3,470 to 3,500. Every box of a random try (x 1,450 to 1,550, widened by
/// half its width) overlaps one of them. They hold units 1 to 468 (4 a
/// pack), so the next free counter is 469.
fn dragoon_column() -> Vec<PlacedPack> {
    (0..117)
        .map(|row| {
            let y = (15 + 30 * row as i32).min(3_485);
            placed(UnitKind::Dragoon, 1 + 4 * row, 1_500, y)
        })
        .collect()
}

/// The AI's zone filled but for the 20 x 20 square x 1,000 to 1,020, y 0 to
/// 20: Sentinels (90 x 40) from x 1,020 on (11 columns, to x 2,010, by 88
/// rows, y 0 to 3,520), and Snipers down x 1,000 to 1,020 from y 20 (174 of
/// them, to y 3,500). The Sentinels hold units 1 to 1,936 and the Snipers
/// 1,937 to 2,110, so the next free counter is 2,111.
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
fn r8_34_after_20_failed_tries_the_scan_from_the_corner_is_used() {
    // Match 1, round 2, gold 100, only Chaff allowed. R8.32: one placed
    // kind (Dragoon) and a budget of 33, so d0 to d4 each pick it and no
    // tech is bought. R8.33: d5 picks the Chaff, d6 to d45 are the 20
    // failed tries. The scan starts at x = 1,000 + hw, y = 0 + hh, with
    // the Chaff's half box 36.25 x 17.5 rounded up to 37 x 18: (1,037, 18),
    // whose box (x 1,000.75 to 1,073.25) is clear of the column.
    let mut state = duel(2, 100);
    give_packs(&mut state, &dragoon_column());
    ban_all_but(&mut state, &[UnitKind::Chaff]);
    let plan = random_plan(&state, 1);
    assert!(plan.techs.is_empty());
    assert_eq!(plan.packs, vec![planned(UnitKind::Chaff, 469, 1_037, 18)]);
}

#[test]
fn r8_34_the_scan_moves_x_in_steps_of_10_within_a_row() {
    // Two Chaff packs (gold 200). The first takes (1,037, 18) as above and
    // units 469 to 486. The second's tries fail on the column too; at
    // y = 18 the scan meets the first pack's box (x 1,000.75 to 1,073.25)
    // until x - 36.25 >= 1,073.25: x = 1,037, 1,047, ..., 1,107 overlap,
    // 1,117 is the first that is clear (its box ends at 1,153.25, before
    // the column).
    let mut state = duel(2, 200);
    give_packs(&mut state, &dragoon_column());
    ban_all_but(&mut state, &[UnitKind::Chaff]);
    let plan = random_plan(&state, 1);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Chaff, 469, 1_037, 18),
            planned(UnitKind::Chaff, 487, 1_117, 18),
        ]
    );
}

#[test]
fn r8_34_the_scan_finds_the_only_free_place() {
    // Only Snipers allowed: the one free square is the scan's first
    // position for a 20 x 20 box, (1,000 + 10, 0 + 10).
    let mut state = duel(2, 100);
    give_packs(&mut state, &zone_with_one_hole());
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    let plan = random_plan(&state, 2);
    assert_eq!(
        plan.packs,
        vec![planned(UnitKind::Sniper, 2_111, 1_010, 10)]
    );
}

#[test]
fn r8_34_a_pack_with_no_position_is_not_bought_and_buying_stops() {
    // Match 2, round 2, gold 300, only Strikers and Snipers allowed. R8.32:
    // placed kinds [Sentinel, Sniper], budget 100: d0 to d4 pick kinds and
    // nothing is bought. R8.33: [Striker, Sniper]; d5 % 2 = 0 picks the
    // Strikers, which fit nowhere (the hole is 20 wide, they are 70), so
    // they are not bought and the AI stops, although a Sniper would fit.
    let d = draws(2, 2, AI, 6);
    assert_eq!(d[5] % 2, 0);
    let mut state = duel(2, 300);
    give_packs(&mut state, &zone_with_one_hole());
    ban_all_but(&mut state, &[UnitKind::Striker, UnitKind::Sniper]);
    let plan = random_plan(&state, 2);
    assert!(plan.packs.is_empty(), "{plan:?}");
    assert!(plan.techs.is_empty());
}

#[test]
fn r8_34_a_full_zone_gives_no_pack() {
    let mut state = duel(2, 100);
    let mut full = zone_with_one_hole();
    full.push(placed(UnitKind::Sniper, 9_000, 1_010, 10));
    give_packs(&mut state, &full);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    assert!(random_plan(&state, 2).packs.is_empty());
}
