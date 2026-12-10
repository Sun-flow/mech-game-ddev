//! The rows of the team table and the geometry made from them (SPECS.md
//! section 12.6).
//!
//! Owned by package 11, which fills in every body in this file and adds the
//! tests that compare the rows with section 12.6 and compute the contrasts
//! of section 12.12.

use settings::TeamPatterns;

use super::{Pattern, PatternProportions, TEAM_ENTRY_COUNT, TeamRow};
use crate::look::{Rgb, Triangle};
use crate::mesh::{at_least_px, circle, push_annulus, push_fan};

/// Section 12.6, entries 1 to 8.
static TEAM_TABLE: [TeamRow; TEAM_ENTRY_COUNT] = [
    entry(1, 0xE69F00, Pattern::Solid),
    entry(2, 0x56B4E9, Pattern::Stripes),
    entry(3, 0x009E73, Pattern::Dots),
    entry(4, 0xF0E442, Pattern::OneBand),
    entry(5, 0x3D7FE0, Pattern::CrossHatch),
    entry(6, 0xD55E00, Pattern::Half),
    entry(7, 0xCC79A7, Pattern::Quarters),
    entry(8, 0xBBBBBB, Pattern::Rings),
];

const fn entry(number: u8, colour: u32, pattern: Pattern) -> TeamRow {
    TeamRow {
        number,
        colour: Rgb::hex(colour),
        pattern,
    }
}

/// Section 12.6, "How they are used".
static PATTERN_PROPORTIONS: PatternProportions = PatternProportions {
    line_width: 1.0 / 5.0,
    line_width_bold: 2.0 / 5.0,
    line_min_px: 1.0,
    stripe_spacing: 1.0 / 2.0,
    dot_radius: 4.0 / 25.0,
    dot_spacing: 1.0 / 2.0,
    band_width: 1.0 / 2.0,
    cross_hatch_spacing: 3.0 / 4.0,
    ring_radii: [7.0 / 20.0, 3.0 / 4.0],
    rim_width: 1.0 / 10.0,
    rim_min_px: 1.0,
};

/// The corners of a dot of the dots pattern: a dot is a sixth of a unit's
/// radius across, so fewer corners than a unit's circle look as round.
const DOT_CORNERS: usize = 16;

/// The row of entry `number`, or `None` when it is not 1 to 8. The number
/// comes from a message (a seat's `colour`), so this never panics (R5.5); an
/// empty seat has entry 0 and no row.
pub fn team(number: u8) -> Option<&'static TeamRow> {
    let index = usize::from(number.checked_sub(1)?);
    TEAM_TABLE.get(index)
}

/// The whole table, in the order of section 12.6: `team_table()[n - 1]` is
/// the row of entry `n`.
pub fn team_table() -> &'static [TeamRow; TEAM_ENTRY_COUNT] {
    &TEAM_TABLE
}

/// The measures of the patterns and of the rim (section 12.6, "How they are
/// used").
pub fn pattern_proportions() -> &'static PatternProportions {
    &PATTERN_PROPORTIONS
}

