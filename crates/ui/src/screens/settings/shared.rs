//! Controls the three screens outside a match share (SPECS.md sections
//! 10.2, 10.3 and 10.9): the value stepper that Left, Right and Space
//! change, the dialog with its own button words, the alert and success
//! lines with their marks, and the invite code drawn large.
//!
//! Owned by package 25, with the screens that use it: the main menu, the
//! Lobby and Settings. Nothing here is a piece of the base: the base's
//! pieces are used where they fit (the confirmation dialog, the swatch, the
//! focus rules), and these are what those screens add.

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{
    Align2, Color32, EventFilter, FontFamily, FontId, Id, Key, Modifiers, Painter, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetInfo,
};

use crate::base::context::ScreenContext;
use crate::base::focus;
use crate::base::pieces;
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS,
    HEADING_POINTS, ITEM_SPACING_POINTS, OUTLINE_POINTS, colour, font,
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
    let mut step = None;
    if enabled && response.has_focus() {
        let filter = EventFilter {
            horizontal_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        let take = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        if take(Key::ArrowLeft) {
            step = Some(Step::Back);
        } else if take(Key::ArrowRight) {
            step = Some(Step::Forward);
        }
    }
    if enabled && response.clicked() {
        let on_left_arrow = response
            .interact_pointer_pos()
            .is_some_and(|pos| pos.x < rect.left() + CONTROL_HEIGHT_POINTS);
        step = Some(if on_left_arrow {
            Step::Back
        } else {
            Step::Forward
        });
    }
    focus::scroll_into_view(&response);
    if ui.is_rect_visible(rect) {
        paint_stepper(ui.painter(), rect, value, enabled);
    }
    (response, step)
}

/// Paints a stepper: a raised box with the value in the middle and an arrow
/// at each end; a disabled one flat, in muted text.
fn paint_stepper(painter: &Painter, rect: Rect, value: &str, enabled: bool) {
    let (fill, ink) = if enabled {
        (colour(COLOURS.raised), colour(COLOURS.text))
    } else {
        (colour(COLOURS.panel), colour(COLOURS.muted_text))
    };
    painter.rect_filled(rect, CORNER_RADIUS_POINTS, fill);
    painter.rect_stroke(
        rect,
        CORNER_RADIUS_POINTS,
        Stroke::new(OUTLINE_POINTS, colour(CONTROL_OUTLINE)),
        StrokeKind::Inside,
    );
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

/// A dialog over the screen with a message and its buttons, for the
/// questions whose second button is not the base's "Cancel" (section 10.9:
/// "Discard" and "Keep editing", "Keep" and "Revert"). When it opens, focus
/// is on button `safe`, which Escape also answers (W6); Tab stays inside it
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
    let ctx = context.egui.clone();
    let id = Id::unique(("screens_dialog", id_salt));
    let (opens, opener) = pieces::opening(&ctx, id);
    // Focus goes to the safe button when the dialog opens. A mouse click
    // that opens the dialog takes focus away again in the same frame (the
    // click lands outside the new button), so the request is repeated until
    // the button has held focus once.
    let settled_id = id.with("settled");
    let settled = !opens && ctx.data(|data| data.get_temp::<bool>(settled_id).unwrap_or(false));
    context.out.menu_open = true;
    let escape = focus::take_escape(&ctx);
    let modal = egui::Modal::new(id).show(&ctx, |ui| {
        ui.set_max_width(480.0);
        ui.label(message);
        ui.add_space(ITEM_SPACING_POINTS);
        ui.horizontal_wrapped(|ui| {
            let mut pressed = None;
            for (index, words) in buttons.iter().enumerate() {
                let button = ui.button(*words);
                if index == safe {
                    if button.has_focus() && !opens {
                        ui.data_mut(|data| data.insert_temp(settled_id, true));
                    } else if !settled {
                        button.request_focus();
                        ui.ctx().request_repaint();
                    }
                }
                if button.clicked() {
                    pressed = Some(index);
                }
            }
            pressed
        })
        .inner
    });
    let answer = modal.inner.or(escape.then_some(safe));
    if answer.is_some() {
        ctx.data_mut(|data| data.remove::<bool>(settled_id));
        pieces::closed(&ctx, id, opener);
    }
    answer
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

/// Paints a tick in `ink` (R11.4: ready, yours, copied carry a mark).
pub(crate) fn paint_tick(painter: &Painter, rect: Rect, ink: Color32) {
    let stroke = Stroke::new(2.0, ink);
    let r = rect.shrink(2.0);
    let a = egui::pos2(r.left(), r.center().y);
    let b = egui::pos2(r.left() + r.width() * 0.38, r.bottom() - 1.0);
    let c = egui::pos2(r.right(), r.top() + 1.0);
    painter.line_segment([a, b], stroke);
    painter.line_segment([b, c], stroke);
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

/// Paints the warning sign that goes with an alert: a triangle with an
/// exclamation mark (R11.4: "Alerts carry an icon and words").
fn paint_warning(painter: &Painter, rect: Rect, ink: Color32) {
    let stroke = Stroke::new(1.5, ink);
    let top = egui::pos2(rect.center().x, rect.top() + 1.0);
    let left = egui::pos2(rect.left() + 1.0, rect.bottom() - 1.0);
    let right = egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0);
    painter.add(egui::Shape::closed_line(vec![top, right, left], stroke));
    let x = rect.center().x;
    painter.line_segment(
        [
            egui::pos2(x, rect.top() + 5.0),
            egui::pos2(x, rect.bottom() - 6.0),
        ],
        stroke,
    );
    painter.circle_filled(egui::pos2(x, rect.bottom() - 3.5), 1.0, ink);
}

/// Adds an alert: the warning sign and the words in the warning colour,
/// wrapped where the line is too narrow.
pub(crate) fn alert_line(ui: &mut Ui, words: &str) {
    let ink = colour(COLOURS.warning);
    ui.horizontal_wrapped(|ui| {
        mark(ui, |painter, rect| paint_warning(painter, rect, ink));
        ui.label(RichText::new(words).color(ink));
    });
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
