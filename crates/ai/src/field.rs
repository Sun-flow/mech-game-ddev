//! The field as the AI measures it (SPECS.md rules R19.7, R19.9 and R19.11)
//! and where Medium and Hard place a pack (R19.13 to R19.15).

use sim::data::{Tech, pack, row_depth};
use sim::rules::{OwnedTech, PlannedPack, pack_box, rects_overlap, tech_applies_for};
use sim::state::player_stats;
use sim::{Fx, PlayerState, Rect, UnitKind, Vec2};

use crate::placement::{half_rounded_up, whole_part, whole_point};
use crate::seat::SeatView;

/// R19.11: a clear position keeps the pack's box 10 from the AI's other
/// packs.
const CLEAR_GAP: i32 = 10;

/// R19.13: the target is kept this far inside the ends of the zone.
const TARGET_MARGIN: i64 = 300;

/// R19.13: the anchor moves towards the target by at most this much.
const ANCHOR_STEP: i64 = 150;

/// R19.14: the step between two places tried in a row.
const ROW_STEP: i64 = 20;

/// R19.14: how much deeper the next row tried is.
const ROW_DEEPER: i64 = 70;

/// R19.15: a flanking pack's box starts this far from the front edge.
const FLANK_DEPTH_GAP: i64 = 20;

/// R19.15: a flanking pack's first place is this far, and half its box,
/// inside the end of the zone.
const FLANK_INSET: i64 = 60;

/// R19.15: the step between two flank places, and how many are tried.
const FLANK_STEP: i64 = 20;
const FLANK_TRIES: i64 = 11;

/// R19.7: the AI's deploy zone by across and depth, in whole numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Field {
    /// The ends of the zone along its longer side: a0 and a1.
    pub(crate) a0: i64,
    pub(crate) a1: i64,
    /// The front edge: the end of the zone's shorter side that is nearer
    /// the arena's centre, as a coordinate along that side.
    front: i64,
    /// The other end of the shorter side.
    back: i64,
    /// Whether the longer side lies along the world's x.
    long_is_x: bool,
}

/// How a pack lies in the AI's zone (R19.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lie {
    /// The longer side of its box lies across.
    Wide,
    /// The longer side of its box lies along the depth.
    Deep,
}

/// A pack as it is turned in a field: its `rotated` and R19.7's ha and hd.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Turned {
    pub(crate) rotated: bool,
    /// Half of the box across, rounded up to a whole number.
    pub(crate) ha: i64,
    /// Half of the box along the depth, rounded up to a whole number.
    pub(crate) hd: i64,
}

impl Field {
    /// The field of the seat of `slot`; `None` for a slot without a seat.
    /// A zone as long one way as the other counts as longer along y.
    pub(crate) fn of(seat: SeatView<'_>) -> Option<Field> {
        let (arena_width, arena_height) = seat.arena();
        let Rect { min, max } = seat.seat_row()?.deploy_zone;
        let xs = (whole_part(min.x), whole_part(max.x));
        let ys = (whole_part(min.y), whole_part(max.y));
        let long_is_x = xs.1 - xs.0 > ys.1 - ys.0;
        let (across, short, arena_short) = if long_is_x {
            (xs, ys, whole_part(arena_height))
        } else {
            (ys, xs, whole_part(arena_width))
        };
        // Twice the distance of each end from the arena's centre.
        let from_centre = |end: i64| (2 * end - arena_short).abs();
        let (front, back) = if from_centre(short.0) < from_centre(short.1) {
            (short.0, short.1)
        } else {
            (short.1, short.0)
        };
        Some(Field {
            a0: across.0,
            a1: across.1,
            front,
            back,
            long_is_x,
        })
    }

    /// The middle of the zone across: (a0 + a1) / 2.
    pub(crate) fn middle(&self) -> i64 {
        (self.a0 + self.a1).div_euclid(2)
    }

    /// The zone's depth: from its front edge to its back edge.
    pub(crate) fn depth(&self) -> i64 {
        (self.back - self.front).abs()
    }

    /// R19.8: the coordinate of `centre` along the zone's longer side,
    /// rounded down to a whole number.
    pub(crate) fn across_of(&self, centre: Vec2) -> i64 {
        whole_part(if self.long_is_x { centre.x } else { centre.y })
    }

    /// The world point at `across` and `depth`, when it fits an `Fx`.
    pub(crate) fn point(&self, across: i64, depth: i64) -> Option<Vec2> {
        let short = if self.back >= self.front {
            self.front + depth
        } else {
            self.front - depth
        };
        if self.long_is_x {
            whole_point(across, short)
        } else {
            whole_point(short, across)
        }
    }

    /// R19.7: how a pack of `kind` is turned to lie `lie` in this zone. A
    /// pack whose box is square is not rotated.
    pub(crate) fn turned(&self, kind: UnitKind, lie: Lie) -> Turned {
        let row = pack(kind);
        let (width, height) = row.extent(false);
        // Not rotated, the box is `width` along x: across when the longer
        // side of the zone lies along x.
        let lies_wide = (width > height) == self.long_is_x;
        let rotated = width != height && (lies_wide != (lie == Lie::Wide));
        let (along_x, along_y) = row.extent(rotated);
        let (across, depth) = if self.long_is_x {
            (along_x, along_y)
        } else {
            (along_y, along_x)
        };
        Turned {
            rotated,
            ha: half_rounded_up(across),
            hd: half_rounded_up(depth),
        }
    }
}

