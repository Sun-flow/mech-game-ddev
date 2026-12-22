//! The Build screen's arena (section 10.5): every player's packs from
//! earlier rounds, this round's own packs with the mark of a pack that can
//! still be moved, the selection and dragged packs, each unit facing its
//! first target (section 12.9) and the focus lines of the selected packs.
//! Their labels are text, which `ui` draws.

use settings::TeamPatterns;
use sim::data::layout;
use sim::rules::{pack_box, player_after_plan};
use sim::state::pack_unit_positions;
use sim::{
    FirstTarget, MatchState, PackId, PlacedPack, PlayerState, RoundPlan, Slot, UnitId, UnitKind,
    Vec2,
};

use super::canvas::fx;

use super::arena::ArenaPlan;
use super::beacon;
use super::canvas::{Bounds, Canvas, Dash, Rgba, ScreenBox, add, direction, point, sub};
use super::memory::Memory;
use super::unit_look::{UnitAt, UnitLooks, UnitPaint, paint_unit, team_paint};
use crate::frame::{PlanningScene, World};
use crate::look::{Rgb, world_colours};

/// How far a pack's mark stands outside its box, in logical pixels, as in
/// the mockups.
const MARK_PAD: f32 = 5.0;
/// The width of that outline.
const MARK_WIDTH: f32 = 2.0;
/// The opacity of the movable pack's ground tint.
const MOVABLE_TINT: f32 = 0.16;
/// The opacity of the box of a pack on an invalid spot.
const INVALID_TINT: f32 = 0.14;
/// The dashes of the outline of a pack on an invalid spot, in logical
/// pixels.
const INVALID_DASH: Dash = Dash { on: 6.0, off: 4.0 };
/// The opacity of the units of a pack on an invalid spot.
const INVALID_OPACITY: f32 = 0.8;
/// The outline of the place a moved pack left, and the dots of the line
/// from it, in logical pixels, and their opacity.
const OLD_PLACE_WIDTH: f32 = 1.5;
const OLD_PLACE_DOTS: Dash = Dash { on: 2.0, off: 4.0 };
const OLD_PLACE_OPACITY: f32 = 0.6;
/// How far the selection's brackets stand outside the mark, the length of
/// their arms and their width, in logical pixels.
const BRACKET_GAP: f32 = 5.0;
const BRACKET_ARM: f32 = 12.0;
const BRACKET_WIDTH: f32 = 3.0;
/// A range circle (A128): its width and its dashes, in logical pixels,
/// and its opacity.
pub(super) const RANGE_WIDTH: f32 = 1.5;
pub(super) const RANGE_DASH: Dash = Dash { on: 8.0, off: 6.0 };
pub(super) const RANGE_OPACITY: f32 = 0.85;
/// The minimum range (A128): the outline's width in logical pixels, and
/// the fill's opacity.
pub(super) const MIN_RANGE_WIDTH: f32 = 2.0;
pub(super) const MIN_RANGE_FILL: f32 = 0.25;
/// The cross on an invalid spot: its size and its width, in logical
/// pixels.
const CROSS_SIZE: f32 = 26.0;
const CROSS_WIDTH: f32 = 4.0;
/// A focus line (section 10.5, UI17): its dashes, its width with no unit
/// and the width the whole pack adds, and its arrowhead's length and
/// width, in logical pixels.
const FOCUS_DASH: Dash = Dash { on: 8.0, off: 5.0 };
const FOCUS_WIDTH: f32 = 1.0;
const FOCUS_WIDTH_PER_SHARE: f32 = 2.0;
const ARROW_LENGTH: f32 = 10.0;
const ARROW_WIDTH: f32 = 8.0;

/// How a pack is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PackStyle {
    /// A locked pack, or the draft's once the plan is locked in: no mark.
    Plain,
    /// A pack of the draft that can still be moved: an outline and a tint.
    Movable,
    /// Dragged packs on an invalid spot: the warning colour, a dashed
    /// outline and a cross (A93, R11.4).
    Invalid,
}

