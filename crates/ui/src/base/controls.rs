//! Controls several screens share beyond the pieces of a match screen
//! (SPECS.md sections 10.2, 10.3, 10.9 and 10.14): the value stepper that
//! Left, Right and Space change, the slider of a number setting, the dialog
//! with its own button words, the primary button, the alert and success
//! lines with their marks, and the invite code drawn large.
//!
//! [`pieces`] holds what a match screen is built from.

mod value_list;

pub(crate) use value_list::{Asked as ListAsked, Choice, OpenList, stepper_with_list};

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{
    Align2, Color32, EventFilter, FontFamily, FontId, Id, Key, Modifiers, Painter, PointerButton,
    Pos2, Rangef, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2,
    WidgetInfo,
};

use super::context::ScreenContext;
use super::focus;
use super::pieces;
use super::theme::{
    BODY_POINTS, COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, HEADING_POINTS,
    ITEM_SPACING_POINTS, choice_outline, colour, font, outline_stroke, paint_control_box,
};

/// Which way a value moves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Step {
    /// Left, or a click on the left arrow.
    Back,
    /// Right, Space, Enter, or a click anywhere else on the control.
    Forward,
}

/// The index of the choice one step from `index` among `count`, going
/// round at either end.
pub(crate) fn step_choice(index: usize, count: usize, step: Step) -> usize {
    if count == 0 {
        return 0;
    }
    let index = index.min(count - 1);
    match step {
        Step::Back => (index + count - 1) % count,
        Step::Forward => (index + 1) % count,
    }
}

/// A value control (sections 10.3 and 10.9: "Left and Right or Space change
/// it"): one stop showing the value between two arrows. While it has focus
/// it keeps Left and Right for itself; Space and Enter step forward; a
/// click on the left arrow steps back and anywhere else forward. A
/// disabled one shows the value and takes no input (section 10.3: the
/// joiner sees the host's values, disabled). `label` names it, and
/// `labelled_by` ties it to its visible label.
pub(crate) fn stepper(
    ui: &mut Ui,
    label: &str,
    labelled_by: Option<Id>,
    value: &str,
    enabled: bool,
    width: f32,
) -> (Response, Option<Step>) {
    let (response, press) = value_bar(ui, label, labelled_by, value, enabled, width);
    let step = press.map(|press| match press {
        Press::Back => Step::Back,
        Press::Forward | Press::Middle => Step::Forward,
    });
    (response, step)
}

/// What the player did with a value's bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    /// Left, or a click on the left arrow.
    Back,
    /// Right, or a click on the right arrow.
    Forward,
    /// Space, Enter, or a click on the value between the arrows.
    Middle,
}

/// The bar of a value control, and what was pressed on it.
fn value_bar(
    ui: &mut Ui,
    label: &str,
    labelled_by: Option<Id>,
    value: &str,
    enabled: bool,
    width: f32,
) -> (Response, Option<Press>) {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(
            width.max(CONTROL_HEIGHT_POINTS * 3.0),
            CONTROL_HEIGHT_POINTS,
        ),
        sense,
    );
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::SpinButton, enabled, label);
        info.current_text_value = Some(value.to_string());
        info
    });
    let response = match labelled_by {
        Some(id) => response.labelled_by(id),
        None => response,
    };
    let mut press = None;
    if enabled && response.has_focus() {
        let filter = EventFilter {
            horizontal_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        let take = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        if take(Key::ArrowLeft) {
            press = Some(Press::Back);
        } else if take(Key::ArrowRight) {
            press = Some(Press::Forward);
        }
    }
    if enabled && response.clicked() {
        // A press of Space or Enter has no place.
        let x = response.interact_pointer_pos().map(|pos| pos.x);
        press = Some(match x {
            Some(x) if x < rect.left() + CONTROL_HEIGHT_POINTS => Press::Back,
            Some(x) if x > rect.right() - CONTROL_HEIGHT_POINTS => Press::Forward,
            _ => Press::Middle,
        });
    }
    focus::scroll_into_view(&response);
    if ui.is_rect_visible(rect) {
        paint_stepper(ui.painter(), rect, value, enabled);
    }
    (response, press)
}

