//! Layouts, deploy zones and walls (SPECS.md section 12.5).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 4 fills them"
)]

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
        todo!()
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
    /// The arena's width.
    pub arena_width: Fx,
    /// The arena's height.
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
    todo!()
}

/// The row of wall layout `id`, or `None` when `id` is not 1 to 5 (0 means
/// no walls).
pub fn wall_layout(id: WallLayoutId) -> Option<&'static WallLayoutRow> {
    todo!()
}