/// One pack to draw.
#[derive(Clone, Copy, PartialEq, Debug)]
struct PackDraw {
    /// Its ID.
    id: PackId,
    owner: Slot,
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
    /// How far it is drawn from its place, in world units: a drag's offset.
    offset: [f32; 2],
    style: PackStyle,
    /// Whether it is an opponent's pack on a round robin's board, whose
    /// centre is turned: its units stand turned about that centre too
    /// (R16.6).
    turned: bool,
}

impl PackDraw {
    /// Its box, where it is drawn.
    fn bounds(&self) -> Bounds {
        Bounds::of_rect(&pack_box(self.kind, self.centre, self.rotated)).moved(self.offset)
    }

    /// Where its units are drawn.
    fn unit_centres(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        let centre = point(self.centre);
        pack_unit_positions(self.kind, self.centre, self.rotated)
            .into_iter()
            .map(move |p| {
                let p = point(p);
                let at = if self.turned {
                    [2.0 * centre[0] - p[0], 2.0 * centre[1] - p[1]]
                } else {
                    p
                };
                add(at, self.offset)
            })
    }

    /// Its units' IDs, in the order of [`PackDraw::unit_centres`]: unit
    /// number n of the pack has the ID `first_unit_id + n` (R8.22).
    fn unit_ids(&self) -> impl Iterator<Item = UnitId> + '_ {
        (0..).map(|n| UnitId(self.id.0.wrapping_add(n)))
    }
}

/// The scene's owner as their draft leaves them (section 20.10, "The board
/// as the draft leaves it"), or as the match state has them where the draft
/// is no valid plan, which `session` never makes (R8.25).
pub(super) fn owner_after(scene: &PlanningScene<'_>) -> Option<PlayerState> {
    player_after_plan(scene.match_state, scene.owner, scene.draft)
        .ok()
        .or_else(|| scene.match_state.player(scene.owner).cloned())
}

/// Every pack of the scene, in the order they are drawn: the other
/// players' by slot, then those of `owner`, the scene's owner as the draft
/// leaves them, with a pack of this round last.
fn packs_of(scene: &PlanningScene<'_>, owner: Option<&PlayerState>) -> Vec<PackDraw> {
    let others = scene
        .match_state
        .players
        .iter()
        .filter(|player| player.slot != scene.owner);
    others
        .chain(owner)
        .flat_map(|player| {
            player.packs.iter().map(|pack| {
                let id = PackId(pack.first_unit_id.0);
                let own = player.slot == scene.owner;
                let drag = scene.drag.filter(|drag| own && drag.packs.contains(&id));
                let style = match drag {
                    Some(drag) if !drag.valid => PackStyle::Invalid,
                    _ if own && scene.draft_movable && in_draft(scene.draft, pack) => {
                        PackStyle::Movable
                    }
                    _ => PackStyle::Plain,
                };
                PackDraw {
                    id,
                    owner: player.slot,
                    kind: pack.kind,
                    centre: pack.centre,
                    rotated: pack.rotated,
                    offset: drag.map_or([0.0, 0.0], |drag| point(drag.delta)),
                    style,
                    turned: scene
                        .board
                        .is_some_and(|board| board.opponent == player.slot),
                }
            })
        })
        .collect()
}

/// Whether `draft` places `pack`: bought, dropped or moved this round.
fn in_draft(draft: &RoundPlan, pack: &PlacedPack) -> bool {
    let id = pack.first_unit_id;
    draft.packs.iter().any(|bought| bought.first_unit_id == id)
        || draft.drops.iter().any(|drop| drop.pack.first_unit_id == id)
        || draft.moves.iter().any(|moved| moved.first_unit_id == id)
}