/// The ink of `pattern` as triangles inside the square from (-1, -1) to
/// (1, 1): what is painted, in the ink colour, over a shape filled with the
/// team's colour. With 1 as the radius, it has the measures of
/// [`pattern_proportions`]: its lines are 1/5 wide, and 2/5 with the Team
/// patterns setting on "bold" (section 12.6).
///
/// `radius_px` is how many pixels 1 of the mesh covers on the screen: on a
/// unit, its radius in pixels at the current zoom; on a swatch, which is
/// the mesh's square, half its side in pixels. Section 12.6: "a line that
/// would be thinner than one pixel is drawn one pixel wide", so a line is
/// 1 / `radius_px` wide where that is more than 1/5 (2/5 bold). A line is
/// never wider than the space between its centre and the next one's: on a
/// unit so small that one-pixel lines would overlap, neighbouring lines meet
/// halfway (stripes then fill the square, and the two rings meet between
/// their radii). `radius_px` that is not a positive, finite number sets no
/// minimum. The solid pattern has no ink.
///
/// The mesh is in the unit's own frame, the frame of
/// [`crate::look::kind_mesh`]: the unit faces along +x, and y grows
/// downward. Stripes, the band and the lines of cross-hatch and quarters run
/// at 45 degrees to the facing; the ink half is the unit's left, the side of
/// negative y; the ink quarters are the front and the back ones, about the x
/// axis.
///
/// The renderer draws it inside a unit's shape, scaled with the unit and
/// turned with it, clipped to [`crate::look::inside_rim_mesh`] so it is not
/// drawn on the rim. `ui` paints a team swatch from the same mesh, clipped
/// to the swatch and turned as on a unit that faces up the screen, so a
/// changed row changes both (UI9).
///
/// As in [`crate::look::kind_mesh`], the triangles do not overlap and each
/// is wound so that (b - a) x (c - a) > 0. "Lines" are the lines of stripes
/// and cross-hatch and the circles of rings; the band's width and the dots'
/// size are given as measures of their own, so bold and the one-pixel
/// minimum leave them, and the filled half and quarters, as they are.
/// Stripes and cross-hatch have a line through the centre, and the dots'
/// grid runs along and across the facing, as in the mockups.
pub fn pattern_mesh(pattern: Pattern, weight: TeamPatterns, radius_px: f32) -> Vec<Triangle> {
    let p = &PATTERN_PROPORTIONS;
    let line_width = match weight {
        TeamPatterns::Normal => p.line_width,
        TeamPatterns::Bold => p.line_width_bold,
    };
    ink(
        pattern,
        at_least_px(line_width, p.line_min_px, radius_px),
        p,
    )
}

/// The ink of `pattern` with lines `line_width` wide, in r, or as wide as
/// the space between neighbouring lines' centres if that is less.
fn ink(pattern: Pattern, line_width: f32, p: &PatternProportions) -> Vec<Triangle> {
    // The half-width of lines whose centres are `spacing` apart.
    let half_line = |spacing: f32| (line_width / 2.0).min(spacing / 2.0);
    let mut mesh = Vec::new();
    match pattern {
        Pattern::Solid => {}
        Pattern::Stripes => {
            let half = half_line(p.stripe_spacing);
            for centre in line_centres(p.stripe_spacing, half) {
                push_piece(&mut mesh, &[Strip::across(centre, half)]);
            }
        }
        Pattern::OneBand => {
            push_piece(&mut mesh, &[Strip::across(0.0, p.band_width / 2.0)]);
        }
        Pattern::CrossHatch => {
            let half = half_line(p.cross_hatch_spacing);
            push_cross_hatch(&mut mesh, p.cross_hatch_spacing, half);
        }
        Pattern::Dots => push_dots(&mut mesh, p.dot_spacing, p.dot_radius),
        // The unit's left: y from -1 to 0.
        Pattern::Half => push_piece(&mut mesh, &[Strip::new([0.0, 1.0], -1.0, 0.0)]),
        Pattern::Quarters => {
            // The front quarter, where |y| < x, and the back one, where
            // |y| < -x: each between the two diagonals through the centre.
            let h = std::f32::consts::FRAC_1_SQRT_2;
            for (from, to) in [(0.0, BEYOND), (-BEYOND, 0.0)] {
                push_piece(
                    &mut mesh,
                    &[Strip::new([h, -h], from, to), Strip::new([h, h], from, to)],
                );
            }
        }
        Pattern::Rings => {
            let [inner, outer] = p.ring_radii;
            let half = half_line(outer - inner);
            for radius in p.ring_radii {
                push_annulus(&mut mesh, radius - half, radius + half);
            }
        }
    }
    mesh
}

/// The centres of parallel lines `spacing` apart, one through the centre,
/// as far out as a line of half-width `half` still reaches into the square
/// (whose corners are √2 from the centre).
fn line_centres(spacing: f32, half: f32) -> Vec<f32> {
    let reach = std::f32::consts::SQRT_2 + half;
    let count = (reach / spacing) as i32;
    (-count..=count).map(|k| k as f32 * spacing).collect()
}

/// Farther from the centre, along any direction, than any corner of the
/// square.
const BEYOND: f32 = 2.0;

