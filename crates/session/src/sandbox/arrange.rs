//! "Arrange for me" (SPECS.md rule R23.10, A285): every pack of both sides
//! placed again in tidy rows, frontline kinds in front and longer ranges
//! behind them, the same armies always alike.

use sim::Fx;
use sim::data::{LayoutId, UnitKind, layout, pack, row_depth};
use sim::state::player_stats;
use sim::{Rect, Vec2};

use super::board::{Board, SideId, blocked_rects, deploy_zone, half_size};
use super::edit::EditRefusal;
use crate::draft::free_spot;

/// R19.11: a clear position keeps the pack's box 10 from the side's other
/// packs.
const CLEAR_GAP: i64 = 10;

/// R23.10: "a row that is full goes on 50 further back".
const ROW_STEP: i64 = 50;

/// The raw value of one world unit.
const ONE: i64 = 1 << Fx::FRACTION_BITS;

/// A side's deploy zone as R19.7 measures it, raw: across along the zone's
/// longer side, depth from its front edge, the end of the shorter side
/// nearer the arena's centre.
struct Zone {
    /// The ends of the longer side.
    across: (i64, i64),
    /// The front edge and the back edge, along the shorter side.
    front: i64,
    back: i64,
    /// Whether the longer side lies along the world's x.
    long_is_x: bool,
}

impl Zone {
    /// The zone of `side`. "A zone as long one way as the other counts as
    /// longer along y."
    fn of(side: SideId) -> Zone {
        let arena = layout(LayoutId::Duel);
        let Rect { min, max } = deploy_zone(side);
        let xs = (raw(min.x), raw(max.x));
        let ys = (raw(min.y), raw(max.y));
        let long_is_x = xs.1 - xs.0 > ys.1 - ys.0;
        let (across, short, arena_short) = if long_is_x {
            (xs, ys, raw(arena.arena_height))
        } else {
            (ys, xs, raw(arena.arena_width))
        };
        // Twice the distance of each end from the arena's centre.
        let from_centre = |end: i64| (2 * end - arena_short).abs();
        let (front, back) = if from_centre(short.0) < from_centre(short.1) {
            (short.0, short.1)
        } else {
            (short.1, short.0)
        };
        Zone {
            across,
            front,
            back,
            long_is_x,
        }
    }

    /// The zone's depth, from its front edge to its back edge.
    fn depth(&self) -> i64 {
        (self.back - self.front).abs()
    }

    /// The raw coordinate along the shorter side at `depth`.
    fn short_at(&self, depth: i64) -> i64 {
        if self.back >= self.front {
            self.front + depth
        } else {
            self.front - depth
        }
    }

    /// A rectangle's raw spans across and along the shorter side.
    fn spans(&self, rect: &Rect) -> ((i64, i64), (i64, i64)) {
        let xs = (raw(rect.min.x), raw(rect.max.x));
        let ys = (raw(rect.min.y), raw(rect.max.y));
        if self.long_is_x { (xs, ys) } else { (ys, xs) }
    }

    /// The world point at raw `across` and raw `short`.
    fn point(&self, across: i64, short: i64) -> Option<Vec2> {
        let fx = |value: i64| i32::try_from(value).ok().map(Fx::from_raw);
        let (x, y) = if self.long_is_x {
            (across, short)
        } else {
            (short, across)
        };
        Some(Vec2 {
            x: fx(x)?,
            y: fx(y)?,
        })
    }

    /// R19.7: whether a pack of `kind` is rotated to lie wide, the longer
    /// side of its box across; "a pack whose box is square is not rotated".
    fn wide(&self, kind: UnitKind) -> bool {
        let (width, height) = pack(kind).extent(false);
        width != height && (width > height) != self.long_is_x
    }
}

/// R23.10: takes up every pack of both sides and places them again; R23.8:
/// "refused with 'No room on this side' when a pack would find no place".
pub(super) fn arrange(board: &mut Board) -> Result<(), EditRefusal> {
    let state = board.match_state().map_err(|_| EditRefusal::NotValid)?;
    let walls = blocked_rects(board.walls);
    for side in SideId::BOTH {
        let zone = Zone::of(side);
        let Some(player) = state.player(side.slot()) else {
            continue;
        };
        // "A side's packs by kind in the order of section 12.1, and within
        // a kind in the order they were added."
        let mut order: Vec<usize> = (0..board.side(side).packs.len()).collect();
        order.sort_by_key(|&index| {
            let kind = board
                .side(side)
                .packs
                .get(index)
                .map(|placed| placed.kind as u8);
            (kind, index)
        });
        let mut placed_boxes: Vec<Rect> = Vec::with_capacity(order.len());
        for index in order {
            let Some(&taken) = board.side(side).packs.get(index) else {
                continue;
            };
            let rotated = zone.wide(taken.kind);
            // "The range read there being the one the side's units have
            // with their techs and cards."
            let range = player_stats(player, taken.kind, 1).range;
            let row = i64::from(row_depth(taken.kind, range));
            let half = half_size(taken.kind, rotated);
            let centre = row_spot(&zone, half, row, &placed_boxes, &walls)
                .or_else(|| {
                    // "A pack that finds no clear position down to the
                    // zone's back edge takes the free spot nearest the
                    // zone's centre (R8.25)."
                    free_spot(&deploy_zone(side), half, &placed_boxes, &walls, None, true)
                })
                .ok_or(EditRefusal::NoRoom)?;
            if let Some(moved) = board.side_mut(side).packs.get_mut(index) {
                moved.centre = centre;
                moved.rotated = rotated;
                placed_boxes.push(moved.pack_box());
            }
        }
    }
    Ok(())
}

