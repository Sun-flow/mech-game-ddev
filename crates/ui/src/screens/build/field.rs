//! The field: the arena view as one stop of the Tab order (SPECS.md section
//! 10.5, "Focus and the field" and "Controls"). It turns the mouse into a
//! selection, a drag and edits of the draft plan, and the arrow keys into
//! panning the camera, or, with the setting "Arrow keys move packs" on,
//! into moves of the selected packs (Q148); and it draws what the world's
//! drawing does not: the labels above the packs and the selection box.

use std::sync::Arc;

use camera::{Camera, ScreenPoint, ViewRect, WorldPoint};
use egui::{
    Align2, Color32, EventFilter, FontId, Galley, Id, Key, Painter, PointerButton, Pos2, Rect,
    Response, Role, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo,
};
use session::{DraftEdit, EditRefusal};
use sim::data::CardCategory;
use sim::rules::pack_box;
use sim::{Direction, Fx, PackId, Tech, Vec2};

use super::icons::{self, diamond_row_width, paint_diamond_row, paint_level_arrow};
use super::{Build, FieldPack, LevelMark, State, coach, field_label, info_box, texts};
use crate::base::card_icons::paint_category;
use crate::base::context::text;
use crate::base::focus;
use crate::base::pieces::coach::Deed;
use crate::base::pieces::world_units;
use crate::base::scale;
use crate::base::theme::{COLOURS, CONTROL_OUTLINE, colour, font};
use crate::frame::{DragPreview, UiOutput};

/// The step of the arrow keys moving packs, in world units, with the
/// setting "Arrow keys move packs" on; with Shift held it is 1 (section
/// 12.4, "Step of the arrow keys moving packs"; section 10.5).
const KEY_STEP: i32 = 10;

/// While the grid is shown, dragging snaps to multiples of this (section
/// 10.5, "Grid").
const GRID_STEP: f32 = 10.0;

/// The field's ID: a click on the arena gives it focus.
pub(super) fn field_id() -> Id {
    Id::unique("build_screen_field")
}

/// A drag with the left button over the field, or packs grabbed.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum Drag {
    /// Own packs of this round being moved together (section 10.5, "Move"):
    /// dragged with the button held, or grabbed, when they follow the
    /// cursor with no button held until the next click places them
    /// (section 10.5, "Grabbing"; A123).
    Packs {
        /// The packs.
        packs: Vec<PackId>,
        /// The ground point where the drag started or the packs were
        /// grabbed, in world units.
        origin: WorldPoint,
        /// The offset so far, in whole world units.
        delta: Vec2,
        /// Whether the packs are grabbed rather than dragged.
        grabbed: bool,
    },
    /// A selection box, from where it started on the screen to where the
    /// pointer is, in points (UN16).
    Box {
        /// Where it started.
        origin: Pos2,
        /// Where the pointer is.
        corner: Pos2,
        /// Whether Shift was held: the packs are added to the selection.
        adding: bool,
    },
}

/// Packs drawn away from where the plan shown has them.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Carried {
    /// The packs.
    pub packs: Vec<PackId>,
    /// How far from their place in the plan, in whole world units.
    pub delta: Vec2,
}

impl State {
    /// The packs that are not drawn where the plan shown has them, and how
    /// far from there: those of a drag or a grab, or those let go this
    /// frame. An edit reaches the plan only after the frame that sends it,
    /// so without the second they would jump back to their old place for
    /// one frame (section 10.5, "Controls").
    fn carried(&self) -> Option<(&[PackId], Vec2)> {
        match &self.drag {
            Some(Drag::Packs { packs, delta, .. }) => Some((packs, *delta)),
            _ => self.let_go.as_ref().map(|gone| (&*gone.packs, gone.delta)),
        }
    }
}

/// What the field hands out for the world's drawing.
#[derive(Clone, Debug, Default)]
pub(super) struct Shown {
    /// The packs being dragged.
    pub drag: Option<DragPreview>,
    /// The pack under the pointer, while the pointer rests on the field
    /// (section 10.5: its range circles, A128).
    pub hovered: Option<PackId>,
}

/// What the arrow keys do in the field this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Keys {
    /// Whether the field had focus as the frame began: only then are the
    /// arrow keys its own.
    pub focused: bool,
    /// The accessibility setting "Arrow keys move packs" (section 12.11):
    /// on, they move the selected packs; off, the field does not use them.
    pub arrows_move_packs: bool,
    /// The setting "Pack names" (section 12.11; A196): on, every pack's
    /// label carries its name; off, only that of a pack that is hovered,
    /// selected, dragged or grabbed.
    pub pack_names: bool,
}

/// The camera's projection in the field: points of the interface to world
/// units and back (section 10.12, "Projection").
#[derive(Clone, Copy, Debug)]
pub(super) struct Projection {
    camera: Camera,
    view: ViewRect,
    zoom: f32,
}

impl Projection {
    /// The projection of `camera` in the arena view `field`, in points at
    /// the interface zoom `zoom`; `None` while the camera has no view height
    /// yet or the view is empty, when no point of the field can be picked.
    pub(super) fn new(camera: &Camera, field: Rect, zoom: f32) -> Option<Projection> {
        let height = camera.view_height.current;
        let usable = height.is_finite()
            && height > 0.0
            && camera.rotation.current.is_finite()
            && field.width() > 0.0
            && field.height() > 0.0
            && zoom > 0.0;
        usable.then(|| Projection {
            camera: *camera,
            view: scale::view_rect(field, zoom),
            zoom,
        })
    }

