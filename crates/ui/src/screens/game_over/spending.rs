//! "Spending" (SPECS.md section 10.8, UI11; R18.12, Q436, A199): the chart
//! of the match statistics that stands where "Tech share" stood.
//!
//! One row for each player, "in slot order, the local player first, each
//! headed by the player's swatch and name, and in each row one bar for each
//! round". A bar is the player's spending up to that round, stacked from
//! the bottom: units, techs, levels, and in a match with reinforcement cards
//! those (section 20.10). The parts differ by fill, in the text
//! colour, never by the player's colour. A round that did not count still
//! has its bar, "since its plans were bought".

use egui::accesskit::Role;
use egui::{
    Align2, EventFilter, Key, Modifiers, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo,
};
use session::view::{MatchView, RoundStatistics};
use sim::Slot;

use super::{
    CAPTION_NOTHING_SPENT, CAPTION_SPENDING, CAPTION_SPENDING_WITH_CARDS, Parts,
    ROUND_LABELS_POINTS, SCALE_POINTS, SPENDING, SPENDING_PARTS, axis, caption, round_labels,
};
use crate::base::context::text;
use crate::base::focus;
use crate::base::pieces::{
    NAME, NUMBER, SWATCH_POINTS, fill, from_reinforcements, hud_order, match_entry, match_name,
    paint_entry_swatch, small_muted, thousands,
};
use crate::base::theme::{COLOURS, ITEM_SPACING_POINTS, colour, font, outline_stroke};

/// The height of a row's line of swatch and name, in points.
const NAME_LINE_POINTS: f32 = 22.0;
/// The same where many rows must fit, with the name in small text.
const SHORT_NAME_LINE_POINTS: f32 = 16.0;
/// The tallest a row's bars are, in points: room for the four values of
/// the scale beside them.
const BARS_POINTS: f32 = 60.0;
/// The shortest a row's bars are, when many players must fit.
const BARS_MIN_POINTS: f32 = 16.0;
/// The room between two rows, in points.
const ROW_GAP_POINTS: f32 = 6.0;
/// The least room between two values of the scale that are both written.
const SCALE_VALUE_POINTS: f32 = 13.0;
/// The widest a bar is, in points.
const BAR_POINTS: f32 = 28.0;
/// "Diagonal lines 2 points wide and 4 apart": the width of a line.
const HATCH_LINE_POINTS: f32 = 2.0;
/// The room between two lines of the hatching, measured across them.
const HATCH_GAP_POINTS: f32 = 4.0;
/// The side of a dot of the cards' part, and from one dot to the next.
const DOT_POINTS: f32 = 2.0;
const DOT_STEP_POINTS: f32 = 4.0;
/// The size of a part's sample in the legend, in points.
const SAMPLE_POINTS: Vec2 = Vec2::new(20.0, 12.0);

/// One player's spending up to one round: "sums over the plans of the
/// rounds so far, that round's included".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Spending {
    /// "The cost of every pack placed, which is the army value".
    pub units: u64,
    /// "The cost of every tech purchase, a level of a tech counting as a
    /// purchase, each at the cost it had when bought".
    pub techs: u64,
    /// "The cost of every pack level".
    pub levels: u64,
    /// The cost of every card taken (section 20.10).
    pub cards: u64,
}

impl Spending {
    /// The bar's height: the parts together.
    pub(crate) fn total(self) -> u64 {
        self.parts().into_iter().sum()
    }

    /// The parts from the bottom of the bar: units, techs, levels,
    /// cards.
    fn parts(self) -> [u64; 4] {
        [self.units, self.techs, self.levels, self.cards]
    }
}

/// The spending of the player in `slot` up to `round`; nothing for a player
/// the round does not hold.
pub(crate) fn spending_of(round: &RoundStatistics, slot: Slot) -> Spending {
    round
        .of(slot)
        .map_or_else(Spending::default, |point| Spending {
            units: u64::from(point.unit_gold),
            techs: u64::from(point.tech_gold),
            levels: u64::from(point.level_gold),
            cards: u64::from(point.card_gold),
        })
}

/// The chart's rows: "one row for each player, in slot order, the local
/// player first".
pub(crate) fn spending_rows(in_match: &MatchView<'_>) -> Vec<Slot> {
    hud_order(in_match)
        .into_iter()
        .map(|player| player.slot)
        .collect()
}

