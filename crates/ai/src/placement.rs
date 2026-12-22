//! Where the random builder and Easy place a pack (SPECS.md rules R8.34 and
//! R19.12, as section 16.2 reads R8.34 for a zone of any shape).

use sim::data::{layout, pack};
use sim::rules::{MatchState, PlannedPack, check_placement};
use sim::{Fx, Rect, Slot, UnitKind, Vec2};

use crate::draws::Draws;

/// R8.34: the random positions tried before the scan.
const RANDOM_TRIES: usize = 20;

/// R8.34: a random position lies within 50 of the middle of the zone's
/// shorter side: `next value % 101` - 50.
const SHORT_SPREAD: i64 = 50;

/// R8.34: the step of the scan, both ways.
const SCAN_STEP: usize = 10;

/// A deploy zone in whole numbers, by its sides (section 16.2): R8.34's "x"
/// is the coordinate along the shorter side and its "y" the one along the
/// longer side. For a zone that is longer along y, the duel's, they are the
/// world's x and y, and R8.34 holds as written.
struct Zone {
    /// R8.34's x0 and x1: the zone's ends along its shorter side.
    short0: i64,
    short1: i64,
    /// R8.34's y0 and y1: the zone's ends along its longer side.
    long0: i64,
    long1: i64,
    /// Whether the longer side lies along the world's x.
    long_is_x: bool,
}

impl Zone {
    /// The zone with the ends `xs` and `ys` along the world's x and y. A
    /// zone as long one way as the other counts as longer along y, as R8.34
    /// is written.
    fn new(xs: (i64, i64), ys: (i64, i64)) -> Zone {
        let long_is_x = xs.1 - xs.0 > ys.1 - ys.0;
        let ((short0, short1), (long0, long1)) = by_sides(long_is_x, (xs, ys));
        Zone {
            short0,
            short1,
            long0,
            long1,
            long_is_x,
        }
    }

    /// The world point of the position `short` along the shorter side and
    /// `long` along the longer side.
    fn world(&self, position: (i64, i64)) -> (i64, i64) {
        by_sides(self.long_is_x, position)
    }
}

/// A pair given along the world's x and y, read along a zone's shorter and
/// longer side (section 16.2), or one given along the sides read along x
/// and y: as it is when the longer side lies along y, the other way round
/// when it lies along x.
fn by_sides<T>(long_is_x: bool, (first, second): (T, T)) -> (T, T) {
    if long_is_x {
        (second, first)
    } else {
        (first, second)
    }
}

/// R8.34: the centre of a pack of `kind`, not rotated, for the AI in `slot`,
/// valid (R8.24) against the match state and the `earlier` packs of this
/// plan; `None` when no position is found, and the pack is not bought.
///
/// Up to 20 random tries, each drawing the position along the shorter side
/// before the one along the longer side; then a scan of the zone, row by row
/// from its lowest corner, in steps of 10.
///
/// The sandbox places its packs with this search too (section 13.7, Q395),
/// with no `earlier` packs and its own generator.
pub fn find_position(
    state: &MatchState,
    slot: Slot,
    earlier: &[PlannedPack],
    kind: UnitKind,
    draws: &mut Draws,
) -> Option<Vec2> {
    find_position_turned(state, slot, earlier, kind, false, draws)
}

/// R8.34 for a pack that is `rotated` or not: [`find_position`] as the
/// random builder uses it, and with the pack wide as Easy does (R19.12) and
/// as Medium and Hard do when a row has no place (R19.14). "hw and hh [are]
/// half the pack's width and half its height as it is turned".
pub(crate) fn find_position_turned(
    state: &MatchState,
    slot: Slot,
    earlier: &[PlannedPack],
    kind: UnitKind,
    rotated: bool,
    draws: &mut Draws,
) -> Option<Vec2> {
    let zone = deploy_zone(state, slot)?;
    let (width, height) = pack(kind).extent(rotated);
    // R8.34's hw and hh, read along the zone's sides like its x and y.
    let half_box = (half_rounded_up(width), half_rounded_up(height));
    let (half_short, half_long) = by_sides(zone.long_is_x, half_box);
    let is_valid = |position: (i64, i64)| {
        let (x, y) = zone.world(position);
        whole_point(x, y)
            .filter(|&centre| check_placement(state, slot, earlier, kind, centre, rotated).is_ok())
    };
    random_tries(&zone, half_long, draws)
        .find_map(is_valid)
        .or_else(|| scan_positions(&zone, half_short, half_long).find_map(is_valid))
}

