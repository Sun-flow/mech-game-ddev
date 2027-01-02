//! Drawing a beacon on the Build screen (SPECS.md section 20.10, "Moves and
//! beacons"; R20.25; P71.13): the button "Beacon" of the top bar and the
//! mode it stands for, in which three clicks, or three presses of Enter, set
//! the circle, the bend and the end; and the label that counts the units
//! that follow.

use camera::WorldPoint;
use egui::{
    Button, Key, PointerButton, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, Ui,
    UiBuilder, WidgetInfo,
};
use session::{DraftEdit, EditRefusal};
use sim::data::{layout, rule_constants};
use sim::rules::{has_beacon, may_place_beacon};
use sim::state::{follows_beacon, pack_unit_positions};
use sim::{BeaconFault, Fx, PlannedBeacon, Vec2};

use super::field::{self, Keys, Projection};
use super::sell::own_packs;
use super::{Build, State, sell, texts};
use crate::base::context::text;
use crate::base::focus;
use crate::base::pieces::{NUMBER, fill, text_width, world_units};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, colour, font,
};
use crate::frame::{BeaconDrawing, UiOutput};

/// The space between the circle and its label, and around the label's
/// words, in points.
const LABEL_GAP: f32 = 8.0;
const LABEL_PADDING: egui::Vec2 = egui::vec2(8.0, 4.0);

/// A beacon being drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Drawing {
    /// The circle's centre, once set.
    centre: Option<Vec2>,
    /// The bend, once set.
    bend: Option<Vec2>,
    /// Where the next point would be set.
    at: Vec2,
    /// Whether the keys put `at` where it is: it then stays until the
    /// pointer moves.
    by_keys: bool,
}

impl Drawing {
    /// The points set so far with the one that would be set next.
    fn preview(&self, valid: bool) -> BeaconDrawing {
        let points = [self.centre, self.bend, Some(self.at)];
        let mut points = points.into_iter().flatten();
        BeaconDrawing {
            centre: points.next().unwrap_or(self.at),
            bend: points.next(),
            end: points.next(),
            valid,
        }
    }

    /// The beacon as far as it is drawn: a point not reached yet lies where
    /// the one before it does, so that the rule can be asked at each point.
    fn so_far(&self) -> PlannedBeacon {
        let centre = self.centre.unwrap_or(self.at);
        PlannedBeacon {
            centre,
            bend: self.bend.unwrap_or(self.at),
            end: self.at,
        }
    }
}

/// Whether the local player has a beacon to draw this round (R20.25): the
/// top bar's button shows only then.
pub(super) fn has_one(build: &Build<'_>) -> bool {
    build
        .planning
        .buyer
        .as_ref()
        .is_some_and(|player| has_beacon(build.state(), player))
}

/// Why the next point of `drawing` cannot be set where it is.
fn fault(build: &Build<'_>, drawing: &Drawing) -> Option<BeaconFault> {
    let player = build.planning.buyer.as_ref()?;
    may_place_beacon(build.state(), player, &drawing.so_far()).err()
}

impl State {
    /// Brings a beacon being drawn up to this frame's view: Lock in, a card
    /// that waits for a pack and a card given back end the drawing.
    pub(super) fn begin_beacon(&mut self, build: &Build<'_>) {
        if !build.planning() || !has_one(build) || self.offer.waits_for_pack(build) {
            self.beacon = None;
        }
    }

