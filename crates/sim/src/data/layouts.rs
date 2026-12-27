//! Layouts, deploy zones and walls (SPECS.md section 12.5).

use super::whole;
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
    /// Layout 2, `ffa-4`: the free-for-all of four (section 16.1).
    Ffa4 = 2,
    /// Layout 3, `rr-8`: the round robin of eight, fought as duels on
    /// boards (section 16.1).
    Rr8 = 3,
}

impl LayoutId {
    /// The layout with number `n`, or `None` for an unknown number.
    pub fn from_number(n: u8) -> Option<LayoutId> {
        match n {
            0 => Some(LayoutId::Duel),
            1 => Some(LayoutId::Test8),
            2 => Some(LayoutId::Ffa4),
            3 => Some(LayoutId::Rr8),
            _ => None,
        }
    }
}

/// The wall layout in use in a match: 1 to 5, 7 or 8 from the table of
/// section 12.5 (7 and 8 joined it in section 16.1), or 0 for no walls.
/// Number 6 is no wall layout: it is "random" in the lobby's `walls` setting,
/// a message field of `protocol`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct WallLayoutId(pub u8);

impl WallLayoutId {
    /// No walls.
    pub const NONE: WallLayoutId = WallLayoutId(0);
    /// The highest wall layout number. Not every number up to it is a wall
    /// layout (6 is not), and a layout allows only some of them
    /// ([`LayoutRow::walls_allowed`]).
    pub const MAX: u8 = 8;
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
    /// Its fixed name: "duel", "test-8", "ffa-4" or "rr-8".
    pub name: &'static str,
    /// The arena's width: its extent along x. For `rr-8` the arena is one
    /// board.
    pub arena_width: Fx,
    /// The arena's height: its extent along y.
    pub arena_height: Fx,
    /// The seats, in slot order. Every seat of `rr-8` holds the planning
    /// frame, the duel's slot 0: where a player stands in a battle is the
    /// round's pairing (rules R16.4 and R16.6).
    pub seats: &'static [SeatRow],
    /// The wall layouts it allows, in ascending order; empty for none.
    pub walls_allowed: &'static [WallLayoutId],
    /// Whether the lobby offers it.
    pub offered_in_lobby: bool,
}

impl LayoutRow {
    /// R16.1: whether this layout allows wall layout `id`. No walls
    /// ([`WallLayoutId::NONE`]) is not a wall layout, so it is not "allowed"
    /// here; every layout can be played without walls.
    pub fn allows_walls(&self, id: WallLayoutId) -> bool {
        self.walls_allowed.contains(&id)
    }

    /// R16.1: the wall layout of a match whose `walls` setting is "random":
    /// item `v` % k of the wall layouts this layout allows, in ascending
    /// number, k being their count and `v` the value of R7.10. A layout that
    /// allows none has no walls.
    pub fn random_wall_layout(&self, v: u64) -> WallLayoutId {
        let Ok(count) = u64::try_from(self.walls_allowed.len()) else {
            return WallLayoutId::NONE;
        };
        v.checked_rem(count)
            .and_then(|item| usize::try_from(item).ok())
            .and_then(|item| self.walls_allowed.get(item))
            .copied()
            .unwrap_or(WallLayoutId::NONE)
    }

    /// The seat of `slot` in this layout, or `None` when no seat holds that
    /// slot (section 12.5). Whoever needs a player's deploy zone, team or
    /// starting camera direction asks here.
    pub fn seat(&self, slot: Slot) -> Option<&'static SeatRow> {
        self.seats.iter().find(|seat| seat.slot == slot)
    }
}

/// One row of the wall-layout table of section 12.5. Its name in the lobby is
/// player-facing text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WallLayoutRow {
    /// The wall layout: 1 to 5, 7 or 8.
    pub id: WallLayoutId,
    /// Its walls, in layout order.
    pub walls: &'static [Wall],
}

/// The row of `id` in the layout table.
pub fn layout(id: LayoutId) -> &'static LayoutRow {
    &LAYOUTS[id as usize]
}

/// The row of wall layout `id`, or `None` when `id` is not 1 to 5, 7 or 8
/// (0 means no walls, and 6 is the `walls` setting "random").
pub fn wall_layout(id: WallLayoutId) -> Option<&'static WallLayoutRow> {
    WALL_LAYOUTS.iter().find(|row| row.id == id)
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
    seat(0, Direction { x: 1, y: 0 }, 0, 1000, 0, 3500),
    seat(1, Direction { x: -1, y: 0 }, 1000, 2000, 0, 3500),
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