/// "Each share rounded to the nearest whole per cent of that bar's total",
/// a half up: of units, techs, levels and cards. All 0 for a bar of nothing.
pub(crate) fn shares(spending: Spending) -> [u32; 4] {
    let total = spending.total();
    spending.parts().map(|part| {
        if total == 0 {
            0
        } else {
            ((200 * part + total) / (2 * total)) as u32
        }
    })
}

/// The values of the bar of the player in `slot` in round `index`, as text:
/// "Round 5 · NAME: units 1,000 (63%), techs 400 (25%), levels 200 (13%)",
/// in a match with cards with ", reinforcements 300 (10%)" after them;
/// "a bar of nothing reads "Round 1 · NAME: nothing spent"".
pub(crate) fn spending_caption(
    in_match: &MatchView<'_>,
    statistics: &[RoundStatistics],
    index: usize,
    slot: Slot,
) -> String {
    let Some(round) = statistics.get(index) else {
        return String::new();
    };
    let number = round.round.to_string();
    let name = match_name(in_match, slot);
    let spending = spending_of(round, slot);
    if spending.total() == 0 {
        return fill(&CAPTION_NOTHING_SPENT, &[(NUMBER, &number), (NAME, &name)]);
    }
    let gold = spending.parts().map(|part| thousands(part as i64));
    let per_cent = shares(spending).map(|share| share.to_string());
    fill(
        if in_match.state.rules.cards {
            &CAPTION_SPENDING_WITH_CARDS
        } else {
            &CAPTION_SPENDING
        },
        &[
            (NUMBER, &number),
            (NAME, &name),
            ("UNITS", &gold[0]),
            ("UP", &per_cent[0]),
            ("TECHS", &gold[1]),
            ("TP", &per_cent[1]),
            ("LEVELS", &gold[2]),
            ("LP", &per_cent[2]),
            ("CARDS", &gold[3]),
            ("CP", &per_cent[3]),
        ],
    )
}

/// Where the chart's keys are: the round, as in every chart, and the
/// player's row.
pub(super) struct Cursor<'s> {
    /// The round, an index into the statistics.
    pub(super) round: &'s mut usize,
    /// The row, an index into [`spending_rows`].
    pub(super) row: &'s mut usize,
}

/// One part of a bar, by its place from the bottom: units "filled", techs
/// "crossed by diagonal lines 2 points wide and 4 apart", levels "an
/// outline only", cards "an outline filled with dots"; all "in the text
/// colour".
fn paint_part(painter: &egui::Painter, rect: Rect, part: usize) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let ink = colour(COLOURS.text);
    match part {
        0 => {
            painter.rect_filled(rect, 0, ink);
        }
        1 => {
            // The lines run up to the right, each where x + y is a whole
            // number of steps, so two bars' lines are of one pattern.
            let clipped = painter.with_clip_rect(painter.clip_rect().intersect(rect));
            let step = (HATCH_LINE_POINTS + HATCH_GAP_POINTS) * std::f32::consts::SQRT_2;
            let first = ((rect.left() + rect.top()) / step).floor();
            let last = ((rect.right() + rect.bottom()) / step).ceil();
            let stroke = Stroke::new(HATCH_LINE_POINTS, ink);
            let mut line = first;
            while line <= last {
                let sum = line * step;
                // A little past the rectangle, so the clip cuts the line's
                // ends square with its sides.
                clipped.line_segment(
                    [
                        Pos2::new(sum - rect.bottom() - 2.0, rect.bottom() + 2.0),
                        Pos2::new(sum - rect.top() + 2.0, rect.top() - 2.0),
                    ],
                    stroke,
                );
                line += 1.0;
            }
            painter.rect_stroke(rect, 0, outline_stroke(COLOURS.text), StrokeKind::Inside);
        }
        3 => {
            // Rows of dots about the part's centre, as far as whole dots fit.
            let across = |length: f32| ((length / 2.0 - DOT_POINTS) / DOT_STEP_POINTS).floor();
            let (columns, rows) = (across(rect.width()), across(rect.height()));
            if columns >= 0.0 && rows >= 0.0 {
                for row in -(rows as i32)..=rows as i32 {
                    for column in -(columns as i32)..=columns as i32 {
                        let off = Vec2::new(column as f32, row as f32) * DOT_STEP_POINTS;
                        let dot =
                            Rect::from_center_size(rect.center() + off, Vec2::splat(DOT_POINTS));
                        painter.rect_filled(dot, 0, ink);
                    }
                }
            }
            painter.rect_stroke(rect, 0, outline_stroke(COLOURS.text), StrokeKind::Inside);
        }
        _ => {
            painter.rect_stroke(rect, 0, outline_stroke(COLOURS.text), StrokeKind::Inside);
        }
    }
}