    /// The button "Beacon" was pressed: the drawing starts, or stops.
    pub(super) fn toggle_beacon(&mut self, ctx: &egui::Context, build: &Build<'_>) {
        if !build.planning() {
            self.say_locked(self.now_ms);
            return;
        }
        if self.beacon.take().is_some() {
            return;
        }
        // Only one mode takes the next click on the field.
        if self.offer.waits_for_pack(build) {
            self.offer.drop_wait();
        }
        self.selling = sell::Selling::default();
        self.drag = None;
        self.notice = None;
        let selected = self.selection.last().copied();
        self.selection.clear();
        let mut own = own_packs(build);
        let first = own_packs(build)
            .find(|pack| Some(pack.id) == selected)
            .or_else(|| own.next())
            .map(|pack| pack.centre);
        let at = first.or_else(|| {
            let zone = build.seat?.deploy_zone;
            Some(Vec2 {
                x: Fx::from_int((zone.min.x + zone.max.x).floor() / 2),
                y: Fx::from_int((zone.min.y + zone.max.y).floor() / 2),
            })
        });
        self.beacon = Some(Drawing {
            centre: None,
            bend: None,
            at: at.unwrap_or(Vec2::ZERO),
            by_keys: true,
        });
        focus::start_on(ctx, field::field_id());
    }

    /// Escape or a right click while a beacon is drawn: the last point set
    /// goes, or the drawing stops when there is none.
    pub(super) fn drop_beacon_point(&mut self) {
        match &mut self.beacon {
            Some(Drawing { bend, .. }) if bend.is_some() => *bend = None,
            Some(Drawing { centre, .. }) if centre.is_some() => *centre = None,
            _ => self.beacon = None,
        }
    }

    /// While a beacon is drawn `build.next_pack` and `build.previous_pack`
    /// bring the next point to the centres of the player's packs in turn.
    pub(super) fn step_beacon(&mut self, build: &Build<'_>, forward: bool) {
        let own: Vec<Vec2> = own_packs(build).map(|pack| pack.centre).collect();
        let Some(drawing) = self.beacon.as_mut().filter(|_| !own.is_empty()) else {
            return;
        };
        let current = own.iter().position(|&centre| centre == drawing.at);
        let next = match (current, forward) {
            (Some(index), true) => (index + 1) % own.len(),
            (Some(index), false) => (index + own.len() - 1) % own.len(),
            (None, true) => 0,
            (None, false) => own.len() - 1,
        };
        drawing.at = own[next];
        drawing.by_keys = true;
    }

    /// The mouse and the keys over the field while a beacon is drawn: the
    /// next point follows the pointer or the arrow keys, and a click or
    /// Enter sets it.
    pub(super) fn draw_beacon(
        &mut self,
        ctx: &egui::Context,
        response: &Response,
        build: &Build<'_>,
        projection: Projection,
        keys: Keys,
        out: &mut UiOutput,
    ) {
        let grid = self.grid;
        let Some(drawing) = &mut self.beacon else {
            return;
        };
        if keys.focused {
            let row = layout(build.state().layout);
            for step in field::arrow_steps(ctx, build, Some(projection)) {
                let within = |value: Fx, most: Fx| value.max(Fx::ZERO).min(most);
                drawing.at = Vec2 {
                    x: within(drawing.at.x + step.x, row.arena_width),
                    y: within(drawing.at.y + step.y, row.arena_height),
                };
                drawing.by_keys = true;
            }
        }
        let clicked = response.clicked_by(PointerButton::Primary);
        let moved = ctx.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
        let pointer = if clicked {
            response.interact_pointer_pos()
        } else {
            response.hover_pos().filter(|_| moved || !drawing.by_keys)
        };
        if let Some(pos) = pointer
            && let Some(ground) = projection.to_world(pos)
        {
            // "It snaps to the centre of a pack of the player's clicked".
            let pack = field::own_pack_at(build, projection, pos)
                .filter(|_| drawing.centre.is_none())
                .and_then(|id| build.pack(id));
            drawing.at = pack.map_or_else(|| field::whole_point(ground, grid), |pack| pack.centre);
            drawing.by_keys = false;
        }
        let enter = keys.focused && ctx.input(|input| input.key_pressed(Key::Enter));
        if clicked || enter {
            self.set_beacon_point(build, out);
        } else if response.clicked_by(PointerButton::Secondary) {
            self.drop_beacon_point();
        }
    }