/// R17.16: the match state the Build screen's packs give a battle: the
/// scene's match state with `owner`, the scene's owner as the draft leaves
/// them, in place of the player it holds.
///
/// On a round robin's board (R16.6) the opponent's packs go back to where
/// their plans put them, since the battle turns units, not packs, and the
/// opponent is in the battle: a copy of a player who is out still fights,
/// and one who is out and no copy has no pack in the scene.
pub(super) fn with_draft(scene: &PlanningScene<'_>, owner: Option<&PlayerState>) -> MatchState {
    let mut state = scene.match_state.clone();
    if let Some(board) = scene.board {
        let row = layout(state.layout);
        for player in &mut state.players {
            if player.slot == board.opponent {
                player.out = false;
                for pack in &mut player.packs {
                    pack.centre = Vec2 {
                        x: row.arena_width - pack.centre.x,
                        y: row.arena_height - pack.centre.y,
                    };
                }
            }
        }
    }
    for player in &mut state.players {
        if let Some(owner) = owner.filter(|owner| owner.slot == player.slot) {
            player.clone_from(owner);
        }
    }
    state
}

/// Section 20.10, "Moves": where each pack the draft moves stood when the
/// build phase began, a dashed outline of its box, and a dotted line to
/// where it stands now; until Lock in.
fn paint_old_places(canvas: &mut Canvas, scene: &PlanningScene<'_>, packs: &[PackDraw]) {
    if !scene.draft_movable {
        return;
    }
    let placed = scene.match_state.player(scene.owner).into_iter();
    for old in placed.flat_map(|player| &player.packs) {
        let id = PackId(old.first_unit_id.0);
        let Some(now) = packs.iter().find(|pack| pack.id == id) else {
            continue;
        };
        if !(scene.draft.moves.iter()).any(|moved| moved.first_unit_id == old.first_unit_id) {
            continue;
        }
        let from = canvas.screen_box(&Bounds::of_rect(&old.pack_box()));
        let to = canvas.screen_box(&now.bounds());
        let colour = Rgba::translucent(world_colours().light, OLD_PLACE_OPACITY);
        let (pad, width) = (canvas.exact_px(MARK_PAD), canvas.px(OLD_PLACE_WIDTH));
        let dash = canvas.dash(INVALID_DASH);
        canvas.box_dashed_outline(&from, pad, width, dash, colour);
        if let (Some(start), Some(end)) = (
            box_edge_towards(&from, to.centre),
            box_edge_towards(&to, from.centre),
        ) {
            let dots = canvas.dash(OLD_PLACE_DOTS);
            canvas.dashed_line(start, end, width, dots, colour);
        }
    }
}

/// The first target of `unit` in `targets` (ascending unit ID), if it has
/// one.
fn target_of(targets: &[FirstTarget], unit: UnitId) -> Option<&FirstTarget> {
    let index = targets.binary_search_by_key(&unit, |each| each.unit).ok()?;
    Some(&targets[index]).filter(|each| each.target != UnitId(0))
}

/// Where each unit of `packs` is drawn, sorted by unit ID.
fn drawn_centres(packs: &[PackDraw]) -> Vec<(UnitId, [f32; 2])> {
    let mut centres: Vec<(UnitId, [f32; 2])> = packs
        .iter()
        .flat_map(|pack| pack.unit_ids().zip(pack.unit_centres()))
        .collect();
    centres.sort_by_key(|(id, _)| *id);
    centres
}

/// Section 12.9: the way a planned unit at `centre` faces: towards where its
/// first target is drawn; with none, along its seat's starting camera
/// direction, `up`, or the opposite way when it stands beyond the arena's
/// centre along it, as an opponent's turned packs in a round robin do.
pub(super) fn planned_facing(
    centre: [f32; 2],
    target: Option<[f32; 2]>,
    up: [f32; 2],
    arena_centre: [f32; 2],
) -> [f32; 2] {
    if let Some(facing) = target.and_then(|target| direction(centre, target)) {
        return facing;
    }
    let from_centre = sub(centre, arena_centre);
    if from_centre[0] * up[0] + from_centre[1] * up[1] > 0.0 {
        [-up[0], -up[1]]
    } else {
        up
    }
}