/// The legend: a sample of each part's fill and its name, the cards' only in
/// a match with them.
fn legend(ui: &mut Ui, with_cards: bool) {
    let parts = if with_cards { 4 } else { 3 };
    for (part, entry) in SPENDING_PARTS.iter().take(parts).enumerate() {
        ui.add_space(ITEM_SPACING_POINTS);
        let (sample, _) = ui.allocate_exact_size(SAMPLE_POINTS, Sense::hover());
        if ui.is_rect_visible(sample) {
            paint_part(ui.painter(), sample, part);
        }
        ui.label(small_muted(text(entry)));
    }
}

/// The keys of the focused chart: "Left and Right move from round to round,
/// Up and Down between players".
fn keys(ui: &Ui, response: &egui::Response, cursor: &mut Cursor<'_>, rounds: usize, rows: usize) {
    let ctx = ui.ctx();
    ctx.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            response.id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..EventFilter::default()
            },
        );
    });
    let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if take(Key::ArrowLeft) {
        *cursor.round = cursor.round.saturating_sub(1);
    }
    if take(Key::ArrowRight) {
        *cursor.round = (*cursor.round + 1).min(rounds.saturating_sub(1));
    }
    if take(Key::ArrowUp) {
        *cursor.row = cursor.row.saturating_sub(1);
    }
    if take(Key::ArrowDown) {
        *cursor.row = (*cursor.row + 1).min(rows.saturating_sub(1));
    }
}

