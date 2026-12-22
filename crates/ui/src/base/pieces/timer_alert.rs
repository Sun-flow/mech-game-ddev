//! The timer alert (SPECS.md section 10.1, "The timer alert"; UI24, A198):
//! for a phase timer's last 15 seconds, the warning sign, the words "Time
//! is running out" and the time left, large in the upper middle of the
//! view for 3 seconds and then small in its upper right corner. The Build
//! screen and the Draft/ban screen paint it, over the field or the cards
//! and under every panel. It is painted, never a control: it takes no
//! pointer and no focus, so clicks, drags and the wheel reach what is
//! under it.

use egui::{Align2, FontId, Pos2, Rect, Stroke, Ui, Vec2};

use super::{TIMER_ALERT_WORDS, clock, timer_warns};
use crate::base::context::text;
use crate::base::theme::{
    BODY_POINTS, COLOURS, HEADING_POINTS, ITEM_SPACING_POINTS, PANEL_CORNER_RADIUS_POINTS, colour,
};

/// The alert stands in the middle while more than this is left, in
/// milliseconds: its first 3 seconds, while the timer shows 0:15 to 0:13.
pub(crate) const ALERT_MIDDLE_UNTIL_MS: u64 = 12_000;

/// How long the alert takes from the middle to the corner, in
/// milliseconds.
pub(crate) const ALERT_MOVE_MS: u64 = 500;

/// The size of the time left in the middle, in points.
const MIDDLE_TIME_POINTS: f32 = 64.0;

/// The size of the time left in the corner, in points.
const CORNER_TIME_POINTS: f32 = 28.0;

/// How far the backing reaches beyond the sign, the words and the time, in
/// points.
const BACKING_REACH_POINTS: f32 = 12.0;

/// The backing's distance from the view's top and right edges in the
/// corner, in points.
const CORNER_MARGIN_POINTS: f32 = 10.0;

/// The backing's opacity: the panel colour at 85%.
const BACKING_OPACITY: f32 = 0.85;

/// Between the line of the sign and the words and the time under it, in
/// the middle, in points.
const MIDDLE_ROW_GAP_POINTS: f32 = 4.0;

/// Whether the alert shows: the setting "Timer alert" is `on`, the player
/// can still act (`acting`: the plan is not locked in, the bans are not
/// confirmed), and a timer runs for them that warns, so from the moment
/// it shows 0:15. A phase without a time limit has no `left_ms`.
pub(crate) fn timer_alert_shows(left_ms: Option<u64>, on: bool, acting: bool) -> bool {
    on && acting && left_ms.is_some_and(timer_warns)
}

/// How far the alert is from the middle, 0, to the corner, 1, with
/// `left_ms` left: the middle while more than 12 seconds are left, then
/// the move over half a second, eased so it is slow at both ends, then the
/// corner. It goes by the time left alone, so an alert that first shows
/// later does not start again. With reduced motion it is in the corner at
/// once.
pub(crate) fn alert_progress(left_ms: u64, reduced_motion: bool) -> f32 {
    if reduced_motion {
        return 1.0;
    }
    let moved = ALERT_MIDDLE_UNTIL_MS
        .saturating_sub(left_ms)
        .min(ALERT_MOVE_MS);
    let linear = moved as f32 / ALERT_MOVE_MS as f32;
    linear * linear * (3.0 - 2.0 * linear)
}

/// Where the alert's parts stand in one of its two places.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Placed {
    /// The centre of the warning sign.
    sign: Pos2,
    /// The centre of the words.
    words: Pos2,
    /// The centre of the time.
    time: Pos2,
    /// The backing.
    backing: Rect,
}

/// The sizes of the alert's parts in one of its two places, in points.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Sizes {
    /// The side of the warning sign's square.
    sign: f32,
    /// The words, as laid out.
    words: Vec2,
    /// The time, as laid out.
    time: Vec2,
}

/// The middle: the sign and the words on one line, centred across `view`
/// with their top a quarter of its height below its top edge, and the time
/// centred under them.
fn in_middle(view: Rect, sizes: Sizes) -> Placed {
    let line_height = sizes.sign.max(sizes.words.y);
    let line_width = sizes.sign + ITEM_SPACING_POINTS + sizes.words.x;
    let top = view.top() + view.height() / 4.0;
    let line_y = top + line_height / 2.0;
    let left = view.center().x - line_width / 2.0;
    let sign = egui::pos2(left + sizes.sign / 2.0, line_y);
    let words = egui::pos2(left + line_width - sizes.words.x / 2.0, line_y);
    let time_top = top + line_height + MIDDLE_ROW_GAP_POINTS;
    let time = egui::pos2(view.center().x, time_top + sizes.time.y / 2.0);
    let width = line_width.max(sizes.time.x);
    let content = Rect::from_min_size(
        egui::pos2(view.center().x - width / 2.0, top),
        egui::vec2(width, time_top + sizes.time.y - top),
    );
    Placed {
        sign,
        words,
        time,
        backing: content.expand(BACKING_REACH_POINTS),
    }
}