/// The deploy zone of the seat of `slot`, its edges rounded down to whole
/// numbers (every zone of section 12.5 is whole already).
fn deploy_zone(state: &MatchState, slot: Slot) -> Option<Zone> {
    let seat = layout(state.layout).seat(slot)?;
    let Rect { min, max } = seat.deploy_zone;
    Some(Zone::new(
        (whole_part(min.x), whole_part(max.x)),
        (whole_part(min.y), whole_part(max.y)),
    ))
}

/// The whole number at or below `value` (R6.30).
pub(crate) fn whole_part(value: Fx) -> i64 {
    i64::from(value.floor())
}

/// R8.34: half of `length`, rounded up to a whole number. Half of the
/// whole number at or above `length` (R6.30), rounded up, is the same
/// number: no whole number lies between a half and its length rounded up.
pub(crate) fn half_rounded_up(length: Fx) -> i64 {
    (i64::from(length.ceil()) + 1).div_euclid(2)
}

/// The point (`x`, `y`), when both fit an `Fx`.
pub(crate) fn whole_point(x: i64, y: i64) -> Option<Vec2> {
    Some(Vec2 {
        x: Fx::from_int(i32::try_from(x).ok()?),
        y: Fx::from_int(i32::try_from(y).ok()?),
    })
}

/// R8.34: up to 20 random positions (along the shorter side, along the
/// longer side), each drawn when it is needed, the shorter side's first:
/// x = (x0 + x1) / 2 + (`next value % 101`) - 50 and y = y0 + hh +
/// `next value % (y1 - y0 - 2 x hh + 1)`, in the rule's letters. None are
/// drawn when the zone is shorter along its longer side than the pack.
fn random_tries<'a>(
    zone: &'a Zone,
    half_long: i64,
    draws: &'a mut Draws,
) -> impl Iterator<Item = (i64, i64)> + 'a {
    let middle_short = (zone.short0 + zone.short1).div_euclid(2);
    let long_choices = u64::try_from(zone.long1 - zone.long0 - 2 * half_long + 1).unwrap_or(0);
    let tries = if long_choices == 0 { 0 } else { RANDOM_TRIES };
    (0..tries).map_while(move |_| {
        let short_offset = draws.below(2 * SHORT_SPREAD.unsigned_abs() + 1)?;
        let long_offset = draws.below(long_choices)?;
        let short = middle_short + i64::try_from(short_offset).ok()? - SHORT_SPREAD;
        let long = zone.long0 + half_long + i64::try_from(long_offset).ok()?;
        Some((short, long))
    })
}

/// R8.34: the positions (along the shorter side, along the longer side) of
/// the scan: y from y0 + hh to y1 - hh in steps of 10 and, for each y, x
/// from x0 + hw to x1 - hw in steps of 10, in the rule's letters.
fn scan_positions(
    zone: &Zone,
    half_short: i64,
    half_long: i64,
) -> impl Iterator<Item = (i64, i64)> {
    let shorts = (zone.short0 + half_short..=zone.short1 - half_short).step_by(SCAN_STEP);
    (zone.long0 + half_long..=zone.long1 - half_long)
        .step_by(SCAN_STEP)
        .flat_map(move |long| shorts.clone().map(move |short| (short, long)))
}

#[cfg(test)]
mod tests {
    use super::find_position;
    use super::half_rounded_up;
    use super::whole_part;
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

    /// A pack of `kind` that the player in `slot` placed at `centre` in
    /// round 1, not rotated, whose first unit has `counter`.
    fn placed(slot: Slot, kind: UnitKind, centre: Vec2, counter: u32) -> PlacedPack {
        PlacedPack {
            kind,
            centre,
            rotated: false,
            first_unit_id: UnitId::from_parts(slot, counter),
            round: 1,
            level: 1,
            xp: 0,
            paid: sim::data::pack(kind).cost,
        }
    }

    /// A match on `layout` without walls in round 2 in which the player in
    /// `slot` placed packs of `kind` at `centres` in round 1.
    fn match_with(layout: LayoutId, slot: Slot, kind: UnitKind, centres: &[Vec2]) -> MatchState {
        let mut state = new_match(layout, WallLayoutId::NONE);
        state.round = 2;
        let player = state.player_mut(slot).expect("the AI has a seat");
        player.packs = centres
            .iter()
            .zip(1u32..)
            .map(|(&centre, index)| placed(slot, kind, centre, 100 * index))
            .collect();
        state
    }

