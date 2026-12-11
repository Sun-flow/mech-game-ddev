//! The Build screen's arena (section 10.5): every player's packs from
//! earlier rounds, this round's own packs with the mark of a pack that can
//! still be moved, the selection, dragged packs and the placement ghost.
//! Their labels are text, which `ui` draws.

use settings::TeamPatterns;
use sim::rules::pack_box;
use sim::state::pack_unit_positions;
use sim::{PackId, Slot, UnitKind, Vec2};

use super::arena::ArenaPlan;
use super::canvas::{Bounds, Canvas, Dash, Rgba, ScreenBox, add, direction, point};
use super::unit_look::{UnitAt, UnitLooks, UnitPaint, paint_unit, team_paint};
use crate::frame::{PlanningScene, World};
use crate::look::{Rgb, world_colours};

/// How far a pack's mark, and a ghost's outline, stand outside its box, in
/// logical pixels, as in the mockups.
const MARK_PAD: f32 = 5.0;
/// The width of that outline.
const MARK_WIDTH: f32 = 2.0;
/// The opacity of the movable pack's ground tint.
const MOVABLE_TINT: f32 = 0.16;
/// The opacity of a ghost's box.
const GHOST_TINT: f32 = 0.14;
/// The dashes of a ghost's outline, in logical pixels.
const GHOST_DASH: Dash = Dash { on: 6.0, off: 4.0 };
/// The opacity of a valid ghost's units.
const GHOST_OPACITY: f32 = 0.6;
/// The opacity of an invalid ghost's units.
const INVALID_OPACITY: f32 = 0.8;
/// How far the selection's brackets stand outside the mark, the length of
/// their arms and their width, in logical pixels.
const BRACKET_GAP: f32 = 5.0;
const BRACKET_ARM: f32 = 12.0;
const BRACKET_WIDTH: f32 = 3.0;
/// The cross on an invalid spot: its size and its width, in logical
/// pixels.
const CROSS_SIZE: f32 = 26.0;
const CROSS_WIDTH: f32 = 4.0;

/// How a pack is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PackStyle {
    /// A locked pack, or the draft's once the plan is locked in: no mark.
    Plain,
    /// A pack of the draft that can still be moved: an outline and a tint.
    Movable,
    /// The placement ghost on a valid spot: translucent, dashed outline.
    Ghost,
    /// The ghost, or dragged packs, on an invalid spot: the warning colour
    /// and a cross (R11.4).
    Invalid,
}

/// One pack to draw.
#[derive(Clone, Copy, PartialEq, Debug)]
struct PackDraw {
    /// Its ID; the ghost has none.
    id: Option<PackId>,
    owner: Slot,
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
    /// How far it is drawn from its place, in world units: a drag's offset.
    offset: [f32; 2],
    style: PackStyle,
}

impl PackDraw {
    /// Its box, where it is drawn.
    fn bounds(&self) -> Bounds {
        Bounds::of_rect(&pack_box(self.kind, self.centre, self.rotated)).moved(self.offset)
    }

    /// Where its units are drawn.
    fn unit_centres(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        pack_unit_positions(self.kind, self.centre, self.rotated)
            .into_iter()
            .map(|p| add(point(p), self.offset))
    }
}

/// Every pack of the scene, in the order they are drawn: the locked ones
/// of earlier rounds by slot, the draft's, then the ghost.
fn packs_of(scene: &PlanningScene<'_>) -> Vec<PackDraw> {
    let locked = scene.match_state.players.iter().flat_map(|player| {
        player.packs.iter().map(|pack| PackDraw {
            id: Some(PackId(pack.first_unit_id.0)),
            owner: player.slot,
            kind: pack.kind,
            centre: pack.centre,
            rotated: pack.rotated,
            offset: [0.0, 0.0],
            style: PackStyle::Plain,
        })
    });
    let draft = scene.draft.packs.iter().filter_map(|pack| {
        let kind = UnitKind::from_number(pack.kind)?;
        let id = PackId(pack.first_unit_id.0);
        let drag = scene.drag.filter(|drag| drag.packs.contains(&id));
        let style = match drag {
            Some(drag) if !drag.valid => PackStyle::Invalid,
            _ if scene.draft_movable => PackStyle::Movable,
            _ => PackStyle::Plain,
        };
        Some(PackDraw {
            id: Some(id),
            owner: scene.owner,
            kind,
            centre: pack.centre,
            rotated: pack.rotated,
            offset: drag.map_or([0.0, 0.0], |drag| point(drag.delta)),
            style,
        })
    });
    let ghost = scene.ghost.map(|ghost| PackDraw {
        id: None,
        owner: scene.owner,
        kind: ghost.kind,
        centre: ghost.centre,
        rotated: ghost.rotated,
        offset: [0.0, 0.0],
        style: if ghost.valid {
            PackStyle::Ghost
        } else {
            PackStyle::Invalid
        },
    });
    locked.chain(draft).chain(ghost).collect()
}

