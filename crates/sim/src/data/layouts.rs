//! Layouts, deploy zones and walls (SPECS.md section 12.5).

use crate::num::{Fx, Rect, Slot, TeamId, Vec2};

/// A layout: the arena, its seats and the wall layouts it allows (TC4). The
/// number is what the `layout` field of messages and files carries:
/// `layout as u8`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum LayoutId {
    /// Layout 0, `duel`: two seats.
    Duel = 0,
    /// Layout 1, `test-8`: eight seats, for automated tests only.
    Test8 = 1,
}

impl LayoutId {
    /// The layout with number `n`, or `None` for an unknown number.
    pub fn from_number(n: u8) -> Option<LayoutId> {
        match n {
            0 => Some(LayoutId::Duel),
            1 => Some(LayoutId::Test8),
            _ => None,
        }
    }
}

/// The wall layout in use in a match: 1 to 5 from the table of section 12.5,
/// or 0 for no walls. (The lobby's `walls` setting, which also has "random",
/// is a message field of `protocol`.)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct WallLayoutId(pub u8);

impl WallLayoutId {
    /// No walls.
    pub const NONE: WallLayoutId = WallLayoutId(0);
    /// The highest wall layout number.
    pub const MAX: u8 = 5;
}

/// A wall: an axis-aligned rectangle given as its centre and half extents.
/// The field order is the order of the state digest (section 6.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Wall {
    /// The centre (x, then y).
    pub centre: Vec2,
    /// Half of the width.
    pub half_width: Fx,
    /// Half of the height.
    pub half_height: Fx,
}

/// A direction along one axis of the world: each component is -1, 0 or 1.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Direction {
    /// The x component.
    pub x: i8,
    /// The y component.
    pub y: i8,
}

/// One seat of a layout.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SeatRow {
    /// The slot of the player in this seat.
    pub slot: Slot,
    /// That player's team.
    pub team: TeamId,
    /// The deploy zone: x from `min.x` to `max.x`, y from `min.y` to `max.y`.
    pub deploy_zone: Rect,
    /// The camera's start: the world direction that points up the screen, so
    /// that the player's own zone is at the bottom.
    pub camera_up: Direction,
}

/// One row of the layout table of section 12.5.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LayoutRow {
    /// The layout.
    pub id: LayoutId,
    /// Its fixed name: "duel" or "test-8".
    pub name: &'static str,
    /// The arena's width: its extent along x.
    pub arena_width: Fx,
    /// The arena's height: its extent along y.
    pub arena_height: Fx,
    /// The seats, in slot order.
    pub seats: &'static [SeatRow],
    /// The wall layouts it allows, in ascending order; empty for none.
    pub walls_allowed: &'static [WallLayoutId],
    /// Whether the lobby offers it.
    pub offered_in_lobby: bool,
}

/// One row of the wall-layout table of section 12.5. Its name in the lobby is
/// player-facing text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WallLayoutRow {
    /// The wall layout, 1 to 5.
    pub id: WallLayoutId,
    /// Its walls, in layout order.
    pub walls: &'static [Wall],
}

/// The row of `id` in the layout table.
pub fn layout(id: LayoutId) -> &'static LayoutRow {
    &LAYOUTS[id as usize]
}

/// The row of wall layout `id`, or `None` when `id` is not 1 to 5 (0 means
/// no walls).
pub fn wall_layout(id: WallLayoutId) -> Option<&'static WallLayoutRow> {
    let index = usize::from(id.0).checked_sub(1)?;
    WALL_LAYOUTS.get(index)
}

const fn whole(n: i32) -> Fx {
    Fx::from_int(n)
}

const fn seat(
    slot: u8,
    camera_up: Direction,
    x_from: i32,
    x_to: i32,
    y_from: i32,
    y_to: i32,
) -> SeatRow {
    SeatRow {
        slot: Slot(slot),
        team: TeamId(slot),
        deploy_zone: Rect {
            min: Vec2 {
                x: whole(x_from),
                y: whole(y_from),
            },
            max: Vec2 {
                x: whole(x_to),
                y: whole(y_to),
            },
        },
        camera_up,
    }
}

/// Seat `slot` of `test-8`: the arena in 4 columns of 420 and 2 rows of 480.
const fn test_8_seat(slot: u8) -> SeatRow {
    let column = (slot % 4) as i32;
    let row = (slot / 4) as i32;
    let camera_up = Direction {
        x: 0,
        y: if row == 0 { 1 } else { -1 },
    };
    seat(
        slot,
        camera_up,
        420 * column,
        420 * column + 420,
        480 * row,
        480 * row + 480,
    )
}

