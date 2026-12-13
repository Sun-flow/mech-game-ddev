//! What the match screens of a larger battle share (SPECS.md section
//! 16.8): the standings list that floats at the upper left of the arena
//! view on the Build, Battle and Result screens, and the facts of a round
//! robin's pairs that several screens name ("Board 2", "copy of Osprey").
//!
//! The list shows only in a match of more than two
//! players; a duel's screens are as section 10 draws them.

use egui::accesskit::Role;
use egui::{Align, Align2, Id, Layout, Order, Rect, RichText, Sense, Stroke, Ui, WidgetInfo};
use protocol::MatchId;
use protocol::event::PairingBoard;
use session::view::{MatchView, Place};
use sim::{LayoutId, Slot};

use super::{
    BOARD, COPY_OF, LOCKED_IN, NAME, NUMBER, OUT, STANDINGS, YOU, fill, match_name, team_swatch,
    thousands,
};
use crate::base::context::{ScreenContext, text};
use crate::base::focus;
use crate::base::scale;
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, DISABLED_OPACITY, ITEM_SPACING_POINTS,
    PANEL_CORNER_RADIUS_POINTS, PANEL_MARGIN_POINTS, SMALL_POINTS, colour,
};

/// Section 16.8: whether a match has more than two players, whose Build,
/// Battle and Result screens show the standings.
pub fn is_larger(view: &MatchView<'_>) -> bool {
    view.players.len() > 2
}

/// Whether the match is a free-for-all (section 16.1), which counts points
/// and no life points (R16.3).
pub fn is_free_for_all(view: &MatchView<'_>) -> bool {
    view.state.layout == LayoutId::Ffa4
}

/// Whether the match is a round robin (section 16.1).
pub fn is_round_robin(view: &MatchView<'_>) -> bool {
    view.state.layout == LayoutId::Rr8
}

/// R16.4 and R16.5: the pair in which `slot` fights as themselves this
/// round: on board seat 0, or on board seat 1 when that is not a copy.
/// `None` for a player with no board.
pub fn own_pair(pairs: &[PairingBoard], slot: Slot) -> Option<&PairingBoard> {
    pairs
        .iter()
        .find(|pair| pair.seat0 == slot || (pair.seat1 == slot && !pair.copy))
}

/// The other side of `pair` as `slot`, who fights on it, sees it: the
/// opponent's slot, and whether it is a copy of that player (R16.5).
pub fn opponent(pair: &PairingBoard, slot: Slot) -> (Slot, bool) {
    if pair.seat0 == slot {
        (pair.seat1, pair.copy)
    } else {
        (pair.seat0, false)
    }
}

/// "copy of NAME" (section 16.8), the copied player's name in it.
pub fn copy_of(view: &MatchView<'_>, slot: Slot) -> String {
    fill(&COPY_OF, &[(NAME, &match_name(view, slot))])
}

/// The standings list's width, in points.
const LIST_POINTS: f32 = 300.0;

/// The width of the board column of a round robin's list, in points.
const BOARD_COLUMN_POINTS: f32 = 112.0;

/// The width of the number column, in points.
const VALUE_COLUMN_POINTS: f32 = 64.0;

/// What the list remembers between frames and screens: folded or not, for
/// the match it was folded in. A new match starts with it as the screen
/// says: folded on the Build screen, open on the others (Q323).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Folded {
    match_id: MatchId,
    folded: bool,
}

/// Where [`Folded`] is kept: in the interface library's memory. The Build
/// screen keeps its own, and the Battle and Result screens share theirs
/// (Q323), so that each remembers what the player chose there.
fn folded_id(on_build: bool) -> Id {
    if on_build {
        Id::unique("standings_folded_build")
    } else {
        Id::unique("standings_folded")
    }
}

/// The id of the list's heading, the button that folds it.
fn heading_id() -> Id {
    Id::unique("standings_heading")
}

