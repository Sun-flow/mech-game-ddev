//! The rows of the team table and the geometry made from them (SPECS.md
//! section 12.6).
//!
//! Owned by package 11, which fills in every body in this file and adds the
//! tests that compare the rows with section 12.6 and compute the contrasts
//! of section 12.12.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 11 fills them"
)]

use settings::TeamPatterns;

use super::{Pattern, PatternProportions, TEAM_ENTRY_COUNT, TeamRow};
use crate::look::Triangle;

/// The row of entry `number`, or `None` when it is not 1 to 8. The number
/// comes from a message (a seat's `colour`), so this never panics (R5.5); an
/// empty seat has entry 0 and no row.
pub fn team(number: u8) -> Option<&'static TeamRow> {
    todo!()
}

/// The whole table, in the order of section 12.6: `team_table()[n - 1]` is
/// the row of entry `n`.
pub fn team_table() -> &'static [TeamRow; TEAM_ENTRY_COUNT] {
    todo!()
}

/// The measures of the patterns and of the rim (section 12.6, "How they are
/// used").
pub fn pattern_proportions() -> &'static PatternProportions {
    todo!()
}

/// The ink of `pattern` as triangles inside the square from (-1, -1) to
/// (1, 1): what is painted, in the ink colour, over a shape filled with the
/// team's colour. With 1 as the radius, it has the measures of
/// [`pattern_proportions`]: its lines are 1/5 wide, and 2/5 with the Team
/// patterns setting on "bold" (section 12.6). The solid pattern has no ink.
///
/// The mesh is in the unit's own frame, the frame of
/// [`crate::look::kind_mesh`]: the unit faces along +x, and y grows
/// downward. Stripes, the band and the lines of cross-hatch and quarters run
/// at 45 degrees to the facing; the ink half is the unit's left, the side of
/// negative y; the ink quarters are the front and the back ones, about the x
/// axis.
///
/// The renderer draws it inside a unit's shape, scaled with the unit and
/// turned with it, and not on the rim. `ui` paints a team swatch from the
/// same mesh, clipped to the swatch and turned as on a unit that faces up
/// the screen, so a changed row changes both (UI9).
pub fn pattern_mesh(pattern: Pattern, weight: TeamPatterns) -> Vec<Triangle> {
    todo!()
}