    /// The ground point under a point of the interface.
    pub(super) fn to_world(self, point: Pos2) -> Option<WorldPoint> {
        let screen = ScreenPoint {
            x: point.x * self.zoom,
            y: point.y * self.zoom,
        };
        let world = camera::screen_to_world(&self.camera, self.view, screen);
        (world.x.is_finite() && world.y.is_finite()).then_some(world)
    }

    /// Where a ground point is drawn, in points.
    pub(super) fn to_screen(self, point: WorldPoint) -> Pos2 {
        let screen = camera::world_to_screen(&self.camera, self.view, point);
        egui::pos2(screen.x / self.zoom, screen.y / self.zoom)
    }

    /// The world axis that points most nearly the way `direction` points on
    /// the screen, as a step of one world unit.
    fn axis(self, direction: egui::Vec2) -> Option<Direction> {
        let centre = self.to_screen(WorldPoint {
            x: self.camera.focus.current.x,
            y: self.camera.focus.current.y,
        });
        let from = self.to_world(centre)?;
        let to = self.to_world(centre + direction * 10.0)?;
        Some(dominant_axis(to.x - from.x, to.y - from.y))
    }
}

/// The axis direction along the larger of two components.
fn dominant_axis(dx: f32, dy: f32) -> Direction {
    if dx.abs() >= dy.abs() {
        Direction {
            x: if dx < 0.0 { -1 } else { 1 },
            y: 0,
        }
    } else {
        Direction {
            x: 0,
            y: if dy < 0.0 { -1 } else { 1 },
        }
    }
}

/// The world axis an arrow key moves along without a working camera: from
/// the seat's starting direction, which points up the screen (section
/// 12.5); the screen's right is a quarter turn from it.
pub(super) fn seat_axis(up: Direction, direction: egui::Vec2) -> Direction {
    let right = Direction { x: -up.y, y: up.x };
    let flip = |d: Direction| Direction { x: -d.x, y: -d.y };
    if direction.y < 0.0 {
        up
    } else if direction.y > 0.0 {
        flip(up)
    } else if direction.x > 0.0 {
        right
    } else {
        flip(right)
    }
}

/// A ground point as a whole-unit point of the world, snapped to the grid
/// while it is shown.
pub(super) fn whole_point(point: WorldPoint, grid: bool) -> Vec2 {
    Vec2 {
        x: whole(point.x, grid),
        y: whole(point.y, grid),
    }
}

/// A coordinate rounded to whole units, or to the grid's step.
fn whole(value: f32, grid: bool) -> Fx {
    // Far beyond any arena, and inside what `Fx` holds.
    const LIMIT: f32 = 30_000.0;
    let value = value.clamp(-LIMIT, LIMIT);
    let rounded = if grid {
        (value / GRID_STEP).round() * GRID_STEP
    } else {
        value.round()
    };
    // In range by the clamp; NaN becomes 0.
    Fx::from_int(rounded as i32)
}

/// A pack's box in world units, moved by `delta`.
fn world_box(pack: &FieldPack, delta: Vec2) -> [WorldPoint; 2] {
    let placed = pack_box(pack.kind, pack.centre + delta, pack.rotated);
    [
        WorldPoint {
            x: world_units(placed.min.x),
            y: world_units(placed.min.y),
        },
        WorldPoint {
            x: world_units(placed.max.x),
            y: world_units(placed.max.y),
        },
    ]
}

/// Whether the pack's box holds a ground point.
fn holds(pack: &FieldPack, point: WorldPoint) -> bool {
    let [min, max] = world_box(pack, Vec2::ZERO);
    (min.x..=max.x).contains(&point.x) && (min.y..=max.y).contains(&point.y)
}

/// The pack whose box holds a ground point: the first in the field's order.
fn pack_at<'b>(build: &'b Build<'_>, point: WorldPoint) -> Option<&'b FieldPack> {
    build.planning.packs.iter().find(|pack| holds(pack, point))
}

/// The corners of a pack's box on the screen, moved by `delta`.
fn screen_corners(pack: &FieldPack, delta: Vec2, projection: Projection) -> [Pos2; 4] {
    let [min, max] = world_box(pack, delta);
    [
        projection.to_screen(min),
        projection.to_screen(max),
        projection.to_screen(WorldPoint { x: min.x, y: max.y }),
        projection.to_screen(WorldPoint { x: max.x, y: min.y }),
    ]
}

/// One press of an arrow key: its direction on the screen and whether Shift
/// was held.
#[derive(Clone, Copy, Debug)]
struct Arrow {
    direction: egui::Vec2,
    fine: bool,
}

/// Takes this frame's presses of the arrow keys without Ctrl or Alt.
fn take_arrows(ctx: &egui::Context) -> Vec<Arrow> {
    let mut arrows = Vec::new();
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            let direction = match key {
                Key::ArrowUp => egui::vec2(0.0, -1.0),
                Key::ArrowDown => egui::vec2(0.0, 1.0),
                Key::ArrowLeft => egui::vec2(-1.0, 0.0),
                Key::ArrowRight => egui::vec2(1.0, 0.0),
                _ => return true,
            };
            if modifiers.ctrl || modifiers.alt || modifiers.command {
                return true;
            }
            arrows.push(Arrow {
                direction,
                fine: modifiers.shift,
            });
            false
        });
    });
    arrows
}