/// Cross-hatch: the lines along one diagonal whole, and those along the
/// other in pieces between them, so no point is inked twice.
fn push_cross_hatch(mesh: &mut Vec<Triangle>, spacing: f32, half: f32) {
    let centres = line_centres(spacing, half);
    for &centre in &centres {
        push_piece(mesh, &[Strip::across(centre, half)]);
    }
    let mut gaps = Vec::with_capacity(centres.len() + 1);
    let mut from = -BEYOND;
    for &centre in &centres {
        gaps.push((from, centre - half));
        from = centre + half;
    }
    gaps.push((from, BEYOND));
    let h = std::f32::consts::FRAC_1_SQRT_2;
    for &centre in &centres {
        for &(from, to) in &gaps {
            let gap = Strip::new([h, -h], from, to);
            push_piece(mesh, &[Strip::along(centre, half), gap]);
        }
    }
}

/// Dots: discs on a square grid along and across the facing, one at the
/// centre, each cut to the square.
fn push_dots(mesh: &mut Vec<Triangle>, spacing: f32, radius: f32) {
    let count = ((1.0 + radius) / spacing) as i32;
    for i in -count..=count {
        for j in -count..=count {
            let centre = [i as f32 * spacing, j as f32 * spacing];
            push_clipped(mesh, &circle(centre, radius, DOT_CORNERS), &[]);
        }
    }
}

/// The points p with `from` <= p · `normal` <= `to`.
#[derive(Clone, Copy, Debug)]
struct Strip {
    normal: [f32; 2],
    from: f32,
    to: f32,
}

impl Strip {
    fn new(normal: [f32; 2], from: f32, to: f32) -> Strip {
        Strip { normal, from, to }
    }

    /// A strip of half-width `half` about the line `centre` from the centre
    /// that runs along the diagonal (1, 1), measured along (1, -1) / √2.
    fn across(centre: f32, half: f32) -> Strip {
        let h = std::f32::consts::FRAC_1_SQRT_2;
        Strip::new([h, -h], centre - half, centre + half)
    }

    /// The same about a line along the other diagonal, (1, -1), measured
    /// along (1, 1) / √2.
    fn along(centre: f32, half: f32) -> Strip {
        let h = std::f32::consts::FRAC_1_SQRT_2;
        Strip::new([h, h], centre - half, centre + half)
    }
}

/// Cuts a convex outline to the half-plane p · `normal` <= `limit`
/// (Sutherland and Hodgman).
fn cut(outline: &[[f32; 2]], normal: [f32; 2], limit: f32) -> Vec<[f32; 2]> {
    let side = |p: [f32; 2]| p[0] * normal[0] + p[1] * normal[1] - limit;
    let mut kept = Vec::with_capacity(outline.len() + 1);
    for (k, &a) in outline.iter().enumerate() {
        let b = outline[(k + 1) % outline.len()];
        let (sa, sb) = (side(a), side(b));
        if sa <= 0.0 {
            kept.push(a);
        }
        if (sa < 0.0 && sb > 0.0) || (sa > 0.0 && sb < 0.0) {
            let t = sa / (sa - sb);
            kept.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    kept
}

/// The square from (-1, -1) to (1, 1), wound like every outline here.
const SQUARE: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// A convex outline cut to the square and to every strip.
fn clip(outline: &[[f32; 2]], strips: &[Strip]) -> Vec<[f32; 2]> {
    let mut kept = outline.to_vec();
    for strip in strips {
        let [x, y] = strip.normal;
        kept = cut(&kept, [x, y], strip.to);
        kept = cut(&kept, [-x, -y], -strip.from);
    }
    for normal in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        kept = cut(&kept, normal, 1.0);
    }
    kept
}

/// The part of the square inside every strip, if it has any area.
fn push_piece(mesh: &mut Vec<Triangle>, strips: &[Strip]) {
    push_clipped(mesh, &SQUARE, strips);
}

/// A convex outline cut to the square and the strips, if anything is left.
fn push_clipped(mesh: &mut Vec<Triangle>, outline: &[[f32; 2]], strips: &[Strip]) {
    let kept = clip(outline, strips);
    let doubled_area: f32 = (0..kept.len())
        .map(|k| {
            let (a, b) = (kept[k], kept[(k + 1) % kept.len()]);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum();
    if kept.len() >= 3 && doubled_area > 1e-6 {
        push_fan(mesh, &kept);
    }
}