    /// Sets the next point where it is, or says why it cannot be there. The
    /// third puts the beacon in the draft.
    fn set_beacon_point(&mut self, build: &Build<'_>, out: &mut UiOutput) {
        let Some(mut drawing) = self.beacon else {
            return;
        };
        if let Some(fault) = fault(build, &drawing) {
            let refusal = EditRefusal::Beacon(fault);
            self.say(refusal, build.packs_most(), self.now_ms);
            return;
        }
        self.notice = None;
        if drawing.centre.is_none() {
            drawing.centre = Some(drawing.at);
        } else if drawing.bend.is_none() {
            drawing.bend = Some(drawing.at);
        } else {
            let beacon = drawing.so_far();
            match self.edit(out, build, DraftEdit::DrawBeacon { beacon }) {
                Ok(()) => {
                    self.beacon = None;
                    self.beacon_set = Some(drawing);
                }
                Err(refusal) => self.say(refusal, build.packs_most(), self.now_ms),
            }
            return;
        }
        self.beacon = Some(drawing);
    }

    /// The beacon being drawn, or the one set this frame, which the draft
    /// shows from the next on.
    fn beacon_shown(&self) -> Option<&Drawing> {
        self.beacon.as_ref().or(self.beacon_set.as_ref())
    }

    /// The beacon being drawn, for the world's drawing.
    pub(super) fn beacon_drawn(&self, build: &Build<'_>) -> Option<BeaconDrawing> {
        let drawing = self.beacon_shown()?;
        Some(drawing.preview(fault(build, drawing).is_none()))
    }
}

/// The hint line while a beacon is drawn: what the next click sets.
pub(super) fn hint(drawing: &Drawing) -> &'static str {
    text(match (drawing.centre, drawing.bend) {
        (None, _) => &texts::BEACON_CIRCLE_HINT,
        (Some(_), None) => &texts::BEACON_BEND_HINT,
        (Some(_), Some(_)) => &texts::BEACON_END_HINT,
    })
}

/// The words of a fault of a point (P71.13); `None` for one that no point
/// can have.
pub(super) fn fault_words(fault: BeaconFault) -> Option<&'static TextEntry> {
    match fault {
        BeaconFault::OutsideDeployZone => Some(&texts::BEACON_OUTSIDE_ZONE),
        BeaconFault::OutsideArena => Some(&texts::BEACON_OUTSIDE_ARENA),
        BeaconFault::MeetsWall => Some(&texts::BEACON_MEETS_WALL),
        BeaconFault::TooMany | BeaconFault::NoCard => None,
    }
}

/// The button "Beacon" of the top bar, pressed while a beacon is drawn.
/// Once the plan is locked in it is faded and still takes a press, as the
/// toolbar's are. Returns whether it was pressed.
pub(super) fn button(ui: &mut Ui, drawing: bool, planning: bool) -> bool {
    ui.add_space(ITEM_SPACING_POINTS * 2.0);
    let name = text(&texts::BEACON);
    let widget = Button::new(name).selected(drawing);
    let response = ui
        .scope(|ui| {
            if planning {
                ui.add(widget)
            } else {
                super::toolbar::locked_button(ui, widget, name)
            }
        })
        .inner;
    focus::tooltip(response, text(&texts::BEACON_TIP)).clicked()
}

/// The width the button takes in the top bar with the space before it.
pub(super) fn button_width(ui: &Ui) -> f32 {
    let words = text_width(ui, text(&texts::BEACON), font(&TextStyle::Button));
    words + 2.0 * ui.spacing().button_padding.x + ITEM_SPACING_POINTS * 3.0
}

/// How many of the player's units start inside the circle of `beacon`, and
/// so follow it (R20.25).
fn followers(build: &Build<'_>, beacon: &PlannedBeacon) -> usize {
    own_packs(build)
        .flat_map(|pack| pack_unit_positions(pack.kind, pack.centre, pack.rotated))
        .filter(|&at| follows_beacon(beacon, at))
        .count()
}