/// Shows the field for one frame in `ui`, whose region is the arena view.
pub(super) fn show(
    ui: &mut Ui,
    state: &mut State,
    build: &Build<'_>,
    projection: Option<Projection>,
    keys: Keys,
    refunded: &[PackId],
    out: &mut UiOutput,
) -> Shown {
    let ctx = ui.ctx().clone();
    let rect = ui.max_rect();
    let id = field_id();
    let mut shown = Shown::default();
    // Section 10.11 (A158): the closed chat lines sit right of the shop.
    // Above the Sell button (section 20.10).
    crate::base::pieces::set_chat_corner(&ctx, rect.left(), super::sell::CHAT_RAISE);

    if keys.focused && keys.arrows_move_packs && state.beacon.is_none() {
        move_by_arrow_keys(&ctx, state, build, projection, out);
    }

    let response = ui.interact(rect, id, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(Role::Group, true, text(&texts::FIELD)));
    if response.has_focus() {
        // Section 12.10 (Q156, Q216): Space is not the field's, also where
        // it activates; its binding fires, by default `camera.recentre`.
        focus::leave_space(&ctx, id);
        ctx.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id,
                EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                    tab: false,
                },
            );
        });
    }
    let pressed = response.clicked()
        || response.secondary_clicked()
        || response.drag_started()
        || response.is_pointer_button_down_on();
    if pressed && !response.has_focus() {
        // Section 10.5: "a click on the arena also gives it focus".
        response.request_focus();
    }
    if let Some(projection) = projection {
        if state.beacon.is_some() {
            state.draw_beacon(&ctx, &response, build, projection, keys, out);
        } else {
            mouse(&ctx, &response, state, build, projection, refunded, out);
        }
    }

    shown.drag = state.carried().map(|(packs, delta)| DragPreview {
        packs: packs.to_vec(),
        delta,
        valid: delta == Vec2::ZERO
            || build
                .check(&DraftEdit::Move {
                    packs: packs.to_vec(),
                    delta,
                })
                .is_ok(),
    });

    if let Some(projection) = projection {
        if state.offer.waits_for_pack(build) {
            pack_choice(ui, rect, state, build, projection, &response, out);
        }
        shown.hovered = response
            .hover_pos()
            .and_then(|pos| projection.to_world(pos))
            .and_then(|point| pack_at(build, point))
            .map(|pack| pack.id);
        state.sell_stepped(build, &response, out);
        let own_hovered = response
            .hover_pos()
            .and_then(|pos| own_pack_at(build, projection, pos));
        let for_sale = own_hovered.or(state.selling.stepped);
        let area_of =
            |pack: &FieldPack| Rect::from_points(&screen_corners(pack, Vec2::ZERO, projection));
        if state.selling.on
            && let Some(pack) = for_sale.and_then(|id| build.pack(id))
        {
            super::sell::paint_pointed(&ui.painter_at(rect), area_of(pack));
        }
        let labels = paint_labels(
            ui,
            rect,
            state,
            build,
            projection,
            shown.hovered,
            keys.pack_names,
        );
        if state.selling.on {
            let boxes: Vec<Rect> = build.planning.packs.iter().map(area_of).collect();
            let places: Vec<Rect> = labels.iter().map(|&(_, label)| label).collect();
            let priced: Vec<super::sell::Priced> = super::sell::own_packs(build)
                .map(|pack| super::sell::Priced {
                    paid: pack.paid,
                    area: area_of(pack),
                    label: labels
                        .iter()
                        .find(|(id, _)| *id == pack.id)
                        .map(|&(_, label)| label),
                    pointed: for_sale == Some(pack.id),
                })
                .collect();
            super::sell::paint_values(&ui.painter_at(rect), &priced, &boxes, &places);
        }
    }
    if let Some(Drag::Box { origin, corner, .. }) = &state.drag {
        let painter = ui.painter_at(rect);
        let area = Rect::from_two_pos(*origin, *corner);
        painter.rect_filled(area, 0, colour(COLOURS.accent).gamma_multiply(0.15));
        painter.rect_stroke(
            area,
            0,
            Stroke::new(1.0, colour(COLOURS.accent)),
            StrokeKind::Inside,
        );
    }
    shown
}

/// The arrow keys while the field has focus and the setting "Arrow keys
/// move packs" is on (section 10.5, "Focus and the field"; section 12.10,
/// fixed keys). Each press moves the selected packs, by 10 or by 1 with
/// Shift, along the seat's world axis nearest its direction on the screen
/// (Q132), whatever the key is bound to: the field takes the presses and
/// holds the keys, so `game` fires no binding of theirs. While no selected
/// pack can be moved the field leaves them, and they act through their
/// bindings (Q131). With the setting off the field does not use the arrow
/// keys at all: the camera pans only through the bindings of the pan
/// actions (Q222).
fn move_by_arrow_keys(
    ctx: &egui::Context,
    state: &mut State,
    build: &Build<'_>,
    projection: Option<Projection>,
    out: &mut UiOutput,
) {
    let movable = build.movable(&state.selection);
    if movable.is_empty() {
        return;
    }
    for delta in arrow_steps(ctx, build, projection) {
        let edit = DraftEdit::Move {
            packs: movable.clone(),
            delta,
        };
        if state.edit(out, build, edit) == Err(EditRefusal::NoMoveLeft) {
            state.say(EditRefusal::NoMoveLeft, build.packs_most(), state.now_ms);
        }
    }
}