/// One choice of a row of them, one of which is chosen (the measure switch,
/// section 10.7; the guide's pages, section 10.15), drawn pressed in with a
/// heavier outline while chosen, as a chooser's button is.
pub(crate) fn choice_button(
    ui: &mut Ui,
    sense: Sense,
    id: Id,
    words: &str,
    chosen: bool,
) -> Response {
    let ink = colour(COLOURS.text);
    let galley = ui
        .painter()
        .layout_no_wrap(words.to_string(), font(&TextStyle::Body), ink);
    let size = egui::vec2(
        galley.size().x + 3.0 * ITEM_SPACING_POINTS,
        CONTROL_HEIGHT_POINTS,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, chosen, words));
    if ui.is_rect_visible(rect) {
        let fill_colour = if chosen {
            colour(COLOURS.raised)
        } else {
            colour(COLOURS.panel)
        };
        let painter = ui.painter();
        let outline = choice_outline(chosen, response.hovered());
        paint_control_box(painter, rect, fill_colour, outline);
        painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
    }
    response
}

/// Paints a stepper: a raised box with the value in the middle and an arrow
/// at each end; a disabled one flat, in muted text.
fn paint_stepper(painter: &Painter, rect: Rect, value: &str, enabled: bool) {
    let (fill, ink) = if enabled {
        (colour(COLOURS.raised), colour(COLOURS.text))
    } else {
        (colour(COLOURS.panel), colour(COLOURS.muted_text))
    };
    paint_control_box(painter, rect, fill, outline_stroke(CONTROL_OUTLINE));
    let arrow = CONTROL_HEIGHT_POINTS;
    let stroke = Stroke::new(1.5, ink);
    let half = 5.0;
    let left = egui::pos2(rect.left() + arrow / 2.0, rect.center().y);
    painter.line_segment([left + egui::vec2(3.0, -half), left], stroke);
    painter.line_segment([left, left + egui::vec2(3.0, half)], stroke);
    let right = egui::pos2(rect.right() - arrow / 2.0, rect.center().y);
    painter.line_segment([right + egui::vec2(-3.0, -half), right], stroke);
    painter.line_segment([right, right + egui::vec2(-3.0, half)], stroke);
    let inner = Rect::from_min_max(
        egui::pos2(rect.left() + arrow, rect.top()),
        egui::pos2(rect.right() - arrow, rect.bottom()),
    );
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(inner));
    painter.text(
        inner.center(),
        Align2::CENTER_CENTER,
        value,
        font(&TextStyle::Body),
        ink,
    );
}

/// The whole numbers a slider offers (section 10.9, A183): every number
/// from `min` to `max`, the lowest at the left end of the track and the
/// highest at the right, each with a place of its own. With `off_below`
/// the left end is 0, "Off", one place below `min` (the frame-rate cap).
/// Places are counted from 0 at the left end.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct SliderRange {
    /// The lowest number.
    pub min: u32,
    /// The highest number.
    pub max: u32,
    /// Whether 0, "Off", is the place below the lowest number.
    pub off_below: bool,
}

impl SliderRange {
    /// The place at the right end of the track.
    pub(crate) fn last_place(self) -> u32 {
        self.max.saturating_sub(self.min) + u32::from(self.off_below)
    }

    /// The place of `value`: a number outside the range has the place of
    /// the nearest end, and with `off_below` every number under the lowest
    /// has the place of "Off".
    pub(crate) fn place_of(self, value: u32) -> u32 {
        if self.off_below && value < self.min {
            return 0;
        }
        value.clamp(self.min, self.max.max(self.min)) - self.min + u32::from(self.off_below)
    }

    /// The number at `place`; a place past the right end has the highest.
    pub(crate) fn value_at(self, place: u32) -> u32 {
        let place = place.min(self.last_place());
        match (self.off_below, place) {
            (true, 0) => 0,
            (true, place) => self.min + place - 1,
            (false, place) => self.min + place,
        }
    }

    /// The number `places` to the right of `value` (to the left when
    /// negative), stopping at either end.
    pub(crate) fn nudged(self, value: u32, places: i64) -> u32 {
        let place = i64::from(self.place_of(value)).saturating_add(places);
        let place = place.clamp(0, i64::from(self.last_place()));
        self.value_at(u32::try_from(place).unwrap_or(0))
    }

