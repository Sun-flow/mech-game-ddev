//! The team table (SPECS.md section 12.6): eight entries, one per possible
//! seat, each a colour and a pattern, so teams never differ by colour alone
//! (W4, UN14).
//!
//! This file belongs to the interface: the types of the table. Its rows, and
//! the geometry made from them, are in `rows.rs`, owned by package 11.
//!
//! The entries' names ("Orange", "Sky blue", ...) are player-facing text and
//! live in the `ui` text table (section 5.5), not here. The "Contrast"
//! column is not stored: package 11's test computes it.

mod rows;

pub use rows::{pattern_mesh, team, team_table};

use crate::look::Rgb;

/// The number of team entries: one per possible seat (R7.1).
pub const TEAM_ENTRY_COUNT: usize = 8;

/// The patterns of section 12.6, in the order of the table's rows.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Pattern {
    /// Solid: no ink (entry 1).
    Solid,
    /// Diagonal stripes (entry 2).
    DiagonalStripes,
    /// Dots (entry 3).
    Dots,
    /// Horizontal stripes (entry 4).
    HorizontalStripes,
    /// Cross-hatch (entry 5).
    CrossHatch,
    /// Vertical stripes (entry 6).
    VerticalStripes,
    /// Checks (entry 7).
    Checks,
    /// Rings (entry 8).
    Rings,
}

impl Pattern {
    /// Every pattern in the order of the rows of section 12.6.
    pub const ALL: [Pattern; TEAM_ENTRY_COUNT] = [
        Pattern::Solid,
        Pattern::DiagonalStripes,
        Pattern::Dots,
        Pattern::HorizontalStripes,
        Pattern::CrossHatch,
        Pattern::VerticalStripes,
        Pattern::Checks,
        Pattern::Rings,
    ];
}

/// One row of the team table: the columns Number, Colour and Pattern of
/// section 12.6.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TeamRow {
    /// The entry's number, 1 to 8: the `colour` of a seat in messages.
    pub number: u8,
    /// The colour a unit's shape is filled with and a projectile is tinted
    /// with. Text is never drawn on it (R11.3).
    pub colour: Rgb,
    /// The pattern drawn inside the shape, in the ink colour.
    pub pattern: Pattern,
}