/// This frame's presses of the arrow keys as steps in the world, taken by
/// the field: by 10, or by 1 with Shift, along the seat's world axis nearest
/// the key's direction on the screen (Q132).
pub(super) fn arrow_steps(
    ctx: &egui::Context,
    build: &Build<'_>,
    projection: Option<Projection>,
) -> Vec<Vec2> {
    // Section 12.10 (Q148, Q153): while they move something the arrow keys
    // are the field's, not their bindings'.
    focus::hold_keys(
        ctx,
        &[
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
        ],
    );
    take_arrows(ctx)
        .iter()
        .map(|arrow| {
            let axis = projection
                .and_then(|projection| projection.axis(arrow.direction))
                .unwrap_or_else(|| seat_axis(build.camera_up(), arrow.direction));
            let step = if arrow.fine { 1 } else { KEY_STEP };
            Vec2 {
                x: Fx::from_int(i32::from(axis.x) * step),
                y: Fx::from_int(i32::from(axis.y) * step),
            }
        })
        .collect()
}

/// The mouse over the field (section 10.5, "Controls").
fn mouse(
    ctx: &egui::Context,
    response: &Response,
    state: &mut State,
    build: &Build<'_>,
    projection: Projection,
    refunded: &[PackId],
    out: &mut UiOutput,
) {
    let shift = ctx.input(|input| input.modifiers.shift);
    if state.offer.waits_for_pack(build) {
        // Section 20.10: "a click on the field chooses a pack and selects
        // nothing", and nothing is dragged.
        if response.clicked_by(PointerButton::Primary)
            && let Some(pack) = response
                .interact_pointer_pos()
                .and_then(|pos| choosable_at(state, build, projection, pos))
        {
            state.choose_pack(build, out, pack);
        }
        return;
    }
    if state.selling.on {
        // Section 20.10: a click on one of the player's packs sells it, and
        // nothing is selected or dragged.
        if response.clicked_by(PointerButton::Primary)
            && let Some(pack) = response
                .interact_pointer_pos()
                .and_then(|pos| own_pack_at(build, projection, pos))
        {
            state.sell(build, out, pack);
        }
        return;
    }
    // A right or a middle click on the field: the button pressed and
    // released without a drag, which goes on panning the camera (section
    // 10.12).
    let right_click = response.clicked_by(PointerButton::Secondary);
    let middle_click = response.clicked_by(PointerButton::Middle);
    if matches!(state.drag, Some(Drag::Packs { grabbed: true, .. })) {
        // Grabbed packs follow the cursor wherever it is, and the next
        // left click on the field, or the release that ends a left drag
        // on it, places them (section 10.5, "Grabbing"; A123). They stay
        // centred on it also when a turn at the zone's edge moved them.
        if let Some(Drag::Packs { packs, origin, .. }) = &mut state.drag {
            let turned = first_turned(build, packs);
            if turned != state.grab_turned
                && let Some(centre) = centre_of(build, packs)
            {
                *origin = centre;
                state.grab_turned = turned;
            }
        }
        if let Some(pointer) = ctx.input(|input| input.pointer.latest_pos()) {
            follow_drag(state, projection, pointer);
        }
        // The release is read from the pointer: the interface library ends
        // its own drag when any button is released, as after a middle
        // click made while the left button is held.
        let (pressed, released) = ctx.input(|input| {
            (
                input.pointer.button_pressed(PointerButton::Primary),
                input.pointer.button_released(PointerButton::Primary),
            )
        });
        state.placing |= pressed && response.is_pointer_button_down_on();
        if response.clicked_by(PointerButton::Primary)
            || response.drag_stopped_by(PointerButton::Primary)
            || (released && state.placing)
        {
            place_grabbed(ctx, state, build, out);
        } else if right_click {
            // A right click puts them back, as Escape does, and keeps the
            // selection.
            state.put_back(ctx);
        } else if middle_click {
            // A middle click turns them, as `build.rotate` does.
            state.rotate(ctx, build, out);
        }
        return;
    }
    // A drag with the left button held lasts until that button is let go:
    // the interface library ends its own drag when any button is released,
    // as after a middle click or a right drag made meanwhile.
    // When the window loses the focus its release may never be seen, so
    // the drag is dropped.
    let left = ctx.input(|input| input.events.contains(&egui::Event::WindowFocused(false)));
    if left && state.drag.take().is_some() {
        return;
    }
    let held = state.drag.is_some();
    let (left_down, left_released, middle_clicked) = ctx.input(|input| {
        (
            input.pointer.button_down(PointerButton::Primary),
            input.pointer.button_released(PointerButton::Primary),
            input.pointer.button_clicked(PointerButton::Middle),
        )
    });
    if !held && response.drag_started_by(PointerButton::Primary) {
        let origin = ctx
            .input(|input| input.pointer.press_origin())
            .or_else(|| response.interact_pointer_pos());
        start_drag(state, build, projection, origin, shift);
    }
    if state.drag.is_some() {
        let pointer = response
            .interact_pointer_pos()
            .or_else(|| ctx.input(|input| input.pointer.latest_pos()));
        if let Some(pointer) = pointer {
            follow_drag(state, projection, pointer);
        }
        // A middle click while packs are dragged turns them, as
        // `build.rotate` does, wherever the cursor is.
        if held && middle_clicked && matches!(state.drag, Some(Drag::Packs { .. })) {
            state.rotate(ctx, build, out);
        }
        if left_released || !left_down {
            if refunded.is_empty() {
                end_drag(ctx, state, build, projection, out);
            } else {
                refund_drag(state, build, refunded, out);
            }
        }
        return;
    }
    if right_click {
        // A right click with nothing grabbed clears the selection, on a
        // pack as on the ground, also after Lock in.
        if !state.selection.is_empty() {
            state.selection.clear();
            coach::note(ctx, Deed::Deselect);
        }
    } else if response.clicked_by(PointerButton::Primary) {
        let ground = response
            .interact_pointer_pos()
            .and_then(|pos| projection.to_world(pos));
        let picked = ground
            .and_then(|point| pack_at(build, point))
            .map(|pack| pack.id);
        match (picked, shift) {
            // A click on a pack that is already selected grabs the
            // selection's movable packs; if none can be moved it only
            // selects, as before (section 10.5, "Grabbing"; A123).
            (Some(id), false)
                if state.selection.contains(&id)
                    && ground.is_some_and(|origin| grab(state, build, origin)) =>
            {
                coach::note(ctx, Deed::Grab);
            }
            (Some(id), false) => {
                if !state.selection.contains(&id) {
                    coach::note(ctx, Deed::Select);
                }
                state.selection = vec![id];
            }
            (Some(id), true) => {
                if state.selection.contains(&id) {
                    state.selection.retain(|&selected| selected != id);
                } else {
                    state.selection.push(id);
                    coach::note(ctx, Deed::Select);
                }
            }
            (None, false) => state.selection.clear(),
            (None, true) => {}
        }
    }
}

