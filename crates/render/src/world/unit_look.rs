//! How a unit looks: its kind's shape filled in its team's colour, and the
//! team's pattern in ink clipped to what the rim encloses, both turned to
//! the unit's facing (sections 12.6 and 12.9).
//!
//! The pattern depends on the unit's size in pixels only where a line or
//! the rim would be thinner than a pixel, so the clipped pattern of a kind
//! is computed once per pattern, weight and size class and reused.

use std::collections::HashMap;

use settings::TeamPatterns;
use sim::{Slot, UnitKind};

use super::canvas::{Canvas, Placement, Rgba};
use super::clip::clip_mesh;
use crate::look::{
    Rgb, Triangle, inside_rim_mesh, kind_edges, kind_mesh, look, proportions, world_colours,
};
use crate::team::{Pattern, pattern_mesh, pattern_proportions, team};

/// Sizes are kept in steps of a quarter of a pixel.
const STEPS_PER_PIXEL: f32 = 4.0;

/// Kept patterns beyond this many are all dropped and made again as needed.
const MAX_KEPT: usize = 512;

/// What one clipped pattern is kept under.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct InkKey {
    kind: UnitKind,
    pattern: Pattern,
    weight: TeamPatterns,
    /// The unit's radius in steps of [`STEPS_PER_PIXEL`].
    size_steps: u32,
}

/// The shapes and clipped patterns of units, kept between frames.
pub(super) struct UnitLooks {
    /// The shape of each kind, in the order of the kinds' numbers.
    fills: Vec<Vec<Triangle>>,
    /// The edges of each kind's shape, in the same order.
    edges: Vec<Vec<Vec<[f32; 2]>>>,
    inks: HashMap<InkKey, Vec<Triangle>>,
}

impl Default for UnitLooks {
    fn default() -> UnitLooks {
        UnitLooks {
            // Every kind a unit of a battle can be, the Thrall too (R21.13).
            fills: UnitKind::EVERY
                .iter()
                .map(|kind| kind_mesh(*kind))
                .collect(),
            edges: UnitKind::EVERY
                .iter()
                .map(|kind| kind_edges(*kind))
                .collect(),
            inks: HashMap::new(),
        }
    }
}

impl UnitLooks {
    /// The shape of `kind` in its own frame (section 12.9).
    fn fill(&self, kind: UnitKind) -> &[Triangle] {
        &self.fills[kind as usize]
    }

    /// The edges of `kind`'s shape as closed loops in its own frame, the
    /// outside edge first.
    pub(super) fn edges(&self, kind: UnitKind) -> &[Vec<[f32; 2]>] {
        &self.edges[kind as usize]
    }

    /// The ink of `pattern` on a unit of `kind` `radius_px` pixels in
    /// radius, clipped to what the rim encloses, in the unit's own frame.
    fn ink(
        &mut self,
        kind: UnitKind,
        pattern: Pattern,
        weight: TeamPatterns,
        radius_px: f32,
    ) -> &[Triangle] {
        let size_steps = size_steps(radius_px);
        let key = InkKey {
            kind,
            pattern,
            weight,
            size_steps,
        };
        if !self.inks.contains_key(&key) && self.inks.len() >= MAX_KEPT {
            self.inks.clear();
        }
        self.inks.entry(key).or_insert_with(|| {
            let radius_px = size_steps as f32 / STEPS_PER_PIXEL;
            clip_mesh(
                &pattern_mesh(pattern, weight, radius_px),
                &inside_rim_mesh(kind, radius_px),
            )
        })
    }
}

/// The radius in pixels above which no line and no rim is held at its
/// one-pixel minimum, so the pattern no longer changes with size: 10 with
/// the table's measures (a rim of r / 10).
fn size_without_minimum() -> f32 {
    let p = pattern_proportions();
    [
        p.rim_min_px / p.rim_width,
        p.line_min_px / p.line_width,
        p.line_min_px / p.line_width_bold,
    ]
    .into_iter()
    .fold(0.0, f32::max)
}

/// A radius in pixels as whole steps, rounded down so that a minimum of one
/// pixel is never drawn thinner; every radius above
/// [`size_without_minimum`] is one class.
fn size_steps(radius_px: f32) -> u32 {
    let largest = size_without_minimum();
    let radius = if radius_px.is_finite() {
        radius_px.clamp(0.0, largest)
    } else {
        largest
    };
    ((radius * STEPS_PER_PIXEL).floor() as u32).max(1)
}

/// The team a unit is drawn in: the colour of its fill and its pattern.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct UnitPaint {
    /// The fill.
    pub fill: Rgba,
    /// The pattern and the colour of its ink; `None` for none.
    pub ink: Option<(Pattern, Rgba)>,
}

/// The fill and pattern of `slot`'s team entry at `opacity` (section 12.6).
/// A slot without an entry is drawn in the death mark's grey, plain.
pub(super) fn team_paint(entries: &[u8; Slot::COUNT], slot: Slot, opacity: f32) -> UnitPaint {
    let entry = entries.get(usize::from(slot.0)).copied().unwrap_or(0);
    match team(entry) {
        Some(row) => UnitPaint {
            fill: Rgba::translucent(row.colour, opacity),
            ink: Some((
                row.pattern,
                Rgba::translucent(world_colours().pattern_ink, opacity),
            )),
        },
        None => UnitPaint {
            fill: Rgba::translucent(world_colours().death_mark, opacity),
            ink: None,
        },
    }
}

