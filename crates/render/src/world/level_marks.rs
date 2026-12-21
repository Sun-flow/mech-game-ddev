//! A unit's level above it in battle (sections 10.6 and 12.9, A188): a row
//! of level diamonds, upright on the screen, just above the health bar's
//! place, whether or not a bar is drawn. The Build screen shows a pack's
//! level in its label, which `ui` draws.

use sim::UnitKind;

use super::canvas::{Canvas, Rgba};
use crate::look::{look, proportions, world_colours};

/// The most diamonds in a row; a higher level adds a line over the row
/// (section 12.9).
pub(super) const MOST_DIAMONDS: u32 = 5;

/// Draws the level diamonds of a unit of `kind` at `centre` (world units)
/// whose level is `level`: nothing at level 1, one diamond for each level
/// up to five, and from level 6 five diamonds under a line.
pub(super) fn paint_level(canvas: &mut Canvas, kind: UnitKind, centre: [f32; 2], level: u32) {
    if level < 2 {
        return;
    }
    let p = proportions();
    let radius = look(kind).radius * canvas.pixels_per_unit();
    let [x, y] = canvas.to_screen(centre);
    let bar = (p.health_bar_height * radius).max(p.health_bar_min_px);
    let bar_top = y - radius - p.health_bar_gap * radius - bar;
    let size = (p.level_diamond * radius).max(p.level_diamond_min_px);
    let foot = bar_top - p.level_diamond_gap_px;
    if !canvas.is_visible([x, foot], MOST_DIAMONDS as f32 * size) {
        return;
    }
    let count = level.min(MOST_DIAMONDS);
    let first = x - size * (count - 1) as f32 / 2.0;
    let middle = foot - size / 2.0;
    let centres = (0..count).map(|index| [first + size * index as f32, middle]);
    let light = Rgba::opaque(world_colours().light);
    if size >= p.level_edge_from_px {
        // An edge 1 pixel from a side at 45 degrees moves the corners out
        // by the square root of 2.
        let half = size / 2.0 + p.level_edge_px * std::f32::consts::SQRT_2;
        let ink = Rgba::opaque(world_colours().pattern_ink);
        for centre in centres.clone() {
            canvas.quad(diamond(centre, half), ink);
        }
    }
    for centre in centres {
        canvas.quad(diamond(centre, size / 2.0), light);
    }
    if level > MOST_DIAMONDS {
        let line = (p.level_line * size).max(p.level_line_min_px);
        let (left, right) = (first - size / 2.0, first + size * (count as f32 - 0.5));
        let bottom = foot - size - line;
        canvas.screen_rect(left, bottom - line, right, bottom, light);
    }
}

/// The corners of a diamond about `centre` that reaches `half` each way.
fn diamond(centre: [f32; 2], half: f32) -> [[f32; 2]; 4] {
    let [x, y] = centre;
    [[x, y - half], [x + half, y], [x, y + half], [x - half, y]]
}