/// R19.9: the mass of packs given as (across, cost): the sum of across x
/// cost divided by the sum of the costs, in whole-number division; `None`
/// for no packs.
pub(crate) fn mass(packs: impl Iterator<Item = (i64, u32)>) -> Option<i64> {
    let (weighted, costs) = packs.fold((0i64, 0i64), |(weighted, costs), (across, cost)| {
        let cost = i64::from(cost);
        (weighted + across * cost, costs + cost)
    });
    (costs > 0).then(|| weighted.div_euclid(costs))
}

/// R19.13: the anchor of the round, from the mass of the opponent's packs
/// whose positions are read (`None` when there are none) and the AI's packs
/// from earlier rounds.
pub(crate) fn anchor(field: &Field, seat: SeatView<'_>, opposite: Option<i64>) -> i64 {
    let (low, high) = (field.a0 + TARGET_MARGIN, field.a1 - TARGET_MARGIN);
    let target = if low > high {
        // A zone shorter than 600 across: the middle of the zone.
        field.middle()
    } else {
        opposite.unwrap_or(field.middle()).clamp(low, high)
    };
    let own = seat.player().into_iter().flat_map(|player| &player.packs);
    match mass(own.map(|placed| (field.across_of(placed.centre), pack(placed.kind).cost))) {
        Some(own_mass) => own_mass + (target - own_mass).clamp(-ANCHOR_STEP, ANCHOR_STEP),
        None => target,
    }
}

/// What a placement is checked against: the match as the AI's seat knows it
/// and the packs it bought or was dropped earlier this round.
#[derive(Clone, Copy)]
pub(crate) struct Board<'a> {
    pub(crate) seat: SeatView<'a>,
    pub(crate) earlier: &'a [PlannedPack],
}

impl Board<'_> {
    /// R19.11: whether `centre` is clear for a pack of `kind`: it is valid
    /// (R8.24) and the pack's box, grown by 10 on every side, overlaps no
    /// box of the AI's other packs, placed or bought earlier this round.
    pub(crate) fn is_clear(&self, kind: UnitKind, centre: Vec2, rotated: bool) -> bool {
        if self
            .seat
            .check_placement(self.earlier, kind, centre, rotated)
            .is_err()
        {
            return false;
        }
        let gap = Vec2 {
            x: Fx::from_int(CLEAR_GAP),
            y: Fx::from_int(CLEAR_GAP),
        };
        let own = pack_box(kind, centre, rotated);
        let grown = Rect {
            min: own.min - gap,
            max: own.max + gap,
        };
        !self
            .seat
            .own_pack_boxes(self.earlier)
            .any(|other| rects_overlap(&grown, &other))
    }
}

/// R19.14: the places across tried in a row, in order: anchor, anchor + 20,
/// anchor - 20, anchor + 40, anchor - 40 and so on, leaving out those where
/// a box of half width `ha` would leave the zone, until both sides are used
/// up.
pub(crate) fn row_places(field: &Field, anchor: i64, ha: i64) -> Vec<i64> {
    let fits = |across: i64| across - ha >= field.a0 && across + ha <= field.a1;
    let mut places = Vec::new();
    let mut step = 0;
    loop {
        let (above, below) = (anchor + step, anchor - step);
        let above_used_up = above + ha > field.a1;
        let below_used_up = below - ha < field.a0;
        if above_used_up && below_used_up {
            return places;
        }
        if fits(above) {
            places.push(above);
        }
        if step > 0 && fits(below) {
            places.push(below);
        }
        step += ROW_STEP;
    }
}

/// A pack's place: its centre and whether it is rotated.
pub(crate) type Place = (Vec2, bool);

/// R19.10 (A226): the range the AI `player` reads for `kind`: the range the
/// kind has for it with the levels of Range it owns (R8.1) and the cards it
/// holds (R20.34), the first level counted as if owned where the kind can
/// buy Range and the player owns none.
pub(crate) fn range_read(player: &PlayerState, kind: UnitKind) -> Fx {
    let tech = Tech::RangeBoost;
    // No level changes a range (R17.7).
    if player.tech_level_of(kind, tech) > 0 || !tech_applies_for(player, kind, tech) {
        return player_stats(player, kind, 1).range;
    }
    let mut with_the_first = player.clone();
    with_the_first.techs.push(OwnedTech { kind, tech });
    player_stats(&with_the_first, kind, 1).range
}

/// R19.14 (A226): how many whole depths a pack's depth is drawn from: its
/// kind's row depth and the 30 after it.
pub(crate) const ROW_WINDOW: u64 = 31;

/// R19.14 (A226): the depth a pack of `kind` is first tried at: `drawn`
/// deeper than its kind's row depth (R19.10), `drawn` being one of the 31
/// values from 0 to 30. A depth at which the box would leave the zone is
/// replaced by the deepest at which it stays inside, when the box stays
/// inside at the row depth itself.
pub(crate) fn row_start(field: &Field, player: &PlayerState, kind: UnitKind, drawn: u64) -> i64 {
    let row = i64::from(row_depth(kind, range_read(player, kind)));
    let deepest = field.depth() - field.turned(kind, Lie::Wide).hd;
    let start = row + i64::try_from(drawn).unwrap_or(0);
    if row <= deepest {
        start.min(deepest)
    } else {
        start
    }
}

