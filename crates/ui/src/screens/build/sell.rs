//! Refunding and selling on the Build screen (SPECS.md section 20.10,
//! "Refund and Sell"; R20.24): the Sell button over the field and the mode
//! it stands for, in which every pack of the player's shows what a sale
//! returns and a click on one sells it; `build.sell_pack`; and the drag of a
//! pack bought this round back onto the shop, which refunds it.

use egui::{
    Align2, Color32, Key, Painter, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo,
};
use session::{DraftEdit, EditRefusal};
use settings::{Action, Bindings};
use sim::PackId;

use super::{Build, FieldPack, Origin, State, field, key_or_unbound, texts};
use crate::base::context::text;
use crate::base::focus;
use crate::base::pieces::{NUMBER, faded_painter, fill, text_width, thousands};
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, colour, font, paint_control_box,
};
use crate::frame::UiOutput;

/// The height of the Sell button over the field, and its distance from the
/// field's left and lower edges, in points.
const BUTTON_HEIGHT: f32 = 36.0;
const BUTTON_GAP: f32 = 10.0;
/// The space the closed chat leaves free under it for the button, in points.
pub(super) const CHAT_RAISE: f32 = BUTTON_HEIGHT + BUTTON_GAP;
/// The width of the button's stacked coins, and the space around each of
/// its parts, in points.
const COINS_WIDTH: f32 = 18.0;
const BUTTON_PADDING: f32 = 12.0;
/// The space around the gold in a pack's box, and between the box and what
/// it stands by, in points.
const VALUE_PADDING: Vec2 = egui::vec2(6.0, 1.0);
const VALUE_GAP: f32 = 3.0;
/// How far from the pack its box stands where a neighbour's label fills the
/// place beside it, in points.
const VALUE_FAR: f32 = 18.0;

/// Whether the Sell button is pressed, and the pack stepped to with the
/// keys while it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Selling {
    /// Whether the button is pressed.
    pub(super) on: bool,
    /// The pack `build.next_pack` and `build.previous_pack` stepped to.
    pub(super) stepped: Option<PackId>,
}

/// The player's own packs, any of which a sale can be of.
pub(super) fn own_packs<'b>(build: &'b Build<'_>) -> impl Iterator<Item = &'b FieldPack> {
    let slot = build.slot();
    build
        .planning
        .packs
        .iter()
        .filter(move |pack| pack.owner == slot)
}

impl State {
    /// Brings the Sell button up to this frame's view: the last sell and
    /// Lock in release it, and so does a card that waits for a pack.
    pub(super) fn begin_selling(&mut self, build: &Build<'_>) {
        if !build.planning() || build.phase.sells_left == 0 || self.offer.waits_for_pack(build) {
            self.selling = Selling::default();
        }
        if let Some(stepped) = self.selling.stepped
            && build.pack(stepped).is_none()
        {
            self.selling.stepped = None;
        }
    }

    /// The Sell button over the field was pressed: it stays pressed, or is
    /// released. With no sell left, and once locked in, it says why not.
    pub(super) fn toggle_selling(&mut self, ctx: &egui::Context, build: &Build<'_>) {
        if self.selling.on {
            self.selling = Selling::default();
        } else if !build.planning() {
            self.say_locked(self.now_ms);
        } else if build.phase.sells_left == 0 {
            self.say(EditRefusal::NoSellLeft, build.packs_most(), self.now_ms);
        } else {
            // A card that waits for a pack stops waiting: both would take
            // the next click on one.
            if self.offer.waits_for_pack(build) {
                self.offer.drop_wait();
            }
            self.selection.clear();
            self.drag = None;
            self.beacon = None;
            self.selling.on = true;
            self.notice = None;
            focus::start_on(ctx, field::field_id());
        }
    }

    /// `build.sell_pack`: it releases the button while it is pressed; sells
    /// the pack selected, when that is one of the player's alone; and
    /// presses the button otherwise.
    pub(super) fn sell_key(&mut self, ctx: &egui::Context, build: &Build<'_>, out: &mut UiOutput) {
        if !self.selling.on
            && let [id] = self.selection.as_slice()
            && let id = *id
            && own_packs(build).any(|pack| pack.id == id)
        {
            self.sell(build, out, id);
        } else {
            self.toggle_selling(ctx, build);
        }
    }

    /// Sells the pack `id` (R20.24), or says why not.
    pub(super) fn sell(&mut self, build: &Build<'_>, out: &mut UiOutput, id: PackId) {
        if !build.planning() {
            self.say_locked(self.now_ms);
        } else if let Err(refusal) = self.edit(out, build, DraftEdit::Sell { pack: id }) {
            self.say(refusal, build.packs_most(), self.now_ms);
        }
    }

