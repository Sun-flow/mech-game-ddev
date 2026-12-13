//! Distance fields and line of sight (SPECS.md sections 8.2 and 8.3).
//!
//! The field itself is part of the battle state
//! ([`crate::state::DistanceField`]).

mod distance;
mod sight;

pub use distance::{
    UNREACHABLE, blocked_rect, build_fields, cell_of, field_of, field_size, is_blocked,
    rebuild_field,
};
pub(crate) use distance::{blocking_wall, field_cell, follow_field};
pub(crate) use sight::{has_line_of_sight, segment_touches_rect};
