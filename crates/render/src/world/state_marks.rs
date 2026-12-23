//! The marks of the states that techs 41 to 47 give a unit (sections 12.9
//! and 21.6): intangible and reviving, shrouded, bulked up, haste. They are
//! read from the unit's fields and differ by their shape, never by colour
//! alone (UI29).

use super::battle::DrawnUnit;
use super::canvas::{Canvas, Dash, Rgba, add, direction};
use super::unit_look::{UnitAt, UnitLooks, drawn_radius, placement};
use crate::look::{proportions, world_colours};

/// The width of every line of these marks, in logical pixels.
const LINE_WIDTH: f32 = 1.5;
/// The dashes of an intangible unit's outline, in logical pixels.
const OUTLINE_DASH: Dash = Dash { on: 3.0, off: 2.0 };
/// The dots of a shrouded unit's ring, in logical pixels.
const SHROUD_DOTS: Dash = Dash { on: 1.5, off: 3.0 };
/// A haste chevron: how far each arm reaches to the side, in the unit's
/// radius and at least in logical pixels.
const CHEVRON_HALF: f32 = 2.0 / 5.0;
const CHEVRON_HALF_MIN: f32 = 3.0;
/// How far behind the unit's centre the first chevron starts, in the unit's
/// radius.
const CHEVRON_START: f32 = 5.0 / 4.0;
/// How far a chevron's arms reach back, and how far the second chevron
/// stands behind the first, in the reach of an arm to the side.
const CHEVRON_DEPTH: f32 = 3.0 / 4.0;
const CHEVRON_SPACING: f32 = 4.0 / 3.0;
/// How long the chevrons take to drift back by their spacing, in
/// milliseconds; then they start again.
const CHEVRON_DRIFT_MS: u64 = 400;

/// Section 12.9: "An intangible unit (R21.1) is drawn as its outline only:
/// every edge of its shape as a dashed line in its team's colour ... with no
/// fill, no pattern and no level outline."
pub(super) fn paint_intangible(
    canvas: &mut Canvas,
    looks: &UnitLooks,
    unit: &UnitAt,
    colour: Rgba,
) {
    let (radius, radius_px) = drawn_radius(canvas, unit.kind);
    let placement = placement(canvas, unit, radius);
    if !canvas.is_visible(placement.centre, radius_px) {
        return;
    }
    let (width, dash) = (canvas.px(LINE_WIDTH), canvas.dash(OUTLINE_DASH));
    for edge in looks.edges(unit.kind) {
        let points: Vec<_> = edge.iter().map(|&p| placement.apply(p)).collect();
        canvas.dashed_closed_line(&points, width, dash, colour);
    }
}

/// The marks round a unit: a shrouded unit's dotted ring, a bulked-up one's
/// second outline, both in `team`, and the chevrons of haste. `now_ms` is
/// the time the chevrons drift by, `None` with reduced motion.
pub(super) fn paint_state_marks(
    canvas: &mut Canvas,
    looks: &UnitLooks,
    drawn: &DrawnUnit<'_>,
    team: Rgba,
    now_ms: Option<u64>,
) {
    let unit = drawn.unit;
    let hasted = unit.haste_ticks > 0;
    if !(unit.shrouded || unit.is_bulked_up() || hasted) {
        return;
    }
    let p = proportions();
    let (radius, radius_px) = drawn_radius(canvas, unit.kind);
    // Just outside the unit's own shape, and clear of a level outline.
    let outside_px =
        (p.state_outline * radius_px).max(radius_px + canvas.exact_px(p.state_outline_min_px));
    let centre = canvas.to_screen(drawn.centre);
    // The chevrons reach farthest: less than three times as far.
    if radius_px <= 0.0 || !canvas.is_visible(centre, 3.0 * outside_px) {
        return;
    }
    let width = canvas.px(LINE_WIDTH);
    if unit.shrouded {
        let dots = canvas.dash(SHROUD_DOTS);
        canvas.dashed_ring(centre, outside_px, width, dots, team);
    }
    if unit.is_bulked_up()
        && let Some(edge) = looks.edges(unit.kind).first()
    {
        let at = UnitAt {
            kind: unit.kind,
            centre: drawn.centre,
            facing: drawn.facing,
        };
        let placement = placement(canvas, &at, radius * outside_px / radius_px);
        let points: Vec<_> = edge.iter().map(|&p| placement.apply(p)).collect();
        canvas.closed_line(&points, width, team);
    }
    if hasted {
        paint_haste(canvas, drawn, radius_px, now_ms);
    }
}

/// Section 12.9: "A unit with haste shows two small open chevrons behind it,
/// one after the other, pointing the way it faces, in the light marks
/// colour; they drift back from it, and with reduced motion they stand
/// still."
fn paint_haste(canvas: &mut Canvas, drawn: &DrawnUnit<'_>, radius_px: f32, now_ms: Option<u64>) {
    let facing = canvas.transform().direction(drawn.facing);
    let Some([x, y]) = direction([0.0, 0.0], facing) else {
        return;
    };
    let centre = canvas.to_screen(drawn.centre);
    // The point `back` pixels behind the unit and `side` to its side.
    let behind = |back: f32, side: f32| add(centre, [-x * back - y * side, -y * back + x * side]);
    let half = (CHEVRON_HALF * radius_px).max(canvas.exact_px(CHEVRON_HALF_MIN));
    let (depth, spacing) = (half * CHEVRON_DEPTH, half * CHEVRON_SPACING);
    let drift = now_ms.map_or(0.0, |now| {
        (now % CHEVRON_DRIFT_MS) as f32 / CHEVRON_DRIFT_MS as f32
    });
    let start = (CHEVRON_START * radius_px)
        .max(radius_px + canvas.exact_px(proportions().state_outline_min_px));
    let width = canvas.px(LINE_WIDTH);
    let light = Rgba::opaque(world_colours().light);
    for k in [0.0, 1.0] {
        let tip = start + (k + drift) * spacing;
        for side in [-half, half] {
            canvas.line(behind(tip, 0.0), behind(tip + depth, side), width, light);
        }
    }
}
