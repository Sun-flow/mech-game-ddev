//! Distance fields and line of sight (SPECS.md sections 8.2 and 8.3).
//!
//! Owned by package 13, which fills in every body in this folder. The field
//! itself is part of the battle state ([`crate::state::DistanceField`]).

mod distance;
mod sight;

pub use distance::{
    CellIndex, FieldSize, UNREACHABLE, blocked_rect, blocking_wall, build_fields, cell_centre,
    cell_of, field_cell, field_of, field_size, follow_field, is_blocked, rebuild_field,
};
pub use sight::{grown_wall, has_line_of_sight, point_in_rect, segment_touches_rect};