    /// A duel without walls in round 2 in which the AI placed packs of
    /// `kind` at `centres` in round 1.
    fn duel_with(kind: UnitKind, centres: &[Vec2]) -> MatchState {
        match_with(LayoutId::Duel, AI, kind, centres)
    }

    /// The Dragoon column of x 1,008.75 to 1,151.25, y 0 to 2,520: 84 packs
    /// (142.5 x 30) stacked at x 1,080, which every random try (x 1,030 to
    /// 1,130) overlaps.
    fn dragoon_column() -> MatchState {
        let centres: Vec<Vec2> = (0..84).map(|row| point(1_080, 15 + 30 * row)).collect();
        duel_with(UnitKind::Dragoon, &centres)
    }

    /// `sim`'s generator as R8.31 seeds the AI's for match 1, round 2 and
    /// `slot`, after `skipped` values.
    fn reference_of(slot: Slot, skipped: usize) -> Rng {
        let mut rng = Rng::from_seed(ai_seed(&MATCH, 2, slot.0));
        for _ in 0..skipped {
            rng.next_u64();
        }
        rng
    }

    /// The generator of the AI in slot 1 after `skipped` values.
    fn reference_after(skipped: usize) -> Rng {
        reference_of(AI, skipped)
    }

    /// Asserts that `draws`, those of the AI in `slot`, has drawn `count`
    /// values.
    fn assert_drawn_by(slot: Slot, draws: &mut Draws, count: usize) {
        let expected = reference_of(slot, count).next_u64() % u64::MAX;
        assert_eq!(draws.below(u64::MAX), Some(expected), "{count} draws");
    }

    /// Asserts that `draws`, those of the AI in slot 1, has drawn `count`
    /// values.
    fn assert_drawn(draws: &mut Draws, count: usize) {
        assert_drawn_by(AI, draws, count);
    }

    fn draws() -> Draws {
        Draws::for_round(&MATCH, 2, AI)
    }

    /// Q394: the two whole numbers of R8.34 are taken with `Fx`'s `floor`
    /// and `ceil` (R6.30) and are the numbers the arithmetic written out
    /// by hand gave: for every raw value around zero, below it too, and at
    /// both ends of the type.
    #[test]
    fn r8_34_the_whole_numbers_are_those_worked_out_by_hand() {
        let one = i64::from(Fx::ONE.raw());
        let near_zero = -5 * 65_536 - 3..=5 * 65_536 + 3;
        let ends = (i32::MIN..=i32::MIN + 3).chain(i32::MAX - 3..=i32::MAX);
        for raw in near_zero.chain(ends) {
            let value = Fx::from_raw(raw);
            let wide = i64::from(raw);
            assert_eq!(whole_part(value), wide.div_euclid(one), "{raw}");
            assert_eq!(
                half_rounded_up(value),
                wide.div_euclid(2 * one) + i64::from(wide.rem_euclid(2 * one) != 0),
                "{raw}"
            );
        }
    }

    #[test]
    fn r8_34_the_first_try_draws_x_then_y() {
        // The AI's zone runs from x 720 to 1,440 and from y 0 to 2,520
        // (section 12.5), so x = 1,080 + `next value % 101` - 50, and for a
        // Sniper (hh = 10) y = 10 + `next value % (2,520 - 20 + 1)`.
        // d0 % 101 = 62: x = 1,080 + 62 - 50 = 1,092.
        // d1 % 2,501 = 1,019: y = 10 + 1,019 = 1,029.
        let mut reference = reference_after(0);
        let (x_value, y_value) = (reference.next_u64(), reference.next_u64());
        assert_eq!((x_value % 101, y_value % 2_501), (62, 1_019));
        let state = duel_with(UnitKind::Sniper, &[]);
        let mut draws = draws();
        let found = find_position(&state, AI, &[], UnitKind::Sniper, &mut draws);
        assert_eq!(found, Some(point(1_092, 1_029)));
        assert_drawn(&mut draws, 2);
    }