/// R19.14: the place of a pack of `kind` in its row: wide, at the depth
/// `start` ([`row_start`]), at the first clear place of [`row_places`]; if
/// the row has none, 70 deeper, and again, while the box stays inside the
/// zone. `None` when no row has a clear place.
pub(crate) fn row_place(
    field: &Field,
    board: Board<'_>,
    kind: UnitKind,
    anchor: i64,
    start: i64,
) -> Option<Place> {
    let turned = field.turned(kind, Lie::Wide);
    let places = row_places(field, anchor, turned.ha);
    let mut depth = start;
    while depth + turned.hd <= field.depth() {
        let found = places
            .iter()
            .filter_map(|&across| field.point(across, depth))
            .find(|&centre| board.is_clear(kind, centre, turned.rotated));
        if let Some(centre) = found {
            return Some((centre, turned.rotated));
        }
        depth += ROW_DEEPER;
    }
    None
}

/// The half of the zone a flanking pack is sent to (R19.15).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FlankSide {
    /// The half from a0 to the middle.
    Lower,
    /// The half from the middle to a1.
    Upper,
}

/// R19.15: the place of a pack of `kind` on the flank `side`: deep, at depth
/// hd + 20, at the first clear of eleven places from 60 + ha inside that
/// end of the zone, each 20 nearer the middle. `None` when none is clear.
pub(crate) fn flank_place(
    field: &Field,
    board: Board<'_>,
    kind: UnitKind,
    side: FlankSide,
) -> Option<Place> {
    let turned = field.turned(kind, Lie::Deep);
    let depth = turned.hd + FLANK_DEPTH_GAP;
    (0..FLANK_TRIES)
        .map(|index| {
            let inset = FLANK_INSET + turned.ha + FLANK_STEP * index;
            match side {
                FlankSide::Lower => field.a0 + inset,
                FlankSide::Upper => field.a1 - inset,
            }
        })
        .filter_map(|across| field.point(across, depth))
        .find(|&centre| board.is_clear(kind, centre, turned.rotated))
        .map(|centre| (centre, turned.rotated))
}

#[cfg(test)]
mod tests {
    use super::{
        Board, Field, FlankSide, Lie, anchor, flank_place, mass, range_read, row_place, row_places,
        row_start,
    };
    use crate::seat::SeatView;
    use crate::testing::{give, match_on, pack_at, point};
    use sim::rules::PlannedPack;
    use sim::{LayoutId, Slot, UnitId, UnitKind};

    fn field(layout: LayoutId, slot: u8) -> Field {
        Field::of(SeatView::of(&match_on(layout), Slot(slot))).expect("the seat has a zone")
    }

    /// R19.7: "across is the coordinate along the zone's longer side, from
    /// a0 to a1, and depth is the distance from the zone's front edge, the
    /// end of its shorter side that is nearer the arena's centre."
    #[test]
    fn r19_7_across_and_depth_in_the_duel() {
        // Slot 1: x 1,000 to 2,000, y 0 to 3,500; the arena's centre is at x
        // 1,000, so the front edge is x = 1,000 and depth grows with x.
        let ai = field(LayoutId::Duel, 1);
        assert_eq!(
            (ai.a0, ai.a1, ai.depth(), ai.middle()),
            (0, 3_500, 1_000, 1_750)
        );
        assert_eq!(ai.point(1_000, 40), Some(point(1_040, 1_000)));
        // Slot 0: x 0 to 1,000; the front edge is x = 1,000 and depth grows
        // as x falls.
        let other = field(LayoutId::Duel, 0);
        assert_eq!((other.a0, other.a1, other.depth()), (0, 3_500, 1_000));
        assert_eq!(other.point(1_000, 40), Some(point(960, 1_000)));
    }

    #[test]
    fn r19_7_across_and_depth_in_the_free_for_all() {
        // Slot 0: x 875 to 3,125, y 3,125 to 4,000: across is x; the centre
        // is at y 2,000, so the front edge is y = 3,125.
        let south = field(LayoutId::Ffa4, 0);
        assert_eq!((south.a0, south.a1, south.depth()), (875, 3_125, 875));
        assert_eq!(south.middle(), 2_000);
        assert_eq!(south.point(1_000, 40), Some(point(1_000, 3_165)));
        // Slot 2: y 0 to 875: the front edge is y = 875.
        assert_eq!(
            field(LayoutId::Ffa4, 2).point(1_000, 40),
            Some(point(1_000, 835))
        );
        // Slot 1: x 0 to 875, y 875 to 3,125: across is y, the front edge
        // x = 875. Slot 3: x 3,125 to 4,000: the front edge x = 3,125.
        let west = field(LayoutId::Ffa4, 1);
        assert_eq!((west.a0, west.a1), (875, 3_125));
        assert_eq!(west.point(1_000, 40), Some(point(835, 1_000)));
        assert_eq!(
            field(LayoutId::Ffa4, 3).point(1_000, 40),
            Some(point(3_165, 1_000))
        );
    }

