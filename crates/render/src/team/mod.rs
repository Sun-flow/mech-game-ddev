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
//!
//! A team is a colour and a pattern and nothing else: there is no separate
//! team marker on top of units (section 12.6).

mod rows;

pub use rows::pattern_mesh;
pub use rows::pattern_proportions;
pub use rows::team;
pub use rows::team_table;

use crate::look::Rgb;

/// The number of team entries: one per possible seat (R7.1).
pub const TEAM_ENTRY_COUNT: usize = 8;

/// The patterns of section 12.6, in the order of the table's rows.
///
/// A pattern is fixed to its unit and turns with it, so the eight differ by
/// what is drawn and never only by the direction of their lines. What each
/// measures is in [`PatternProportions`]; r is the unit's radius.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Pattern {
    /// Solid: no ink (entry 1).
    Solid,
    /// Stripes: parallel lines (entry 2).
    Stripes,
    /// Dots: discs on a square grid, one at the centre (entry 3).
    Dots,
    /// One band: a single band through the centre (entry 4).
    OneBand,
    /// Cross-hatch: two sets of parallel lines at right angles (entry 5).
    CrossHatch,
    /// Half: the half of the shape on one side of a line through the centre,
    /// in ink (entry 6).
    Half,
    /// Quarters: the two opposite quarters of the shape that two lines at
    /// right angles through the centre cut off, in ink (entry 7).
    Quarters,
    /// Rings: two circles about the centre (entry 8).
    Rings,
}

impl Pattern {
    /// Every pattern in the order of the rows of section 12.6.
    pub const ALL: [Pattern; TEAM_ENTRY_COUNT] = [
        Pattern::Solid,
        Pattern::Stripes,
        Pattern::Dots,
        Pattern::OneBand,
        Pattern::CrossHatch,
        Pattern::Half,
        Pattern::Quarters,
        Pattern::Rings,
    ];
}

/// Section 12.6, "How they are used": the measures of the patterns and of
/// the rim. Lengths given "in r" are fractions of the unit's radius, so a
/// pattern scales with its unit and never extends beyond it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PatternProportions {
    /// The width of a pattern's lines, in r: 1/5.
    pub line_width: f32,
    /// The same with the Team patterns setting on "bold", in r: 2/5.
    pub line_width_bold: f32,
    /// A line that would be thinner than this many pixels is drawn this
    /// wide: 1.
    pub line_min_px: f32,
    /// Stripes: the distance between neighbouring lines, in r: 1/2.
    pub stripe_spacing: f32,
    /// Dots: the radius of a disc, in r: 4/25.
    pub dot_radius: f32,
    /// Dots: the distance between neighbouring discs of the square grid, in
    /// r: 1/2. One disc is at the centre.
    pub dot_spacing: f32,
    /// One band: its width, in r: 1/2.
    pub band_width: f32,
    /// Cross-hatch: the distance between neighbouring lines of one set, in
    /// r: 3/4.
    pub cross_hatch_spacing: f32,
    /// Rings: the radii of the two circles, in r: 7/20 and 3/4.
    pub ring_radii: [f32; 2],
    /// The rim: a band in the team's colour just inside the shape's edge, on
    /// which the pattern is not drawn, so the outline of a thin shape stays
    /// whole. Its width, in r: 1/10. Its geometry is
    /// [`crate::look::rim_mesh`], and what it encloses, where the pattern
    /// is drawn, [`crate::look::inside_rim_mesh`].
    pub rim_width: f32,
    /// The rim is never less than this many pixels wide: 1.
    pub rim_min_px: f32,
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
