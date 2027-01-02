//! Where a bought pack drops (SPECS.md rule R8.25, section 10.5 "Buying").
//!
//! A bought pack drops into its owner's deploy zone at the free spot nearest
//! the zone's centre: of all centres in whole world units at which its box
//! is validly placed (R8.24), the one at the smallest straight-line distance
//! from the centre of the deploy zone; on a tie, the one with the smaller y,
//! then the smaller x (Q147). Where the zone has room, the spot also keeps
//! a margin of 20 world units from the player's other packs, so that their
//! labels stay apart (Q322).
//!
//! The search is exact and works on raw fixed-point integers. The box of a
//! pack centred on c overlaps an obstacle (the box of another pack of the
//! owner, or a wall's blocked rectangle) exactly when c lies strictly inside
//! the obstacle grown by the box's half size on every side. The valid
//! centres are therefore the zone shrunk by the half size, less those grown
//! obstacles. The rows of whole y in the shrunk zone are searched from the
//! centre's row outward: on a row the grown obstacles that reach it block
//! open intervals of x, and the free whole x nearest the centre is the whole
//! x beside the centre or one that borders a blocked interval. The search
//! ends at the first row that lies further from the centre than the best
//! spot found, because every spot from there on is further still; with the
//! centre free that is after a row or two, and only a zone without room is
//! searched whole.

use sim::data::wall_layout;
use sim::field::blocked_rect;
use sim::rules::{pack_box, pack_boxes_of, player_for_plan};
use sim::{Direction, Fx, MatchState, Rect, RoundPlan, Slot, UnitKind, Vec2};

use super::edits::deploy_zone;

#[cfg(test)]
mod tests;

/// The raw value of one world unit.
const ONE: i64 = 1 << Fx::FRACTION_BITS;

/// Section 10.5, "Buying" (A90): whether a bought pack starts rotated, for a
/// seat whose starting camera direction is `camera_up` (section 12.5: the
/// world direction that points up the screen). The pack starts turned so
/// that its width runs across the owner's screen: rotated where the
/// direction is along x, as for both seats of `duel`, and not rotated where
/// it is along y. `build.rotate` turns it from there as usual; the rules of
/// placement are not changed by it.
pub(crate) fn drops_rotated(camera_up: Direction) -> bool {
    camera_up.x != 0 && camera_up.y == 0
}

/// R8.25: where a pack of `kind`, turned as `rotated` says, drops when the
/// player in `slot` buys it with `plan` as the draft stands: the free spot
/// nearest the centre of the deploy zone, or `None` when the zone has no
/// room for it. Free is valid by R8.24: inside the deploy zone, clear of
/// the player's packs from earlier rounds and of this plan's packs and
/// drops, and clear of every wall's blocked rectangle.
pub(super) fn drop_spot(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
    kind: UnitKind,
    rotated: bool,
) -> Option<Vec2> {
    let zone = deploy_zone(state, slot)?;
    let half_size = pack_box(kind, Vec2::ZERO, rotated).max;
    // The packs of earlier rounds as step 0 of R8.22 leaves them: without
    // those the plan sells, and where it moves them (R20.23, R20.24).
    let player = player_for_plan(state, slot, plan).ok()?;
    let drops = plan.drops.iter().filter_map(|drop| drop.pack.pack_box());
    let packs: Vec<Rect> = pack_boxes_of(&player, &plan.packs).chain(drops).collect();
    let walls: Vec<Rect> = wall_layout(state.wall_layout)
        .into_iter()
        .flat_map(|row| row.walls)
        .map(blocked_rect)
        .collect();
    // Q322: first a spot clear of the other packs by the margin, so that
    // their labels stay apart; only without one, any free spot.
    let spaced: Vec<Rect> = packs
        .iter()
        .map(|pack| grow(pack, LABEL_MARGIN))
        .chain(walls.iter().copied())
        .collect();
    nearest_free_centre(&zone, half_size, &spaced).or_else(|| {
        let tight: Vec<Rect> = packs.into_iter().chain(walls).collect();
        nearest_free_centre(&zone, half_size, &tight)
    })
}

