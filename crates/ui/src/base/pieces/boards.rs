//! A round robin's board tabs (SPECS.md section 16.8): which board the
//! Battle and Result screens show, the tabs in the top bar that choose it,
//! and `battle.next_board` and `battle.previous_board`.
//!
//! The board shown is kept in the interface's memory
//! for the match, round and attempt it was chosen in, so that the Battle
//! screen and the Result screen after it show the same board; a new battle
//! starts on the board the session has in view: the player's own, or board
//! 1 for a player who is out.

use egui::accesskit::Role;
use egui::{Align2, Id, Rect, Response, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo};
use protocol::MatchId;
use protocol::event::PairingBoard;
use session::view::{MatchView, RoundBoard};
use settings::{Action, TeamPatterns};

use super::{
    BOARD_TAB, Looks, NAME, NUMBER, SWATCH_POINTS, copy_of, fill, match_entry, match_name,
    paint_swatch,
};
use crate::base::context::ScreenContext;
use crate::base::focus::{Group, GroupAxis};
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, colour, font,
};

/// What a screen with board tabs keeps from one frame to the next: where
/// focus is among the tabs, which are one stop (section 10.1).
#[derive(Debug, Default)]
pub struct BoardTabs {
    group: Group,
}

/// The board the player chose, for the match, round and attempt it was
/// chosen in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Chosen {
    match_id: MatchId,
    round: u32,
    attempt: u8,
    board: u8,
}

/// Where [`Chosen`] is kept.
fn chosen_id() -> Id {
    Id::unique("board_in_view")
}

/// The id of the tab of `board`.
fn tab_id(board: u8) -> Id {
    Id::unique(("board_tab", board))
}

/// The placeholder of the other side of a tab: "2 Kestrel v OTHER".
const OTHER: &str = "OTHER";

/// The height of a tab, in points.
const TAB_HEIGHT_POINTS: f32 = 28.0;

/// The space inside a tab at each end, in points.
const TAB_PADDING_POINTS: f32 = 8.0;

/// The width of the tick on the pressed tab, with its space, in points.
const TICK_POINTS: f32 = 14.0;

/// Section 16.8: a round robin's boards in the order of their tabs, each
/// with its pair: "the local player's own board is shown first", the
/// others in board order. Empty outside a round robin's battle and its
/// Result screen: the one battle of every other mode has no tab.
pub fn boards_in_tab_order<'a>(view: &MatchView<'a>) -> Vec<(PairingBoard, RoundBoard<'a>)> {
    let own = view.own_board();
    let boards = view.boards();
    let paired = || {
        boards
            .iter()
            .filter_map(|board| Some((board.pair?, *board)))
    };
    paired()
        .filter(|(pair, _)| Some(pair.board) == own)
        .chain(paired().filter(|(pair, _)| Some(pair.board) != own))
        .collect()
}

/// Section 16.8: the tabs, one per board of a round robin's battle, in
/// the order of [`boards_in_tab_order`].
pub fn tab_order(view: &MatchView<'_>) -> Vec<PairingBoard> {
    boards_in_tab_order(view)
        .into_iter()
        .map(|(pair, _)| pair)
        .collect()
}

/// The board the screen shows: the one the player chose with a tab or a
/// key in this round and attempt, or the one the session has in view
/// (section 16.8). `None` outside a round robin's battle.
pub fn shown_board(
    ctx: &egui::Context,
    view: &MatchView<'_>,
    round: u32,
    attempt: u8,
) -> Option<u8> {
    let order = tab_order(view);
    let exists = |board: &u8| order.iter().any(|pair| pair.board == *board);
    let chosen = ctx
        .data(|data| data.get_temp::<Chosen>(chosen_id()))
        .filter(|chosen| {
            chosen.match_id == view.match_id && chosen.round == round && chosen.attempt == attempt
        })
        .map(|chosen| chosen.board)
        .filter(exists);
    let in_view = view
        .round_robin
        .as_deref()
        .and_then(|robin| robin.board_in_view)
        .filter(exists);
    chosen
        .or(in_view)
        .or_else(|| order.first().map(|pair| pair.board))
}

/// Makes `board` the one shown in this round and attempt.
fn choose(ctx: &egui::Context, view: &MatchView<'_>, round: u32, attempt: u8, board: u8) {
    let chosen = Chosen {
        match_id: view.match_id,
        round,
        attempt,
        board,
    };
    ctx.data_mut(|data| data.insert_temp(chosen_id(), chosen));
}

