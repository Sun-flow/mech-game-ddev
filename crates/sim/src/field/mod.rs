//! Distance fields and line of sight (SPECS.md sections 8.2 and 8.3).
//!
//! The field itself is part of the battle state
//! ([`crate::state::DistanceField`]).

mod cells;
mod distance;
mod sight;

pub use cells::FieldCells;
pub use distance::UNREACHABLE;
pub use distance::blocked_rect;
pub(crate) use distance::blocking_wall;
pub use distance::build_fields;
pub use distance::cell_of;
pub(crate) use distance::field_cell;
pub use distance::field_of;
pub use distance::field_size;
pub(crate) use distance::follow_field;
pub use distance::is_blocked;
pub use distance::rebuild_field;
pub use distance::work_out_field;
pub(crate) use sight::grown_wall;
pub(crate) use sight::has_line_of_sight;
pub(crate) use sight::point_in_rect;
pub(crate) use sight::segment_touches_rect;