    #[test]
    fn r19_7_across_and_depth_in_the_round_robin_and_test_8() {
        // Every seat of `rr-8` plans on x 0 to 1,000, y 0 to 3,500 of a
        // board 2,000 wide: the front edge is x = 1,000.
        for slot in 0..8 {
            let seat = field(LayoutId::Rr8, slot);
            assert_eq!((seat.a0, seat.a1, seat.depth()), (0, 3_500, 1_000));
            assert_eq!(seat.point(1_000, 40), Some(point(960, 1_000)));
        }
        // `test-8`, 1,680 wide: slot 0 has x 0 to 420, y 0 to 480, the
        // front edge x = 420; slot 5 has x 420 to 840, y 480 to 960, the
        // front edge x = 840, on the centre.
        let first = field(LayoutId::Test8, 0);
        assert_eq!((first.a0, first.a1, first.depth()), (0, 480, 420));
        assert_eq!(first.point(100, 40), Some(point(380, 100)));
        let sixth = field(LayoutId::Test8, 5);
        assert_eq!((sixth.a0, sixth.a1), (480, 960));
        assert_eq!(sixth.point(600, 40), Some(point(800, 600)));
    }

    #[test]
    fn a_slot_without_a_seat_has_no_field() {
        assert_eq!(
            Field::of(SeatView::of(&match_on(LayoutId::Duel), Slot(4))),
            None
        );
    }

    /// R19.7: "A pack is wide when the longer side of its box lies across,
    /// and deep when it lies along the depth; `rotated` is set to whichever
    /// gives that in the seat's zone, and a pack whose box is square is not
    /// rotated. ha and hd are half of the pack's box across and along the
    /// depth, as it is turned, each rounded up to a whole number."
    #[test]
    fn r19_7_wide_and_deep_set_rotated_by_the_zone() {
        // Chaff: 72.5 x 35, halves 36.25 and 17.5: 37 and 18. Not rotated,
        // the 72.5 lies along x: in the duel, whose zone is longer along y,
        // that is along the depth.
        let duel = field(LayoutId::Duel, 1);
        let wide = duel.turned(UnitKind::Chaff, Lie::Wide);
        assert_eq!((wide.rotated, wide.ha, wide.hd), (true, 37, 18));
        let deep = duel.turned(UnitKind::Chaff, Lie::Deep);
        assert_eq!((deep.rotated, deep.ha, deep.hd), (false, 18, 37));
        // In the zone of slot 0 of the free-for-all, longer along x, it is
        // the other way round.
        let south = field(LayoutId::Ffa4, 0);
        let wide = south.turned(UnitKind::Chaff, Lie::Wide);
        assert_eq!((wide.rotated, wide.ha, wide.hd), (false, 37, 18));
        let deep = south.turned(UnitKind::Chaff, Lie::Deep);
        assert_eq!((deep.rotated, deep.ha, deep.hd), (true, 18, 37));
        // A Sniper's box is square, 20 x 20: never rotated.
        for seat in [duel, south] {
            for lie in [Lie::Wide, Lie::Deep] {
                let sniper = seat.turned(UnitKind::Sniper, lie);
                assert_eq!((sniper.rotated, sniper.ha, sniper.hd), (false, 10, 10));
            }
        }
        // Berserkers 105 x 30: 53 and 15. Scouts 56 x 36: 28 and 18.
        // Skirmishers 47.5 x 35: 24 and 18.
        let berserkers = duel.turned(UnitKind::Berserker, Lie::Deep);
        assert_eq!((berserkers.ha, berserkers.hd), (15, 53));
        let scouts = duel.turned(UnitKind::Scout, Lie::Wide);
        assert_eq!((scouts.ha, scouts.hd), (28, 18));
        let skirmishers = duel.turned(UnitKind::Skirmisher, Lie::Wide);
        assert_eq!((skirmishers.ha, skirmishers.hd), (24, 18));
    }

    /// R19.9: "the sum of (across x cost) over the packs divided by the sum
    /// of their costs, in whole-number division."
    #[test]
    fn r19_9_mass_is_the_cost_weighted_mean_in_whole_numbers() {
        // (100 x 100 + 400 x 200) / 300 = 90,000 / 300 = 300.
        assert_eq!(mass([(100, 100), (400, 200)].into_iter()), Some(300));
        // (0 + 1 x 200) / 300 = 0, rounded down.
        assert_eq!(mass([(0, 100), (1, 200)].into_iter()), Some(0));
        // (1,000 x 200 + 1,600 x 100) / 300 = 1,200.
        assert_eq!(mass([(1_000, 200), (1_600, 100)].into_iter()), Some(1_200));
        assert_eq!(mass(std::iter::empty()), None);
    }