/// The player's own pack at `pos`.
pub(super) fn own_pack_at(build: &Build<'_>, projection: Projection, pos: Pos2) -> Option<PackId> {
    let point = projection.to_world(pos)?;
    let hit = super::sell::own_packs(build).find(|pack| holds(pack, point));
    hit.map(|pack| pack.id)
}

/// Of the packs a waiting card can be given, the one at `pos`.
fn choosable_at(
    state: &State,
    build: &Build<'_>,
    projection: Projection,
    pos: Pos2,
) -> Option<PackId> {
    let point = projection.to_world(pos)?;
    let packs = state.offer.packs(build);
    let hit = packs.iter().find(|pack| holds(pack, point));
    hit.map(|pack| pack.id)
}

/// The field while a card waits for a pack (section 20.10): Enter on the
/// field chooses the pack stepped to, the packs that can be chosen have a
/// dashed outline, and the one under the pointer, or else the one stepped
/// to, says what the card would do to it.
fn pack_choice(
    ui: &Ui,
    rect: Rect,
    state: &mut State,
    build: &Build<'_>,
    projection: Projection,
    response: &Response,
    out: &mut UiOutput,
) {
    let enter = response.has_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if enter && let Some(pack) = state.offer.stepped() {
        state.choose_pack(build, out, pack);
        return;
    }
    let boxes: Vec<(PackId, Rect)> = state
        .offer
        .packs(build)
        .into_iter()
        .map(|pack| {
            let corners = screen_corners(pack, Vec2::ZERO, projection);
            (pack.id, Rect::from_points(&corners))
        })
        .collect();
    let pointed = response
        .hover_pos()
        .and_then(|pos| Some((choosable_at(state, build, projection, pos)?, pos)));
    let on = pointed.or_else(|| {
        let id = state.offer.stepped()?;
        let (_, area) = boxes.iter().find(|(listed, _)| *listed == id)?;
        Some((id, area.right_bottom()))
    });
    let on = on.and_then(|(id, at)| Some((id, at, state.offer.effect(build, build.pack(id)?)?)));
    super::offer::paint_pack_choice(&ui.painter_at(rect), &boxes, on);
}

/// A drag starts at `origin`: on a pack that can be moved it moves the
/// selection, selecting that pack first if it is not selected; anywhere else
/// it draws a selection box.
fn start_drag(
    state: &mut State,
    build: &Build<'_>,
    projection: Projection,
    origin: Option<Pos2>,
    adding: bool,
) {
    let Some(origin) = origin else {
        return;
    };
    let ground = projection.to_world(origin);
    let picked = ground.and_then(|point| pack_at(build, point));
    match (picked, ground) {
        (Some(pack), Some(ground)) if build.can_move(pack) => {
            if !state.selection.contains(&pack.id) {
                if adding {
                    state.selection.push(pack.id);
                } else {
                    state.selection = vec![pack.id];
                }
            }
            state.drag = Some(Drag::Packs {
                packs: build.movable(&state.selection),
                origin: ground,
                delta: Vec2::ZERO,
                grabbed: false,
            });
        }
        _ => {
            state.drag = Some(Drag::Box {
                origin,
                corner: origin,
                adding,
            });
        }
    }
}

/// The pointer is at `pointer` while the button is held.
fn follow_drag(state: &mut State, projection: Projection, pointer: Pos2) {
    let grid = state.grid;
    match &mut state.drag {
        Some(Drag::Packs { origin, delta, .. }) => {
            if let Some(point) = projection.to_world(pointer) {
                *delta = whole_point(
                    WorldPoint {
                        x: point.x - origin.x,
                        y: point.y - origin.y,
                    },
                    grid,
                );
            }
        }
        Some(Drag::Box { corner, .. }) => *corner = pointer,
        None => {}
    }
}

/// The button is released: a move is sent as one edit if the plan accepts
/// it, and a box selects every own pack of this round whose centre is inside
/// it (UN16).
fn end_drag(
    ctx: &egui::Context,
    state: &mut State,
    build: &Build<'_>,
    projection: Projection,
    out: &mut UiOutput,
) {
    match state.drag.take() {
        Some(Drag::Packs { packs, delta, .. }) => {
            if delta != Vec2::ZERO
                && !packs.is_empty()
                && move_packs(state, build, out, packs, delta)
            {
                coach::note(ctx, Deed::DragDrop);
            }
        }
        Some(Drag::Box {
            origin,
            corner,
            adding,
        }) => {
            let area = Rect::from_two_pos(origin, corner);
            let inside: Vec<PackId> = build
                .planning
                .packs
                .iter()
                .filter(|pack| pack.this_round())
                .filter(|pack| {
                    area.contains(projection.to_screen(WorldPoint {
                        x: world_units(pack.centre.x),
                        y: world_units(pack.centre.y),
                    }))
                })
                .map(|pack| pack.id)
                .collect();
            if !adding {
                state.selection.clear();
            }
            for id in inside {
                if !state.selection.contains(&id) {
                    state.selection.push(id);
                }
            }
            // The box grabs the movable packs of the selection it leaves,
            // Shift held or not (section 10.5, "Grabbing"; A123).
            if let Some(origin) = projection.to_world(corner)
                && grab(state, build, origin)
            {
                coach::note(ctx, Deed::BoxGrab);
            }
        }
        None => {}
    }
}

