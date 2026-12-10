//! R8.34: where the AI places a pack, and what happens when nothing fits.

mod common;

use common::{AI, ban_all_but, draws, duel, give_packs, placed, planned, random_plan};
use sim::{PlacedPack, UnitKind};

/// 32 Dragoons of the AI stacked at x 1,260 (box x 1,188.75 to 1,331.25),
/// rows 30 high from y 0 to 960: every box of a random try (x 1,210 to
/// 1,310, widened by half its width) overlaps one of them.
fn dragoon_column() -> Vec<PlacedPack> {
    (0..32)
        .map(|row| placed(UnitKind::Dragoon, 1 + 4 * row, 1_260, 15 + 30 * row as i32))
        .collect()
}

/// The AI's zone filled but for the 20 x 20 square x 840 to 860, y 0 to
/// 20: Sentinels (90 x 40) from x 860 on, and Snipers down x 840 to 860
/// from y 20.
fn zone_with_one_hole() -> Vec<PlacedPack> {
    let mut counter = 1;
    let mut packs = Vec::new();
    for row in 0..24 {
        for column in 0..10 {
            packs.push(placed(
                UnitKind::Sentinel,
                counter,
                905 + 90 * column,
                20 + 40 * row,
            ));
            counter += 2;
        }
    }
    for row in 0..47 {
        packs.push(placed(UnitKind::Sniper, counter, 850, 30 + 20 * row));
        counter += 1;
    }
    packs
}

#[test]
fn r8_34_after_20_failed_tries_the_scan_from_the_corner_is_used() {
    // Match 1, round 2, gold 100, only Chaff allowed. R8.32: one placed
    // kind (Dragoon) and a budget of 33, so d0 to d4 each pick it and no
    // tech is bought. R8.33: d5 picks the Chaff, d6 to d45 are the 20
    // failed tries. The scan starts at x = 840 + hw, y = 0 + hh, with the
    // Chaff's half box 36.25 x 17.5 rounded up to 37 x 18: (877, 18), whose
    // box (x 840.75 to 913.25) is clear of the column.
    let mut state = duel(2, 100);
    give_packs(&mut state, &dragoon_column());
    ban_all_but(&mut state, &[UnitKind::Chaff]);
    let plan = random_plan(&state, 1);
    assert!(plan.techs.is_empty());
    assert_eq!(plan.packs, vec![planned(UnitKind::Chaff, 129, 877, 18)]);
}

#[test]
fn r8_34_the_scan_moves_x_in_steps_of_10_within_a_row() {
    // Two Chaff packs (gold 200). The first takes (877, 18) as above. The
    // second's tries fail on the column too; at y = 18 the scan meets the
    // first pack's box (x 840.75 to 913.25) until x - 36.25 >= 913.25:
    // x = 877, 887, ..., 947 overlap, 957 is the first that is clear.
    let mut state = duel(2, 200);
    give_packs(&mut state, &dragoon_column());
    ban_all_but(&mut state, &[UnitKind::Chaff]);
    let plan = random_plan(&state, 1);
    assert_eq!(
        plan.packs,
        vec![
            planned(UnitKind::Chaff, 129, 877, 18),
            planned(UnitKind::Chaff, 147, 957, 18),
        ]
    );
}

#[test]
fn r8_34_the_scan_finds_the_only_free_place() {
    // Only Snipers allowed: the one free square is the scan's first
    // position for a 20 x 20 box, (850, 10).
    let mut state = duel(2, 100);
    give_packs(&mut state, &zone_with_one_hole());
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    let plan = random_plan(&state, 2);
    assert_eq!(plan.packs, vec![planned(UnitKind::Sniper, 528, 850, 10)]);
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
    full.push(placed(UnitKind::Sniper, 9_000, 850, 10));
    give_packs(&mut state, &full);
    ban_all_but(&mut state, &[UnitKind::Sniper]);
    assert!(random_plan(&state, 2).packs.is_empty());
}