/// Section 16.1: one zone in the middle of each edge, 2,250 long and 875
/// deep, each the one before it turned a quarter turn about (2,000, 2,000).
static FFA_4_SEATS: [SeatRow; 4] = [
    seat(0, Direction { x: 0, y: -1 }, 875, 3125, 3125, 4000),
    seat(1, Direction { x: 1, y: 0 }, 0, 875, 875, 3125),
    seat(2, Direction { x: 0, y: 1 }, 875, 3125, 0, 875),
    seat(3, Direction { x: -1, y: 0 }, 3125, 4000, 875, 3125),
];

/// Seat `slot` of `rr-8`: a team of its own, planning in the frame of the
/// duel's slot 0 whatever board seat the round gives (section 16.1).
const fn rr_8_seat(slot: u8) -> SeatRow {
    let planning = DUEL_SEATS[0];
    SeatRow {
        slot: Slot(slot),
        team: TeamId(slot),
        deploy_zone: planning.deploy_zone,
        camera_up: planning.camera_up,
    }
}

static RR_8_SEATS: [SeatRow; 8] = [
    rr_8_seat(0),
    rr_8_seat(1),
    rr_8_seat(2),
    rr_8_seat(3),
    rr_8_seat(4),
    rr_8_seat(5),
    rr_8_seat(6),
    rr_8_seat(7),
];

static FFA_4_WALLS_ALLOWED: [WallLayoutId; 2] = [WallLayoutId(7), WallLayoutId(8)];

static DUEL_WALLS_ALLOWED: [WallLayoutId; 5] = [
    WallLayoutId(1),
    WallLayoutId(2),
    WallLayoutId(3),
    WallLayoutId(4),
    WallLayoutId(5),
];