/// The search of R8.25 for the sandbox's board (R23.7): where a box of half
/// size `half_size` goes in `zone`, clear of `packs`, the boxes of its
/// side's other packs, and of `walls`, the blocked rectangles: the free
/// spot nearest `near`, or nearest the zone's centre with `None`, by the
/// same order of ties. With `margin` a spot that keeps the margin of Q322
/// from `packs` is taken first, and any free spot only without one.
pub(crate) fn free_spot(
    zone: &Rect,
    half_size: Vec2,
    packs: &[Rect],
    walls: &[Rect],
    near: Option<Vec2>,
    margin: bool,
) -> Option<Vec2> {
    let target = match near {
        Some(near) => (2 * raw(near.x), 2 * raw(near.y)),
        None => centre_twice(zone),
    };
    let spaced = margin.then(|| {
        let spaced: Vec<Rect> = packs
            .iter()
            .map(|pack| grow(pack, LABEL_MARGIN))
            .chain(walls.iter().copied())
            .collect();
        nearest_free_centre_to(zone, half_size, &spaced, target)
    });
    spaced.flatten().or_else(|| {
        let tight: Vec<Rect> = packs.iter().chain(walls).copied().collect();
        nearest_free_centre_to(zone, half_size, &tight, target)
    })
}

/// Twice the centre of `zone`, raw: distances are compared doubled, so that
/// a centre on a half raw unit stays a whole number.
fn centre_twice(zone: &Rect) -> (i64, i64) {
    (
        raw(zone.min.x) + raw(zone.max.x),
        raw(zone.min.y) + raw(zone.max.y),
    )
}

/// R8.25 (Q322): the margin a bought pack keeps, where the zone has room,
/// from the boxes of the player's other packs: 20 world units on every
/// side, about the size of a pack's label at the zoom the Build screen
/// starts at, so the labels of neighbouring packs stay apart.
const LABEL_MARGIN: i32 = 20;

/// `rect` grown by `by` whole world units on every side.
fn grow(rect: &Rect, by: i32) -> Rect {
    let by = Vec2 {
        x: Fx::from_int(by),
        y: Fx::from_int(by),
    };
    Rect {
        min: rect.min - by,
        max: rect.max + by,
    }
}

/// Of all points with whole coordinates at which a box of half size
/// `half_size` lies inside `zone` (touching its edge is allowed) and
/// overlaps none of `obstacles` (touching one is allowed), the one nearest
/// the centre of `zone`; on a tie the one with the smaller y, then the
/// smaller x. `None` when there is no such point.
fn nearest_free_centre(zone: &Rect, half_size: Vec2, obstacles: &[Rect]) -> Option<Vec2> {
    nearest_free_centre_to(zone, half_size, obstacles, centre_twice(zone))
}