/// The starting camera direction of `slot`'s seat in the world's layout,
/// of length 1; +y for a slot with no seat.
fn seat_up(world: &World<'_>, slot: Slot) -> [f32; 2] {
    layout(world.layout)
        .seat(slot)
        .and_then(|seat| {
            direction(
                [0.0, 0.0],
                [f32::from(seat.camera_up.x), f32::from(seat.camera_up.y)],
            )
        })
        .unwrap_or([0.0, 1.0])
}

/// Draws the scene's packs with each unit facing its first target, their
/// marks, the focus lines and the selection.
pub(super) fn paint(
    canvas: &mut Canvas,
    looks: &mut UnitLooks,
    memory: &mut Memory,
    weight: TeamPatterns,
    world: &World<'_>,
    scene: &PlanningScene<'_>,
    arena: &ArenaPlan,
) {
    let owner = owner_after(scene);
    let packs = packs_of(scene, owner.as_ref());
    // R16.6: on a round robin's board the army of board seat 1 is turned.
    let seat_1 = scene.board.map(|board| {
        if board.local_seat_1 {
            scene.owner
        } else {
            board.opponent
        }
    });
    let local_turned = scene.board.is_some_and(|board| board.local_seat_1);
    let targets = memory
        .first_targets(with_draft(scene, owner.as_ref()), seat_1)
        .to_vec();
    let centres = drawn_centres(&packs);
    let centre_of = |unit: UnitId| {
        centres
            .binary_search_by_key(&unit, |(id, _)| *id)
            .ok()
            .map(|index| centres[index].1)
    };
    for &(id, _, min_range) in scene.ranges {
        if let Some(circles) = circles_around(canvas, &packs, id, min_range) {
            paint_min_range(canvas, &circles);
        }
    }
    paint_old_places(canvas, scene, &packs);
    let beacons: Vec<beacon::Path> = scene
        .draft
        .beacon
        .iter()
        .map(beacon::Path::drawn)
        .chain(scene.beacon.as_ref().map(beacon::Path::being_drawn))
        .collect();
    let beacon_colour = team_paint(&world.team_entries, scene.owner, 1.0).fill.rgb();
    for path in &beacons {
        beacon::paint_planned_band(canvas, path, beacon_colour, arena);
    }
    for pack in &packs {
        let screen_box = canvas.screen_box(&pack.bounds());
        paint_mark(canvas, scene, pack.style, &screen_box);
        let paint = unit_paint(world, scene, pack);
        let up = seat_up(world, pack.owner);
        for (id, centre) in pack.unit_ids().zip(pack.unit_centres()) {
            let target = target_of(&targets, id).and_then(|first| centre_of(first.target));
            let facing = planned_facing(centre, target, up, arena.centre());
            // The battle of a player in board seat 1 is this frame turned
            // a half turn, and so is the way a unit faces in it.
            memory.face(
                id,
                if local_turned {
                    [-facing[0], -facing[1]]
                } else {
                    facing
                },
            );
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
    for path in &beacons {
        beacon::paint_planned_path(canvas, path, beacon_colour, &scene.colours);
    }
    for &(id, range, _) in scene.ranges {
        if let Some(circles) = circles_around(canvas, &packs, id, range) {
            paint_range_circles(canvas, &circles);
        }
    }
    for pack in packs
        .iter()
        .filter(|pack| scene.selection.contains(&pack.id))
    {
        let ids: Vec<UnitId> = pack.unit_ids().take(pack.unit_centres().count()).collect();
        for (target, share) in focus_of(pack.id, &ids, &targets) {
            if let Some(target) = packs.iter().find(|each| each.id == target) {
                let from = canvas.screen_box(&pack.bounds());
                let to = canvas.screen_box(&target.bounds());
                paint_focus_line(canvas, &from, &to, share, scene.colours.selection);
            }
        }
    }
    for pack in packs
        .iter()
        .filter(|pack| scene.selection.contains(&pack.id))
    {
        let screen_box = canvas.screen_box(&pack.bounds());
        paint_brackets(canvas, &screen_box, scene.colours.selection);
    }
}

/// Section 10.5 (UI17): the packs that the units `ids` of the pack `own`
/// target first, each with the share of those units that target it, in the
/// order of their first targeting unit.
pub(super) fn focus_of(own: PackId, ids: &[UnitId], targets: &[FirstTarget]) -> Vec<(PackId, f32)> {
    let mut counts: Vec<(PackId, u32)> = Vec::new();
    for &id in ids {
        let Some(first) = target_of(targets, id) else {
            continue;
        };
        let Some(target) = pack_of(targets, first.target) else {
            continue;
        };
        if target == own {
            continue;
        }
        match counts.iter_mut().find(|(each, _)| *each == target) {
            Some((_, count)) => *count += 1,
            None => counts.push((target, 1)),
        }
    }
    let units = ids.len().max(1) as f32;
    counts
        .into_iter()
        .map(|(target, count)| (target, count as f32 / units))
        .collect()
}

/// The pack of `unit`, a unit of the battle the first targets come from.
fn pack_of(targets: &[FirstTarget], unit: UnitId) -> Option<PackId> {
    let index = targets.binary_search_by_key(&unit, |each| each.unit).ok()?;
    Some(targets[index].pack)
}

/// Section 10.5 (UI17): a focus line from the centre of `from` to the edge
/// of `to`, dashed 8 points on and 5 off, 1 point plus 2 points x `share`
/// wide, ending in a filled arrowhead 10 points long and 8 wide whose tip
/// touches that edge; nothing where the boxes' centres are one point or
/// the line would end inside `from`'s centre.
pub(super) fn paint_focus_line(
    canvas: &mut Canvas,
    from: &ScreenBox,
    to: &ScreenBox,
    share: f32,
    colour: Rgb,
) {
    let Some(tip) = box_edge_towards(to, from.centre) else {
        return;
    };
    let Some(along) = direction(from.centre, tip) else {
        return;
    };
    let length = (tip[0] - from.centre[0]).hypot(tip[1] - from.centre[1]);
    let arrow = canvas.exact_px(ARROW_LENGTH).min(length);
    let base = [tip[0] - along[0] * arrow, tip[1] - along[1] * arrow];
    let colour = Rgba::opaque(colour);
    let width = canvas.px(FOCUS_WIDTH + FOCUS_WIDTH_PER_SHARE * share.clamp(0.0, 1.0));
    let dash = canvas.dash(FOCUS_DASH);
    canvas.dashed_line(from.centre, base, width, dash, colour);
    let half = canvas.exact_px(ARROW_WIDTH) / 2.0;
    let normal = [-along[1] * half, along[0] * half];
    let left = [base[0] + normal[0], base[1] + normal[1]];
    let right = [base[0] - normal[0], base[1] - normal[1]];
    canvas.triangle([tip, left, right], colour);
}

/// Where the segment from `to`'s centre towards `point` leaves `to`; `None`
/// when `point` is inside the box or is its centre.
pub(super) fn box_edge_towards(to: &ScreenBox, point: [f32; 2]) -> Option<[f32; 2]> {
    let d = sub(point, to.centre);
    let length = d[0].hypot(d[1]);
    if length <= f32::EPSILON || !length.is_finite() {
        return None;
    }
    let u = [d[0] / length, d[1] / length];
    let along = (u[0] * to.along[0] + u[1] * to.along[1]).abs();
    let across = (u[0] * to.across[0] + u[1] * to.across[1]).abs();
    let reach = |half: f32, part: f32| {
        if part <= f32::EPSILON {
            f32::INFINITY
        } else {
            half / part
        }
    };
    let out = reach(to.half[0], along).min(reach(to.half[1], across));
    if out >= length {
        return None;
    }
    Some([to.centre[0] + u[0] * out, to.centre[1] + u[1] * out])
}

/// What a pack's units are drawn in: the owner's team entry; the warning
/// colour, without a pattern, on an invalid spot.
fn unit_paint(world: &World<'_>, scene: &PlanningScene<'_>, pack: &PackDraw) -> UnitPaint {
    if pack.style == PackStyle::Invalid {
        return UnitPaint {
            fill: Rgba::translucent(scene.colours.invalid, INVALID_OPACITY),
            ink: None,
        };
    }
    team_paint(&world.team_entries, pack.owner, 1.0)
}

/// The mark under a pack: the movable pack's tint and outline; on an
/// invalid spot a tint and a dashed outline in the warning colour.
fn paint_mark(
    canvas: &mut Canvas,
    scene: &PlanningScene<'_>,
    style: PackStyle,
    screen_box: &ScreenBox,
) {
    let (pad, width) = (canvas.exact_px(MARK_PAD), canvas.px(MARK_WIDTH));
    let dash = canvas.dash(INVALID_DASH);
    match style {
        PackStyle::Plain => {}
        PackStyle::Movable => {
            let colour = scene.colours.movable;
            canvas.box_fill(screen_box, pad, Rgba::translucent(colour, MOVABLE_TINT));
            canvas.box_outline(screen_box, pad, width, Rgba::opaque(colour));
        }
        PackStyle::Invalid => {
            let colour = scene.colours.invalid;
            canvas.box_fill(screen_box, pad, Rgba::translucent(colour, INVALID_TINT));
            canvas.box_dashed_outline(screen_box, pad, width, dash, Rgba::opaque(colour));
        }
    }
}

/// The cross of an invalid spot, upright on the screen, at `centre`.
fn paint_cross(canvas: &mut Canvas, centre: [f32; 2]) {
    let (half, width) = (canvas.exact_px(CROSS_SIZE) / 2.0, canvas.px(CROSS_WIDTH));
    canvas.cross(centre, half, width, Rgba::opaque(world_colours().light));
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

/// A circle of `radius` world units around each unit of the pack `id`, each
/// `(centre, radius)` in physical pixels: what a pack's range circles and
/// its minimum range are drawn from. `None` when no pack of `packs` has the
/// ID.
fn circles_around(
    canvas: &Canvas,
    packs: &[PackDraw],
    id: PackId,
    radius: sim::Fx,
) -> Option<Vec<([f32; 2], f32)>> {
    let pack = packs.iter().find(|pack| pack.id == id)?;
    let radius = fx(radius) * canvas.pixels_per_unit();
    Some(
        pack.unit_centres()
            .map(|centre| (canvas.to_screen(centre), radius))
            .collect(),
    )
}

/// Sections 10.5 and 10.6 (A128): range circles, dashed in the light marks
/// colour, each `(centre, radius)` in physical pixels; where they overlap
/// only their outer edge is drawn.
pub(super) fn paint_range_circles(canvas: &mut Canvas, circles: &[([f32; 2], f32)]) {
    let dash = canvas.dash(RANGE_DASH);
    let width = canvas.px(RANGE_WIDTH);
    let colour = Rgba::translucent(world_colours().light, RANGE_OPACITY);
    canvas.dashed_outline(circles, width, dash, colour);
}

/// Sections 10.5 and 10.6 (A128): the ground within a minimum range, each
/// `(centre, radius)` in physical pixels: filled once in the minimum range
/// colour, see-through, and outlined by a solid line of that colour where
/// no other circle of the group covers it. Nothing where the radius is 0.
pub(super) fn paint_min_range(canvas: &mut Canvas, circles: &[([f32; 2], f32)]) {
    if circles.iter().all(|&(_, radius)| radius <= 0.0) {
        return;
    }
    let colour = world_colours().min_range;
    canvas.filled_union(circles, Rgba::translucent(colour, MIN_RANGE_FILL));
    let solid = Dash {
        on: canvas.exact_px(RANGE_DASH.on),
        off: 0.0,
    };
    let width = canvas.px(MIN_RANGE_WIDTH);
    canvas.dashed_outline(circles, width, solid, Rgba::opaque(colour));
}