const fn wall(centre_x: i32, centre_y: i32, half_width: i32, half_height: i32) -> Wall {
    Wall {
        centre: Vec2 {
            x: whole(centre_x),
            y: whole(centre_y),
        },
        half_width: whole(half_width),
        half_height: whole(half_height),
    }
}

static DUEL_SEATS: [SeatRow; 2] = [
    seat(0, Direction { x: 1, y: 0 }, 0, 480, 0, 1680),
    seat(1, Direction { x: -1, y: 0 }, 480, 960, 0, 1680),
];

static TEST_8_SEATS: [SeatRow; 8] = [
    test_8_seat(0),
    test_8_seat(1),
    test_8_seat(2),
    test_8_seat(3),
    test_8_seat(4),
    test_8_seat(5),
    test_8_seat(6),
    test_8_seat(7),
];

static DUEL_WALLS_ALLOWED: [WallLayoutId; 5] = [
    WallLayoutId(1),
    WallLayoutId(2),
    WallLayoutId(3),
    WallLayoutId(4),
    WallLayoutId(5),
];

/// Indexed by the layout's number.
static LAYOUTS: [LayoutRow; 2] = [
    LayoutRow {
        id: LayoutId::Duel,
        name: "duel",
        arena_width: whole(960),
        arena_height: whole(1680),
        seats: &DUEL_SEATS,
        walls_allowed: &DUEL_WALLS_ALLOWED,
        offered_in_lobby: true,
    },
    LayoutRow {
        id: LayoutId::Test8,
        name: "test-8",
        arena_width: whole(1680),
        arena_height: whole(960),
        seats: &TEST_8_SEATS,
        walls_allowed: &[],
        offered_in_lobby: false,
    },
];

