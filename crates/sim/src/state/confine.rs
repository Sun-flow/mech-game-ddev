//! Keeping a position out of the blocked cells, clear of the walls and inside
//! the arena (SPECS.md rule R8.4, steps 4 to 6).

use super::BattleState;
use crate::data::Wall;
use crate::field::{blocked_rect, blocking_wall, grown_wall};
use crate::num::{Fx, Rect, Vec2, closer_than, step_towards};

/// R8.4 steps 4 to 6 for one position: where a unit of radius `radius` ends
/// up when its new position would be `pos`.
///
/// 4. If the point lies in a blocked cell, it is moved straight out of that
///    wall's blocked rectangle through its nearest side (on a tie left, then
///    right, then top, then bottom).
/// 5. For each wall in layout order, a centre closer to the wall than the
///    radius is moved away from the wall's nearest point until its distance
///    is the radius.
/// 6. x is clamped to [radius, arena width - radius] and y to [radius, arena
///    height - radius].
///
/// The movement step applies it to every unit (step 3 of the tick), and a
/// unit that appears during a battle is placed by it (R8.10), so it lives
/// here, where both can reach it.
pub(crate) fn confine_position(state: &BattleState, pos: Vec2, radius: Fx) -> Vec2 {
    let out_of_blocked_cells = leave_blocked_cells(&state.walls, pos);
    let clear_of_walls = state
        .walls
        .iter()
        .fold(out_of_blocked_cells, |centre, wall| {
            keep_clear_of_wall(wall, centre, radius)
        });
    let inside_arena = Rect {
        min: Vec2 {
            x: radius,
            y: radius,
        },
        max: Vec2 {
            x: state.arena_width - radius,
            y: state.arena_height - radius,
        },
    };
    nearest_point_in(&inside_arena, clear_of_walls)
}

/// R8.4 step 4: a point in a blocked cell is moved straight out of that
/// wall's blocked rectangle through its nearest side, to raw 1 beyond it,
/// keeping its other coordinate.
fn leave_blocked_cells(walls: &[Wall], pos: Vec2) -> Vec2 {
    let Some(wall) = blocking_wall(walls, pos).and_then(|index| walls.get(index)) else {
        return pos;
    };
    let rect = blocked_rect(wall);
    let raw_1 = Fx::from_raw(1);
    // The four sides in the order a tie prefers them: left, right, top,
    // bottom; each with the distance to it and the position beyond it.
    let exits = [
        (
            pos.x - rect.min.x,
            Vec2 {
                x: rect.min.x - raw_1,
                ..pos
            },
        ),
        (
            rect.max.x - pos.x,
            Vec2 {
                x: rect.max.x + raw_1,
                ..pos
            },
        ),
        (
            pos.y - rect.min.y,
            Vec2 {
                y: rect.min.y - raw_1,
                ..pos
            },
        ),
        (
            rect.max.y - pos.y,
            Vec2 {
                y: rect.max.y + raw_1,
                ..pos
            },
        ),
    ];
    let mut nearest = exits[0];
    for exit in exits {
        // Only a strictly smaller distance replaces an earlier side.
        if exit.0 < nearest.0 {
            nearest = exit;
        }
    }
    nearest.1
}

/// R8.4 step 5 for one wall: a centre closer than `radius` to the nearest
/// point of the wall's rectangle is moved away from that point, along the
/// line from it to the centre, until its distance is `radius` (R6.14). A
/// centre on the wall itself has no such line and stays; step 4 has already
/// moved every centre out of the walls.
fn keep_clear_of_wall(wall: &Wall, centre: Vec2, radius: Fx) -> Vec2 {
    let nearest = nearest_point_in(&grown_wall(wall, Fx::ZERO), centre);
    if nearest == centre || !closer_than(centre, nearest, radius) {
        return centre;
    }
    nearest + step_towards(nearest, centre, radius)
}