/// One row of the list.
struct Row {
    slot: Slot,
    entry: u8,
    name: String,
    local: bool,
    out: bool,
    /// The Build screen of an online match: this person has locked in
    /// (Q321).
    locked: bool,
    /// What a round robin's row says of this round: "Board 2", "copy of
    /// Osprey"; empty elsewhere.
    board: String,
    /// LP, or points in a free-for-all.
    value: i64,
}

/// Section 16.8: the rows, "ordered by LP, or points, highest first (lower
/// slot on a tie)".
fn rows(view: &MatchView<'_>, locked_in: &[bool; Slot::COUNT]) -> Vec<Row> {
    let points = is_free_for_all(view);
    let pairs = view
        .round_robin
        .as_ref()
        .map_or(&[][..], |robin| robin.pairs);
    let mut rows: Vec<Row> = view
        .players
        .iter()
        .map(|player| {
            let state = view.state.player(player.slot);
            let out = state.is_some_and(|state| state.out);
            let value = if points {
                i64::from(player.points)
            } else {
                state.map_or(0, |state| i64::from(state.lp))
            };
            let board = if out || !is_round_robin(view) {
                String::new()
            } else {
                match own_pair(pairs, player.slot) {
                    Some(pair) if pair.seat0 == player.slot && pair.copy => {
                        copy_of(view, pair.seat1)
                    }
                    Some(pair) => fill(&BOARD, &[(NUMBER, &pair.board.to_string())]),
                    None => String::new(),
                }
            };
            Row {
                slot: player.slot,
                entry: player.colour,
                name: match_name(view, player.slot),
                local: player.slot == view.local_slot,
                out,
                locked: !out
                    && locked_in
                        .get(usize::from(player.slot.0))
                        .copied()
                        .unwrap_or(false),
                board,
                value,
            }
        })
        .collect();
    rows.sort_by_key(|row| (std::cmp::Reverse(row.value), row.slot));
    rows
}

/// Section 16.8: in a match of more than two players, the standings list
/// floating at the upper left of `arena`, the arena view in points: one row
/// per player with swatch, name and LP or points, a player who is out
/// drawn as disabled with "out", and in a round robin each row naming that
/// player's board this round. It "folds to its heading and opens again
/// with a click or Enter"; it starts folded on the Build screen
/// (`on_build`), where the top bar already shows every player's points, and
/// open on the others (Q323). On the Build screen of an online match a
/// person who has locked in is marked "locked in" (Q321). It leaves the
/// arena view as it is; the wheel over it is the interface's (section
/// 10.12). Returns where the list stands, in points, when it is shown.
pub fn standings(context: &mut ScreenContext<'_, '_>, arena: Rect, on_build: bool) -> Option<Rect> {
    let Place::Match(in_match) = &context.input.view.place else {
        return None;
    };
    if !is_larger(in_match) {
        return None;
    }
    let ctx = context.egui.clone();
    let match_id = in_match.match_id;
    let mut folded = ctx
        .data(|data| data.get_temp::<Folded>(folded_id(on_build)))
        .filter(|remembered| remembered.match_id == match_id)
        .map_or(on_build, |remembered| remembered.folded);
    let no_marks = [false; Slot::COUNT];
    let locked_in = if on_build {
        &context.input.view.online.locked_in
    } else {
        &no_marks
    };
    let rows = rows(in_match, locked_in);
    let round_robin = is_round_robin(in_match);
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    let width = LIST_POINTS
        .min(arena.width() - 2.0 * PANEL_MARGIN_POINTS)
        .max(CONTROL_HEIGHT_POINTS * 3.0);
    let at = egui::pos2(
        arena.left() + PANEL_MARGIN_POINTS,
        arena.top() + PANEL_MARGIN_POINTS,
    );
    let shown = egui::Area::new(Id::unique("standings_list"))
        .order(Order::Middle)
        .pivot(Align2::LEFT_TOP)
        .fixed_pos(at)
        .show(&ctx, |ui| {
            egui::Frame::new()
                .fill(colour(COLOURS.panel))
                .stroke(Stroke::new(1.0, colour(super::DIVIDER)))
                .corner_radius(PANEL_CORNER_RADIUS_POINTS)
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.set_width(width);
                    if heading(ui, folded).clicked() {
                        folded = !folded;
                    }
                    if folded {
                        return;
                    }
                    for row in &rows {
                        row_line(ui, &looks, weight, row, round_robin);
                    }
                });
        });
    ctx.data_mut(|data| data.insert_temp(folded_id(on_build), Folded { match_id, folded }));
    let zoom = context.egui.zoom_factor();
    context
        .out
        .arena_covers
        .push(scale::view_rect(shown.response.rect, zoom));
    Some(shown.response.rect)
}