/// One unit to draw.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct UnitAt {
    /// Its kind.
    pub kind: UnitKind,
    /// Where it is drawn, in world units.
    pub centre: [f32; 2],
    /// The world direction it faces, of length 1.
    pub facing: [f32; 2],
}

/// Section 10.13 (A189): the least radius a unit is drawn with, in logical
/// pixels, so that a far zoom still shows each unit and its level outline.
const MIN_RADIUS_LOGICAL_PX: f32 = 3.0;

/// The radius a unit of `kind` is drawn with, in world units and in pixels:
/// its true size (section 10.13), or 3 pixels where that would be smaller
/// (A189).
pub(super) fn drawn_radius(canvas: &Canvas, kind: UnitKind) -> (f32, f32) {
    let true_radius = look(kind).radius;
    let pixels_per_unit = canvas.pixels_per_unit();
    let radius_px = (true_radius * pixels_per_unit).max(canvas.exact_px(MIN_RADIUS_LOGICAL_PX));
    if pixels_per_unit > 0.0 {
        (radius_px / pixels_per_unit, radius_px)
    } else {
        (true_radius, true_radius * pixels_per_unit)
    }
}

/// Draws a unit: its shape at its true size, or 3 pixels in radius where
/// that would be smaller (section 10.13, A189), turned to its facing,
/// filled, with the pattern's ink inside the rim. A unit wholly outside the
/// view is left out.
pub(super) fn paint_unit(
    canvas: &mut Canvas,
    looks: &mut UnitLooks,
    weight: TeamPatterns,
    unit: &UnitAt,
    paint: &UnitPaint,
) {
    let (radius, radius_px) = drawn_radius(canvas, unit.kind);
    let placement = placement(canvas, unit, radius);
    if !canvas.is_visible(placement.centre, radius_px) {
        return;
    }
    canvas.placed(looks.fill(unit.kind), &placement, paint.fill);
    if let Some((pattern, colour)) = paint.ink
        && pattern != Pattern::Solid
    {
        let ink = looks.ink(unit.kind, pattern, weight, radius_px);
        canvas.placed(ink, &placement, colour);
    }
}

/// Where the unit's own frame lands: its +x along the facing, its +y a
/// quarter turn on (the way of growing angles), scaled by the radius.
pub(super) fn placement(canvas: &Canvas, unit: &UnitAt, radius: f32) -> Placement {
    let [fx, fy] = unit.facing;
    let transform = canvas.transform();
    Placement {
        centre: canvas.to_screen(unit.centre),
        axis_x: transform.direction([fx * radius, fy * radius]),
        axis_y: transform.direction([-fy * radius, fx * radius]),
    }
}

/// Section 12.9 (A188): the colour of the level outline of a unit of
/// `level` and its place in the look table's widths: silver at level 2,
/// gold at level 3, ruby from level 4; none at level 1.
pub(super) fn level_outline(level: u8) -> Option<(usize, Rgb)> {
    let colours = world_colours();
    match level {
        0 | 1 => None,
        2 => Some((0, colours.level_silver)),
        3 => Some((1, colours.level_gold)),
        _ => Some((2, colours.level_ruby)),
    }
}

/// The eight ways a level outline's copies of the shape are moved, each of
/// length 1: along the screen's axes and its diagonals.
const OUTLINE_WAYS: [[f32; 2]; 8] = {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    [
        [1.0, 0.0],
        [D, D],
        [0.0, 1.0],
        [-D, D],
        [-1.0, 0.0],
        [-D, -D],
        [0.0, -1.0],
        [D, -D],
    ]
};

/// Draws the level outline of a unit of `level` (section 12.9, A188): its
/// shape, turned and sized as it is drawn, eight times in the level's
/// colour, each moved by the outline's width one of eight ways. The unit is
/// drawn over them, so the colour shows as a border of the same width all
/// round, on a thin shape too. Nothing at level 1, nor for a unit wholly
/// outside the view.
pub(super) fn paint_level_outline(
    canvas: &mut Canvas,
    looks: &UnitLooks,
    unit: &UnitAt,
    level: u8,
) {
    let Some((step, colour)) = level_outline(level) else {
        return;
    };
    let p = proportions();
    let (radius, radius_px) = drawn_radius(canvas, unit.kind);
    if radius_px <= 0.0 {
        return;
    }
    let width_px = (p.level_outline[step] * radius_px).max(canvas.exact_px(p.level_outline_min_px));
    let placement = placement(canvas, unit, radius);
    if !canvas.is_visible(placement.centre, radius_px + width_px) {
        return;
    }
    for [dx, dy] in OUTLINE_WAYS {
        let moved = Placement {
            centre: [
                placement.centre[0] + dx * width_px,
                placement.centre[1] + dy * width_px,
            ],
            ..placement
        };
        canvas.placed(looks.fill(unit.kind), &moved, Rgba::opaque(colour));
    }
}
