//! Segments against rectangles, and line of sight (SPECS.md section 8.3).

use crate::data::{Wall, rule_constants};
use crate::num::{Fx, Rect, Vec2};

/// Whether the point `p` lies in `rect`, edges included.
pub fn point_in_rect(p: Vec2, rect: &Rect) -> bool {
    rect.min.x <= p.x && p.x <= rect.max.x && rect.min.y <= p.y && p.y <= rect.max.y
}

/// Section 8.3, "segment against rectangle": whether the segment from `a` to
/// `b` touches `rect`, edges included.
pub fn segment_touches_rect(a: Vec2, b: Vec2, rect: &Rect) -> bool {
    // (1) Both ends strictly beyond the same edge.
    let both_left = a.x < rect.min.x && b.x < rect.min.x;
    let both_right = a.x > rect.max.x && b.x > rect.max.x;
    let both_above = a.y < rect.min.y && b.y < rect.min.y;
    let both_below = a.y > rect.max.y && b.y > rect.max.y;
    if both_left || both_right || both_above || both_below {
        return false;
    }

    // (2) All four corners strictly on the same side of the line through a
    // and b.
    let corners = [
        rect.min,
        Vec2 {
            x: rect.max.x,
            y: rect.min.y,
        },
        rect.max,
        Vec2 {
            x: rect.min.x,
            y: rect.max.y,
        },
    ];
    let sides = corners.map(|corner| side_of_line(a, b, corner));
    let all_on_one_side = sides.iter().all(|&side| side > 0) || sides.iter().all(|&side| side < 0);
    !all_on_one_side
}

/// The sign of the cross product (b - a) x (p - a) on raw values: 1, 0 or
/// -1. It says on which side of the line through `a` and `b` the point `p`
/// lies; 0 means on the line (or that `a` and `b` are the same point).
///
/// The rule computes it in `i64`, which holds it for every coordinate the
/// game reaches (R6.16). It is taken in `i128` here so that no pair of `Fx`
/// values at all can overflow; wherever the `i64` value exists, this is it.
fn side_of_line(a: Vec2, b: Vec2, p: Vec2) -> i128 {
    let raw = |value: Fx| i128::from(value.raw());
    let (line_x, line_y) = (raw(b.x) - raw(a.x), raw(b.y) - raw(a.y));
    let (to_p_x, to_p_y) = (raw(p.x) - raw(a.x), raw(p.y) - raw(a.y));
    (line_x * to_p_y - line_y * to_p_x).signum()
}

/// The wall's rectangle grown by `by` on every side.
pub fn grown_wall(wall: &Wall, by: Fx) -> Rect {
    let reach = Vec2 {
        x: wall.half_width + by,
        y: wall.half_height + by,
    };
    Rect {
        min: wall.centre - reach,
        max: wall.centre + reach,
    }
}

/// R8.13: whether the segment from `a` to `b` touches no wall rectangle grown
/// by 3 on every side. With no walls it always holds. The same test stops a
/// projectile (R8.8) and hides a rocket from an Interceptor (R8.7).
pub fn has_line_of_sight(walls: &[Wall], a: Vec2, b: Vec2) -> bool {
    let growth = rule_constants().wall_growth_sight;
    walls
        .iter()
        .all(|wall| !segment_touches_rect(a, b, &grown_wall(wall, growth)))
}

#[cfg(test)]
mod tests {
    use super::{grown_wall, has_line_of_sight, point_in_rect, segment_touches_rect};
    use crate::data::{Wall, WallLayoutId, wall_layout};
    use crate::num::{Fx, Rect, Vec2};

    /// The smallest step an `Fx` can make: raw 1.
    const RAW_ONE: Fx = Fx::from_raw(1);