/// Indexed by the layout's number.
static LAYOUTS: [LayoutRow; 4] = [
    LayoutRow {
        id: LayoutId::Duel,
        name: "duel",
        arena_width: whole(2000),
        arena_height: whole(3500),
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
    LayoutRow {
        id: LayoutId::Ffa4,
        name: "ffa-4",
        arena_width: whole(4000),
        arena_height: whole(4000),
        seats: &FFA_4_SEATS,
        walls_allowed: &FFA_4_WALLS_ALLOWED,
        offered_in_lobby: true,
    },
    LayoutRow {
        id: LayoutId::Rr8,
        name: "rr-8",
        arena_width: whole(2000),
        arena_height: whole(3500),
        seats: &RR_8_SEATS,
        walls_allowed: &DUEL_WALLS_ALLOWED,
        offered_in_lobby: true,
    },
];

/// Wall layouts 1 to 5 (the duel arena) and 7 and 8 (`ffa-4`), in ascending
/// number.
static WALL_LAYOUTS: [WallLayoutRow; 7] = [
    WallLayoutRow {
        id: WallLayoutId(1),
        walls: &[wall(1000, 1750, 85, 165)],
    },
    WallLayoutRow {
        id: WallLayoutId(2),
        walls: &[wall(1000, 1050, 65, 125), wall(1000, 2450, 65, 125)],
    },
    WallLayoutRow {
        id: WallLayoutId(3),
        walls: &[
            wall(1000, 875, 105, 85),
            wall(1000, 1750, 105, 85),
            wall(1000, 2625, 105, 85),
        ],
    },
    WallLayoutRow {
        id: WallLayoutId(4),
        walls: &[wall(940, 1400, 40, 125), wall(1060, 2100, 40, 125)],
    },
    WallLayoutRow {
        id: WallLayoutId(5),
        walls: &[wall(1000, 700, 125, 65), wall(1000, 2800, 125, 65)],
    },
    WallLayoutRow {
        id: WallLayoutId(7),
        walls: &[wall(2000, 2000, 165, 165)],
    },
    WallLayoutRow {
        id: WallLayoutId(8),
        walls: &[
            wall(1500, 1500, 65, 65),
            wall(2500, 1500, 65, 65),
            wall(1500, 2500, 65, 65),
            wall(2500, 2500, 65, 65),
        ],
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
    fn from_number_knows_layouts_zero_to_three() {
        assert_eq!(LayoutId::from_number(0), Some(LayoutId::Duel));
        assert_eq!(LayoutId::from_number(1), Some(LayoutId::Test8));
        assert_eq!(LayoutId::from_number(2), Some(LayoutId::Ffa4));
        assert_eq!(LayoutId::from_number(3), Some(LayoutId::Rr8));
        assert_eq!(LayoutId::from_number(4), None);
        assert_eq!(LayoutId::from_number(255), None);
    }

    const ALL_LAYOUTS: [LayoutId; 4] = [
        LayoutId::Duel,
        LayoutId::Test8,
        LayoutId::Ffa4,
        LayoutId::Rr8,
    ];

    #[test]
    fn every_layout_is_its_own_row_with_its_number() {
        for (number, id) in (0u8..).zip(ALL_LAYOUTS) {
            assert_eq!(id as u8, number);
            assert_eq!(LayoutId::from_number(number), Some(id));
            assert_eq!(layout(id).id, id);
        }
    }

    /// Section 16.1: the row of `ffa-4` and its seat table.
    #[test]
    fn ffa_4_row_matches_section_16_1() {
        let row = layout(LayoutId::Ffa4);
        assert_eq!(row.name, "ffa-4");
        assert_eq!(row.arena_width, whole(4000));
        assert_eq!(row.arena_height, whole(4000));
        assert!(row.offered_in_lobby);
        assert_eq!(row.walls_allowed, [WallLayoutId(7), WallLayoutId(8)]);
        assert_eq!(row.seats.len(), 4);
        let expected = [
            (zone(875, 3125, 3125, 4000), Direction { x: 0, y: -1 }),
            (zone(0, 875, 875, 3125), Direction { x: 1, y: 0 }),
            (zone(875, 3125, 0, 875), Direction { x: 0, y: 1 }),
            (zone(3125, 4000, 875, 3125), Direction { x: -1, y: 0 }),
        ];
        for (number, (seat, (deploy_zone, camera_up))) in
            (0u8..).zip(row.seats.iter().zip(expected))
        {
            assert_eq!(seat.slot, Slot(number));
            assert_eq!(seat.team, TeamId(number), "a team of their own");
            assert_eq!(seat.deploy_zone, deploy_zone, "seat {number}");
            assert_eq!(seat.camera_up, camera_up, "seat {number}");
        }
    }

    /// The point `p` turned a quarter turn about (2,000, 2,000), the turn that
    /// takes slot 0's zone of `ffa-4` to slot 1's.
    fn quarter_turn(p: Vec2) -> Vec2 {
        Vec2 {
            x: whole(4000) - p.y,
            y: p.x,
        }
    }

    /// Section 16.1: "Every seat has the same view of the arena turned a
    /// quarter turn"; each zone is 2,250 long and 875 deep; a centre square
    /// of 2,250 x 2,250 and the corners belong to nobody; neighbours touch
    /// only at a corner point.
    #[test]
    fn ffa_4_seats_are_one_seat_turned_by_quarter_turns() {
        let seats = layout(LayoutId::Ffa4).seats;
        for (index, seat) in seats.iter().enumerate() {
            let next = &seats[(index + 1) % 4];
            let a = quarter_turn(seat.deploy_zone.min);
            let b = quarter_turn(seat.deploy_zone.max);
            let turned = Rect {
                min: Vec2 {
                    x: a.x.min(b.x),
                    y: a.y.min(b.y),
                },
                max: Vec2 {
                    x: a.x.max(b.x),
                    y: a.y.max(b.y),
                },
            };
            assert_eq!(turned, next.deploy_zone, "seat {index} turned");
            assert_eq!(
                (-seat.camera_up.y, seat.camera_up.x),
                (next.camera_up.x, next.camera_up.y),
                "the camera of seat {index} turned"
            );

            let width = seat.deploy_zone.max.x - seat.deploy_zone.min.x;
            let height = seat.deploy_zone.max.y - seat.deploy_zone.min.y;
            assert_eq!(
                (width.max(height), width.min(height)),
                (whole(2250), whole(875)),
                "seat {index}"
            );
            // The centre square, 875 to 3,125 both ways, is outside the zone.
            let overlaps_centre = seat.deploy_zone.min.x < whole(3125)
                && seat.deploy_zone.max.x > whole(875)
                && seat.deploy_zone.min.y < whole(3125)
                && seat.deploy_zone.max.y > whole(875);
            assert!(!overlaps_centre, "seat {index} reaches the centre square");
            // The camera looks from the zone towards the centre.
            let centre_x = (seat.deploy_zone.min.x + seat.deploy_zone.max.x).raw() / 2;
            let centre_y = (seat.deploy_zone.min.y + seat.deploy_zone.max.y).raw() / 2;
            let towards = (
                (whole(2000).raw() - centre_x).signum(),
                (whole(2000).raw() - centre_y).signum(),
            );
            assert_eq!(
                towards,
                (i32::from(seat.camera_up.x), i32::from(seat.camera_up.y)),
                "seat {index}"
            );
            // Neighbours share no area: at most a corner point.
            let shared_x = seat.deploy_zone.max.x.min(next.deploy_zone.max.x)
                - seat.deploy_zone.min.x.max(next.deploy_zone.min.x);
            let shared_y = seat.deploy_zone.max.y.min(next.deploy_zone.max.y)
                - seat.deploy_zone.min.y.max(next.deploy_zone.min.y);
            assert_eq!((shared_x, shared_y), (Fx::ZERO, Fx::ZERO), "seat {index}");
        }
    }

    /// Section 16.1: each board of `rr-8` is the duel arena; every player is
    /// a team of their own and plans in the frame of the duel's slot 0, with
    /// the deploy zone x 0 to 1,000, y 0 to 3,500; the walls are the duel's.
    #[test]
    fn rr_8_row_matches_section_16_1() {
        let row = layout(LayoutId::Rr8);
        let duel = layout(LayoutId::Duel);
        assert_eq!(row.name, "rr-8");
        assert_eq!(row.arena_width, whole(2000));
        assert_eq!(row.arena_height, whole(3500));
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
        assert_eq!(row.seats.len(), 8);
        for (number, seat) in (0u8..).zip(row.seats) {
            assert_eq!(seat.slot, Slot(number));
            assert_eq!(seat.team, TeamId(number), "team = slot");
            assert_eq!(seat.deploy_zone, zone(0, 1000, 0, 3500), "seat {number}");
            assert_eq!(seat.camera_up, duel.seats[0].camera_up, "seat {number}");
        }
    }

    /// Section 16.1: "The duel's wall layouts are each the same after a half
    /// turn about the arena's centre".
    #[test]
    fn the_duels_wall_layouts_are_the_same_after_a_half_turn() {
        for id in layout(LayoutId::Rr8).walls_allowed {
            let walls = wall_layout(*id).unwrap().walls;
            for one in walls {
                let turned = Wall {
                    centre: Vec2 {
                        x: whole(2000) - one.centre.x,
                        y: whole(3500) - one.centre.y,
                    },
                    ..*one
                };
                assert!(walls.contains(&turned), "wall layout {id:?}");
            }
        }
    }

    /// Section 16.1: wall layouts 7 and 8 are "each the same after a quarter
    /// turn about the centre (2,000, 2,000)".
    #[test]
    fn the_wall_layouts_of_ffa_4_are_the_same_after_a_quarter_turn() {
        for id in layout(LayoutId::Ffa4).walls_allowed {
            let walls = wall_layout(*id).unwrap().walls;
            for one in walls {
                let turned = Wall {
                    centre: quarter_turn(one.centre),
                    half_width: one.half_height,
                    half_height: one.half_width,
                };
                assert!(walls.contains(&turned), "wall layout {id:?}");
            }
        }
    }

    /// Section 16.1: on `ffa-4` no blocked rectangle touches a deploy zone.
    #[test]
    fn no_blocked_rectangle_of_ffa_4_touches_a_deploy_zone() {
        let row = layout(LayoutId::Ffa4);
        let growth = whole(15);
        for id in row.walls_allowed {
            for one in wall_layout(*id).unwrap().walls {
                for seat in row.seats {
                    let zone = seat.deploy_zone;
                    let apart = one.centre.x + one.half_width + growth < zone.min.x
                        || one.centre.x - one.half_width - growth > zone.max.x
                        || one.centre.y + one.half_height + growth < zone.min.y
                        || one.centre.y - one.half_height - growth > zone.max.y;
                    assert!(apart, "wall layout {id:?}, seat {:?}", seat.slot);
                }
            }
        }
    }

    /// R16.1: what each layout allows; none allows "no walls" as a wall
    /// layout, 6 (random) or a number past the table.
    #[test]
    fn r16_1_allows_walls_follows_the_table() {
        let allowed: [(LayoutId, &[u8]); 4] = [
            (LayoutId::Duel, &[1, 2, 3, 4, 5]),
            (LayoutId::Test8, &[]),
            (LayoutId::Ffa4, &[7, 8]),
            (LayoutId::Rr8, &[1, 2, 3, 4, 5]),
        ];
        for (id, numbers) in allowed {
            for number in 0..=u8::MAX {
                assert_eq!(
                    layout(id).allows_walls(WallLayoutId(number)),
                    numbers.contains(&number),
                    "{id:?}, wall layout {number}"
                );
            }
            // Ascending, and every allowed number is a wall layout.
            let row = layout(id).walls_allowed;
            assert!(row.windows(2).all(|pair| pair[0] < pair[1]), "{id:?}");
            assert!(row.iter().all(|id| wall_layout(*id).is_some()), "{id:?}");
        }
    }

    /// R16.1: "the item v % k of the layout's allowed wall layouts in
    /// ascending number"; for the duel that is R7.10's 1 + (v % 5).
    #[test]
    fn r16_1_random_wall_layout_is_item_v_mod_k() {
        let values = [
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            4_999,
            u64::MAX - 1,
            u64::MAX,
        ];
        for v in values {
            let r7_10 = WallLayoutId(1 + u8::try_from(v % 5).unwrap());
            assert_eq!(layout(LayoutId::Duel).random_wall_layout(v), r7_10);
            assert_eq!(layout(LayoutId::Rr8).random_wall_layout(v), r7_10);
            let of_ffa_4 = if v % 2 == 0 { 7 } else { 8 };
            assert_eq!(
                layout(LayoutId::Ffa4).random_wall_layout(v),
                WallLayoutId(of_ffa_4)
            );
            // A layout that allows none has no walls.
            assert_eq!(
                layout(LayoutId::Test8).random_wall_layout(v),
                WallLayoutId::NONE
            );
        }
    }

    #[test]
    fn duel_row_matches_section_12_5() {
        let row = layout(LayoutId::Duel);
        assert_eq!(row.id, LayoutId::Duel);
        assert_eq!(row.name, "duel");
        assert_eq!(row.arena_width, whole(2000));
        assert_eq!(row.arena_height, whole(3500));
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
            (0, 0, zone(0, 1000, 0, 3500), Direction { x: 1, y: 0 }),
            (1, 1, zone(1000, 2000, 0, 3500), Direction { x: -1, y: 0 }),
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
            (1, vec![wall(1000, 1750, 85, 165)]),
            (
                2,
                vec![wall(1000, 1050, 65, 125), wall(1000, 2450, 65, 125)],
            ),
            (
                3,
                vec![
                    wall(1000, 875, 105, 85),
                    wall(1000, 1750, 105, 85),
                    wall(1000, 2625, 105, 85),
                ],
            ),
            (4, vec![wall(940, 1400, 40, 125), wall(1060, 2100, 40, 125)]),
            (5, vec![wall(1000, 700, 125, 65), wall(1000, 2800, 125, 65)]),
        ];
        for (number, walls) in expected {
            let row = wall_layout(WallLayoutId(number)).expect("wall layout 1 to 5 exists");
            assert_eq!(row.id, WallLayoutId(number));
            assert_eq!(row.walls, walls.as_slice(), "wall layout {number}");
        }
    }

    #[test]
    fn wall_layouts_7_and_8_match_section_16_1() {
        let expected: [(u8, Vec<Wall>); 2] = [
            (7, vec![wall(2000, 2000, 165, 165)]),
            (
                8,
                vec![
                    wall(1500, 1500, 65, 65),
                    wall(2500, 1500, 65, 65),
                    wall(1500, 2500, 65, 65),
                    wall(2500, 2500, 65, 65),
                ],
            ),
        ];
        assert_eq!(WallLayoutId::MAX, 8);
        for (number, walls) in expected {
            let row = wall_layout(WallLayoutId(number)).expect("wall layouts 7 and 8 exist");
            assert_eq!(row.id, WallLayoutId(number));
            assert_eq!(row.walls, walls.as_slice(), "wall layout {number}");
        }
    }

    #[test]
    fn wall_layout_is_none_for_zero_six_and_above_eight() {
        assert!(wall_layout(WallLayoutId(0)).is_none());
        assert!(wall_layout(WallLayoutId::NONE).is_none());
        assert!(wall_layout(WallLayoutId(6)).is_none(), "6 is random");
        assert!(wall_layout(WallLayoutId(9)).is_none());
        assert!(wall_layout(WallLayoutId(255)).is_none());
    }

    #[test]
    fn blocked_rectangles_are_at_least_40_apart_and_40_from_the_edge() {
        let growth = whole(15);
        let forty = whole(40);
        let pairs = ALL_LAYOUTS.iter().flat_map(|id| {
            layout(*id)
                .walls_allowed
                .iter()
                .map(|walls| (layout(*id), walls.0))
        });
        let mut checked = 0;
        for (arena, number) in pairs {
            checked += 1;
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
        // The duel's five, the two of `ffa-4`, the five of `rr-8`.
        assert_eq!(checked, 12);
    }
}