/// Draws the scene's packs, their marks and the selection.
pub(super) fn paint(
    canvas: &mut Canvas,
    looks: &mut UnitLooks,
    weight: TeamPatterns,
    world: &World<'_>,
    scene: &PlanningScene<'_>,
    arena: &ArenaPlan,
) {
    let packs = packs_of(scene);
    for pack in &packs {
        let screen_box = canvas.screen_box(&pack.bounds());
        paint_mark(canvas, scene, pack.style, &screen_box);
        let paint = unit_paint(world, scene, pack);
        for centre in pack.unit_centres() {
            let facing = direction(centre, arena.centre()).unwrap_or([1.0, 0.0]);
            let unit = UnitAt {
                kind: pack.kind,
                centre,
                facing,
            };
            paint_unit(canvas, looks, weight, &unit, &paint);
        }
        if pack.style == PackStyle::Invalid {
            paint_cross(canvas, screen_box.centre);
        }
    }
    for pack in packs
        .iter()
        .filter(|pack| pack.id.is_some_and(|id| scene.selection.contains(&id)))
    {
        let screen_box = canvas.screen_box(&pack.bounds());
        paint_brackets(canvas, &screen_box, scene.colours.selection);
    }
}

/// What a pack's units are drawn in: the owner's team entry, translucent on
/// the ghost; the warning colour, without a pattern, on an invalid spot.
fn unit_paint(world: &World<'_>, scene: &PlanningScene<'_>, pack: &PackDraw) -> UnitPaint {
    if pack.style == PackStyle::Invalid {
        return UnitPaint {
            fill: Rgba::translucent(scene.colours.invalid, INVALID_OPACITY),
            ink: None,
        };
    }
    let opacity = if pack.style == PackStyle::Ghost {
        GHOST_OPACITY
    } else {
        1.0
    };
    team_paint(&world.team_entries, pack.owner, opacity)
}

/// The mark under a pack: the movable pack's tint and outline, the ghost's
/// tint and dashed outline.
fn paint_mark(
    canvas: &mut Canvas,
    scene: &PlanningScene<'_>,
    style: PackStyle,
    screen_box: &ScreenBox,
) {
    let (pad, width) = (canvas.exact_px(MARK_PAD), canvas.px(MARK_WIDTH));
    let dash = Dash {
        on: canvas.exact_px(GHOST_DASH.on),
        off: canvas.exact_px(GHOST_DASH.off),
    };
    match style {
        PackStyle::Plain => {}
        PackStyle::Movable => {
            let colour = scene.colours.movable;
            canvas.box_fill(screen_box, pad, Rgba::translucent(colour, MOVABLE_TINT));
            canvas.box_outline(screen_box, pad, width, Rgba::opaque(colour));
        }
        PackStyle::Ghost | PackStyle::Invalid => {
            let colour = if style == PackStyle::Ghost {
                world_colours().light
            } else {
                scene.colours.invalid
            };
            canvas.box_fill(screen_box, pad, Rgba::translucent(colour, GHOST_TINT));
            canvas.box_dashed_outline(screen_box, pad, width, dash, Rgba::opaque(colour));
        }
    }
}

/// The cross of an invalid spot, upright on the screen, at `centre`.
fn paint_cross(canvas: &mut Canvas, centre: [f32; 2]) {
    let (half, width) = (canvas.exact_px(CROSS_SIZE) / 2.0, canvas.px(CROSS_WIDTH));
    let colour = Rgba::opaque(world_colours().light);
    let [x, y] = centre;
    canvas.line([x - half, y - half], [x + half, y + half], width, colour);
    canvas.line([x - half, y + half], [x + half, y - half], width, colour);
}

/// Section 10.5: the selection, "as corner brackets around the pack's box,
/// in the focus ring colour", `colour`, which `game` hands in (Q212).
fn paint_brackets(canvas: &mut Canvas, screen_box: &ScreenBox, colour: Rgb) {
    let grow = canvas.exact_px(MARK_PAD + BRACKET_GAP);
    let (arm, width) = (canvas.exact_px(BRACKET_ARM), canvas.px(BRACKET_WIDTH));
    let colour = Rgba::opaque(colour);
    for (sign_along, sign_across) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = screen_box.corner(sign_along, sign_across, grow);
        // Each arm runs from just beyond the corner, so the two meet square.
        for (axis, sign) in [
            (screen_box.along, sign_along),
            (screen_box.across, sign_across),
        ] {
            let inward = [-sign * axis[0], -sign * axis[1]];
            let start = [
                corner[0] - inward[0] * width / 2.0,
                corner[1] - inward[1] * width / 2.0,
            ];
            let end = [corner[0] + inward[0] * arm, corner[1] + inward[1] * arm];
            canvas.line(start, end, width, colour);
        }
    }
}
