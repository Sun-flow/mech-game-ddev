//! The ground: the view outside the arena, the arena's ground and edge, the
//! Build screen's grid, the centre line, the outlined deploy zone and the
//! walls (sections 10.5, 10.6, 12.5 and 12.12).

use sim::data::{layout, wall_layout};
use sim::{Fx, Vec2, Wall};

use super::canvas::{Bounds, Canvas, Dash, Rgba, fx, point};
use super::clip::clip_mesh;
use crate::frame::{Scene, World};
use crate::look::{Triangle, world_colours};

/// The Build screen's grid: a line every 10 world units (section 10.5).
const GRID_STEP: f32 = 10.0;

/// The centre line's dashes, in logical pixels, as in the mockups.
const CENTRE_DASH: Dash = Dash { on: 14.0, off: 8.0 };
/// The centre line's width, in logical pixels.
const CENTRE_WIDTH: f32 = 1.5;
/// The outline of a deploy zone, in logical pixels.
const ZONE_WIDTH: f32 = 2.0;
/// The space between a wall's hatch lines, measured along the screen's x,
/// and their width, in logical pixels.
const HATCH_STEP: f32 = 12.0;
const HATCH_WIDTH: f32 = 2.0;

/// What the ground is drawn from.
pub(super) struct ArenaPlan {
    /// The arena, from (0, 0).
    pub bounds: Bounds,
    /// The ends of the centre line.
    pub centre_line: [[f32; 2]; 2],
    /// The outlined deploy zone.
    pub zone: Option<Bounds>,
    /// The walls.
    pub walls: Vec<Bounds>,
}

impl ArenaPlan {
    /// The ground of `world`. A battle's own arena and walls are drawn; the
    /// Build screen's come from the layout (section 12.5).
    pub(super) fn of(world: &World<'_>) -> ArenaPlan {
        let row = layout(world.layout);
        let (width, height, walls): (Fx, Fx, &[Wall]) = match &world.scene {
            Scene::Battle(battle) => (
                battle.state.arena_width,
                battle.state.arena_height,
                &battle.state.walls,
            ),
            Scene::Planning(_) => (
                row.arena_width,
                row.arena_height,
                wall_layout(world.wall_layout).map_or(&[], |walls| walls.walls),
            ),
        };
        let (width, height) = (fx(width), fx(height));
        // The centre line runs across the seats' starting direction, through
        // the arena's middle: between the duel's two zones.
        let across_x = row.seats.first().is_none_or(|seat| seat.camera_up.x != 0);
        let centre_line = if across_x {
            [[width / 2.0, 0.0], [width / 2.0, height]]
        } else {
            [[0.0, height / 2.0], [width, height / 2.0]]
        };
        ArenaPlan {
            bounds: Bounds {
                min: [0.0, 0.0],
                max: [width, height],
            },
            centre_line,
            zone: world.outlined_zone.and_then(|slot| {
                row.seats
                    .iter()
                    .find(|seat| seat.slot == slot)
                    .map(|seat| Bounds::of_rect(&seat.deploy_zone))
            }),
            walls: walls.iter().map(wall_bounds).collect(),
        }
    }

    /// The arena's middle, which a unit faces before it has had a target
    /// or moved (section 12.9).
    pub(super) fn centre(&self) -> [f32; 2] {
        self.bounds.centre()
    }
}

/// A wall's rectangle.
fn wall_bounds(wall: &Wall) -> Bounds {
    let half = Vec2 {
        x: wall.half_width,
        y: wall.half_height,
    };
    Bounds::about(point(wall.centre), point(half))
}

/// Section 12.12 (Q207): the arena view in the outside colour, then the
/// arena in the ground colour, under everything else. The frame is cleared
/// to the ground colour, so this is what darkens the view beyond the
/// arena's edge.
pub(super) fn paint_backdrop(canvas: &mut Canvas, plan: &ArenaPlan) {
    let colours = world_colours();
    let view = canvas.clip();
    let (left, top) = (view.x as f32, view.y as f32);
    let (right, bottom) = (left + view.width as f32, top + view.height as f32);
    canvas.screen_rect(left, top, right, bottom, Rgba::opaque(colours.outside));
    canvas.world_rect(&plan.bounds, Rgba::opaque(colours.ground));
}