    /// R19.13: "Let the target be the mass of the opponent's packs whose
    /// positions are read, or the middle of the zone when there are none;
    /// it is kept between a0 + 300 and a1 - 300."
    #[test]
    fn r19_13_without_own_packs_the_anchor_is_the_target() {
        let state = match_on(LayoutId::Duel);
        let ai = field(LayoutId::Duel, 1);
        assert_eq!(anchor(&ai, SeatView::of(&state, Slot(1)), None), 1_750);
        assert_eq!(
            anchor(&ai, SeatView::of(&state, Slot(1)), Some(1_700)),
            1_700
        );
        assert_eq!(anchor(&ai, SeatView::of(&state, Slot(1)), Some(100)), 300);
        assert_eq!(anchor(&ai, SeatView::of(&state, Slot(1)), Some(300)), 300);
        assert_eq!(
            anchor(&ai, SeatView::of(&state, Slot(1)), Some(3_400)),
            3_200
        );
        // The free-for-all's zone runs from 875 to 3,125: 1,175 to 2,825.
        let south = field(LayoutId::Ffa4, 0);
        let ffa = match_on(LayoutId::Ffa4);
        assert_eq!(anchor(&south, SeatView::of(&ffa, Slot(0)), None), 2_000);
        assert_eq!(
            anchor(&south, SeatView::of(&ffa, Slot(0)), Some(950)),
            1_175
        );
        assert_eq!(
            anchor(&south, SeatView::of(&ffa, Slot(0)), Some(3_050)),
            2_825
        );
    }

    /// R19.13: "If the AI has packs from earlier rounds, the anchor is
    /// their mass moved towards the target by at most 150."
    #[test]
    fn r19_13_with_own_packs_the_anchor_is_their_mass_moved_by_at_most_150() {
        let ai = field(LayoutId::Duel, 1);
        let mut state = match_on(LayoutId::Duel);
        // Strikers (200) at y 900 and Chaff (100) at y 1,200: mass
        // (900 x 200 + 1,200 x 100) / 300 = 1,000.
        give(
            &mut state,
            Slot(1),
            &[
                pack_at(UnitKind::Striker, point(1_180, 900), true),
                pack_at(UnitKind::Chaff, point(1_080, 1_200), true),
            ],
        );
        // The middle, 1,750, is 750 away: 1,000 + 150.
        assert_eq!(anchor(&ai, SeatView::of(&state, Slot(1)), None), 1_150);
        // A target 100 above is reached; one below pulls the other way.
        assert_eq!(
            anchor(&ai, SeatView::of(&state, Slot(1)), Some(1_100)),
            1_100
        );
        assert_eq!(
            anchor(&ai, SeatView::of(&state, Slot(1)), Some(1_000)),
            1_000
        );
        assert_eq!(anchor(&ai, SeatView::of(&state, Slot(1)), Some(400)), 850);
        // The target is kept inside the zone first: 100 becomes 300, which
        // is 700 below the mass.
        assert_eq!(anchor(&ai, SeatView::of(&state, Slot(1)), Some(100)), 850);
    }

    /// P62.3: in a zone shorter than 600 across, `test-8`'s 480, the
    /// target is the middle of the zone.
    #[test]
    fn r19_13_in_a_zone_shorter_than_600_the_target_is_the_middle() {
        let state = match_on(LayoutId::Test8);
        let first = field(LayoutId::Test8, 0);
        for opposite in [None, Some(0), Some(100), Some(470)] {
            assert_eq!(anchor(&first, SeatView::of(&state, Slot(0)), opposite), 240);
        }
    }

    /// R19.14: "its across positions are tried in the order anchor, anchor
    /// plus 20, anchor less 20, anchor plus 40, anchor less 40 and so on,
    /// leaving out those where the box would leave the zone, until both
    /// sides are used up."
    #[test]
    fn r19_14_the_places_of_a_row_alternate_outwards_from_the_anchor() {
        // `test-8`, slot 0: a0 = 0, a1 = 480. With ha = 37 a centre fits
        // from 37 to 443.
        let first = field(LayoutId::Test8, 0);
        let places = row_places(&first, 240, 37);
        assert_eq!(&places[..7], &[240, 260, 220, 280, 200, 300, 180]);
        // Above up to 440 and below down to 40: 1 + 2 x 10 places.
        assert_eq!(places.len(), 21);
        assert_eq!(&places[19..], &[440, 40]);
    }

    #[test]
    fn r19_14_places_where_the_box_would_leave_the_zone_are_left_out() {
        let first = field(LayoutId::Test8, 0);
        // Anchor 10: 10 and 30 would leave the zone below; every place
        // under the anchor too. 50 to 430 are left.
        let low: Vec<i64> = (0..20).map(|index| 50 + 20 * index).collect();
        assert_eq!(row_places(&first, 10, 37), low);
        // Anchor 470: 470 and 450 would leave it above. 430 down to 50.
        let high: Vec<i64> = (0..20).map(|index| 430 - 20 * index).collect();
        assert_eq!(row_places(&first, 470, 37), high);
        // One side is used up before the other: anchor 400 has 420 and 440
        // above, then only places below.
        let places = row_places(&first, 400, 37);
        assert_eq!(&places[..7], &[400, 420, 380, 440, 360, 340, 320]);
        // A box wider than the zone has no place.
        assert_eq!(row_places(&first, 240, 241), Vec::<i64>::new());
    }

    fn board<'a>(state: &'a sim::MatchState, earlier: &'a [PlannedPack]) -> Board<'a> {
        Board {
            seat: SeatView::of(state, Slot(1)),
            earlier,
        }
    }