/// The point of `rect` nearest to `p`: `p` itself when it lies in `rect`,
/// otherwise each coordinate brought to the edge it lies beyond. Steps 5 and
/// 6 of R8.4 both clamp with it.
fn nearest_point_in(rect: &Rect, p: Vec2) -> Vec2 {
    Vec2 {
        x: clamp_between(p.x, rect.min.x, rect.max.x),
        y: clamp_between(p.y, rect.min.y, rect.max.y),
    }
}

/// `value` brought into [`low`, `high`]. Where the limits cross (a radius
/// wider than half the arena, which no kind has), `high` wins.
fn clamp_between(value: Fx, low: Fx, high: Fx) -> Fx {
    value.max(low).min(high)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Wall;
    use crate::num::{len, within};
    use crate::testing::{RAW_1, battle_of, point, whole};

    /// A wall whose rectangle is x 820 to 860, y 380 to 580. Grown by 15 it
    /// holds the cell centres x 805 to 875 and y 365 to 595, so its blocked
    /// rectangle is xl = 800, xr = 880 less raw 1, yt = 360, yb = 600 less
    /// raw 1.
    fn one_wall() -> BattleState {
        battle_of(
            &[0, 1],
            vec![Wall {
                centre: point(840, 480),
                half_width: Fx::from_int(20),
                half_height: Fx::from_int(100),
            }],
            Vec::new(),
        )
    }

    fn at(x: Fx, y: Fx) -> Vec2 {
        Vec2 { x, y }
    }

    #[test]
    fn a_position_in_the_open_is_kept() {
        let state = one_wall();
        for pos in [
            point(400, 480),
            point(790, 480),
            point(840, 300),
            point(10, 10),
        ] {
            assert_eq!(confine_position(&state, pos, whole(10)), pos);
        }
        let no_walls = battle_of(&[0, 1], Vec::new(), Vec::new());
        assert_eq!(
            confine_position(&no_walls, point(840, 480), whole(10)),
            point(840, 480)
        );
    }

    #[test]
    fn r8_4_step_4_a_point_in_a_blocked_cell_leaves_through_the_nearest_side() {
        let state = one_wall();
        let radius = whole(5);
        // Left: x = xl less raw 1.
        assert_eq!(
            confine_position(&state, point(803, 480), radius),
            at(whole(800) - RAW_1, whole(480))
        );
        // Right: x = xr plus raw 1 = 880.
        assert_eq!(
            confine_position(&state, point(878, 480), radius),
            point(880, 480)
        );
        // Top: y = yt less raw 1.
        assert_eq!(
            confine_position(&state, point(840, 362), radius),
            at(whole(840), whole(360) - RAW_1)
        );
        // Bottom: y = yb plus raw 1 = 600.
        assert_eq!(
            confine_position(&state, point(840, 598), radius),
            point(840, 600)
        );
        // The edges of the blocked rectangle are part of it.
        assert_eq!(
            confine_position(&state, point(800, 480), radius),
            at(whole(800) - RAW_1, whole(480))
        );
        assert_eq!(
            confine_position(&state, at(whole(880) - RAW_1, whole(480)), radius),
            point(880, 480)
        );
        // Just outside it, nothing moves.
        assert_eq!(
            confine_position(&state, at(whole(800) - RAW_1, whole(480)), radius),
            at(whole(800) - RAW_1, whole(480))
        );
        assert_eq!(
            confine_position(&state, point(880, 480), radius),
            point(880, 480)
        );
    }

    #[test]
    fn r8_4_step_4_uses_the_blocked_rectangle_of_the_wall_that_blocks_the_cell() {
        // Wall layout 2, "Two pillars": (480, 504, 30, 60) and (480, 1,176,
        // 30, 60). The second, grown by 15, is x 435 to 525 and y 1,101 to
        // 1,251: it holds the cell centres 435 to 525 by 1,105 to 1,245, so
        // its blocked rectangle is x 430 to 530 and y 1,100 to 1,250. (442,
        // 1,176) is 12 from its left side and (480, 1,103) is 3 from its top.
        let pillar = |y: i32| Wall {
            centre: point(480, y),
            half_width: Fx::from_int(30),
            half_height: Fx::from_int(60),
        };
        let state = battle_of(&[0, 1], vec![pillar(504), pillar(1_176)], Vec::new());
        assert_eq!(
            confine_position(&state, point(442, 1_176), whole(5)),
            at(whole(430) - RAW_1, whole(1_176))
        );
        assert_eq!(
            confine_position(&state, point(480, 1_103), whole(5)),
            at(whole(480), whole(1_100) - RAW_1)
        );
    }

    #[test]
    fn r8_4_step_4_ties_prefer_left_then_right_then_top_then_bottom() {
        let state = one_wall();
        let radius = whole(5);
        // 3 from the left and 3 from the top: left.
        assert_eq!(
            confine_position(&state, point(803, 363), radius),
            at(whole(800) - RAW_1, whole(363))
        );
        // xr - x = yb - y: right before bottom. xr and yb are each raw 1
        // below 880 and 600.
        assert_eq!(
            confine_position(&state, point(877, 597), radius),
            point(880, 597)
        );
        // xr - x = y - yt: right before top.
        assert_eq!(
            confine_position(&state, at(whole(877) - RAW_1, whole(363)), radius),
            at(whole(880), whole(363))
        );
        // x - xl = yb - y: left before bottom.
        assert_eq!(
            confine_position(&state, at(whole(803), whole(597) - RAW_1), radius),
            at(whole(800) - RAW_1, whole(597) - RAW_1)
        );
        // y - yt = yb - y, with both sides further: top before bottom. The
        // rectangle is 80 wide and 240 high, so its middle row is nearer to
        // the left and right; a wall wider than high shows it.
        let wide = battle_of(
            &[0, 1],
            vec![Wall {
                centre: point(840, 480),
                half_width: Fx::from_int(100),
                half_height: Fx::from_int(20),
            }],
            Vec::new(),
        );
        // Its blocked rectangle is y 440 to 520 less raw 1.
        assert_eq!(
            confine_position(&wide, at(whole(840), whole(480) - RAW_1), radius),
            at(whole(840), whole(440) - RAW_1)
        );
        assert_eq!(
            confine_position(&wide, point(840, 480), radius),
            point(840, 520)
        );
        // Midway between left and right (x - xl = xr - x is impossible by raw
        // 1; one raw nearer the right goes right).
        assert_eq!(
            confine_position(&state, point(840, 480), radius),
            point(880, 480)
        );
        assert_eq!(
            confine_position(&state, at(whole(840) - RAW_1, whole(480)), radius),
            at(whole(800) - RAW_1, whole(480))
        );
    }

    #[test]
    fn r8_4_step_5_a_large_unit_is_moved_to_its_radius_from_the_wall() {
        let state = one_wall();
        // Radius 30 is wider than the blocked cells (20 beside the wall).
        // Straight left of the wall: the nearest wall point is (820, 480).
        assert_eq!(
            confine_position(&state, point(810, 480), whole(30)),
            point(790, 480)
        );
        assert_eq!(
            confine_position(&state, point(795, 480), whole(30)),
            point(790, 480)
        );
        // Exactly at its radius it stays ("closer than").
        assert_eq!(
            confine_position(&state, point(790, 480), whole(30)),
            point(790, 480)
        );
        // Below the wall: nearest point (840, 580).
        assert_eq!(
            confine_position(&state, point(840, 605), whole(30)),
            point(840, 610)
        );
        // A unit of radius 10 at the same spots is clear of the wall.
        assert_eq!(
            confine_position(&state, point(795, 480), whole(10)),
            point(795, 480)
        );
    }

    #[test]
    fn r8_4_step_5_off_a_corner_the_unit_moves_along_the_line_from_the_corner() {
        let state = one_wall();
        // The wall's top-left corner is (820, 380). (795, 355) is 25 left and
        // 25 above it, about 35.36 away, outside the blocked cells.
        let corner = point(820, 380);
        let moved = confine_position(&state, point(795, 355), whole(40));
        assert_eq!(moved.x - corner.x, moved.y - corner.y);
        assert!(moved.x < whole(795));
        let distance = len(moved.x - corner.x, moved.y - corner.y);
        assert!((distance.raw() - whole(40).raw()).abs() <= 2);
        // R6.14: each coordinate is -25 x 40 / len(25, 25), truncated.
        let l = i64::from(len(whole(25), whole(25)).raw());
        let step = i64::from(whole(-25).raw()) * i64::from(whole(40).raw()) / l;
        assert_eq!(i64::from((moved.x - corner.x).raw()), step);
    }

    #[test]
    fn r8_4_step_5_takes_each_wall_in_layout_order() {
        // Two small walls, x 395 to 405 and x 435 to 445, both y 475 to 485.
        // (420, 500) is outside both blocked rectangles and about 21.2 from
        // the nearest corner of each: (405, 485) and (435, 485). A unit of
        // radius 30 is moved to 30 from the first wall's corner, which leaves
        // it about 23 from the second's, and then to 30 from the second's,
        // which leaves it about 33 from the first's.
        let wall = |x: i32| Wall {
            centre: point(x, 480),
            half_width: Fx::from_int(5),
            half_height: Fx::from_int(5),
        };
        let mut state = battle_of(&[0, 1], vec![wall(400), wall(440)], Vec::new());
        let start = point(420, 500);
        let (left_corner, right_corner) = (point(405, 485), point(435, 485));
        // R6.14 rounds the length down and each coordinate towards zero, so
        // the distance is the radius to within a few raw units either way.
        let at_radius = |p: Vec2, corner: Vec2| {
            within(p, corner, whole(30) + Fx::from_raw(3))
                && !within(p, corner, whole(30) - Fx::from_raw(3))
        };

        let moved = confine_position(&state, start, whole(30));
        assert!(at_radius(moved, right_corner));
        assert!(!within(moved, left_corner, whole(33)));
        assert!(within(moved, left_corner, whole(34)));

        // Listed the other way round, the left-hand wall is the last word.
        state.walls.reverse();
        let moved = confine_position(&state, start, whole(30));
        assert!(at_radius(moved, left_corner));
        assert!(!within(moved, right_corner, whole(33)));
        assert!(within(moved, right_corner, whole(34)));
    }

    #[test]
    fn r8_4_step_6_the_position_is_clamped_to_the_arena_less_the_radius() {
        // The arena is 960 along x by 1,680 along y: a radius of 10 keeps x
        // in 10 to 950 and y in 10 to 1,670; a radius of 15, x in 15 to 945;
        // a radius of 5, y up to 1,675.
        let state = battle_of(&[0, 1], Vec::new(), Vec::new());
        assert_eq!(
            confine_position(&state, point(-5, 2_000), whole(10)),
            point(10, 1_670)
        );
        assert_eq!(
            confine_position(&state, point(1_700, -3), whole(15)),
            point(945, 15)
        );
        assert_eq!(
            confine_position(&state, point(3, 1_675), whole(5)),
            point(5, 1_675)
        );
        // On the limit it stays.
        assert_eq!(
            confine_position(&state, point(10, 1_670), whole(10)),
            point(10, 1_670)
        );
        assert_eq!(
            confine_position(&state, point(950, 10), whole(10)),
            point(950, 10)
        );
    }

    #[test]
    fn the_steps_run_in_order_blocked_cells_then_walls_then_bounds() {
        let state = one_wall();
        // Inside the wall itself: out through the left side of the blocked
        // rectangle (step 4), then a radius of 30 moves it to 790 (step 5).
        assert_eq!(
            confine_position(&state, point(825, 480), whole(30)),
            point(790, 480)
        );
    }
}