/// The arena's edge, a line one pixel wide along its boundary in the arena
/// edge colour (section 12.12, Q207).
pub(super) fn paint_edge(canvas: &mut Canvas, plan: &ArenaPlan) {
    let arena = canvas.screen_box(&plan.bounds);
    let width = canvas.px(1.0);
    canvas.box_outline(&arena, 0.0, width, Rgba::opaque(world_colours().arena_edge));
}

/// Section 10.5: "the optional grid (lines every 10)", over the arena.
pub(super) fn paint_grid(canvas: &mut Canvas, plan: &ArenaPlan) {
    paint_lines_every(
        canvas,
        &plan.bounds,
        GRID_STEP,
        Rgba::opaque(world_colours().grid),
    );
}

/// Lines one pixel wide across `bounds` at every multiple of `step` along
/// x and along y.
pub(super) fn paint_lines_every(canvas: &mut Canvas, bounds: &Bounds, step: f32, colour: Rgba) {
    let width = canvas.px(1.0);
    let [left, top] = bounds.min;
    let [right, bottom] = bounds.max;
    let multiples = |from: f32, to: f32| {
        let first = (from / step).ceil() as i64;
        let last = (to / step).floor() as i64;
        (first..=last).map(move |k| k as f32 * step)
    };
    for x in multiples(left, right) {
        canvas.world_line([x, top], [x, bottom], width, colour);
    }
    for y in multiples(top, bottom) {
        canvas.world_line([left, y], [right, y], width, colour);
    }
}

/// The centre line, dashed, and the outlined deploy zone, in the
/// deploy-zone line colour (section 12.12).
pub(super) fn paint_lines(canvas: &mut Canvas, plan: &ArenaPlan) {
    let colour = Rgba::opaque(world_colours().deploy_zone_line);
    let [from, to] = plan.centre_line.map(|p| canvas.to_screen(p));
    let dash = Dash {
        on: canvas.exact_px(CENTRE_DASH.on),
        off: canvas.exact_px(CENTRE_DASH.off),
    };
    let width = canvas.px(CENTRE_WIDTH);
    canvas.dashed_line(from, to, width, dash, colour);
    if let Some(zone) = &plan.zone {
        let zone = canvas.screen_box(zone);
        let width = canvas.px(ZONE_WIDTH);
        canvas.box_outline(&zone, 0.0, width, colour);
    }
}

/// The walls in the wall colour of section 12.12, with a hatch in the
/// ground's colour and a light edge, as in the mockups.
pub(super) fn paint_walls(canvas: &mut Canvas, plan: &ArenaPlan) {
    let colours = world_colours();
    let edge_width = canvas.px(1.0);
    for wall in &plan.walls {
        let wall = canvas.screen_box(wall);
        canvas.box_fill(&wall, 0.0, Rgba::opaque(colours.wall));
        paint_hatch(canvas, &wall.triangles(0.0), Rgba::opaque(colours.ground));
        canvas.box_outline(&wall, 0.0, edge_width, Rgba::opaque(colours.light));
    }
}

/// Diagonal lines over the area of `area` (screen triangles), clipped to
/// it.
fn paint_hatch(canvas: &mut Canvas, area: &[Triangle], colour: Rgba) {
    let corners = area.iter().flatten();
    let (low, high) = corners.fold((f32::MAX, f32::MIN), |(low, high), p| {
        (low.min(p[0] + p[1]), high.max(p[0] + p[1]))
    });
    let (top, bottom) = area
        .iter()
        .flatten()
        .fold((f32::MAX, f32::MIN), |(t, b), p| (t.min(p[1]), b.max(p[1])));
    let (step, width) = (canvas.exact_px(HATCH_STEP), canvas.px(HATCH_WIDTH));
    let mut lines = Vec::new();
    let mut sum = low;
    while sum <= high + width && step > 0.0 {
        // The line x + y = sum, from the area's bottom to its top.
        if let Some([a, b, c, d]) =
            Canvas::line_quad([sum - bottom, bottom], [sum - top, top], width)
        {
            lines.extend([[a, b, c], [a, c, d]]);
        }
        sum += step;
    }
    canvas.triangles(&clip_mesh(&lines, area), colour);
}
