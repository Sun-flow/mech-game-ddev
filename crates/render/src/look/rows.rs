//! The rows of the look table and the geometry made from them (SPECS.md
//! section 12.9).
//!
//! Owned by package 11, which fills in every body in this file and adds the
//! tests that compare the rows with section 12.9 and the colours with
//! section 12.12.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 11 fills them"
)]

use sim::UnitKind;

use super::{LookRow, Proportions, Triangle, WorldColours};

/// The row of `kind`.
pub fn look(kind: UnitKind) -> &'static LookRow {
    todo!()
}

/// The whole table, in the order of section 12.9, which is the order of the
/// kinds' numbers: `look_table()[kind as usize]` is the row of `kind`.
pub fn look_table() -> &'static [LookRow; UnitKind::COUNT] {
    todo!()
}

/// The proportions and times of section 12.9.
pub fn proportions() -> &'static Proportions {
    todo!()
}

/// The colours of the world (sections 12.6, 12.9 and 12.12).
pub fn world_colours() -> &'static WorldColours {
    todo!()
}

/// The shape of `kind` as triangles inside the circle of radius 1 about the
/// origin, facing along +x; a round edge is a polygon fine enough to look
/// round. The renderer scales it by the kind's radius and turns it to the
/// unit's facing, and the team's pattern with it
/// ([`crate::team::pattern_mesh`] is in the same frame); `ui` scales it to
/// an icon. Both paint this and nothing else for a kind, so a changed row
/// changes both (UI9).
pub fn kind_mesh(kind: UnitKind) -> Vec<Triangle> {
    todo!()
}