    /// The number whose place is nearest to `x` on a track from `track.min`
    /// to `track.max`: the lowest at or left of the left end, the highest
    /// at or right of the right end.
    pub(crate) fn value_near(self, x: f32, track: Rangef) -> u32 {
        let last = self.last_place();
        if last == 0 || track.max <= track.min {
            return self.value_at(0);
        }
        let along = ((x - track.min) / (track.max - track.min)).clamp(0.0, 1.0);
        // A place is a small whole number (at most a few hundred), exact
        // in an `f32`.
        self.value_at((along * last as f32).round() as u32)
    }

    /// How far along the track `value` is, from 0 at the left end to 1 at
    /// the right.
    pub(crate) fn along(self, value: u32) -> f32 {
        match self.last_place() {
            0 => 0.0,
            last => self.place_of(value) as f32 / last as f32,
        }
    }
}

/// From the slider's left edge to the left end of its track, in points, so
/// the handle at the left end stays inside the control.
const SLIDER_INSET_POINTS: f32 = 8.0;

/// The width of the column the value is written in, at the slider's right:
/// room for the longest value, "180° per second".
const SLIDER_VALUE_POINTS: f32 = 124.0;

/// Between the track and the value's column, in points.
const SLIDER_GAP_POINTS: f32 = 8.0;

/// The height of the track, in points.
const SLIDER_TRACK_POINTS: f32 = 4.0;

/// The handle's width and height, in points.
const SLIDER_HANDLE_POINTS: [f32; 2] = [12.0, 24.0];

/// The shortest track, in points, which sets the narrowest slider.
const SLIDER_SHORTEST_TRACK_POINTS: f32 = 48.0;

/// Where the track of a slider drawn in `rect` runs, left to right: from
/// the inset to the gap before the value's column.
pub(crate) fn slider_track(rect: Rect) -> Rangef {
    Rangef::new(
        rect.left() + SLIDER_INSET_POINTS,
        rect.right() - SLIDER_VALUE_POINTS - SLIDER_GAP_POINTS,
    )
}

/// A number control (section 10.9, A183): one stop showing a track with a
/// handle, and the value in words at the right, inside `width`. A press on
/// the track or a drag that began there sets the whole number whose place
/// is nearest to the pointer; while it has focus it keeps Left and Right
/// for itself, and each press, or repeat of a held key, moves the number by
/// 1 and stops at the ends. Space and Enter do nothing. `label` names it,
/// `labelled_by` ties it to its visible label, and `value_text` is `value`
/// in the screen's words. Returns the number the player set, when it is
/// another than `value`.
pub(crate) fn slider(
    ui: &mut Ui,
    label: &str,
    labelled_by: Option<Id>,
    value_text: &str,
    range: SliderRange,
    value: u32,
    width: f32,
) -> (Response, Option<u32>) {
    let narrowest = SLIDER_INSET_POINTS
        + SLIDER_SHORTEST_TRACK_POINTS
        + SLIDER_GAP_POINTS
        + SLIDER_VALUE_POINTS;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width.max(narrowest), CONTROL_HEIGHT_POINTS),
        Sense::click_and_drag(),
    );
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Slider, true, label);
        info.current_text_value = Some(value_text.to_string());
        info
    });
    let response = match labelled_by {
        Some(id) => response.labelled_by(id),
        None => response,
    };
    let track = slider_track(rect);
    let mut set = None;
    if response.has_focus() {
        let filter = EventFilter {
            horizontal_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        let count = |key| ui.input_mut(|input| input.count_and_consume_key(Modifiers::NONE, key));
        let (left, right) = (count(Key::ArrowLeft), count(Key::ArrowRight));
        let places = i64::try_from(right).unwrap_or(0) - i64::try_from(left).unwrap_or(0);
        if places != 0 {
            set = Some(range.nudged(value, places));
        }
    }
    // A press of Space or Enter reaches a focused control as a click with
    // no pointer, so the pointer alone is asked, never `clicked()`.
    if response.is_pointer_button_down_on() {
        let pointer = ui.input(|input| {
            let pointer = &input.pointer;
            pointer
                .primary_down()
                .then(|| pointer.press_origin().zip(pointer.interact_pos()))
                .flatten()
        });
        if let Some((origin, at)) = pointer
            && origin.x <= track.max + SLIDER_GAP_POINTS
        {
            set = Some(range.value_near(at.x, track));
        }
    } else if response.clicked_by(PointerButton::Primary)
        && let Some(at) = response.interact_pointer_pos()
        && at.x <= track.max + SLIDER_GAP_POINTS
    {
        // A press and its release in one frame, as a tap on a touchpad
        // sends them: the button is no longer down, and the click says
        // where it was.
        set = Some(range.value_near(at.x, track));
    }
    focus::scroll_into_view(&response);
    if ui.is_rect_visible(rect) {
        paint_slider(ui.painter(), rect, value_text, range.along(value));
    }
    (response, set.filter(|set| *set != value))
}