/// Section 16.8: `battle.next_board` and `battle.previous_board` show the
/// next or the previous tab's board, going round at the ends.
pub fn step_boards(context: &ScreenContext<'_, '_>, view: &MatchView<'_>, round: u32, attempt: u8) {
    let order = tab_order(view);
    if order.is_empty() {
        return;
    }
    for action in context.input.actions {
        let forward = match action {
            Action::BattleNextBoard => true,
            Action::BattlePreviousBoard => false,
            _ => continue,
        };
        let shown = shown_board(context.egui, view, round, attempt);
        let index = order
            .iter()
            .position(|pair| Some(pair.board) == shown)
            .unwrap_or(0);
        let count = order.len();
        let next = if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        };
        choose(context.egui, view, round, attempt, order[next].board);
    }
}

/// The board the Battle or the Result screen shows in this round and
/// attempt: in a round robin the one of [`shown_board`], in every other
/// mode the one battle of the round (section 16.5). `None` outside a
/// battle and its Result screen.
pub fn shown_round_board<'a>(
    ctx: &egui::Context,
    view: &MatchView<'a>,
    round: u32,
    attempt: u8,
) -> Option<RoundBoard<'a>> {
    let number = shown_board(ctx, view, round, attempt);
    view.boards()
        .into_iter()
        .find(|board| board.pair.map(|pair| pair.board) == number)
}

/// Section 16.8 (Q277): the words of a tab, "2 Kestrel v Halcyon" or "4
/// Anvil v copy of Osprey".
pub fn board_words(view: &MatchView<'_>, pair: &PairingBoard) -> String {
    let other = if pair.copy {
        copy_of(view, pair.seat1)
    } else {
        match_name(view, pair.seat1)
    };
    fill(
        &BOARD_TAB,
        &[
            (NUMBER, &pair.board.to_string()),
            (NAME, &match_name(view, pair.seat0)),
            (OTHER, &other),
        ],
    )
}

/// How much a tab says: everything, the swatches and the number, or the
/// number alone, as room allows. Its accessible name is always the whole.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fit {
    Whole,
    Swatches,
    Number,
}

/// Section 16.8: the board tabs, in the top bar from where `ui` stands: one
/// per board, each with the two swatches of its pair and its words; the own
/// board marked with a bar under its tab, the board shown drawn pressed
/// (with a heavier frame and a tick, R11.4). A tab shows its board. The
/// tabs are one stop; Left and Right move inside them. Nothing outside a
/// round robin's battle.
pub fn board_tabs(
    ui: &mut Ui,
    looks: &Looks,
    weight: TeamPatterns,
    view: &MatchView<'_>,
    round: u32,
    attempt: u8,
    tabs: &mut BoardTabs,
) {
    let order = tab_order(view);
    if order.is_empty() {
        return;
    }
    let ctx = ui.ctx().clone();
    let shown = shown_board(&ctx, view, round, attempt);
    let own = view.own_board();
    let words: Vec<String> = order.iter().map(|pair| board_words(view, pair)).collect();
    let body = font(&TextStyle::Body);
    let width_of = |ui: &Ui, words: &str| {
        ui.painter()
            .layout_no_wrap(words.to_string(), body.clone(), egui::Color32::WHITE)
            .size()
            .x
    };
    let swatches = 2.0 * SWATCH_POINTS + ITEM_SPACING_POINTS;
    let spacing = ui.spacing().item_spacing.x;
    let widths = |fit: Fit, ui: &Ui| -> Vec<f32> {
        order
            .iter()
            .zip(&words)
            .map(|(pair, words)| {
                let inner = match fit {
                    Fit::Whole => swatches + ITEM_SPACING_POINTS + width_of(ui, words),
                    Fit::Swatches => {
                        swatches + ITEM_SPACING_POINTS + width_of(ui, &pair.board.to_string())
                    }
                    Fit::Number => width_of(ui, &pair.board.to_string()),
                };
                inner + 2.0 * TAB_PADDING_POINTS + TICK_POINTS
            })
            .collect()
    };
    let room = ui.available_width();
    let fit = [Fit::Whole, Fit::Swatches]
        .into_iter()
        .find(|fit| {
            let all: f32 = widths(*fit, ui).iter().map(|width| width + spacing).sum();
            all <= room
        })
        .unwrap_or(Fit::Number);
    let widths = widths(fit, ui);
    let focused = ui.memory(|memory| {
        memory
            .focused()
            .is_some_and(|id| order.iter().any(|pair| id == tab_id(pair.board)))
    });
    if !focused {
        let index = order
            .iter()
            .position(|pair| Some(pair.board) == shown)
            .unwrap_or(0);
        tabs.group.set_current(index);
    }
    let count = order.len();
    for (index, pair) in order.iter().enumerate() {
        let tab = Tab {
            pair,
            words: &words[index],
            width: widths[index],
            fit,
            pressed: Some(pair.board) == shown,
            own: Some(pair.board) == own,
        };
        let response = tabs
            .group
            .item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                tab.show(ui, sense, view, looks, weight)
            });
        if response.clicked() {
            choose(&ctx, view, round, attempt, pair.board);
        }
    }
}