/// The label under the circle, "N units follow", of the beacon being drawn
/// or else of the one the draft holds, which has a button "Remove" beside it
/// while the plan can be changed. Returns where the two stand, and whether
/// Remove was pressed.
pub(super) fn label(
    ui: &mut Ui,
    field: Rect,
    state: &State,
    build: &Build<'_>,
    projection: Projection,
) -> Option<(Rect, bool)> {
    let drawn = build.plan().beacon.first();
    let being_drawn = state.beacon_shown();
    let beacon = match (being_drawn, drawn) {
        (Some(drawing), _) => drawing.so_far(),
        (None, Some(drawn)) => *drawn,
        (None, None) => return None,
    };
    let removable = being_drawn.is_none() && build.planning();
    let corner = |at: Vec2| {
        projection.to_screen(WorldPoint {
            x: world_units(at.x),
            y: world_units(at.y),
        })
    };
    let centre = corner(beacon.centre);
    let beside = corner(Vec2 {
        x: beacon.centre.x + rule_constants().beacon_radius,
        ..beacon.centre
    });
    let radius = centre.distance(beside);
    if !field.intersects(Rect::from_center_size(
        centre,
        egui::Vec2::splat(2.0 * radius),
    )) {
        return None;
    }
    let count = followers(build, &beacon);
    let words = if count == 1 {
        text(&texts::ONE_UNIT_FOLLOWS).to_string()
    } else {
        fill(&texts::UNITS_FOLLOW, &[(NUMBER, &count.to_string())])
    };
    let ink = colour(COLOURS.text);
    let galley = ui
        .painter()
        .layout_no_wrap(words.clone(), font(&TextStyle::Small), ink);
    let remove = text(&texts::REMOVE_BEACON);
    let button = if removable {
        let words = text_width(ui, remove, font(&TextStyle::Button));
        egui::vec2(
            words + 2.0 * ui.spacing().button_padding.x,
            ui.spacing().interact_size.y,
        )
    } else {
        egui::Vec2::ZERO
    };
    let gap = if removable { ITEM_SPACING_POINTS } else { 0.0 };
    let size = egui::vec2(
        galley.size().x + gap + button.x,
        galley.size().y.max(button.y),
    ) + LABEL_PADDING * 2.0;
    let under = Rect::from_min_size(
        egui::pos2(centre.x - size.x / 2.0, centre.y + radius + LABEL_GAP),
        size,
    );
    let at = inside(under, field);
    let painter = ui.painter();
    painter.rect(
        at,
        CORNER_RADIUS_POINTS,
        colour(COLOURS.panel),
        Stroke::new(1.0, colour(CONTROL_OUTLINE)),
        StrokeKind::Inside,
    );
    let words_at = egui::pos2(
        at.left() + LABEL_PADDING.x,
        at.center().y - galley.size().y / 2.0,
    );
    let words_rect = Rect::from_min_size(words_at, galley.size());
    painter.galley(words_at, galley, ink);
    // The words can be read by a screen reader; they take no pointer.
    let response = ui.interact(words_rect, ui.scope_id().with("followers"), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
    let pressed = removable && {
        let place = Rect::from_min_size(
            egui::pos2(
                at.right() - LABEL_PADDING.x - button.x,
                at.center().y - button.y / 2.0,
            ),
            button,
        );
        ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
            ui.add_sized(place.size(), Button::new(remove)).clicked()
        })
        .inner
    };
    Some((at, pressed))
}

/// `rect` moved as little as brings it inside `field`.
fn inside(rect: Rect, field: Rect) -> Rect {
    let area = field.shrink(LABEL_GAP);
    let x = rect
        .left()
        .min(area.right() - rect.width())
        .max(area.left());
    let y = rect
        .top()
        .min(area.bottom() - rect.height())
        .max(area.top());
    Rect::from_min_size(egui::pos2(x, y), rect.size())
}