/// [`nearest_free_centre`] with any point in place of the zone's centre:
/// `centre_twice` is that point, doubled and raw.
fn nearest_free_centre_to(
    zone: &Rect,
    half_size: Vec2,
    obstacles: &[Rect],
    centre_twice: (i64, i64),
) -> Option<Vec2> {
    let (half_x, half_y) = (raw(half_size.x), raw(half_size.y));
    // The centres at which the box is inside the zone, as whole numbers.
    let columns = whole_numbers_within(raw(zone.min.x) + half_x, raw(zone.max.x) - half_x)?;
    let rows = whole_numbers_within(raw(zone.min.y) + half_y, raw(zone.max.y) - half_y)?;
    // Each obstacle that has an inside, grown by the half size: the box
    // overlaps the obstacle exactly when its centre is strictly inside.
    let grown: Vec<Grown> = obstacles
        .iter()
        .filter(|obstacle| obstacle.min.x < obstacle.max.x && obstacle.min.y < obstacle.max.y)
        .map(|obstacle| Grown {
            x: (raw(obstacle.min.x) - half_x, raw(obstacle.max.x) + half_x),
            y: (raw(obstacle.min.y) - half_y, raw(obstacle.max.y) + half_y),
        })
        .collect();
    // The raw y at which an obstacle starts or stops reaching a row, in
    // ascending order. Two rows on the same side of every one of them are
    // reached by the same obstacles, so they have the same free x.
    let mut edges: Vec<i64> = grown
        .iter()
        .flat_map(|grown| [grown.y.0, grown.y.1])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    let mut best: Option<Spot> = None;
    let mut reaching = Vec::new();
    let mut blocked = Vec::new();
    // The answer of the last row searched on each side of the centre,
    // which the next row on that side often shares: a zone without room is
    // searched whole, and most of its rows lie between the same edges.
    let mut last_searched: [Option<(RowClass, Option<i64>)>; 2] = [None, None];
    for y in rows_outward(rows, centre_twice.1) {
        // A spot on this row is at least as far from the centre as the row.
        let down = i128::from(2 * y * ONE - centre_twice.1);
        if best.is_some_and(|best| down * down > best.distance) {
            break;
        }
        let class = RowClass::of(&edges, y * ONE);
        let side = usize::from(down > 0);
        let x = match last_searched[side] {
            Some((searched, x)) if searched == class => x,
            _ => {
                reaching.clear();
                reaching.extend(
                    grown
                        .iter()
                        .filter(|grown| grown.y.0 < y * ONE && y * ONE < grown.y.1)
                        .map(|grown| grown.x),
                );
                merge_spans(&mut reaching, &mut blocked);
                let x = nearest_free_on_row(columns, centre_twice.0, &blocked);
                last_searched[side] = Some((class, x));
                x
            }
        };
        let Some(x) = x else {
            continue;
        };
        let spot = Spot::new(x, y, centre_twice);
        if best.is_none_or(|best| spot < best) {
            best = Some(spot);
        }
    }
    let best = best?;
    Some(Vec2 {
        x: Fx::from_int(i32::try_from(best.x).ok()?),
        y: Fx::from_int(i32::try_from(best.y).ok()?),
    })
}

/// Where a row lies among the raw y at which the obstacles start and stop
/// reaching rows: how many of those lie below it, and whether it lies on
/// one. An obstacle reaches the rows strictly between its two edges, so the
/// rows of one class are reached by the same obstacles.
#[derive(Clone, Copy, PartialEq, Eq)]
struct RowClass {
    /// How many edges lie below the row.
    below: usize,
    /// Whether the row lies on an edge.
    on_edge: bool,
}

impl RowClass {
    /// The class of the row at raw `y`, for `edges` in ascending order.
    fn of(edges: &[i64], y: i64) -> RowClass {
        let below = edges.partition_point(|&edge| edge < y);
        RowClass {
            below,
            on_edge: edges.get(below) == Some(&y),
        }
    }
}

/// An obstacle grown by the box's half size: the open spans of raw x and of
/// raw y in which the box's centre makes the two overlap.
struct Grown {
    /// From and to along x, both outside the span.
    x: (i64, i64),
    /// From and to along y, both outside the span.
    y: (i64, i64),
}

/// A candidate spot. The derived order is the rule's: the smaller distance
/// from the zone's centre, then the smaller y, then the smaller x.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    /// The square of twice the straight-line distance from the zone's
    /// centre, in raw units: exact, and in the order of the distance.
    distance: i128,
    /// The whole y.
    y: i64,
    /// The whole x.
    x: i64,
}

impl Spot {
    /// The spot at whole (x, y), for a zone whose centre, doubled and raw,
    /// is `centre_twice`.
    fn new(x: i64, y: i64, centre_twice: (i64, i64)) -> Spot {
        let across = i128::from(2 * x * ONE - centre_twice.0);
        let down = i128::from(2 * y * ONE - centre_twice.1);
        Spot {
            distance: across * across + down * down,
            y,
            x,
        }
    }
}