/// The button is released over the shop: the dragged packs in `refunded`
/// are given back.
fn refund_drag(state: &mut State, build: &Build<'_>, refunded: &[PackId], out: &mut UiOutput) {
    let Some(Drag::Packs { delta, .. }) = state.drag.take() else {
        return;
    };
    let sent = state.edits_sent;
    state.refund(build, out, refunded);
    if state.edits_sent > sent {
        state.let_go = Some(Carried {
            packs: refunded.to_vec(),
            delta,
        });
    }
}

/// Sends the move of `packs` as one edit, and returns whether the plan
/// accepts it. One that would take more moves than are left says so (R20.23);
/// a spot that is not free was marked while the packs were over it.
fn move_packs(
    state: &mut State,
    build: &Build<'_>,
    out: &mut UiOutput,
    packs: Vec<PackId>,
    delta: Vec2,
) -> bool {
    let edit = DraftEdit::Move {
        packs: packs.clone(),
        delta,
    };
    match state.edit(out, build, edit) {
        Ok(()) => {
            state.let_go = Some(Carried { packs, delta });
            true
        }
        Err(refusal) => {
            if refusal == EditRefusal::NoMoveLeft {
                state.say(refusal, build.packs_most(), state.now_ms);
            }
            false
        }
    }
}

/// Grabs the movable packs of the selection, centred on the cursor at
/// `cursor`, the ground point under it: the origin is the centre of the box
/// around all of them, so they jump to the cursor and keep their places
/// relative to one another (section 10.5, "Grabbing"; A124, Q237). Returns
/// whether any pack was grabbed.
fn grab(state: &mut State, build: &Build<'_>, cursor: WorldPoint) -> bool {
    let packs = build.movable(&state.selection);
    let Some(origin) = centre_of(build, &packs) else {
        return false;
    };
    let delta = whole_point(
        WorldPoint {
            x: cursor.x - origin.x,
            y: cursor.y - origin.y,
        },
        state.grid,
    );
    state.placing = false;
    state.grab_turned = first_turned(build, &packs);
    state.drag = Some(Drag::Packs {
        packs,
        origin,
        delta,
        grabbed: true,
    });
    true
}

/// Whether the first of `packs` is turned; `None` when it is gone.
fn first_turned(build: &Build<'_>, packs: &[PackId]) -> Option<bool> {
    Some(build.pack(*packs.first()?)?.rotated)
}

/// The centre of the box around the boxes of `packs`, in world units;
/// `None` for no pack.
fn centre_of(build: &Build<'_>, packs: &[PackId]) -> Option<WorldPoint> {
    let boxes: Vec<[WorldPoint; 2]> = packs
        .iter()
        .filter_map(|&id| build.pack(id))
        .map(|pack| world_box(pack, Vec2::ZERO))
        .collect();
    let first = boxes.first()?;
    let [mut min, mut max] = *first;
    for [low, high] in &boxes {
        min.x = min.x.min(low.x);
        min.y = min.y.min(low.y);
        max.x = max.x.max(high.x);
        max.y = max.y.max(high.y);
    }
    Some(WorldPoint {
        x: (min.x + max.x) / 2.0,
        y: (min.y + max.y) / 2.0,
    })
}

/// The click that places grabbed packs: the grab ends, and the move is
/// sent as one edit if it has an offset and the plan accepts it; on a spot
/// where it would be refused nothing is sent and the packs stay where they
/// were before they were grabbed, as after a refused drag (section 10.5,
/// "Grabbing"; A123).
fn place_grabbed(ctx: &egui::Context, state: &mut State, build: &Build<'_>, out: &mut UiOutput) {
    if let Some(Drag::Packs { packs, delta, .. }) = state.drag.take()
        && (delta == Vec2::ZERO || move_packs(state, build, out, packs, delta))
    {
        coach::note(ctx, Deed::Place);
    }
}

/// The marks of a pack's label (section 10.5, A188), in points: a level
/// diamond's side, the level-up arrow's width and height, and the space
/// before each.
const LABEL_DIAMOND: f32 = 6.0;
const LABEL_ARROW: [f32; 2] = [9.0, 10.0];
const LABEL_SPACE: f32 = 4.0;
/// The side of the mark of a pack dropped this round (section 20.10), in
/// points.
const LABEL_DROP: f32 = 12.0;

/// The tech line of a pack's label (section 10.5, A196), in points: a
/// tile's side and the space between two tiles; the space between the
/// tiles and the level line, in which the level bars stand; the side of a
/// stat's icon in a tile and the size of a behaviour tech's two letters;
/// a level bar's width and height, which is also the space around it.
const TECH_TILE: f32 = 14.0;
const TECH_TILE_SPACE: f32 = 2.0;
const TECH_LINE_SPACE: f32 = 3.0;
const TECH_ICON: f32 = 12.0;
const TECH_LETTERS: f32 = 7.0;
const TECH_BAR: [f32; 2] = [3.0, 1.0];

