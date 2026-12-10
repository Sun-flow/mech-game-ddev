//! Scale and layout (SPECS.md section 10.13, W10): points, the interface
//! scale setting, and the helpers by which a screen keeps every control
//! visible from 75% to 200%.
//!
//! Owned by package 12, which writes the rest of this file. The measures
//! below belong to the interface: they are numbers section 10 gives for the
//! match screens, kept once so that the screens which share them agree.

/// Section 10.1, "Bars": the height of the top bar of a match screen and of
/// its bottom row (the Build toolbar, the Battle status row), in points.
/// Each is one line high; the arena view takes everything between them that
/// a docked panel does not.
pub const MATCH_BAR_HEIGHT_POINTS: f32 = 40.0;

/// Section 10.5: the width of the stripe down the left edge of a shop item,
/// in its tier's colour, in points.
pub const TIER_STRIPE_WIDTH_POINTS: f32 = 4.0;

/// Section 10.7, "Damage this round": the gap between two segments of a
/// bar, in points.
pub const CHART_SEGMENT_GAP_POINTS: f32 = 2.0;

/// Section 10.7, "Damage this round": how many rows show before the list
/// scrolls.
pub const DAMAGE_CHART_ROWS_SHOWN: usize = 8;