/// The whole y from `rows.0` to `rows.1`, each once, in the order of their
/// distance from the centre, whose raw y doubled is `centre_twice`: never a
/// row before one that is nearer.
fn rows_outward(rows: (i64, i64), centre_twice: i64) -> impl Iterator<Item = i64> {
    // Two cursors leave the centre: one goes down the whole numbers at or
    // below it, the other up those above it. The nearer goes next.
    let below_centre = centre_twice.div_euclid(2 * ONE).clamp(rows.0 - 1, rows.1);
    let mut lower = below_centre;
    let mut upper = below_centre + 1;
    let distance = move |y: i64| (2 * y * ONE - centre_twice).abs();
    std::iter::from_fn(move || {
        let (has_lower, has_upper) = (lower >= rows.0, upper <= rows.1);
        let take_lower = match (has_lower, has_upper) {
            (false, false) => return None,
            (true, false) => true,
            (false, true) => false,
            (true, true) => distance(lower) <= distance(upper),
        };
        if take_lower {
            lower -= 1;
            Some(lower + 1)
        } else {
            upper += 1;
            Some(upper - 1)
        }
    })
}

/// On one row: the whole x from `columns.0` to `columns.1` that lies in none
/// of the `blocked` open spans of raw x and is nearest the centre, whose raw
/// x doubled is `centre_twice`; of two equally near, the smaller.
fn nearest_free_on_row(
    columns: (i64, i64),
    centre_twice: i64,
    blocked: &[(i64, i64)],
) -> Option<i64> {
    // The free whole numbers of the row form runs. The nearest point of a
    // run to the centre is the centre itself rounded down or up, when the
    // run holds it, and otherwise an end of the run: the first or last
    // column, or the last whole number at or below the start of a blocked
    // span, or the first at or above its end.
    let below_centre = centre_twice.div_euclid(2 * ONE);
    let beside_centre = [below_centre, below_centre + 1]
        .into_iter()
        .map(|x| x.clamp(columns.0, columns.1));
    let beside_blocked = blocked
        .iter()
        .flat_map(|&(from, to)| [from.div_euclid(ONE), ceil_div(to, ONE)]);
    beside_centre
        .chain(beside_blocked)
        .filter(|&x| columns.0 <= x && x <= columns.1)
        .filter(|&x| {
            !blocked
                .iter()
                .any(|&(from, to)| from < x * ONE && x * ONE < to)
        })
        .min_by_key(|&x| ((2 * x * ONE - centre_twice).abs(), x))
}

/// Fills `merged` with the open spans of `spans` in ascending order, two
/// that share a point made one: the same set of blocked x in fewer spans.
/// Spans that only touch stay apart, because the point where they touch is
/// in neither. `spans` is left sorted.
fn merge_spans(spans: &mut [(i64, i64)], merged: &mut Vec<(i64, i64)>) {
    spans.sort_unstable();
    merged.clear();
    for &(from, to) in spans.iter() {
        match merged.last_mut() {
            Some(last) if from < last.1 => last.1 = last.1.max(to),
            _ => merged.push((from, to)),
        }
    }
}

/// The whole numbers n with `from` <= n x one world unit <= `to`, both raw,
/// as the first and the last; `None` when there is none.
fn whole_numbers_within(from: i64, to: i64) -> Option<(i64, i64)> {
    let (first, last) = (ceil_div(from, ONE), to.div_euclid(ONE));
    (first <= last).then_some((first, last))
}

/// `value` / `divisor` rounded up, for a `divisor` above zero.
fn ceil_div(value: i64, divisor: i64) -> i64 {
    -(-value).div_euclid(divisor)
}

/// The raw value of `value`, widened so that sums cannot overflow.
fn raw(value: Fx) -> i64 {
    i64::from(value.raw())
}