    #[test]
    fn r8_34_a_try_that_overlaps_is_followed_by_the_next() {
        // An earlier pack of this plan on the first try's spot: the second
        // try, d2 % 101 = 6 and d3 % 2,501 = 1,256, gives x = 1,080 + 6 - 50
        // = 1,036, y = 10 + 1,256 = 1,266.
        let mut reference = reference_after(2);
        let (x_value, y_value) = (reference.next_u64(), reference.next_u64());
        assert_eq!((x_value % 101, y_value % 2_501), (6, 1_256));
        let state = duel_with(UnitKind::Sniper, &[]);
        let earlier = [PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: point(1_092, 1_029),
            rotated: false,
            first_unit_id: UnitId::from_parts(AI, 1),
        }];
        let mut draws = draws();
        let found = find_position(&state, AI, &earlier, UnitKind::Sniper, &mut draws);
        assert_eq!(found, Some(point(1_036, 1_266)));
        assert_drawn(&mut draws, 4);
    }

    #[test]
    fn r8_34_twenty_failed_tries_draw_40_values_before_the_scan() {
        let state = dragoon_column();
        let mut draws = draws();
        let found = find_position(&state, AI, &[], UnitKind::Sniper, &mut draws);
        // The scan's first position: (720 + 10, 0 + 10).
        assert_eq!(found, Some(point(730, 10)));
        assert_drawn(&mut draws, 40);
    }

    #[test]
    fn r8_34_half_boxes_are_rounded_up_to_whole_numbers() {
        // Chaff: 72.5 x 35, halves 36.25 and 17.5, rounded up to 37 and 18:
        // the scan starts at (720 + 37, 0 + 18).
        let state = dragoon_column();
        let found = find_position(&state, AI, &[], UnitKind::Chaff, &mut draws());
        assert_eq!(found, Some(point(757, 18)));
        // Dragoons: 142.5 x 30, halves 71.25 and 15: 72 and 15. The scan
        // starts at (720 + 72, 0 + 15), whose box (x 720.75 to 863.25) is
        // clear of the column.
        let found = find_position(&state, AI, &[], UnitKind::Dragoon, &mut draws());
        assert_eq!(found, Some(point(792, 15)));
    }

    #[test]
    fn r8_34_the_scan_goes_row_by_row_in_steps_of_10() {
        // Besides the column, Sentinels (90 x 40) at (765, 20) cover x 720
        // to 810, y 0 to 40: the zone is 288.75 wide before the column, so
        // the Sentinels fit there. A Sniper's scan starts on the row y = 10
        // and moves x by 10: x = 730 to 810 overlap the Sentinels (at 810 the
        // box starts at 800); x = 820 (box 810 to 830) touches them and is
        // clear of the column (from 1,008.75). Scanning x before y would
        // have given (730, 50) instead.
        let mut state = dragoon_column();
        let player = state.player_mut(AI).expect("the AI has a seat");
        player
            .packs
            .push(placed(AI, UnitKind::Sentinel, point(765, 20), 9_000));
        let found = find_position(&state, AI, &[], UnitKind::Sniper, &mut draws());
        assert_eq!(found, Some(point(820, 10)));
    }

    #[test]
    fn r8_34_no_valid_position_gives_none_after_the_20_tries() {
        // The whole zone covered: Sentinels (90 x 40) in 8 columns from
        // x 720 to 1,440 and 63 rows from y 0 to 2,520.
        let centres: Vec<Vec2> = (0..63)
            .flat_map(|row| (0..8).map(move |column| point(765 + 90 * column, 20 + 40 * row)))
            .collect();
        let state = duel_with(UnitKind::Sentinel, &centres);
        let mut draws = draws();
        assert_eq!(
            find_position(&state, AI, &[], UnitKind::Sniper, &mut draws),
            None
        );
        assert_drawn(&mut draws, 40);
    }

    /// A free-for-all without walls in round 2 in which the player in
    /// `slot` placed packs of `kind` at `centres` in round 1.
    fn ffa_4_with(slot: Slot, kind: UnitKind, centres: &[Vec2]) -> MatchState {
        match_with(LayoutId::Ffa4, slot, kind, centres)
    }

    /// Section 16.2: "R8.34 places a pack along the zone's longer side and
    /// near the middle of its shorter side: in it, read 'x' as the coordinate
    /// along the shorter side and 'y' as the one along the longer side."
    #[test]
    fn section_16_2_a_zone_longer_along_x_is_placed_along_x() {
        // Slots 0 and 2 of `ffa-4` (section 16.1): x 630 to 2,250, 1,620
        // long; y 2,250 to 2,880 or 0 to 630, 630 deep. A pack of Chaff is
        // 72.5 along the longer side and 35 along the shorter: 37 and 18.
        // The first value gives the place near the middle of the shorter
        // side, y = (y0 + y1) / 2 + `value % 101` - 50; the second the place
        // along the longer side, x = 630 + 37 + `value % (1,620 - 74 + 1)`.
        for (slot, middle_y) in [(Slot(0), 2_565), (Slot(2), 315)] {
            let mut reference = reference_of(slot, 0);
            let short_value = i32::try_from(reference.next_u64() % 101).unwrap();
            let long_value = i32::try_from(reference.next_u64() % 1_547).unwrap();
            let mut draws = Draws::for_round(&MATCH, 2, slot);
            let state = ffa_4_with(slot, UnitKind::Chaff, &[]);
            let found = find_position(&state, slot, &[], UnitKind::Chaff, &mut draws);
            let expected = point(630 + 37 + long_value, middle_y + short_value - 50);
            assert_eq!(found, Some(expected), "{slot:?}");
        }
    }

    /// Section 16.2: a zone that is longer along y keeps R8.34 as written,
    /// here slots 1 and 3 of `ffa-4`: x 0 to 630 or 2,250 to 2,880, y 630 to
    /// 2,250.
    #[test]
    fn section_16_2_a_zone_longer_along_y_keeps_r8_34_as_written() {
        // Chaff: hh = 18, so y = 630 + 18 + `value % (1,620 - 36 + 1)`.
        for (slot, middle_x) in [(Slot(1), 315), (Slot(3), 2_565)] {
            let mut reference = reference_of(slot, 0);
            let x_value = i32::try_from(reference.next_u64() % 101).unwrap();
            let y_value = i32::try_from(reference.next_u64() % 1_585).unwrap();
            let state = ffa_4_with(slot, UnitKind::Chaff, &[]);
            let mut draws = Draws::for_round(&MATCH, 2, slot);
            let found = find_position(&state, slot, &[], UnitKind::Chaff, &mut draws);
            let expected = point(middle_x + x_value - 50, 630 + 18 + y_value);
            assert_eq!(found, Some(expected), "{slot:?}");
        }
    }

    /// Section 16.2 with R8.34's scan: "scan y ... and for each y scan x",
    /// y being the coordinate along the longer side.
    #[test]
    fn section_16_2_the_scan_of_a_zone_longer_along_x_goes_along_its_shorter_side_first() {
        // Slot 0 of `ffa-4`. Sentinels (90 x 40) in 18 columns from x 630 to
        // 2,250 and 4 rows from y 2,490 to 2,650 cover every random try of a
        // Sniper (20 x 20: its box reaches y 2,505 to 2,625 at most). One
        // more at (675, 2,270) covers x 630 to 720, y 2,250 to 2,290.
        let mut centres: Vec<Vec2> = (0..4)
            .flat_map(|row| (0..18).map(move |column| point(675 + 90 * column, 2_510 + 40 * row)))
            .collect();
        centres.push(point(675, 2_270));
        let state = ffa_4_with(Slot(0), UnitKind::Sentinel, &centres);
        let mut draws = Draws::for_round(&MATCH, 2, Slot(0));
        let found = find_position(&state, Slot(0), &[], UnitKind::Sniper, &mut draws);
        // The scan starts at x = 630 + 10 and, for that x, moves y from
        // 2,250 + 10 by 10: y = 2,260 to 2,290 overlap the Sentinels (at
        // 2,290 the box starts at 2,280); y = 2,300 touches them and is
        // free. Scanning x for each y would have given (730, 2,260).
        assert_eq!(found, Some(point(640, 2_300)));
        // Twenty failed tries drew 40 values first.
        assert_drawn_by(Slot(0), &mut draws, 40);
    }

    /// Section 16.2: "For the duel, whose zones are longer along y, this is
    /// R8.34 unchanged"; so it is for `test-8` (420 x 480) and `rr-8`.
    #[test]
    fn section_16_2_the_zones_of_the_duel_test_8_and_rr_8_are_longer_along_y() {
        for id in [LayoutId::Duel, LayoutId::Test8, LayoutId::Rr8] {
            for seat in sim::data::layout(id).seats {
                let zone = seat.deploy_zone;
                assert!(
                    zone.max.y - zone.min.y > zone.max.x - zone.min.x,
                    "{id:?}, {:?}",
                    seat.slot
                );
            }
        }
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