    /// R19.11: "A position is clear when it is valid (R8.24) and the pack's
    /// box, grown by 10 on every side, overlaps no box of the AI's other
    /// packs, placed or bought earlier this round."
    #[test]
    fn r19_11_a_clear_position_keeps_10_from_the_ais_other_packs() {
        let mut state = match_on(LayoutId::Duel);
        // Chaff, rotated, at (1,040, 1,000): its box runs from y 963.75 to
        // 1,036.25 and from x 1,022.5 to 1,057.5.
        give(
            &mut state,
            Slot(1),
            &[pack_at(UnitKind::Chaff, point(1_040, 1_000), true)],
        );
        let board = board(&state, &[]);
        let sniper_at = |x, y| board.is_clear(UnitKind::Sniper, point(x, y), false);
        // A Sniper (20 x 20) at y 1,047 touches nothing (its box starts at
        // 1,037) and is valid, but its box grown by 10 starts at 1,027.
        assert!(
            sim::rules::check_placement(
                &state,
                Slot(1),
                &[],
                UnitKind::Sniper,
                point(1_040, 1_047),
                false
            )
            .is_ok()
        );
        assert!(!sniper_at(1_040, 1_047));
        // Grown, the box at y 1,056 starts at 1,036, inside by a quarter;
        // at 1,057 it starts at 1,037.
        assert!(!sniper_at(1_040, 1_056));
        assert!(sniper_at(1_040, 1_057));
        // Across the depth: the Chaff ends at x 1,057.5; a Sniper at x
        // 1,077 grows to 1,057, at x 1,078 to 1,058.
        assert!(!sniper_at(1_077, 1_000));
        assert!(sniper_at(1_078, 1_000));
        // A position that is not valid is not clear: outside the zone.
        assert!(!sniper_at(1_005, 2_000));
        assert!(sniper_at(1_010, 2_000));
    }