/// Paints a slider: the track in the control outline colour, the part left
/// of the handle and the handle in the text colour, and the value's words
/// against the right edge. `along` is where the handle is, from 0 to 1.
fn paint_slider(painter: &Painter, rect: Rect, value_text: &str, along: f32) {
    let ink = colour(COLOURS.text);
    let track = slider_track(rect);
    let y = rect.center().y;
    let half = SLIDER_TRACK_POINTS / 2.0;
    let line = |x: Rangef| Rect::from_x_y_ranges(x, Rangef::new(y - half, y + half));
    let handle_x = track.min + (track.max - track.min) * along.clamp(0.0, 1.0);
    painter.rect_filled(line(track), half, colour(CONTROL_OUTLINE));
    painter.rect_filled(line(Rangef::new(track.min, handle_x)), half, ink);
    let handle = Rect::from_center_size(egui::pos2(handle_x, y), SLIDER_HANDLE_POINTS.into());
    painter.rect_filled(handle, 3.0, ink);
    // A dark line around the handle parts it from the track's light half.
    painter.rect_stroke(
        handle,
        3.0,
        Stroke::new(1.0, colour(COLOURS.panel)),
        StrokeKind::Outside,
    );
    painter.text(
        egui::pos2(rect.right(), y),
        Align2::RIGHT_CENTER,
        value_text,
        font(&TextStyle::Body),
        ink,
    );
}

/// A dialog over the screen with a message and buttons of the screen's
/// choosing (section 10.9: "Discard" and "Keep editing", "Keep" and
/// "Revert", "Swap" and "Cancel"). Each time it opens,
/// focus is on button `safe`, which Escape also answers (W6), by the rule
/// every dialog follows (section 10.1, "Dialogs"; A179); Tab stays inside it
/// and the screen behind takes no input. A screen calls it every frame while
/// the question is open and stops when it answers: the index of the button
/// pressed. Focus then goes back to what opened it.
pub(crate) fn dialog(
    context: &mut ScreenContext<'_, '_>,
    id_salt: &str,
    message: &str,
    buttons: &[&str],
    safe: usize,
) -> Option<usize> {
    let id = Id::unique(("screens_dialog", id_salt));
    pieces::question_over_screen(context, id, message, safe, |ui, opens| {
        pieces::dialog_buttons(ui, id, opens, buttons, safe)
    })
}

/// The primary button of a screen (Connect, Apply), filled with the accent
/// colour, its words in the text-on-accent colour.
pub(crate) fn primary_button(words: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(words.to_string()).color(colour(COLOURS.text_on_accent)))
        .fill(colour(COLOURS.accent))
}

/// The size of a mark beside small or body text, in points.
const MARK_POINTS: f32 = BODY_POINTS;

/// Adds a mark of one body line: a square the painter draws in.
fn mark(ui: &mut Ui, draw: impl FnOnce(&Painter, Rect)) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(MARK_POINTS), Sense::hover());
    if ui.is_rect_visible(rect) {
        draw(ui.painter(), rect);
    }
}

