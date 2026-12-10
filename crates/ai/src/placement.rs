//! Where the AI places a pack (SPECS.md rule R8.34).

use sim::data::{layout, pack};
use sim::rules::{MatchState, PlannedPack, check_placement};
use sim::{Fx, Rect, Slot, UnitKind, Vec2};

use crate::draws::Draws;

/// R8.34: the random positions tried before the scan.
const RANDOM_TRIES: usize = 20;

/// R8.34: a random x lies within 50 of the middle of the zone:
/// `next value % 101` - 50.
const X_SPREAD: i64 = 50;

/// R8.34: the step of the scan, in x and in y.
const SCAN_STEP: usize = 10;

/// A deploy zone in whole numbers: x0 to x1 and y0 to y1 of R8.34.
struct Zone {
    x0: i64,
    x1: i64,
    y0: i64,
    y1: i64,
}

/// R8.34: the centre of a pack of `kind`, not rotated, for the AI in `slot`,
/// valid (R8.24) against the match state and the `earlier` packs of this
/// plan; `None` when no position is found, and the pack is not bought.
///
/// Up to 20 random tries, each drawing x before y; then a scan of the zone,
/// row by row from its lowest corner, in steps of 10.
pub(crate) fn find_position(
    state: &MatchState,
    slot: Slot,
    earlier: &[PlannedPack],
    kind: UnitKind,
    draws: &mut Draws,
) -> Option<Vec2> {
    let zone = deploy_zone(state, slot)?;
    let row = pack(kind);
    let half_width = half_rounded_up(row.width);
    let half_height = half_rounded_up(row.height);
    let is_valid = |x: i64, y: i64| {
        whole_point(x, y)
            .filter(|&centre| check_placement(state, slot, earlier, kind, centre, false).is_ok())
    };
    random_tries(&zone, half_height, draws)
        .find_map(|(x, y)| is_valid(x, y))
        .or_else(|| {
            scan_positions(&zone, half_width, half_height).find_map(|(x, y)| is_valid(x, y))
        })
}

/// The deploy zone of the seat of `slot`, its edges rounded down to whole
/// numbers (every zone of section 12.5 is whole already).
fn deploy_zone(state: &MatchState, slot: Slot) -> Option<Zone> {
    let seat = layout(state.layout)
        .seats
        .iter()
        .find(|seat| seat.slot == slot)?;
    let Rect { min, max } = seat.deploy_zone;
    Some(Zone {
        x0: whole_part(min.x),
        x1: whole_part(max.x),
        y0: whole_part(min.y),
        y1: whole_part(max.y),
    })
}

/// The whole number at or below `value`.
fn whole_part(value: Fx) -> i64 {
    i64::from(value.raw()).div_euclid(i64::from(Fx::ONE.raw()))
}

/// R8.34: half of `length`, rounded up to a whole number.
fn half_rounded_up(length: Fx) -> i64 {
    let two = 2 * i64::from(Fx::ONE.raw());
    let raw = i64::from(length.raw());
    raw.div_euclid(two) + i64::from(raw.rem_euclid(two) != 0)
}

/// The point (`x`, `y`), when both fit an `Fx`.
fn whole_point(x: i64, y: i64) -> Option<Vec2> {
    Some(Vec2 {
        x: Fx::from_int(i32::try_from(x).ok()?),
        y: Fx::from_int(i32::try_from(y).ok()?),
    })
}

/// R8.34: up to 20 random positions, each drawn when it is needed, x before
/// y: x = (x0 + x1) / 2 + (`next value % 101`) - 50 and y = y0 + hh +
/// `next value % (y1 - y0 - 2 x hh + 1)`. None are drawn when the zone is
/// lower than the pack.
fn random_tries<'a>(
    zone: &'a Zone,
    half_height: i64,
    draws: &'a mut Draws,
) -> impl Iterator<Item = (i64, i64)> + 'a {
    let middle_x = (zone.x0 + zone.x1).div_euclid(2);
    let y_choices = u64::try_from(zone.y1 - zone.y0 - 2 * half_height + 1).unwrap_or(0);
    let tries = if y_choices == 0 { 0 } else { RANDOM_TRIES };
    (0..tries).map_while(move |_| {
        let x_offset = draws.below(2 * X_SPREAD.unsigned_abs() + 1)?;
        let y_offset = draws.below(y_choices)?;
        let x = middle_x + i64::try_from(x_offset).ok()? - X_SPREAD;
        let y = zone.y0 + half_height + i64::try_from(y_offset).ok()?;
        Some((x, y))
    })
}