    #[test]
    fn r19_11_packs_bought_earlier_this_round_count() {
        let state = match_on(LayoutId::Duel);
        let earlier = [PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: point(1_180, 500),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(1), 1),
        }];
        // The earlier Sniper ends at y 510: the next needs its grown box to
        // start there, at y 530.
        let board = board(&state, &earlier);
        assert!(!board.is_clear(UnitKind::Sniper, point(1_180, 529), false));
        assert!(board.is_clear(UnitKind::Sniper, point(1_180, 530), false));
    }

    /// R19.14: "The pack is wide. ... the first clear position is used.", at
    /// the least depth of each kind's window, its row depth (R19.10).
    #[test]
    fn r19_14_a_pack_stands_wide_at_its_kinds_row_depth_at_the_anchor() {
        let state = match_on(LayoutId::Duel);
        let ai = field(LayoutId::Duel, 1);
        let player = state.player(Slot(1)).expect("the AI's seat");
        let place = |kind| {
            let start = row_start(&ai, player, kind, 0);
            row_place(&ai, board(&state, &[]), kind, 1_750, start)
        };
        // Melee kinds by their role, Screen 40, Front 110, Support 180,
        // from the front edge x = 1,000.
        assert_eq!(place(UnitKind::Chaff), Some((point(1_040, 1_750), true)));
        assert_eq!(place(UnitKind::Sentinel), Some((point(1_110, 1_750), true)));
        assert_eq!(place(UnitKind::Shield), Some((point(1_180, 1_750), true)));
        // A kind that is not melee at 110 + (r - 100) x 5/4 (R19.10, A226),
        // r counting the first level of Range where the kind can buy it:
        // the Dragoon 160 gives 185, the Striker 200 gives 235, the Seeder
        // 260 gives 310, the Artillery, which cannot, 400 gives 485.
        assert_eq!(place(UnitKind::Dragoon), Some((point(1_185, 1_750), true)));
        assert_eq!(place(UnitKind::Striker), Some((point(1_235, 1_750), true)));
        assert_eq!(place(UnitKind::Seeder), Some((point(1_310, 1_750), true)));
        assert_eq!(
            place(UnitKind::Artillery),
            Some((point(1_485, 1_750), true))
        );
        // A square box is not rotated: the Echo, 240, at 285; the Sniper,
        // 500, at 610.
        assert_eq!(place(UnitKind::Echo), Some((point(1_285, 1_750), false)));
        assert_eq!(place(UnitKind::Sniper), Some((point(1_610, 1_750), false)));
    }

    /// R19.10 (A226): "the range the kind has for the AI with the levels of
    /// Range it owns; where the kind can buy Range and the AI owns no level
    /// of it, the first level is counted as if owned".
    #[test]
    fn r19_10_the_range_read_counts_range_owned_and_its_first_level_before() {
        use sim::Fx;
        use sim::data::Tech;
        use sim::rules::OwnedTech;

        let mut state = match_on(LayoutId::Duel);
        let read = |state: &sim::MatchState, kind| {
            range_read(state.player(Slot(1)).expect("the AI's seat"), kind)
        };
        // None owned: 40 more for a kind that can buy Range, the range of
        // section 12.1 for one that cannot.
        assert_eq!(read(&state, UnitKind::Striker), Fx::from_int(200));
        assert_eq!(read(&state, UnitKind::Echo), Fx::from_int(240));
        assert_eq!(read(&state, UnitKind::Scout), Fx::from_int(140));
        assert_eq!(read(&state, UnitKind::Artillery), Fx::from_int(400));
        assert_eq!(read(&state, UnitKind::Sniper), Fx::from_int(500));
        assert_eq!(read(&state, UnitKind::Sentinel), Fx::from_int(80));
        // One level owned is the same range; another tech changes nothing.
        let own = |state: &mut sim::MatchState, kind, tech| {
            state
                .player_mut(Slot(1))
                .expect("the AI's seat")
                .techs
                .push(OwnedTech { kind, tech });
        };
        own(&mut state, UnitKind::Striker, Tech::ArmourBoost);
        assert_eq!(read(&state, UnitKind::Striker), Fx::from_int(200));
        own(&mut state, UnitKind::Striker, Tech::RangeBoost);
        assert_eq!(read(&state, UnitKind::Striker), Fx::from_int(200));
        // A second level is counted as owned: what R8.1 gives.
        own(&mut state, UnitKind::Striker, Tech::RangeBoost);
        let two =
            sim::state::stats_with_techs(UnitKind::Striker, &[Tech::RangeBoost, Tech::RangeBoost])
                .range;
        assert!(two > Fx::from_int(200));
        assert_eq!(read(&state, UnitKind::Striker), two);
        // Only that kind's techs count.
        assert_eq!(read(&state, UnitKind::Ranger), Fx::from_int(340));
    }

    /// R19.14 (A226): "it picks one of the 31 whole depths from its kind's
    /// row depth to 30 more"; "A drawn depth at which the box would leave
    /// the zone is replaced by the deepest at which it stays inside, when
    /// the box stays inside at the row depth itself."
    #[test]
    fn r19_14_the_depth_is_the_row_depth_and_what_was_drawn() {
        let state = match_on(LayoutId::Duel);
        let ai = field(LayoutId::Duel, 1);
        let player = state.player(Slot(1)).expect("the AI's seat");
        for drawn in [0, 1, 17, 30] {
            let more = i64::try_from(drawn).unwrap();
            assert_eq!(row_start(&ai, player, UnitKind::Chaff, drawn), 40 + more);
            assert_eq!(row_start(&ai, player, UnitKind::Shield, drawn), 180 + more);
            assert_eq!(row_start(&ai, player, UnitKind::Striker, drawn), 235 + more);
            // The duel's zone is 1,000 deep: a Sniper (half 10) fits to 990.
            assert_eq!(row_start(&ai, player, UnitKind::Sniper, drawn), 610 + more);
        }
        // `test-8`'s zone is 420 deep: Interceptors (half 10) fit to 410.
        // With three levels of Range their range is 330 and their row
        // depth 110 + 230 x 5/4 = 397, rounded down, so a depth drawn past
        // 410 is 410.
        let mut state = match_on(LayoutId::Test8);
        let ai = field(LayoutId::Test8, 0);
        let ranged = sim::rules::OwnedTech {
            kind: UnitKind::Interceptor,
            tech: sim::data::Tech::RangeBoost,
        };
        let owner = state.player_mut(Slot(0)).expect("the AI's seat");
        owner.techs.extend([ranged; 3]);
        let player = state.player(Slot(0)).expect("the AI's seat");
        assert_eq!(ai.depth(), 420);
        assert_eq!(row_start(&ai, player, UnitKind::Interceptor, 0), 397);
        assert_eq!(row_start(&ai, player, UnitKind::Interceptor, 10), 407);
        assert_eq!(row_start(&ai, player, UnitKind::Interceptor, 13), 410);
        assert_eq!(row_start(&ai, player, UnitKind::Interceptor, 30), 410);
        // The Artillery's row depth of 485 is outside that zone, so nothing
        // is brought forward and no row has a place.
        assert_eq!(row_start(&ai, player, UnitKind::Artillery, 5), 490);
        let board = Board {
            seat: SeatView::of(&state, Slot(0)),
            earlier: &[],
        };
        assert_eq!(row_place(&ai, board, UnitKind::Artillery, 240, 490), None);
    }

    #[test]
    fn r19_14_the_first_clear_place_of_the_row_is_used() {
        let ai = field(LayoutId::Duel, 1);
        let mut state = match_on(LayoutId::Duel);
        // Chaff at the anchor: y 1,713.75 to 1,786.25. The next Chaff
        // (half 36.25, and 10 clear) fits at 1,832.5 or more above and at
        // 1,667.5 or less below: in the order 1,770, 1,730, 1,790, 1,710,
        // 1,810, 1,690, 1,830, 1,670, 1,850 the first is 1,850.
        give(
            &mut state,
            Slot(1),
            &[pack_at(UnitKind::Chaff, point(1_040, 1_750), true)],
        );
        assert_eq!(
            row_place(&ai, board(&state, &[]), UnitKind::Chaff, 1_750, 40),
            Some((point(1_040, 1_850), true))
        );
        // With that place taken too, the next in order is 1,650.
        give(
            &mut state,
            Slot(1),
            &[pack_at(UnitKind::Chaff, point(1_040, 1_850), true)],
        );
        assert_eq!(
            row_place(&ai, board(&state, &[]), UnitKind::Chaff, 1_750, 40),
            Some((point(1_040, 1_650), true))
        );
    }

    /// R19.14: "If the row has none, the same is tried 70 deeper, and
    /// again, while the box stays inside the zone."
    #[test]
    fn r19_14_a_full_row_sends_the_pack_70_deeper() {
        // `test-8`, slot 0: across 0 to 480, the front edge x = 420. Chaff
        // across 100, 240 and 380 at depth 40 (x = 380) cover 63.75 to
        // 136.25, 203.75 to 276.25 and 343.75 to 416.25: no gap of 92.5 is
        // left in the row. Depth 110 is x = 310.
        let first = field(LayoutId::Test8, 0);
        let mut state = match_on(LayoutId::Test8);
        let row: Vec<_> = [100, 240, 380]
            .into_iter()
            .map(|y| pack_at(UnitKind::Chaff, point(380, y), true))
            .collect();
        give(&mut state, Slot(0), &row);
        let board = Board {
            seat: SeatView::of(&state, Slot(0)),
            earlier: &[],
        };
        assert_eq!(
            row_place(&first, board, UnitKind::Chaff, 240, 40),
            Some((point(310, 240), true))
        );
        // With rows at depth 110, 180, 250, 320 and 390 full as well, the
        // next would be 460, where the box (18 deep) leaves the zone of
        // 420: there is no place.
        for depth in [110, 180, 250, 320, 390] {
            let deeper: Vec<_> = [100, 240, 380]
                .into_iter()
                .map(|y| pack_at(UnitKind::Chaff, point(420 - depth, y), true))
                .collect();
            give(&mut state, Slot(0), &deeper);
        }
        let board = Board {
            seat: SeatView::of(&state, Slot(0)),
            earlier: &[],
        };
        assert_eq!(row_place(&first, board, UnitKind::Chaff, 240, 40), None);
    }

    /// R19.15: "The pack is deep, at depth hd + 20, and its across
    /// positions are tried from 60 + ha inside that end of the zone, moving
    /// 20 towards the middle each time, eleven positions in all; the first
    /// clear one is used."
    #[test]
    fn r19_15_a_flanking_pack_stands_deep_near_the_end_of_the_zone() {
        let ai = field(LayoutId::Duel, 1);
        let mut state = match_on(LayoutId::Duel);
        // Scouts are 56 x 36: deep in the duel they are not rotated, ha =
        // 18 and hd = 28: depth 48 is x = 1,048; the first place is 60 + 18
        // = 78 from the end.
        let flank = |state: &sim::MatchState, side| {
            flank_place(&ai, board(state, &[]), UnitKind::Scout, side)
        };
        assert_eq!(
            flank(&state, FlankSide::Lower),
            Some((point(1_048, 78), false))
        );
        assert_eq!(
            flank(&state, FlankSide::Upper),
            Some((point(1_048, 3_422), false))
        );
        // A Sniper on the first place: the next is 20 nearer the middle.
        give(
            &mut state,
            Slot(1),
            &[pack_at(UnitKind::Sniper, point(1_048, 78), false)],
        );
        // The Sniper covers y 68 to 88; Scouts at 98 (80 to 116) overlap
        // it; at 118 (100 to 136) they are 12 clear.
        assert_eq!(
            flank(&state, FlankSide::Lower),
            Some((point(1_048, 118), false))
        );
    }

    #[test]
    fn r19_15_eleven_flank_places_are_tried_and_no_more() {
        let ai = field(LayoutId::Duel, 1);
        let mut state = match_on(LayoutId::Duel);
        // A Dragoon, rotated, is 30 along x and 142.5 along y: at x 1,048
        // and y 150 it covers y 78.75 to 221.25. A Sniper at y 255 covers
        // 245 to 265. Scouts (18 across, and 10 clear) need 28 on either
        // side of their place: the first nine places, 78 to 238, are not
        // clear of the Dragoon, and the tenth and eleventh, 258 and 278,
        // not of the Sniper. The twelfth, 298, is clear from 270 on.
        give(
            &mut state,
            Slot(1),
            &[
                pack_at(UnitKind::Dragoon, point(1_048, 150), true),
                pack_at(UnitKind::Sniper, point(1_048, 255), false),
            ],
        );
        let taken = board(&state, &[]);
        for place in 0..11 {
            let y = 78 + 20 * place;
            assert!(
                !taken.is_clear(UnitKind::Scout, point(1_048, y), false),
                "place {} at {y}",
                place + 1
            );
        }
        // The twelfth place is clear, and is not tried: the pack is not
        // placed on the flank.
        assert!(taken.is_clear(UnitKind::Scout, point(1_048, 298), false));
        assert_eq!(
            flank_place(&ai, taken, UnitKind::Scout, FlankSide::Lower),
            None
        );
        // One pack alone covers 78.75 to 221.25: Scouts (18 across, and 10
        // clear) fit from 249.25, so the first clear place is 258, the
        // tenth.
        let mut state = match_on(LayoutId::Duel);
        give(
            &mut state,
            Slot(1),
            &[pack_at(UnitKind::Dragoon, point(1_048, 150), true)],
        );
        assert_eq!(
            flank_place(&ai, board(&state, &[]), UnitKind::Scout, FlankSide::Lower),
            Some((point(1_048, 258), false))
        );
    }
}