/// One tile of a pack's tech line (section 10.5, A196): a tech the pack's
/// owner has for its kind, and the level they have it at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct TechMark {
    pub(super) tech: Tech,
    pub(super) level: u8,
}

impl TechMark {
    /// How many bars stand under the tile: two or three for a tech owned
    /// at level 2 or 3, none at level 1.
    pub(super) fn bars(self) -> usize {
        if self.level >= 2 {
            usize::from(self.level.min(3))
        } else {
            0
        }
    }
}

/// The tech line of `pack` (section 10.5, A196): the techs its owner has
/// for its kind, in the order of section 12.3, each with its level; for
/// the local player with the techs and levels of the draft plan, as the
/// info box counts them (Q139), for another player those of the match
/// state, which they had in the last battle.
pub(super) fn tech_marks(build: &Build<'_>, pack: &FieldPack) -> Vec<TechMark> {
    let owned = info_box::player_techs(build, pack.owner, pack.kind);
    info_box::techs_open_to(build, pack.owner, pack.kind)
        .into_iter()
        .filter_map(|tech| {
            let level = owned.iter().filter(|&&has| has == tech).count();
            (level > 0).then(|| TechMark {
                tech,
                level: u8::try_from(level).unwrap_or(u8::MAX),
            })
        })
        .collect()
}

/// The width of a level line: the mark of a drop, its words, its diamonds and the arrow, each
/// [`LABEL_SPACE`] after what is before it; 0 for a line with nothing on
/// it, which is not drawn.
pub(super) fn level_line_width(dropped: bool, words: f32, diamonds: usize, arrow: bool) -> f32 {
    let parts = [
        if dropped { LABEL_DROP } else { 0.0 },
        words,
        diamond_row_width(diamonds, LABEL_DIAMOND),
        if arrow { LABEL_ARROW[0] } else { 0.0 },
    ];
    let shown = parts.iter().filter(|&&part| part > 0.0).count();
    parts.iter().sum::<f32>() + LABEL_SPACE * shown.saturating_sub(1) as f32
}

/// The width of a tech line of `tiles` tiles; 0 for none.
pub(super) fn tech_line_width(tiles: usize) -> f32 {
    if tiles == 0 {
        0.0
    } else {
        TECH_TILE * tiles as f32 + TECH_TILE_SPACE * (tiles - 1) as f32
    }
}

/// The size of a label whose level line is `level_line` wide, 0 for none,
/// and `row` high, with `tiles` tech tiles: the width of its wider line,
/// and the height of both with the space under the tiles. Zero for a pack
/// with neither line, which has no label.
pub(super) fn label_size(level_line: f32, row: f32, tiles: usize) -> egui::Vec2 {
    let mut height = 0.0;
    if level_line > 0.0 {
        height += row;
    }
    if tiles > 0 {
        height += TECH_TILE + TECH_LINE_SPACE;
    }
    egui::vec2(level_line.max(tech_line_width(tiles)), height)
}

/// Above each pack's box, its label of up to two lines (section 10.5;
/// A99, A188, A196). The level line, the lower one: the pack's name in
/// small muted text, where it shows, then its level as diamonds in the
/// text colour and, for an own pack that can level, the level-up arrow in
/// the success colour. The tech line, above it: one tile for each tech
/// the pack's owner has for its kind. With `pack_names` off a name shows
/// only for a pack that is hovered, selected, dragged or grabbed. The
/// packs being dragged carry their label along. Labels never overlap
/// (A157): they are placed one by one, the dragged, selected and hovered
/// packs' first, then the rest in the order the packs were bought, each
/// just above its box or raised to stand [`LABEL_RAISE`] above a placed
/// label it would cover, at most twice; one that still covers a placed
/// label is not drawn. Returns where each label drawn stands.
fn paint_labels(
    ui: &Ui,
    rect: Rect,
    state: &State,
    build: &Build<'_>,
    projection: Projection,
    hovered: Option<PackId>,
    pack_names: bool,
) -> Vec<(PackId, Rect)> {
    let painter = ui.painter_at(rect);
    let small = font(&TextStyle::Small);
    let muted: Color32 = colour(COLOURS.muted_text);
    let (carried, offset) = state.carried().unwrap_or((&[], Vec2::ZERO));
    let rank = |pack: &FieldPack| {
        if carried.contains(&pack.id) {
            0
        } else if state.selection.contains(&pack.id) {
            1
        } else if hovered == Some(pack.id) {
            2
        } else {
            3
        }
    };
    let mut order: Vec<&FieldPack> = build.planning.packs.iter().collect();
    // A stable sort keeps the order the packs were bought within a rank.
    order.sort_by_key(|pack| rank(pack));
    let mut placed: Vec<Rect> = Vec::new();
    let mut labels = Vec::new();
    for pack in order {
        let delta = if carried.contains(&pack.id) {
            offset
        } else {
            Vec2::ZERO
        };
        let corners = screen_corners(pack, delta, projection);
        let top = corners
            .iter()
            .map(|corner| corner.y)
            .fold(f32::MAX, f32::min);
        let centre_x = corners.iter().map(|corner| corner.x).sum::<f32>() / 4.0;
        let anchor = egui::pos2(centre_x, top - 2.0);
        if !rect.expand(40.0).contains(anchor) {
            continue;
        }
        let mark = build.level_mark(pack);
        let named = pack_names || rank(pack) < 3;
        let words = field_label(pack.kind, mark.level, named);
        // The galley of no words is still one row of small text high.
        let galley = painter.layout_no_wrap(words, small.clone(), muted);
        let words_size = galley.size();
        let level_line =
            level_line_width(mark.dropped, words_size.x, mark.diamonds(), mark.can_level);
        let techs = tech_marks(build, pack);
        let size = label_size(level_line, words_size.y, techs.len());
        if size.y <= 0.0 {
            continue;
        }
        let Some(label) = place_label(&placed, anchor, size) else {
            continue;
        };
        placed.push(label);
        labels.push((pack.id, label));
        let mut tiles_bottom = label.bottom() - TECH_LINE_SPACE;
        if level_line > 0.0 {
            let row = Rect::from_min_max(
                egui::pos2(
                    label.center().x - level_line / 2.0,
                    label.bottom() - words_size.y,
                ),
                egui::pos2(label.center().x + level_line / 2.0, label.bottom()),
            );
            tiles_bottom = row.top() - TECH_LINE_SPACE;
            paint_level_line(&painter, row, galley, mark);
        }
        let left = label.center().x - tech_line_width(techs.len()) / 2.0;
        for (index, tech) in techs.into_iter().enumerate() {
            let x = left + (TECH_TILE + TECH_TILE_SPACE) * index as f32;
            let tile = Rect::from_min_size(
                egui::pos2(x, tiles_bottom - TECH_TILE),
                egui::Vec2::splat(TECH_TILE),
            );
            paint_tech_mark(&painter, tile, tech);
        }
    }
    labels
}