    fn point(x: i32, y: i32) -> Vec2 {
        Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        }
    }

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            min: point(left, top),
            max: point(right, bottom),
        }
    }

    fn wall(centre_x: i32, centre_y: i32, half_width: i32, half_height: i32) -> Wall {
        Wall {
            centre: point(centre_x, centre_y),
            half_width: Fx::from_int(half_width),
            half_height: Fx::from_int(half_height),
        }
    }

    /// The test both ways round: a segment has no direction.
    fn touches(a: Vec2, b: Vec2, rect: &Rect) -> bool {
        let forward = segment_touches_rect(a, b, rect);
        assert_eq!(forward, segment_touches_rect(b, a, rect), "{a:?} to {b:?}");
        forward
    }

    #[test]
    fn a_point_on_an_edge_or_a_corner_lies_in_the_rectangle() {
        let r = rect(10, 20, 30, 40);
        assert!(point_in_rect(point(20, 30), &r));
        assert!(point_in_rect(point(10, 20), &r));
        assert!(point_in_rect(point(30, 40), &r));
        assert!(point_in_rect(point(10, 40), &r));
        assert!(point_in_rect(point(30, 30), &r));
        assert!(point_in_rect(point(20, 20), &r));
    }

    #[test]
    fn a_point_raw_1_outside_an_edge_does_not_lie_in_the_rectangle() {
        let r = rect(10, 20, 30, 40);
        let left = Fx::from_int(10) - RAW_ONE;
        let right = Fx::from_int(30) + RAW_ONE;
        let top = Fx::from_int(20) - RAW_ONE;
        let bottom = Fx::from_int(40) + RAW_ONE;
        let middle_x = Fx::from_int(20);
        let middle_y = Fx::from_int(30);
        assert!(!point_in_rect(
            Vec2 {
                x: left,
                y: middle_y
            },
            &r
        ));
        assert!(!point_in_rect(
            Vec2 {
                x: right,
                y: middle_y
            },
            &r
        ));
        assert!(!point_in_rect(
            Vec2 {
                x: middle_x,
                y: top
            },
            &r
        ));
        assert!(!point_in_rect(
            Vec2 {
                x: middle_x,
                y: bottom
            },
            &r
        ));
    }

    #[test]
    fn a_wall_grows_by_the_same_amount_on_every_side() {
        // Centre block of section 12.5, grown by 3 and by 15.
        let centre_block = wall(480, 840, 40, 80);
        assert_eq!(
            grown_wall(&centre_block, Fx::from_int(3)),
            rect(437, 757, 523, 923)
        );
        assert_eq!(
            grown_wall(&centre_block, Fx::from_int(15)),
            rect(425, 745, 535, 935)
        );
        assert_eq!(
            grown_wall(&centre_block, Fx::ZERO),
            rect(440, 760, 520, 920)
        );
    }

    #[test]
    fn a_segment_through_or_inside_the_rectangle_touches_it() {
        let r = rect(10, 20, 30, 40);
        // Straight across, both ends outside.
        assert!(touches(point(0, 30), point(50, 30), &r));
        assert!(touches(point(20, 0), point(20, 60), &r));
        // Corner to corner and beyond.
        assert!(touches(point(0, 10), point(40, 50), &r));
        // Wholly inside.
        assert!(touches(point(15, 25), point(25, 35), &r));
        // One end inside.
        assert!(touches(point(20, 30), point(100, 100), &r));
        // Cutting one corner off.
        assert!(touches(point(5, 30), point(20, 15), &r));
    }

    #[test]
    fn a_segment_with_both_ends_strictly_beyond_one_edge_does_not_touch() {
        let r = rect(10, 20, 30, 40);
        assert!(!touches(point(0, 0), point(9, 60), &r));
        assert!(!touches(point(31, 0), point(40, 60), &r));
        assert!(!touches(point(0, 0), point(60, 19), &r));
        assert!(!touches(point(0, 41), point(60, 50), &r));
    }

    #[test]
    fn a_segment_that_only_reaches_an_edge_or_a_corner_touches() {
        let r = rect(10, 20, 30, 40);
        // Ends on the left edge.
        assert!(touches(point(0, 30), point(10, 30), &r));
        // Runs along the top edge's line and overlaps the edge.
        assert!(touches(point(0, 20), point(20, 20), &r));
        // Runs along the right edge, from above to below.
        assert!(touches(point(30, 0), point(30, 60), &r));
        // Passes exactly through the top-left corner, diagonally.
        assert!(touches(point(0, 30), point(20, 10), &r));
        // Ends exactly on the bottom-right corner.
        assert!(touches(point(40, 50), point(30, 40), &r));
    }

    #[test]
    fn a_segment_raw_1_short_of_an_edge_does_not_touch() {
        let r = rect(10, 20, 30, 40);
        let just_left = Fx::from_int(10) - RAW_ONE;
        let a = Vec2 {
            x: Fx::ZERO,
            y: Fx::from_int(30),
        };
        let b = Vec2 {
            x: just_left,
            y: Fx::from_int(30),
        };
        assert!(!touches(a, b, &r));
        let just_above = Fx::from_int(20) - RAW_ONE;
        let c = Vec2 {
            x: Fx::ZERO,
            y: just_above,
        };
        let d = Vec2 {
            x: Fx::from_int(50),
            y: just_above,
        };
        assert!(!touches(c, d, &r));
    }

    #[test]
    fn a_segment_raw_1_beyond_the_right_or_bottom_edge_does_not_touch() {
        let r = rect(10, 20, 30, 40);
        let just_right = Fx::from_int(30) + RAW_ONE;
        let a = Vec2 {
            x: just_right,
            y: Fx::from_int(30),
        };
        let b = Vec2 {
            x: Fx::from_int(50),
            y: Fx::from_int(30),
        };
        assert!(!touches(a, b, &r));
        assert!(touches(point(30, 30), b, &r));
        let just_below = Fx::from_int(40) + RAW_ONE;
        let c = Vec2 {
            x: Fx::ZERO,
            y: just_below,
        };
        let d = Vec2 {
            x: Fx::from_int(50),
            y: just_below,
        };
        assert!(!touches(c, d, &r));
        assert!(touches(point(0, 40), point(50, 40), &r));
    }

    #[test]
    fn a_segment_passing_a_corner_with_all_corners_on_one_side_does_not_touch() {
        let r = rect(10, 20, 30, 40);
        // The line x + y = 28 passes the top-left corner (10, 20), whose sum
        // is 30; its ends are on different sides of the left and top edges,
        // so only the cross-product test (2) can clear it.
        assert!(!touches(point(0, 28), point(28, 0), &r));
        // Raw 1 short of the corner on the line x + y = 30 - raw 1.
        let a = Vec2 {
            x: Fx::ZERO,
            y: Fx::from_int(30) - RAW_ONE,
        };
        let b = Vec2 {
            x: Fx::from_int(30) - RAW_ONE,
            y: Fx::ZERO,
        };
        assert!(!touches(a, b, &r));
        // The same past the bottom-right corner (30, 40): x + y = 72.
        assert!(!touches(point(60, 12), point(12, 60), &r));
        // And past the top-right corner (30, 20): y = x - 12.
        assert!(!touches(point(20, 8), point(50, 38), &r));
    }

    #[test]
    fn a_segment_on_an_edges_line_but_beyond_the_edge_does_not_touch() {
        let r = rect(10, 20, 30, 40);
        // On the line of the top edge, wholly to the right of the rectangle:
        // the corners are not strictly on one side, but both ends are
        // strictly right of the right edge.
        assert!(!touches(point(31, 20), point(60, 20), &r));
        assert!(!touches(point(10, 41), point(10, 90), &r));
    }

    #[test]
    fn a_segment_of_one_point_touches_exactly_when_the_point_is_in_the_rectangle() {
        let r = rect(10, 20, 30, 40);
        assert!(touches(point(20, 30), point(20, 30), &r));
        assert!(touches(point(10, 20), point(10, 20), &r));
        assert!(!touches(point(9, 30), point(9, 30), &r));
        assert!(!touches(point(31, 41), point(31, 41), &r));
    }

    #[test]
    fn the_cross_product_holds_the_longest_segments_of_the_arena() {
        // A wall rectangle in the far corner and segments across the whole
        // duel arena, and from beyond its edge (R6.16: a projectile can fly
        // past the edge): the raw products are near 2 to the power 55.
        // The arena is 960 along x by 1,680 along y. The diagonal from (0, 0)
        // to (960, 1,680) is y = 1.75 x: at x = 920 it is at y 1,610, inside
        // the rectangle. The segment to (800, 1,680) is at x 790.5 at most
        // while y is 1,660 or less, left of the rectangle.
        let r = rect(900, 1_600, 940, 1_660);
        assert!(touches(point(0, 0), point(960, 1_680), &r));
        assert!(!touches(point(0, 0), point(800, 1_680), &r));
        assert!(!touches(point(-96, -168), point(880, 1_848), &r));
        assert!(touches(point(-96, -168), point(1_056, 1_848), &r));
    }

    #[test]
    fn r8_13_with_no_walls_there_is_always_line_of_sight() {
        assert!(has_line_of_sight(&[], point(0, 0), point(960, 1_680)));
        assert!(has_line_of_sight(&[], point(480, 840), point(480, 840)));
    }

    #[test]
    fn r8_13_a_wall_grown_by_3_blocks_line_of_sight() {
        // Centre block: the wall is x 440 to 520, y 760 to 920; grown by 3 it
        // is x 437 to 523, y 757 to 923.
        let walls = [wall(480, 840, 40, 80)];
        // Straight through.
        assert!(!has_line_of_sight(&walls, point(340, 840), point(620, 840)));
        assert!(!has_line_of_sight(&walls, point(620, 840), point(340, 840)));
        // Past the wall itself but through its grown rectangle (y = 758).
        assert!(!has_line_of_sight(&walls, point(340, 758), point(620, 758)));
        // Along the grown rectangle's top edge: touching counts.
        assert!(!has_line_of_sight(&walls, point(340, 757), point(620, 757)));
        // Raw 1 above that edge: clear.
        let y = Fx::from_int(757) - RAW_ONE;
        let a = Vec2 {
            x: Fx::from_int(340),
            y,
        };
        let b = Vec2 {
            x: Fx::from_int(620),
            y,
        };
        assert!(has_line_of_sight(&walls, a, b));
        // Both on the same side of the wall.
        assert!(has_line_of_sight(
            &walls,
            point(340, 660),
            point(340, 1_060)
        ));
        // Exactly through the grown corner (437, 757): x + y = 1,194.
        assert!(!has_line_of_sight(&walls, point(427, 767), point(447, 747)));
        // Diagonally past that corner: x + y = 1,184.
        assert!(has_line_of_sight(&walls, point(427, 757), point(437, 747)));
    }

    #[test]
    fn r8_13_any_wall_of_the_layout_can_block() {
        // Three blocks (wall layout 3): the third wall is (480, 1,260, 50,
        // 40).
        let walls = wall_layout(WallLayoutId(3))
            .expect("wall layout 3 exists")
            .walls;
        assert!(!has_line_of_sight(
            walls,
            point(340, 1_260),
            point(620, 1_260)
        ));
        assert!(!has_line_of_sight(walls, point(340, 420), point(620, 420)));
        // Between the first and second wall: grown, they end at y 463 and
        // begin at y 797.
        assert!(has_line_of_sight(walls, point(340, 630), point(620, 630)));
        // From the top left to the bottom right, through the middle wall
        // (its centre, (480, 840), is on that line).
        assert!(!has_line_of_sight(walls, point(0, 0), point(960, 1_680)));
    }
}
