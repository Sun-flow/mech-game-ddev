//! The debug views of section 13.7: the distance field of a chosen team as
//! shaded cells, the uniform grid, unit IDs, targets and hit discs. The
//! debug screens are outside the accessibility checks of section 11.

use sim::data::rule_constants;
use sim::field::{UNREACHABLE, field_of, field_size};
use sim::{BattleState, TeamId};

use super::arena::paint_lines_every;
use super::battle::{DrawnUnit, find, state_of};
use super::canvas::{Bounds, Canvas, Rgba, fx};
use super::digits::paint_number;
use super::unit_look::team_paint;
use crate::frame::{BattleScene, DebugViews, World};
use crate::look::{look, world_colours};

/// R8.4: the side of a cell of the uniform grid, "50 to start with". The
/// simulation keeps its own value private, so the view repeats the spec's.
const UNIFORM_GRID_SIDE: f32 = 50.0;

/// The opacity of a reachable cell at the source, and far from it.
const FIELD_NEAR: f32 = 0.5;
const FIELD_FAR: f32 = 0.05;
/// The opacity of a cell no path reaches.
const FIELD_UNREACHED: f32 = 0.35;

/// The space between a unit and its ID, in logical pixels.
const ID_GAP: f32 = 2.0;

/// The views drawn on the ground, under the units: the distance field and
/// the uniform grid.
pub(super) fn paint_under(canvas: &mut Canvas, state: &BattleState, views: &DebugViews) {
    if let Some(team) = views.distance_field {
        paint_distance_field(canvas, state, team);
    }
    if views.uniform_grid {
        let arena = Bounds {
            min: [0.0, 0.0],
            max: [fx(state.arena_width), fx(state.arena_height)],
        };
        paint_lines_every(
            canvas,
            &arena,
            UNIFORM_GRID_SIDE,
            Rgba::opaque(world_colours().debug_uniform_grid),
        );
    }
}

/// Section 13.7: "the distance field of a chosen team (as shaded cells)":
/// a cell is the more opaque the nearer it is to a source (R8.2), and a
/// cell no path reaches, or a blocked one, is shaded in a colour of its
/// own. A team without a field shades nothing.
fn paint_distance_field(canvas: &mut Canvas, state: &BattleState, team: TeamId) {
    let Some(field) = field_of(state, team) else {
        return;
    };
    let size = field_size(state.arena_width, state.arena_height);
    let side = fx(rule_constants().field_cell);
    let cells = field.cells.read();
    let farthest = cells
        .iter()
        .filter(|cell| cell.dist != UNREACHABLE)
        .map(|cell| cell.dist)
        .max()
        .unwrap_or(0)
        .max(1);
    let cell_radius = side * canvas.pixels_per_unit();
    for (index, cell) in cells.iter().enumerate() {
        let cols = size.cols.max(1) as usize;
        let corner = [(index % cols) as f32 * side, (index / cols) as f32 * side];
        let bounds = Bounds {
            min: corner,
            max: [corner[0] + side, corner[1] + side],
        };
        if !canvas.is_visible(canvas.to_screen(bounds.centre()), cell_radius) {
            continue;
        }
        let colour = if cell.dist == UNREACHABLE {
            Rgba::translucent(world_colours().debug_unreached, FIELD_UNREACHED)
        } else {
            let nearness = 1.0 - f32::from(cell.dist) / f32::from(farthest);
            Rgba::translucent(
                world_colours().debug_reachable,
                FIELD_FAR + (FIELD_NEAR - FIELD_FAR) * nearness,
            )
        };
        canvas.world_rect(&bounds, colour);
    }
}

/// The views drawn over the units: hit discs, targets and unit IDs.
pub(super) fn paint_over(
    canvas: &mut Canvas,
    world: &World<'_>,
    scene: &BattleScene<'_>,
    units: &[DrawnUnit<'_>],
    views: &DebugViews,
) {
    let width = canvas.px(1.0);
    let scale = canvas.pixels_per_unit();
    for drawn in units {
        let centre = canvas.to_screen(drawn.centre);
        if views.hit_discs
            && let Some(state) = state_of(scene, drawn.unit)
        {
            canvas.ring(
                centre,
                fx(state.radius_of(drawn.unit)) * scale,
                width,
                Rgba::opaque(world_colours().light),
            );
        }
        if views.targets
            && let Some(target) = find(units, drawn.unit.target)
        {
            let colour = team_paint(&world.team_entries, drawn.unit.owner, 1.0).fill;
            canvas.world_line(drawn.centre, target.centre, width, colour);
        }
        if views.unit_ids {
            let below = look(drawn.unit.kind).radius * scale + canvas.exact_px(ID_GAP);
            let top_centre = [centre[0], centre[1] + below];
            paint_number(
                canvas,
                drawn.unit.id.0,
                top_centre,
                Rgba::opaque(world_colours().light),
            );
        }
    }
}