/// R8.34: y from y0 + hh to y1 - hh in steps of 10 and, for each y, x from
/// x0 + hw to x1 - hw in steps of 10.
fn scan_positions(
    zone: &Zone,
    half_width: i64,
    half_height: i64,
) -> impl Iterator<Item = (i64, i64)> {
    let xs = (zone.x0 + half_width..=zone.x1 - half_width).step_by(SCAN_STEP);
    (zone.y0 + half_height..=zone.y1 - half_height)
        .step_by(SCAN_STEP)
        .flat_map(move |y| xs.clone().map(move |x| (x, y)))
}

#[cfg(test)]
mod tests {
    use super::find_position;
    use crate::draws::Draws;
    use protocol::hash::{MatchId, ai_seed};
    use sim::rules::{MatchState, PlacedPack, PlannedPack, new_match};
    use sim::{Fx, LayoutId, Rng, Slot, UnitId, UnitKind, Vec2, WallLayoutId};

    const MATCH: MatchId = MatchId([1; 16]);
    const AI: Slot = Slot(1);

    fn point(x: i32, y: i32) -> Vec2 {
        Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        }
    }

    /// A duel without walls in round 2 in which the AI placed `packs` of
    /// `kind` at `centres` in round 1.
    fn duel_with(kind: UnitKind, centres: &[Vec2]) -> MatchState {
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        state.round = 2;
        let player = state.player_mut(AI).expect("the AI has a seat");
        player.packs = centres
            .iter()
            .zip(1u32..)
            .map(|(&centre, index)| PlacedPack {
                kind,
                centre,
                rotated: false,
                first_unit_id: UnitId::from_parts(AI, 100 * index),
                round: 1,
            })
            .collect();
        state
    }

    /// The Dragoon column of x 648.75 to 791.25, y 0 to 1,680: 56 packs
    /// (142.5 x 30) stacked at x 720, which every random try (x 670 to 770)
    /// overlaps.
    fn dragoon_column() -> MatchState {
        let centres: Vec<Vec2> = (0..56).map(|row| point(720, 15 + 30 * row)).collect();
        duel_with(UnitKind::Dragoon, &centres)
    }

    /// `sim`'s generator as R8.31 seeds the AI's for match 1, round 2,
    /// slot 1, after `skipped` values.
    fn reference_after(skipped: usize) -> Rng {
        let mut rng = Rng::from_seed(ai_seed(&MATCH, 2, AI.0));
        for _ in 0..skipped {
            rng.next_u64();
        }
        rng
    }

    /// Asserts that `draws` has drawn `count` values.
    fn assert_drawn(draws: &mut Draws, count: usize) {
        let expected = reference_after(count).next_u64() % u64::MAX;
        assert_eq!(draws.below(u64::MAX), Some(expected), "{count} draws");
    }

    fn draws() -> Draws {
        Draws::for_round(&MATCH, 2, AI)
    }

    #[test]
    fn r8_34_the_first_try_draws_x_then_y() {
        // The AI's zone runs from x 480 to 960 and from y 0 to 1,680
        // (section 12.5), so x = 720 + `next value % 101` - 50, and for a
        // Sniper (hh = 10) y = 10 + `next value % (1,680 - 20 + 1)`.
        // d0 % 101 = 62: x = 720 + 62 - 50 = 732.
        // d1 % 1,661 = 1,589: y = 10 + 1,589 = 1,599.
        let mut reference = reference_after(0);
        let (x_value, y_value) = (reference.next_u64(), reference.next_u64());
        assert_eq!((x_value % 101, y_value % 1_661), (62, 1_589));
        let state = duel_with(UnitKind::Sniper, &[]);
        let mut draws = draws();
        let found = find_position(&state, AI, &[], UnitKind::Sniper, &mut draws);
        assert_eq!(found, Some(point(732, 1_599)));
        assert_drawn(&mut draws, 2);
    }

    #[test]
    fn r8_34_a_try_that_overlaps_is_followed_by_the_next() {
        // An earlier pack of this plan on the first try's spot: the second
        // try, d2 % 101 = 6 and d3 % 1,661 = 400, gives x = 720 + 6 - 50 =
        // 676, y = 10 + 400 = 410.
        let mut reference = reference_after(2);
        let (x_value, y_value) = (reference.next_u64(), reference.next_u64());
        assert_eq!((x_value % 101, y_value % 1_661), (6, 400));
        let state = duel_with(UnitKind::Sniper, &[]);
        let earlier = [PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: point(732, 1_599),
            rotated: false,
            first_unit_id: UnitId::from_parts(AI, 1),
        }];
        let mut draws = draws();
        let found = find_position(&state, AI, &earlier, UnitKind::Sniper, &mut draws);
        assert_eq!(found, Some(point(676, 410)));
        assert_drawn(&mut draws, 4);
    }

    #[test]
    fn r8_34_twenty_failed_tries_draw_40_values_before_the_scan() {
        let state = dragoon_column();
        let mut draws = draws();
        let found = find_position(&state, AI, &[], UnitKind::Sniper, &mut draws);
        // The scan's first position: (480 + 10, 0 + 10).
        assert_eq!(found, Some(point(490, 10)));
        assert_drawn(&mut draws, 40);
    }

    #[test]
    fn r8_34_half_boxes_are_rounded_up_to_whole_numbers() {
        // Chaff: 72.5 x 35, halves 36.25 and 17.5, rounded up to 37 and 18:
        // the scan starts at (480 + 37, 0 + 18).
        let state = dragoon_column();
        let found = find_position(&state, AI, &[], UnitKind::Chaff, &mut draws());
        assert_eq!(found, Some(point(517, 18)));
        // Dragoons: 142.5 x 30, halves 71.25 and 15: 72 and 15. The scan
        // starts at (480 + 72, 0 + 15), whose box (x 480.75 to 623.25) is
        // clear of the column.
        let found = find_position(&state, AI, &[], UnitKind::Dragoon, &mut draws());
        assert_eq!(found, Some(point(552, 15)));
    }

    #[test]
    fn r8_34_the_scan_goes_row_by_row_in_steps_of_10() {
        // Besides the column, Sentinels (90 x 40) at (525, 20) cover x 480
        // to 570, y 0 to 40: the zone is 168.75 wide before the column, so
        // one pack of them fits there. A Sniper's scan starts on the row
        // y = 10 and moves x by 10: x = 490 to 570 overlap the Sentinels (at
        // 570 the box starts at 560); x = 580 (box 570 to 590) touches them
        // and is clear of the column (from 648.75). Scanning x before y
        // would have given (490, 50) instead.
        let mut state = dragoon_column();
        let player = state.player_mut(AI).expect("the AI has a seat");
        player.packs.push(PlacedPack {
            kind: UnitKind::Sentinel,
            centre: point(525, 20),
            rotated: false,
            first_unit_id: UnitId::from_parts(AI, 9_000),
            round: 1,
        });
        let found = find_position(&state, AI, &[], UnitKind::Sniper, &mut draws());
        assert_eq!(found, Some(point(580, 10)));
    }

    #[test]
    fn r8_34_no_valid_position_gives_none_after_the_20_tries() {
        // The whole zone covered: Sentinels (90 x 40) in 6 columns from
        // x 480 to 1,020 and 42 rows from y 0 to 1,680.
        let centres: Vec<Vec2> = (0..42)
            .flat_map(|row| (0..6).map(move |column| point(525 + 90 * column, 20 + 40 * row)))
            .collect();
        let state = duel_with(UnitKind::Sentinel, &centres);
        let mut draws = draws();
        assert_eq!(
            find_position(&state, AI, &[], UnitKind::Sniper, &mut draws),
            None
        );
        assert_drawn(&mut draws, 40);
    }

    #[test]
    fn r8_34_a_slot_without_a_seat_has_no_position_and_draws_nothing() {
        let state = duel_with(UnitKind::Sniper, &[]);
        let mut draws = Draws::for_round(&MATCH, 2, AI);
        assert_eq!(
            find_position(&state, Slot(4), &[], UnitKind::Sniper, &mut draws),
            None
        );
        assert_drawn(&mut draws, 0);
    }
}