    /// While the button is pressed, `build.next_pack` and
    /// `build.previous_pack` step through the player's own packs without
    /// selecting them.
    pub(super) fn step_sale(&mut self, build: &Build<'_>, forward: bool) {
        let own: Vec<PackId> = own_packs(build).map(|pack| pack.id).collect();
        let current = self
            .selling
            .stepped
            .and_then(|id| own.iter().position(|&listed| listed == id));
        let next = match (current, forward) {
            (Some(index), true) => (index + 1) % own.len(),
            (Some(index), false) => (index + own.len() - 1) % own.len(),
            (None, true) => 0,
            (None, false) => own.len().saturating_sub(1),
        };
        self.selling.stepped = own.get(next).copied();
    }

    /// Enter on the field while the button is pressed sells the pack
    /// stepped to.
    pub(super) fn sell_stepped(&mut self, build: &Build<'_>, field: &Response, out: &mut UiOutput) {
        if self.selling.on
            && field.has_focus()
            && field.ctx.input(|input| input.key_pressed(Key::Enter))
            && let Some(id) = self.selling.stepped
        {
            self.sell(build, out, id);
        }
    }

    /// The packs of a drag that a release over the shop refunds: those
    /// bought this round, while the pointer is over `shop`.
    pub(super) fn refunded_over(
        &self,
        ctx: &egui::Context,
        build: &Build<'_>,
        shop: Rect,
    ) -> Vec<PackId> {
        let Some(field::Drag::Packs {
            packs,
            grabbed: false,
            ..
        }) = &self.drag
        else {
            return Vec::new();
        };
        let over = ctx
            .input(|input| input.pointer.latest_pos())
            .is_some_and(|at| shop.contains(at));
        if over {
            build.refundable(packs)
        } else {
            Vec::new()
        }
    }
}

/// The gold that a refund of `packs` gives back: what was paid for them.
fn paid_for(build: &Build<'_>, packs: &[PackId]) -> u32 {
    packs
        .iter()
        .filter_map(|&id| build.pack(id))
        .map(|pack| pack.paid)
        .sum()
}

/// Over the shop while packs bought this round are dragged onto it: what
/// letting go gives back, as "Refund · 200".
pub(super) fn paint_shop_refund(
    painter: &Painter,
    shop: Rect,
    build: &Build<'_>,
    packs: &[PackId],
) {
    let accent = colour(COLOURS.accent);
    let area = shop.shrink(4.0);
    painter.rect_filled(area, CORNER_RADIUS_POINTS, accent.gamma_multiply(0.15));
    painter.rect_stroke(
        area,
        CORNER_RADIUS_POINTS,
        Stroke::new(2.0, accent),
        StrokeKind::Inside,
    );
    let gold = thousands(paid_for(build, packs).into());
    let words = fill(&texts::REFUND_FOR, &[(NUMBER, &gold)]);
    let ink = colour(COLOURS.text);
    let galley = painter.layout_no_wrap(words, font(&TextStyle::Button), ink);
    let label = Rect::from_center_size(area.center(), galley.size() + egui::vec2(24.0, 12.0));
    paint_control_box(
        painter,
        label,
        colour(COLOURS.panel),
        Stroke::new(1.0, colour(CONTROL_OUTLINE)),
    );
    painter.galley(label.center() - galley.size() / 2.0, galley, ink);
}

/// The hint line while the Sell button is pressed: what a click does, and
/// the keys that stop it.
pub(super) fn hint(bindings: &Bindings) -> String {
    let key = key_or_unbound(bindings, Action::BuildSellPack);
    fill(&texts::SELLING_HINT, &[("KEY", &key)])
}

/// The button "Sell" over the field, in its lower left corner, with stacked
/// coins and the sells left (A223). It is faded with no sell left and once
/// locked in, and still takes a press, which says why. Returns where it
/// stands and whether it was pressed.
pub(super) fn button(
    ui: &mut Ui,
    field: Rect,
    state: &State,
    build: &Build<'_>,
    tip: &str,
) -> (Rect, bool) {
    let name = text(&texts::SELL);
    let left = build.sells_shown();
    let name_width = text_width(ui, name, font(&TextStyle::Button));
    let left_width = text_width(ui, &left, font(&TextStyle::Small));
    let width = BUTTON_PADDING * 4.0 + COINS_WIDTH + name_width + left_width;
    let at = Rect::from_min_size(
        egui::pos2(
            field.left() + BUTTON_GAP,
            field.bottom() - BUTTON_GAP - BUTTON_HEIGHT,
        ),
        egui::vec2(width, BUTTON_HEIGHT),
    );
    let pressed = state.selling.on;
    let usable = build.planning() && build.phase.sells_left > 0;
    let response = ui.allocate_rect(at, Sense::click());
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Button, usable, format!("{name} {left}"));
        info.selected = Some(pressed);
        info
    });
    let painter = faded_painter(ui, at.expand(1.0), !usable);
    let fill_colour = if pressed {
        colour(COLOURS.background)
    } else if response.hovered() || response.has_focus() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        colour(COLOURS.raised)
    };
    let outline = if pressed {
        Stroke::new(2.0, colour(COLOURS.text))
    } else {
        Stroke::new(1.0, colour(CONTROL_OUTLINE))
    };
    paint_control_box(&painter, at, fill_colour, outline);
    let coins = Rect::from_center_size(
        egui::pos2(
            at.left() + BUTTON_PADDING + COINS_WIDTH / 2.0,
            at.center().y,
        ),
        egui::vec2(COINS_WIDTH, 20.0),
    );
    paint_coins(&painter, coins, fill_colour);
    let mut x = coins.right() + BUTTON_PADDING;
    painter.text(
        egui::pos2(x, at.center().y),
        Align2::LEFT_CENTER,
        name,
        font(&TextStyle::Button),
        colour(COLOURS.text),
    );
    x += name_width + BUTTON_PADDING;
    painter.text(
        egui::pos2(x, at.center().y),
        Align2::LEFT_CENTER,
        &left,
        font(&TextStyle::Small),
        colour(COLOURS.muted_text),
    );
    let response = focus::tooltip(response, tip);
    (at, response.clicked())
}