/// Wall layouts 1 to 5, in order.
static WALL_LAYOUTS: [WallLayoutRow; 5] = [
    WallLayoutRow {
        id: WallLayoutId(1),
        walls: &[wall(480, 840, 40, 80)],
    },
    WallLayoutRow {
        id: WallLayoutId(2),
        walls: &[wall(480, 504, 30, 60), wall(480, 1176, 30, 60)],
    },
    WallLayoutRow {
        id: WallLayoutId(3),
        walls: &[
            wall(480, 420, 50, 40),
            wall(480, 840, 50, 40),
            wall(480, 1260, 50, 40),
        ],
    },
    WallLayoutRow {
        id: WallLayoutId(4),
        walls: &[wall(450, 672, 20, 60), wall(510, 1008, 20, 60)],
    },
    WallLayoutRow {
        id: WallLayoutId(5),
        walls: &[wall(480, 336, 60, 30), wall(480, 1344, 60, 30)],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn whole(n: i32) -> Fx {
        Fx::from_int(n)
    }

    fn zone(x_from: i32, x_to: i32, y_from: i32, y_to: i32) -> Rect {
        Rect {
            min: Vec2 {
                x: whole(x_from),
                y: whole(y_from),
            },
            max: Vec2 {
                x: whole(x_to),
                y: whole(y_to),
            },
        }
    }

    fn wall(centre_x: i32, centre_y: i32, half_width: i32, half_height: i32) -> Wall {
        Wall {
            centre: Vec2 {
                x: whole(centre_x),
                y: whole(centre_y),
            },
            half_width: whole(half_width),
            half_height: whole(half_height),
        }
    }

    #[test]
    fn from_number_knows_layouts_zero_and_one() {
        assert_eq!(LayoutId::from_number(0), Some(LayoutId::Duel));
        assert_eq!(LayoutId::from_number(1), Some(LayoutId::Test8));
        assert_eq!(LayoutId::from_number(2), None);
        assert_eq!(LayoutId::from_number(255), None);
    }

    #[test]
    fn duel_row_matches_section_12_5() {
        let row = layout(LayoutId::Duel);
        assert_eq!(row.id, LayoutId::Duel);
        assert_eq!(row.name, "duel");
        assert_eq!(row.arena_width, whole(960));
        assert_eq!(row.arena_height, whole(1680));
        assert!(row.offered_in_lobby);
        assert_eq!(
            row.walls_allowed,
            [
                WallLayoutId(1),
                WallLayoutId(2),
                WallLayoutId(3),
                WallLayoutId(4),
                WallLayoutId(5)
            ]
        );
        assert_eq!(row.seats.len(), 2);
        let expected = [
            (0, 0, zone(0, 480, 0, 1680), Direction { x: 1, y: 0 }),
            (1, 1, zone(480, 960, 0, 1680), Direction { x: -1, y: 0 }),
        ];
        for (seat, (slot, team, deploy_zone, camera_up)) in row.seats.iter().zip(expected) {
            assert_eq!(seat.slot, Slot(slot));
            assert_eq!(seat.team, TeamId(team));
            assert_eq!(seat.deploy_zone, deploy_zone);
            assert_eq!(seat.camera_up, camera_up);
        }
    }

    #[test]
    fn duel_zones_tile_the_arena() {
        let row = layout(LayoutId::Duel);
        let left = row.seats[0].deploy_zone;
        let right = row.seats[1].deploy_zone;
        assert_eq!(left.min, Vec2::ZERO);
        assert_eq!(left.max.x, right.min.x);
        assert_eq!(left.max.y, row.arena_height);
        assert_eq!(right.min.y, Fx::ZERO);
        assert_eq!(right.max.x, row.arena_width);
        assert_eq!(right.max.y, row.arena_height);
    }

    #[test]
    fn test_8_row_matches_section_12_5() {
        let row = layout(LayoutId::Test8);
        assert_eq!(row.id, LayoutId::Test8);
        assert_eq!(row.name, "test-8");
        assert_eq!(row.arena_width, whole(1680));
        assert_eq!(row.arena_height, whole(960));
        assert!(!row.offered_in_lobby);
        assert!(row.walls_allowed.is_empty());
        assert_eq!(row.seats.len(), 8);
        let expected = [
            (zone(0, 420, 0, 480), 1),
            (zone(420, 840, 0, 480), 1),
            (zone(840, 1260, 0, 480), 1),
            (zone(1260, 1680, 0, 480), 1),
            (zone(0, 420, 480, 960), -1),
            (zone(420, 840, 480, 960), -1),
            (zone(840, 1260, 480, 960), -1),
            (zone(1260, 1680, 480, 960), -1),
        ];
        for (index, (seat, (deploy_zone, camera_up_y))) in
            row.seats.iter().zip(expected).enumerate()
        {
            let number = u8::try_from(index).unwrap();
            assert_eq!(seat.slot, Slot(number), "seat {index}");
            assert_eq!(seat.team, TeamId(number), "seat {index}");
            assert_eq!(seat.deploy_zone, deploy_zone, "seat {index}");
            assert_eq!(
                seat.camera_up,
                Direction {
                    x: 0,
                    y: camera_up_y
                },
                "seat {index}"
            );
        }
    }

    #[test]
    fn wall_layouts_match_section_12_5() {
        let expected: [(u8, Vec<Wall>); 5] = [
            (1, vec![wall(480, 840, 40, 80)]),
            (2, vec![wall(480, 504, 30, 60), wall(480, 1176, 30, 60)]),
            (
                3,
                vec![
                    wall(480, 420, 50, 40),
                    wall(480, 840, 50, 40),
                    wall(480, 1260, 50, 40),
                ],
            ),
            (4, vec![wall(450, 672, 20, 60), wall(510, 1008, 20, 60)]),
            (5, vec![wall(480, 336, 60, 30), wall(480, 1344, 60, 30)]),
        ];
        for (number, walls) in expected {
            let row = wall_layout(WallLayoutId(number)).expect("wall layout 1 to 5 exists");
            assert_eq!(row.id, WallLayoutId(number));
            assert_eq!(row.walls, walls.as_slice(), "wall layout {number}");
        }
    }

    #[test]
    fn wall_layout_is_none_for_zero_and_above_five() {
        assert!(wall_layout(WallLayoutId(0)).is_none());
        assert!(wall_layout(WallLayoutId::NONE).is_none());
        assert!(wall_layout(WallLayoutId(6)).is_none());
        assert!(wall_layout(WallLayoutId(255)).is_none());
    }

    #[test]
    fn blocked_rectangles_are_at_least_40_apart_and_40_from_the_edge() {
        let arena = layout(LayoutId::Duel);
        let growth = whole(15);
        let forty = whole(40);
        for number in 1..=WallLayoutId::MAX {
            let walls = wall_layout(WallLayoutId(number)).unwrap().walls;
            for wall in walls {
                assert!(wall.centre.x - wall.half_width - growth >= forty);
                assert!(wall.centre.y - wall.half_height - growth >= forty);
                assert!(wall.centre.x + wall.half_width + growth + forty <= arena.arena_width);
                assert!(wall.centre.y + wall.half_height + growth + forty <= arena.arena_height);
            }
            for (index, first) in walls.iter().enumerate() {
                for second in &walls[index + 1..] {
                    let gap_x = (first.centre.x - second.centre.x).raw().abs()
                        - (first.half_width + second.half_width).raw();
                    let gap_y = (first.centre.y - second.centre.y).raw().abs()
                        - (first.half_height + second.half_height).raw();
                    let blocked_gap = gap_x.max(gap_y) - 2 * growth.raw();
                    assert!(blocked_gap >= forty.raw(), "wall layout {number}");
                }
            }
        }
    }
}