/// The heading, "Standings" with a chevron: a button that folds the list
/// and opens it again (Enter or a click).
fn heading(ui: &mut Ui, folded: bool) -> egui::Response {
    let width = ui.available_width();
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, CONTROL_HEIGHT_POINTS), Sense::hover());
    let response = ui.interact(rect, heading_id(), Sense::click());
    let words = text(&STANDINGS);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, !folded, words));
    focus::scroll_into_view(&response);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.text(
            egui::pos2(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            words,
            egui::FontId::proportional(super::BODY_POINTS),
            colour(COLOURS.text),
        );
        // A chevron: down while open, right while folded.
        let centre = egui::pos2(rect.right() - 10.0, rect.center().y);
        let stroke = Stroke::new(2.0, colour(COLOURS.text));
        let points = if folded {
            [
                centre + egui::vec2(-2.5, -5.0),
                centre + egui::vec2(2.5, 0.0),
                centre + egui::vec2(-2.5, 5.0),
            ]
        } else {
            [
                centre + egui::vec2(-5.0, -2.5),
                centre + egui::vec2(0.0, 2.5),
                centre + egui::vec2(5.0, -2.5),
            ]
        };
        painter.line_segment([points[0], points[1]], stroke);
        painter.line_segment([points[1], points[2]], stroke);
        if response.hovered() {
            painter.line_segment(
                [rect.left_bottom(), rect.right_bottom()],
                Stroke::new(1.0, colour(super::DIVIDER)),
            );
        }
    }
    response
}

/// One row: swatch, name ("you" after the local player's), the board in a
/// round robin, and LP or points at the right, or "out".
fn row_line(
    ui: &mut Ui,
    looks: &super::Looks,
    weight: settings::TeamPatterns,
    row: &Row,
    round_robin: bool,
) {
    ui.horizontal(|ui| {
        if row.out {
            ui.multiply_opacity(DISABLED_OPACITY);
        }
        ui.spacing_mut().item_spacing.x = ITEM_SPACING_POINTS;
        let _ = team_swatch(ui, looks, row.entry, weight);
        let name_width = ui.available_width()
            - VALUE_COLUMN_POINTS
            - if round_robin {
                BOARD_COLUMN_POINTS
            } else {
                0.0
            };
        ui.allocate_ui_with_layout(
            egui::vec2(name_width.max(0.0), ui.spacing().interact_size.y),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_width(name_width.max(0.0));
                ui.add(egui::Label::new(row.name.as_str()).truncate());
                if row.local {
                    ui.label(
                        RichText::new(text(&YOU))
                            .size(SMALL_POINTS)
                            .color(colour(COLOURS.muted_text)),
                    );
                }
                if row.locked {
                    ui.label(
                        RichText::new(text(&LOCKED_IN))
                            .size(SMALL_POINTS)
                            .color(colour(COLOURS.muted_text)),
                    );
                }
            },
        );
        if round_robin {
            ui.allocate_ui_with_layout(
                egui::vec2(BOARD_COLUMN_POINTS, ui.spacing().interact_size.y),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(BOARD_COLUMN_POINTS);
                    ui.add(
                        egui::Label::new(
                            RichText::new(row.board.as_str())
                                .size(SMALL_POINTS)
                                .color(colour(COLOURS.muted_text)),
                        )
                        .truncate(),
                    );
                },
            );
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if row.out {
                ui.label(text(&OUT));
            } else {
                ui.label(thousands(row.value));
            }
        });
    });
}