/// Three coins on top of one another, in the text colour, each filled with
/// `behind` so that it covers the one under it.
fn paint_coins(painter: &Painter, rect: Rect, behind: Color32) {
    let radius = egui::vec2(rect.width() / 2.0, rect.height() * 0.18);
    let stroke = Stroke::new(1.6, colour(COLOURS.text));
    for down in [0.78, 0.5, 0.22] {
        let centre = egui::pos2(rect.center().x, rect.top() + rect.height() * down);
        painter.add(Shape::ellipse_filled(centre, radius, behind));
        painter.add(Shape::ellipse_stroke(centre, radius, stroke));
    }
}

/// While the button is pressed: the outline and tint of the pack that a
/// click or Enter would sell, under the labels.
pub(super) fn paint_pointed(painter: &Painter, area: Rect) {
    let accent = colour(COLOURS.accent);
    let area = area.expand(4.0);
    painter.rect_filled(area, CORNER_RADIUS_POINTS, accent.gamma_multiply(0.25));
    painter.rect_stroke(
        area,
        CORNER_RADIUS_POINTS,
        Stroke::new(3.0, accent),
        StrokeKind::Outside,
    );
}

/// A pack of the player's while the button is pressed: where its box and its
/// label are drawn.
pub(super) struct Priced {
    /// What a sale of it returns.
    pub(super) paid: u32,
    /// Its box.
    pub(super) area: Rect,
    /// Its label, where it has one.
    pub(super) label: Option<Rect>,
    /// Whether a click or Enter would sell this one.
    pub(super) pointed: bool,
}

/// What a sale of each of `packs` returns, in a small box above its label,
/// or beside the pack where a neighbour is in the way: one of `boxes`, the
/// boxes of every pack on the field, one of `labels`, or a value drawn
/// before.
pub(super) fn paint_values(painter: &Painter, packs: &[Priced], boxes: &[Rect], labels: &[Rect]) {
    let ink = colour(COLOURS.text);
    let mut drawn: Vec<Rect> = Vec::new();
    for pack in packs {
        let words = thousands(pack.paid.into());
        let galley = painter.layout_no_wrap(words, font(&TextStyle::Body), ink);
        let size = galley.size() + VALUE_PADDING * 2.0;
        let taken: Vec<Rect> = boxes.iter().chain(labels).chain(&drawn).copied().collect();
        let at = value_place(pack, size, &taken, painter.clip_rect());
        let outline = if pack.pointed {
            colour(COLOURS.text)
        } else {
            colour(CONTROL_OUTLINE)
        };
        paint_control_box(
            painter,
            at,
            colour(COLOURS.panel),
            Stroke::new(1.0, outline),
        );
        painter.galley(at.center() - galley.size() / 2.0, galley, ink);
        drawn.push(at);
    }
}

/// Where the value of `pack`, `size` large, stands: above its label, to the
/// right of its box, to the left of it, under it, or a little further to the
/// right or the left, the first of these that covers none of `taken` and is inside `view`; above its label where none
/// is.
pub(super) fn value_place(pack: &Priced, size: Vec2, taken: &[Rect], view: Rect) -> Rect {
    let area = pack.area;
    let top = pack.label.map_or(area.top(), |label| label.top());
    let above = Rect::from_min_size(
        egui::pos2(area.center().x - size.x / 2.0, top - VALUE_GAP - size.y),
        size,
    );
    let beside =
        |left: f32| Rect::from_min_size(egui::pos2(left, area.center().y - size.y / 2.0), size);
    let under = Rect::from_min_size(
        egui::pos2(area.center().x - size.x / 2.0, area.bottom() + VALUE_GAP),
        size,
    );
    let places = [
        above,
        beside(area.right() + VALUE_GAP),
        beside(area.left() - VALUE_GAP - size.x),
        under,
        beside(area.right() + VALUE_FAR),
        beside(area.left() - VALUE_FAR - size.x),
    ];
    places
        .into_iter()
        .find(|place| {
            view.contains_rect(*place) && !taken.iter().any(|other| other.intersects(*place))
        })
        .unwrap_or(above)
}

/// Whether `pack` was dropped this round, which its label marks.
pub(super) fn is_drop(pack: &FieldPack) -> bool {
    pack.origin == Origin::Dropped
}