/// UI11: "Spending", one stop: the heading with the legend, a row per
/// player with a stacked bar per round on one scale for the whole chart,
/// "marked as the army value chart's is", the round numbers along the
/// bottom, and under it the values of the focused or hovered bar as text.
/// Rows grow shorter where many players must fit in `room`, so the whole
/// chart is in view when it has focus.
pub(super) fn chart(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    statistics: &[RoundStatistics],
    mut cursor: Cursor<'_>,
    room: f32,
) {
    let in_match = parts.in_match;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(text(&SPENDING)).strong());
        legend(ui, in_match.state.rules.cards);
    });
    let slots = spending_rows(in_match);
    let rows = slots.len();
    let rounds = statistics.len();
    let tallest = NAME_LINE_POINTS + BARS_POINTS + ROW_GAP_POINTS;
    let shortest = SHORT_NAME_LINE_POINTS + BARS_MIN_POINTS + ROW_GAP_POINTS;
    let row_height = ((room - ROUND_LABELS_POINTS - 3.0 * ITEM_SPACING_POINTS)
        / rows.max(1) as f32)
        .floor()
        .clamp(shortest, tallest);
    // A short row heads itself in small text and keeps the rest for bars.
    let (name_line, name_style) = if row_height < tallest {
        (SHORT_NAME_LINE_POINTS, TextStyle::Small)
    } else {
        (NAME_LINE_POINTS, TextStyle::Body)
    };
    let bars_height = row_height - name_line - ROW_GAP_POINTS;
    let width = ui.available_width();
    let height = row_height * rows.max(1) as f32 + ROUND_LABELS_POINTS;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Group, true, text(&SPENDING)));
    focus::scroll_into_view(&response);

    let left = rect.left() + SCALE_POINTS;
    let column_width = if rounds == 0 {
        0.0
    } else {
        (rect.right() - 8.0 - left).max(0.0) / rounds as f32
    };
    let columns: Vec<f32> = (0..rounds)
        .map(|index| left + column_width * (index as f32 + 0.5))
        .collect();
    let bars_of = |row: usize| {
        let top = rect.top() + row as f32 * row_height + name_line;
        Rect::from_min_max(
            Pos2::new(left, top),
            Pos2::new(rect.right() - 8.0, top + bars_height),
        )
    };

    *cursor.round = (*cursor.round).min(rounds.saturating_sub(1));
    *cursor.row = (*cursor.row).min(rows.saturating_sub(1));
    if response.has_focus() {
        keys(ui, &response, &mut cursor, rounds, rows);
    }
    let hovered = response.hover_pos().and_then(|at| {
        let row = (((at.y - rect.top()) / row_height).floor().max(0.0) as usize)
            .min(rows.checked_sub(1)?);
        let round = columns
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - at.x).abs().total_cmp(&(*b - at.x).abs()))
            .map(|(index, _)| index)?;
        Some((round, row))
    });
    // Section 10.1 (A155): the focused chart marks its bar only while the
    // keyboard is in use.
    let keyboard = response.has_focus() && focus::ring_shown(ui.ctx());
    let shown = hovered
        .or_else(|| (keyboard && rounds > 0 && rows > 0).then_some((*cursor.round, *cursor.row)));

    let largest = statistics
        .iter()
        .flat_map(|round| slots.iter().map(|slot| spending_of(round, *slot).total()))
        .max()
        .unwrap_or(0);
    let (top, step) = axis(largest);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect.expand(4.0));
        let small = font(&TextStyle::Small);
        for (row, slot) in slots.iter().enumerate() {
            let bars = bars_of(row);
            let heading = Rect::from_min_max(
                Pos2::new(left, bars.top() - name_line),
                Pos2::new(bars.right(), bars.top()),
            );
            let swatch_side = SWATCH_POINTS.min(name_line - 4.0);
            let swatch = Rect::from_center_size(
                Pos2::new(left + swatch_side / 2.0, heading.center().y),
                Vec2::splat(swatch_side),
            );
            paint_entry_swatch(
                &painter,
                swatch,
                &parts.looks,
                match_entry(in_match, *slot),
                parts.weight,
            );
            let name = painter.text(
                Pos2::new(swatch.right() + ITEM_SPACING_POINTS, heading.center().y),
                Align2::LEFT_CENTER,
                match_name(in_match, *slot),
                font(&name_style),
                colour(COLOURS.text),
            );
            let given = statistics.last().and_then(|round| round.of(*slot));
            let given = given.map_or(0, |point| point.gold_from_cards);
            if let Some(words) = from_reinforcements(in_match.state.rules.cards, given) {
                painter.text(
                    Pos2::new(name.right() + 2.0 * ITEM_SPACING_POINTS, heading.center().y),
                    Align2::LEFT_CENTER,
                    words,
                    small.clone(),
                    colour(COLOURS.muted_text),
                );
            }
            let y_of =
                |value: u64| bars.bottom() - bars.height() * value.min(top) as f32 / top as f32;
            // Every line of the scale is drawn; where the rows are short,
            // only its ends are written.
            let every_value = bars.height() * step as f32 / top as f32 >= SCALE_VALUE_POINTS;
            let mut value = 0;
            while value <= top {
                let y = y_of(value);
                painter.line_segment(
                    [Pos2::new(bars.left(), y), Pos2::new(bars.right(), y)],
                    outline_stroke(COLOURS.raised),
                );
                if every_value || value == 0 || value == top {
                    painter.text(
                        Pos2::new(bars.left() - 6.0, y),
                        Align2::RIGHT_CENTER,
                        thousands(value as i64),
                        small.clone(),
                        colour(COLOURS.muted_text),
                    );
                }
                value += step;
            }
            let bar_width = (column_width * 0.6).clamp(1.0, BAR_POINTS);
            for (round, x) in statistics.iter().zip(&columns) {
                let mut below = 0;
                for (part, gold) in spending_of(round, *slot).parts().into_iter().enumerate() {
                    if gold == 0 {
                        continue;
                    }
                    let piece = Rect::from_min_max(
                        Pos2::new(x - bar_width / 2.0, y_of(below + gold)),
                        Pos2::new(x + bar_width / 2.0, y_of(below)),
                    );
                    paint_part(&painter, piece, part);
                    below += gold;
                }
            }
            if let Some((round, _)) = shown.filter(|(_, shown_row)| *shown_row == row) {
                let cell = Rect::from_center_size(
                    Pos2::new(columns[round], bars.center().y),
                    Vec2::new(column_width.max(4.0), bars.height() + 4.0),
                );
                painter.rect_stroke(
                    cell,
                    2,
                    Stroke::new(2.0, colour(COLOURS.focus_ring)),
                    StrokeKind::Inside,
                );
            }
        }
        round_labels(
            &painter,
            statistics,
            &columns,
            rect.bottom() - ROUND_LABELS_POINTS + 2.0,
        );
    }
    caption(
        ui,
        shown.map_or_else(String::new, |(round, row)| {
            slots.get(row).map_or_else(String::new, |slot| {
                spending_caption(in_match, statistics, round, *slot)
            })
        }),
    );
}