/// One tab, as [`board_tabs`] lays it out.
struct Tab<'t> {
    pair: &'t PairingBoard,
    words: &'t str,
    width: f32,
    fit: Fit,
    pressed: bool,
    own: bool,
}

impl Tab<'_> {
    fn show(
        &self,
        ui: &mut Ui,
        sense: Sense,
        view: &MatchView<'_>,
        looks: &Looks,
        weight: TeamPatterns,
    ) -> Response {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(self.width, TAB_HEIGHT_POINTS), Sense::hover());
        let response = ui.interact(rect, tab_id(self.pair.board), sense);
        let words = self.words.to_string();
        response.widget_info(|| WidgetInfo::selected(Role::Tab, true, self.pressed, &words));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let painter = ui.painter();
        let fill_colour = if self.pressed {
            COLOURS.raised
        } else {
            COLOURS.panel
        };
        painter.rect_filled(rect, CORNER_RADIUS_POINTS, colour(fill_colour));
        let (width, outline) = if self.pressed {
            (2.0, colour(COLOURS.text))
        } else if response.hovered() {
            (1.0, colour(COLOURS.text))
        } else {
            (1.0, colour(CONTROL_OUTLINE))
        };
        painter.rect_stroke(
            rect,
            CORNER_RADIUS_POINTS,
            Stroke::new(width, outline),
            StrokeKind::Inside,
        );
        let mut left = rect.left() + TAB_PADDING_POINTS;
        if self.fit != Fit::Number {
            for slot in [self.pair.seat0, self.pair.seat1] {
                let swatch = Rect::from_min_size(
                    egui::pos2(left, rect.center().y - SWATCH_POINTS / 2.0),
                    egui::Vec2::splat(SWATCH_POINTS),
                );
                if let Some(team) = (looks.team)(match_entry(view, slot)) {
                    let ink = (looks.pattern)(
                        team.pattern,
                        weight,
                        SWATCH_POINTS / 2.0 * ui.ctx().pixels_per_point(),
                    );
                    paint_swatch(painter, swatch, team, &ink);
                }
                left += SWATCH_POINTS + ITEM_SPACING_POINTS / 2.0;
            }
            left += ITEM_SPACING_POINTS;
        }
        let shown_words = match self.fit {
            Fit::Whole => self.words.to_string(),
            Fit::Swatches | Fit::Number => self.pair.board.to_string(),
        };
        painter.text(
            egui::pos2(left, rect.center().y),
            Align2::LEFT_CENTER,
            shown_words,
            font(&TextStyle::Body),
            colour(COLOURS.text),
        );
        if self.pressed {
            // The tick at the right end: pressed is not told by colour
            // alone (R11.4).
            let at = egui::pos2(rect.right() - TAB_PADDING_POINTS - 9.0, rect.center().y);
            painter.add(egui::Shape::line(
                vec![at, at + egui::vec2(3.0, 3.5), at + egui::vec2(8.0, -4.0)],
                Stroke::new(2.0, colour(COLOURS.success)),
            ));
        }
        if self.own {
            // The bar under the own board's tab.
            let bar = Rect::from_min_max(
                egui::pos2(rect.left() + 4.0, rect.bottom() - 4.0),
                egui::pos2(rect.right() - 4.0, rect.bottom() - 2.0),
            );
            painter.rect_filled(bar, 0, colour(COLOURS.text));
        }
        response
    }
}