/// R23.10: the centre of a box of half size `half` "at its kind's row
/// depth, at the clear position (R19.11) of that depth nearest the middle
/// of the zone across, the lower coordinate on a tie. A row that is full
/// goes on 50 further back, and again", down to the zone's back edge.
fn row_spot(zone: &Zone, half: Vec2, row: i64, others: &[Rect], walls: &[Rect]) -> Option<Vec2> {
    let (half_across, half_short) = if zone.long_is_x {
        (raw(half.x), raw(half.y))
    } else {
        (raw(half.y), raw(half.x))
    };
    let mut depth = row;
    while depth <= zone.depth() / ONE {
        if let Some(across) = clear_across(zone, half_across, half_short, depth, others, walls) {
            return zone.point(across, zone.short_at(depth * ONE));
        }
        depth += ROW_STEP;
    }
    None
}

/// The raw coordinate across of the clear position at whole `depth`
/// nearest the middle of the zone, "the lower coordinate on a tie"; `None`
/// when the depth has none. A position is a whole number (R19.7), and
/// clear when it is valid (R8.24) and the box, grown by 10, overlaps none
/// of `others` (R19.11).
fn clear_across(
    zone: &Zone,
    half_across: i64,
    half_short: i64,
    depth: i64,
    others: &[Rect],
    walls: &[Rect],
) -> Option<i64> {
    let short = zone.short_at(depth * ONE);
    let (near, far) = (short - half_short, short + half_short);
    // The box stays inside the zone along the shorter side.
    let (low, high) = (zone.front.min(zone.back), zone.front.max(zone.back));
    if near < low || far > high {
        return None;
    }
    // The whole centres across at which the box is inside the zone.
    let first = ceil_div(zone.across.0 + half_across, ONE);
    let last = (zone.across.1 - half_across).div_euclid(ONE);
    if first > last {
        return None;
    }
    // Each obstacle that reaches the box's span along the shorter side
    // blocks an open span of centres across.
    let blocks = |rect: &Rect, gap: i64| {
        let (across, along) = zone.spans(rect);
        let reaches = along.0 - gap < far && near < along.1 + gap;
        let has_inside = across.0 < across.1 && along.0 < along.1;
        (reaches && has_inside)
            .then_some((across.0 - gap - half_across, across.1 + gap + half_across))
    };
    let blocked: Vec<(i64, i64)> = others
        .iter()
        .filter_map(|rect| blocks(rect, CLEAR_GAP * ONE))
        .chain(walls.iter().filter_map(|rect| blocks(rect, 0)))
        .collect();
    // "The middle of the zone across": (a0 + a1) / 2, doubled to stay
    // whole.
    let middle_twice = zone.across.0 + zone.across.1;
    let below_middle = middle_twice.div_euclid(2 * ONE);
    let beside_middle = [below_middle, below_middle + 1]
        .into_iter()
        .map(|across| across.clamp(first, last));
    let beside_blocked = blocked
        .iter()
        .flat_map(|&(from, to)| [from.div_euclid(ONE), ceil_div(to, ONE)]);
    beside_middle
        .chain(beside_blocked)
        .filter(|&across| first <= across && across <= last)
        .filter(|&across| {
            !blocked
                .iter()
                .any(|&(from, to)| from < across * ONE && across * ONE < to)
        })
        .min_by_key(|&across| ((2 * across * ONE - middle_twice).abs(), across))
        .map(|across| across * ONE)
}

/// `value` / `divisor` rounded up, for a `divisor` above zero.
fn ceil_div(value: i64, divisor: i64) -> i64 {
    -(-value).div_euclid(divisor)
}

/// The raw value of `value`, widened so that sums cannot overflow.
fn raw(value: Fx) -> i64 {
    i64::from(value.raw())
}