/// How far above a placed label a label that would cover it is raised, in
/// points (section 10.5; A157).
const LABEL_RAISE: f32 = 1.0;

/// Where a label of `size` goes among the labels `placed` (section 10.5;
/// A157): with the middle of its lower edge at `anchor`, or, where it
/// would cover a placed label there, raised to stand [`LABEL_RAISE`]
/// above the label it covers, at most twice; `None` where it still covers
/// one, and it is not drawn.
pub(super) fn place_label(placed: &[Rect], anchor: Pos2, size: egui::Vec2) -> Option<Rect> {
    let mut label =
        Rect::from_min_size(egui::pos2(anchor.x - size.x / 2.0, anchor.y - size.y), size);
    for _ in 0..2 {
        let Some(covered) = placed.iter().find(|other| other.intersects(label)) else {
            return Some(label);
        };
        label = label.translate(egui::vec2(
            0.0,
            covered.top() - LABEL_RAISE - label.bottom(),
        ));
    }
    (!placed.iter().any(|other| other.intersects(label))).then_some(label)
}

/// Paints a label's level line in `row`: the mark of a drop, the words, then the diamonds,
/// then the arrow, each [`LABEL_SPACE`] after what is before it and the
/// first at the row's start.
fn paint_level_line(painter: &Painter, row: Rect, words: Arc<Galley>, mark: LevelMark) {
    let mut left = egui::pos2(row.left(), row.center().y);
    if mark.dropped {
        let icon = Rect::from_min_size(
            egui::pos2(left.x, left.y - LABEL_DROP / 2.0),
            egui::Vec2::splat(LABEL_DROP),
        );
        paint_category(
            painter,
            icon.shrink(1.0),
            CardCategory::UnitDrop,
            colour(COLOURS.success),
        );
        left.x += LABEL_DROP + LABEL_SPACE;
    }
    let words_width = words.size().x;
    if words_width > 0.0 {
        painter.galley(
            egui::pos2(left.x, row.top()),
            words,
            colour(COLOURS.muted_text),
        );
        left.x += words_width + LABEL_SPACE;
    }
    let diamonds = diamond_row_width(mark.diamonds(), LABEL_DIAMOND);
    if diamonds > 0.0 {
        let ink = colour(COLOURS.text);
        paint_diamond_row(painter, left, mark.diamonds(), LABEL_DIAMOND, ink);
        left.x += diamonds + LABEL_SPACE;
    }
    if mark.can_level {
        let arrow = Rect::from_min_size(
            egui::pos2(left.x, left.y - LABEL_ARROW[1] / 2.0),
            LABEL_ARROW.into(),
        );
        paint_level_arrow(painter, arrow, colour(COLOURS.success));
    }
}

/// Paints one tile of a tech line in `tile` (section 10.5, A196): its
/// outline in the control outline colour, the icon the tech's tile has in
/// the info box, a stat's icon or a behaviour tech's two letters, in the
/// text colour, and under it the bars of a tech owned at level 2 or 3.
fn paint_tech_mark(painter: &Painter, tile: Rect, mark: TechMark) {
    let ink = colour(COLOURS.text);
    painter.rect_stroke(
        tile,
        0,
        Stroke::new(1.0, colour(CONTROL_OUTLINE)),
        StrokeKind::Inside,
    );
    match icons::tech_stat(mark.tech) {
        Some(stat) => {
            let icon = Rect::from_center_size(tile.center(), egui::Vec2::splat(TECH_ICON));
            icons::paint(painter, icon, stat, ink);
        }
        None => {
            painter.text(
                tile.center(),
                Align2::CENTER_CENTER,
                texts::tech_letters(mark.tech).unwrap_or_default(),
                FontId::proportional(TECH_LETTERS),
                ink,
            );
        }
    }
    let bars = mark.bars();
    if bars == 0 {
        return;
    }
    let [width, height] = TECH_BAR;
    let step = width + height;
    let row = width * bars as f32 + height * (bars - 1) as f32;
    let left = tile.center().x - row / 2.0;
    for index in 0..bars {
        let bar = Rect::from_min_size(
            egui::pos2(left + step * index as f32, tile.bottom() + height),
            egui::vec2(width, height),
        );
        painter.rect_filled(bar, 0, ink);
    }
}