/// Paints the tick in `ink`, 2 points inside `rect` (R11.4: ready, yours,
/// copied carry a mark). It is the one tick of every screen (section 10.1,
/// "Not colour alone"; Q294): the lobby's, the Build screen's on the Grid
/// button and an owned tech, and the Battle screen's on the chosen speed.
pub(crate) fn paint_tick(painter: &Painter, rect: Rect, ink: Color32) {
    let stroke = Stroke::new(2.0, ink);
    let r = rect.shrink(2.0);
    let a = egui::pos2(r.left(), r.center().y);
    let b = egui::pos2(r.left() + r.width() * 0.38, r.bottom() - 1.0);
    let c = egui::pos2(r.right(), r.top() + 1.0);
    painter.line_segment([a, b], stroke);
    painter.line_segment([b, c], stroke);
}

/// Paints a circle of six dashes about `centre`: the icon of a range, and
/// the mark of a range circle in the tutorial (sections 10.5 and 10.17).
pub(crate) fn dashed_circle(painter: &Painter, centre: Pos2, radius: f32, stroke: Stroke) {
    const DASHES: u8 = 6;
    const STEPS: u8 = 4;
    let dash = std::f32::consts::TAU / f32::from(DASHES);
    for index in 0..DASHES {
        let start = f32::from(index) * dash;
        let points: Vec<Pos2> = (0..=STEPS)
            .map(|step| {
                let angle = start + dash * 0.6 * f32::from(step) / f32::from(STEPS);
                centre + egui::vec2(angle.cos(), angle.sin()) * radius
            })
            .collect();
        painter.add(Shape::line(points, stroke));
    }
}

/// Paints a padlock in `ink` (section 10.3: a taken entry is marked).
pub(crate) fn paint_padlock(painter: &Painter, rect: Rect, ink: Color32) {
    let r = rect.shrink(2.0);
    let body = Rect::from_min_max(
        egui::pos2(r.left() + 1.0, r.center().y - 1.0),
        egui::pos2(r.right() - 1.0, r.bottom()),
    );
    painter.rect_filled(body, 1.0, ink);
    let shackle = Rect::from_min_max(
        egui::pos2(body.left() + 2.5, r.top()),
        egui::pos2(body.right() - 2.5, body.top() + 3.0),
    );
    painter.rect_stroke(shackle, 3.0, Stroke::new(1.5, ink), StrokeKind::Inside);
}

/// Adds an alert: the warning sign and the words in the warning colour,
/// wrapped where the line is too narrow.
pub(crate) fn alert_line(ui: &mut Ui, words: &str) {
    ui.horizontal_wrapped(|ui| pieces::alert_words(ui, words));
}

/// Adds a line of good news: a tick and the words in the success colour.
pub(crate) fn success_line(ui: &mut Ui, words: &str) {
    let ink = colour(COLOURS.success);
    ui.horizontal(|ui| {
        mark(ui, |painter, rect| paint_tick(painter, rect, ink));
        ui.label(RichText::new(words).color(ink));
    });
}

/// The font of an invite code (sections 10.2 and 10.3): the monospace font
/// at heading size.
pub(crate) fn invite_font() -> FontId {
    FontId::new(HEADING_POINTS, FontFamily::Monospace)
}

/// The layout of an invite code `wrap_width` points wide: in the accent
/// colour, broken anywhere so it wraps onto a second line where it does not
/// fit (section 10.2).
pub(crate) fn invite_job(text: &str, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::simple(
        text.to_string(),
        invite_font(),
        colour(COLOURS.accent),
        wrap_width,
    );
    job.wrap.break_anywhere = true;
    job
}

/// The underline of an invite code, in the accent colour, under `rect`.
pub(crate) fn paint_underline(painter: &Painter, rect: Rect) {
    painter.hline(
        rect.x_range(),
        rect.bottom() + 2.0,
        Stroke::new(2.0, colour(COLOURS.accent)),
    );
}

/// The width of a button holding `words`, in points: the words and the
/// button's padding.
pub(crate) fn button_width(ui: &Ui, words: &str) -> f32 {
    let galley =
        ui.painter()
            .layout_no_wrap(words.to_string(), font(&TextStyle::Button), Color32::WHITE);
    galley.size().x + ui.spacing().button_padding.x * 2.0
}

#[cfg(test)]
mod tests;
