//! What the match screens of a larger battle share (SPECS.md section
//! 16.8): the standings list that floats at the upper left of the arena
//! view on the Build, Battle and Result screens, and the facts of a round
//! robin's pairs that several screens name ("Board 2", "copy of Osprey").
//!
//! The list shows only in a match of more than two
//! players; a duel's screens are as section 10 draws them.

use egui::accesskit::Role;
use egui::{Align, Align2, Id, Layout, Order, Rect, Sense, Stroke, Ui, WidgetInfo};
use protocol::MatchId;
use session::view::{MatchView, Place, own_pair};
use sim::{HeldCard, Slot};

use super::{
    BOARD, COPY_OF, LOCKED_IN, NAME, NUMBER, OUT, REINFORCEMENTS, STANDINGS, YOU, fill, held,
    match_name, small_muted, team_swatch, thousands,
};
use crate::base::context::{ScreenContext, text};
use crate::base::focus;
use crate::base::scale;
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, DISABLED_OPACITY, ITEM_SPACING_POINTS,
    PANEL_CORNER_RADIUS_POINTS, PANEL_MARGIN_POINTS, colour,
};

/// Section 16.8: whether a match has more than two players, whose Build,
/// Battle and Result screens show the standings.
pub fn is_larger(view: &MatchView<'_>) -> bool {
    view.players.len() > 2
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
    let mut rows: Vec<Row> = view
        .players
        .iter()
        .map(|player| {
            let out = view.is_out(player.slot);
            let board = if out || !view.is_round_robin() {
                String::new()
            } else {
                match own_pair(view.pairs(), player.slot) {
                    Some(pair) => match pair.opponent_of(player.slot) {
                        (copied, true) => copy_of(view, copied),
                        (_, false) => fill(&BOARD, &[(NUMBER, &pair.board.to_string())]),
                    },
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
                value: view.standing(player.slot),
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
/// 10.12). Each row ends in the player's reinforcement cards, the local
/// player's as `own_cards` where that says them (section 20.10, "Held
/// cards"; P71.14). Returns where the list stands, in points, when it is
/// shown.
pub fn standings(
    context: &mut ScreenContext<'_, '_>,
    arena: Rect,
    on_build: bool,
    own_cards: Option<&[HeldCard]>,
) -> Option<Rect> {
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
    let round_robin = in_match.is_round_robin();
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    let cards = CardColumn::of(in_match, own_cards, arena.width() / 3.0);
    let width = (LIST_POINTS + if folded { 0.0 } else { cards.width })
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
                    if heading(ui, folded, &cards).clicked() {
                        folded = !folded;
                    }
                    if folded {
                        return;
                    }
                    for row in &rows {
                        let held = held::cards_of(in_match, row.slot, own_cards);
                        ui.horizontal(|ui| {
                            let left = ui.available_width() - cards.width;
                            let height = ui.spacing().interact_size.y;
                            ui.allocate_ui(egui::vec2(left, height), |ui| {
                                ui.set_width(left);
                                row_line(ui, &looks, weight, row, round_robin);
                            });
                            cards.show(ui, &looks, weight, row, held);
                        });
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

/// The column of the players' reinforcement cards at the right of the list.
struct CardColumn {
    /// Its width with the space before it; 0 where nobody holds a card.
    width: f32,
    /// Whether it has a row of tiles for each player, not the icon.
    tiles: bool,
}

impl CardColumn {
    /// The column for the cards held in `view`: tiles in a free-for-all
    /// whose list then takes no more than `most`, and otherwise the icon.
    fn of(view: &MatchView<'_>, own: Option<&[HeldCard]>, most: f32) -> CardColumn {
        let widest = view
            .players
            .iter()
            .map(|player| held::row_width(held::cards_of(view, player.slot, own)))
            .fold(0.0, f32::max);
        if widest == 0.0 {
            return CardColumn {
                width: 0.0,
                tiles: false,
            };
        }
        let gap = ITEM_SPACING_POINTS * 2.0;
        let tiles = !view.is_round_robin() && LIST_POINTS + gap + widest <= most;
        CardColumn {
            width: gap + if tiles { widest } else { held::ICON_WIDTH },
            tiles,
        }
    }

    /// The cards of the player of `row`, at the column's left.
    fn show(
        &self,
        ui: &mut Ui,
        looks: &super::Looks,
        weight: settings::TeamPatterns,
        row: &Row,
        cards: &[HeldCard],
    ) {
        if self.width == 0.0 {
            return;
        }
        let style = held::Style { looks, weight };
        let holder = held::Holder {
            name: &row.name,
            entry: row.entry,
            cards,
        };
        if self.tiles {
            let salt = Id::unique("standings_held").with(row.slot.0);
            held::held_row(ui, style, holder, salt);
        } else {
            held::held_icon(ui, style, holder);
        }
    }
}

/// The heading, "Standings" with a chevron: a button that folds the list
/// and opens it again (Enter or a click).
fn heading(ui: &mut Ui, folded: bool, cards: &CardColumn) -> egui::Response {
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
        let column = rect.right() - cards.width + ITEM_SPACING_POINTS * 2.0;
        let small = egui::FontId::proportional(crate::base::theme::SMALL_POINTS);
        let title = painter.layout_no_wrap(
            text(&REINFORCEMENTS).to_string(),
            small,
            colour(COLOURS.muted_text),
        );
        // Over the tiles, where it fits before the chevron.
        if !folded && cards.tiles && column + title.size().x <= rect.right() - 20.0 {
            let at = egui::pos2(column, rect.center().y - title.size().y / 2.0);
            painter.galley(at, title, colour(COLOURS.muted_text));
        }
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
                    ui.label(small_muted(text(&YOU)));
                }
                if row.locked {
                    ui.label(small_muted(text(&LOCKED_IN)));
                }
            },
        );
        if round_robin {
            ui.allocate_ui_with_layout(
                egui::vec2(BOARD_COLUMN_POINTS, ui.spacing().interact_size.y),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(BOARD_COLUMN_POINTS);
                    ui.add(egui::Label::new(small_muted(row.board.as_str())).truncate());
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