/// The corner: one line, the sign, the words and then the time, whose
/// backing is 10 points from the top and right edges of `view`.
fn in_corner(view: Rect, sizes: Sizes) -> Placed {
    let height = sizes.sign.max(sizes.words.y).max(sizes.time.y);
    let width = sizes.sign + sizes.words.x + sizes.time.x + 2.0 * ITEM_SPACING_POINTS;
    let reach = CORNER_MARGIN_POINTS + BACKING_REACH_POINTS;
    let content = Rect::from_min_size(
        egui::pos2(view.right() - reach - width, view.top() + reach),
        egui::vec2(width, height),
    );
    let y = content.center().y;
    let sign = egui::pos2(content.left() + sizes.sign / 2.0, y);
    let words = egui::pos2(
        content.left() + sizes.sign + ITEM_SPACING_POINTS + sizes.words.x / 2.0,
        y,
    );
    let time = egui::pos2(content.right() - sizes.time.x / 2.0, y);
    Placed {
        sign,
        words,
        time,
        backing: content.expand(BACKING_REACH_POINTS),
    }
}

/// A size between its first and its last, `progress` of the way.
fn between(first: f32, last: f32, progress: f32) -> f32 {
    first + (last - first) * progress
}

/// A point between its first and its last place.
fn point_between(first: Pos2, last: Pos2, progress: f32) -> Pos2 {
    first + (last - first) * progress
}

/// Paints the alert for a timer with `left_ms` left over `view`, the
/// arena view or the cards, cut at its edges. The caller has asked
/// [`timer_alert_shows`].
pub(crate) fn timer_alert(ui: &Ui, view: Rect, left_ms: u64, reduced_motion: bool) {
    let progress = alert_progress(left_ms, reduced_motion);
    let warning = colour(COLOURS.warning);
    let painter = ui.painter().with_clip_rect(view.intersect(ui.clip_rect()));
    let words = text(&TIMER_ALERT_WORDS);
    let time = clock(left_ms);
    let layout = |words_points: f32, time_points: f32| {
        (
            painter.layout_no_wrap(
                words.to_string(),
                FontId::proportional(words_points),
                warning,
            ),
            painter.layout_no_wrap(time.clone(), FontId::proportional(time_points), warning),
        )
    };
    let sizes = |sign: f32, words: &egui::Galley, time: &egui::Galley| Sizes {
        sign,
        words: words.size(),
        time: time.size(),
    };
    let (first_words, first_time) = layout(HEADING_POINTS, MIDDLE_TIME_POINTS);
    let (last_words, last_time) = layout(BODY_POINTS, CORNER_TIME_POINTS);
    let first = in_middle(view, sizes(HEADING_POINTS, &first_words, &first_time));
    let last = in_corner(view, sizes(BODY_POINTS, &last_words, &last_time));
    // Each part goes from its first place and size to its last, text sizes
    // in whole points.
    let (words_galley, time_galley) = if progress <= 0.0 {
        (first_words, first_time)
    } else if progress >= 1.0 {
        (last_words, last_time)
    } else {
        layout(
            between(HEADING_POINTS, BODY_POINTS, progress).round(),
            between(MIDDLE_TIME_POINTS, CORNER_TIME_POINTS, progress).round(),
        )
    };
    let backing = Rect::from_min_max(
        point_between(first.backing.min, last.backing.min, progress),
        point_between(first.backing.max, last.backing.max, progress),
    );
    painter.rect_filled(
        backing,
        PANEL_CORNER_RADIUS_POINTS,
        colour(COLOURS.panel).gamma_multiply(BACKING_OPACITY),
    );
    let sign = Rect::from_center_size(
        point_between(first.sign, last.sign, progress),
        Vec2::splat(between(HEADING_POINTS, BODY_POINTS, progress)),
    );
    paint_sign(&painter, sign);
    let centred = |centre: Pos2, galley: &egui::Galley| {
        Align2::CENTER_CENTER.anchor_size(centre, galley.size()).min
    };
    let words_at = centred(
        point_between(first.words, last.words, progress),
        &words_galley,
    );
    painter.galley(words_at, words_galley, warning);
    let time_at = centred(point_between(first.time, last.time, progress), &time_galley);
    painter.galley(time_at, time_galley, warning);
}

/// The warning sign of R11.4 in `rect`: a triangle with an exclamation
/// mark in the warning colour, as [`super::warning_sign`] draws it, at the
/// alert's size.
fn paint_sign(painter: &egui::Painter, rect: Rect) {
    let warning = colour(COLOURS.warning);
    let scale = rect.width() / BODY_POINTS;
    let stroke = Stroke::new(1.5 * scale, warning);
    let at = |x: f32, y: f32| rect.lerp_inside(egui::vec2(x, y));
    painter.add(egui::Shape::closed_line(
        vec![at(0.5, 0.06), at(0.94, 0.94), at(0.06, 0.94)],
        stroke,
    ));
    painter.line_segment([at(0.5, 0.32), at(0.5, 0.62)], stroke);
    painter.circle_filled(at(0.5, 0.78), scale, warning);
}

#[cfg(test)]
mod tests;
