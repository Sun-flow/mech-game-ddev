//! The Replays screen (SPECS.md section 10.16): the recorded matches, saved
//! and recent, to watch in the game.
//!
//! Added for the playtests (UI14). The router opens it from the main menu's
//! Replays button and keeps it open while a replay started here runs, so
//! the replay returns here: Leave replay, the replay's "Back to replays" on
//! Game over, and a file that stops on an unreadable part. Its State is
//! kept meanwhile, so the match watched is still chosen. What it lists, and
//! how Watch and Save went, comes from `game` through `AppStatus::replays`;
//! reading the list, Watch, Save and Open data folder are `AppRequest`s.

#[cfg(test)]
mod tests;

use egui::accesskit::Role;
use egui::{
    Align, Align2, Layout, PointerButton, Rect, Response, RichText, ScrollArea, Sense, TextStyle,
    Ui, UiBuilder, Vec2, WidgetInfo,
};
use sim::Slot;

use crate::base::context::{ScreenContext, text};
use crate::base::controls::{alert_line, primary_button};
use crate::base::focus::{Group, GroupAxis};
use crate::base::pieces::{NAME, NUMBER, display_name, fill, small_muted};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, colour, font,
    outline_stroke, paint_control_box, panel_frame,
};
use crate::frame::{
    AppRequest, LocalTime, ReplayMode, ReplayName, ReplayPlace, ReplayPlayers, ReplayResult,
    ReplayRow, ReplaySummary, ReplaysMessage,
};

/// What the screen keeps from one frame to the next, and while a replay
/// started here runs: the chosen match and whether the list was asked for.
#[derive(Debug, Default)]
pub struct State {
    /// Whether the list was asked of `game` since the screen opened from
    /// the main menu.
    asked: bool,
    /// The chosen match: its file name and which part of the list it is in.
    /// `None` until the list is read: then the first row that can be
    /// chosen.
    chosen: Option<(String, ReplayPlace)>,
    /// The list's rows that can be chosen, as one group: its current item
    /// is the chosen match.
    list: Group,
    /// Focus is to go to the list, or to Back when nothing can be chosen,
    /// once the list is read.
    focus_pending: bool,
}

impl State {
    /// The chosen match's file name and which part of the list it is in.
    pub fn chosen(&self) -> Option<(&str, &ReplayPlace)> {
        self.chosen
            .as_ref()
            .map(|(name, place)| (name.as_str(), place))
    }
}

/// The share of the row's width at which each column starts: Played, Mode,
/// Players, Rounds and Result, as in the mockup.
const COLUMNS: [f32; 5] = [0.0, 0.19, 0.39, 0.53, 0.63];

/// The height of a row of the list, in points.
const ROW_POINTS: f32 = CONTROL_HEIGHT_POINTS + ITEM_SPACING_POINTS;

/// The width of a button of the bottom row, at most, in points.
const BUTTON_POINTS: f32 = 220.0;

/// What a row of the list is: the index of its row in `rows`, and its
/// place among the rows that can be chosen, if it can be.
struct Shown {
    row: usize,
    choosable: Option<usize>,
}

/// What the player pressed this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pressed {
    Watch,
    Save,
    OpenFolder,
    Back,
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let status = context.input.app.replays;
    if !state.asked {
        state.asked = true;
        context.out.requests.push(AppRequest::ListReplays);
    }
    if context.opened {
        state.focus_pending = true;
    }
    let rows = status.rows;
    let choosable: Vec<usize> = rows
        .unwrap_or_default()
        .iter()
        .enumerate()
        .filter(|(_, row)| can_be_chosen(row))
        .map(|(index, _)| index)
        .collect();
    if let Some(rows) = rows {
        follow_rows(state, rows, &choosable);
    }
    let chosen_row = rows.and_then(|rows| {
        choosable
            .get(state.list.current())
            .and_then(|index| rows.get(*index))
    });
    let can_watch = chosen_row.is_some();
    let can_save = chosen_row.is_some_and(|row| !row.place.is_saved());
    let focus_now = state.focus_pending && rows.is_some();
    let back_takes_focus = focus_now && !can_watch;

    let mut pressed = Vec::new();
    let ui = &mut *context.ui;
    let whole = ui.max_rect().shrink(PANEL_MARGIN_POINTS);
    let footer_height = CONTROL_HEIGHT_POINTS + ITEM_SPACING_POINTS;
    let body = Rect::from_min_max(
        whole.min,
        egui::pos2(whole.right(), whole.bottom() - footer_height),
    );
    let footer = Rect::from_min_max(egui::pos2(whole.left(), body.bottom()), whole.max);
    ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
        ui.heading(text(&HEADING));
        ui.label(small_muted(text(&KEPT_LINE)));
        ui.add_space(ITEM_SPACING_POINTS);
        let message_height = if status.message.is_some() {
            ui.text_style_height(&TextStyle::Body) + ITEM_SPACING_POINTS
        } else {
            0.0
        };
        let list_height = (ui.available_height() - message_height).max(ROW_POINTS);
        let list_rect = Rect::from_min_size(
            ui.cursor().min,
            Vec2::new(ui.available_width(), list_height),
        );
        ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| {
            panel_frame().show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                match rows {
                    None => {
                        ui.label(text(&READING));
                    }
                    Some(rows) => {
                        let watch = list(ui, state, rows, &choosable, focus_now);
                        if watch {
                            pressed.push(Pressed::Watch);
                        }
                    }
                }
            });
        });
        ui.advance_cursor_after_rect(list_rect);
        if let Some(message) = status.message {
            ui.add_space(ITEM_SPACING_POINTS);
            alert_line(ui, text(message_entry(message)));
        }
    });
    draw_footer(
        ui,
        footer,
        can_watch,
        can_save,
        back_takes_focus,
        &mut pressed,
    );
    if focus_now {
        state.focus_pending = false;
    }

    carry_out(context, state, chosen_row, pressed);
}

/// The footer's row: Watch, Save and "Open folder" from the left, Back at
/// the right, which takes the focus when no match can be watched.
fn draw_footer(
    ui: &mut Ui,
    footer: Rect,
    can_watch: bool,
    can_save: bool,
    back_takes_focus: bool,
    pressed: &mut Vec<Pressed>,
) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(footer)
            .layout(Layout::left_to_right(Align::Max)),
        |ui| {
            let size = |ui: &Ui, words: &str| {
                let width = crate::base::controls::button_width(ui, words).max(BUTTON_POINTS);
                Vec2::new(width.min(ui.available_width()), CONTROL_HEIGHT_POINTS)
            };
            let words = text(&WATCH);
            let watch = ui.add_enabled(can_watch, primary_button(words).min_size(size(ui, words)));
            let words = text(&SAVE);
            let save = ui.add_enabled(can_save, egui::Button::new(words).min_size(size(ui, words)));
            let words = text(&OPEN_FOLDER);
            let folder = ui.add(egui::Button::new(words).min_size(size(ui, words)));
            let words = text(&BACK);
            let back_size = size(ui, words);
            let back = ui
                .with_layout(Layout::right_to_left(Align::Max), |ui| {
                    ui.add(egui::Button::new(words).min_size(back_size))
                })
                .inner;
            if back_takes_focus {
                back.request_focus();
            }
            for (response, what) in [
                (watch, Pressed::Watch),
                (save, Pressed::Save),
                (folder, Pressed::OpenFolder),
                (back, Pressed::Back),
            ] {
                if response.clicked() {
                    pressed.push(what);
                }
            }
        },
    );
}

/// Turns what was pressed into requests, on the chosen match where the
/// button is about one.
fn carry_out(
    context: &mut ScreenContext<'_, '_>,
    state: &mut State,
    chosen_row: Option<&ReplayRow>,
    pressed: Vec<Pressed>,
) {
    for what in pressed {
        match what {
            Pressed::Watch => {
                if let Some(row) = chosen_row {
                    context.out.requests.push(AppRequest::WatchReplay {
                        name: row.name.clone(),
                        place: row.place.clone(),
                    });
                }
            }
            Pressed::Save => {
                if let Some(row) = chosen_row.filter(|row| !row.place.is_saved()) {
                    context.out.requests.push(AppRequest::SaveReplay {
                        name: row.name.clone(),
                    });
                    // Section 10.16: "the match moves to Saved and stays
                    // chosen"; if the move fails it is found again under
                    // Recent by its name.
                    state.chosen = Some((row.name.clone(), ReplayPlace::Saved));
                }
            }
            Pressed::OpenFolder => context.out.requests.push(AppRequest::OpenDataFolder),
            Pressed::Back => context.close(),
        }
    }
}

/// Whether a row can be chosen: a file of this version that can be read.
fn can_be_chosen(row: &ReplayRow) -> bool {
    matches!(row.summary, ReplaySummary::Match { .. })
}

/// Puts the list's group on the chosen match, found by its file name and
/// place, else by its name alone (it may have moved to Saved or to another
/// folder, or a Save failed), else the first row that can be chosen
/// (section 10.16, "Default").
fn follow_rows(state: &mut State, rows: &[ReplayRow], choosable: &[usize]) {
    let found = state.chosen.as_ref().and_then(|(name, place)| {
        let at = |exact: bool| {
            choosable.iter().position(|index| {
                rows.get(*index)
                    .is_some_and(|row| row.name == *name && (!exact || row.place == *place))
            })
        };
        at(true).or_else(|| at(false))
    });
    let current = found.unwrap_or(0);
    state.list.set_current(current);
    state.chosen = choosable
        .get(current)
        .and_then(|index| rows.get(*index))
        .map(|row| (row.name.clone(), row.place.clone()));
}

/// The list: the group Saved, then Recent, each with its heading, the
/// column headings and its rows, those of each of the player's folders
/// under the folder's name, scrolling where they do not fit. Returns
/// whether a row asked to be watched: Enter on it, or a double click.
fn list(
    ui: &mut Ui,
    state: &mut State,
    rows: &[ReplayRow],
    choosable: &[usize],
    focus_now: bool,
) -> bool {
    let mut watch = false;
    ScrollArea::vertical()
        .id_salt("replays_list")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (saved, heading, empty) in [(true, &SAVED, &NO_SAVED), (false, &RECENT, &NO_RECENT)]
            {
                if !saved {
                    ui.add_space(ITEM_SPACING_POINTS * 2.0);
                }
                ui.heading(text(heading));
                column_headings(ui);
                let in_group: Vec<Shown> = rows
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.place.is_saved() == saved)
                    .map(|(row, _)| Shown {
                        row,
                        choosable: choosable.iter().position(|index| *index == row),
                    })
                    .collect();
                if in_group.is_empty() {
                    ui.label(small_muted(text(empty)));
                }
                let mut folder = None;
                for shown in in_group {
                    let Some(row) = rows.get(shown.row) else {
                        continue;
                    };
                    if row.place.folder() != folder {
                        folder = row.place.folder();
                        folder_heading(ui, folder.unwrap_or_default());
                    }
                    let Some(place) = shown.choosable else {
                        disabled_row(ui, row);
                        continue;
                    };
                    let chosen = place == state.list.current();
                    let response = state.list.item(
                        ui,
                        place,
                        choosable.len(),
                        GroupAxis::Vertical,
                        |ui, sense| row_control(ui, sense, row, chosen),
                    );
                    if chosen && focus_now {
                        response.request_focus();
                    }
                    // Enter (or Space) on the chosen row, or a double click,
                    // watches it; a single click chooses it.
                    let by_key = response.clicked() && !response.clicked_by(PointerButton::Primary);
                    if (chosen && by_key) || response.double_clicked() {
                        state.list.set_current(place);
                        watch = true;
                    }
                }
            }
        });
    if let Some(index) = choosable.get(state.list.current())
        && let Some(row) = rows.get(*index)
    {
        state.chosen = Some((row.name.clone(), row.place.clone()));
    }
    watch
}

/// The name of one of the player's folders, above its rows: strong text on
/// one line, cut short where it does not fit.
fn folder_heading(ui: &mut Ui, name: &str) {
    ui.add_space(ITEM_SPACING_POINTS);
    ui.add(egui::Label::new(RichText::new(name).strong()).truncate());
}

/// The column headings of a group, in small muted text.
fn column_headings(ui: &mut Ui) {
    let height = ui.text_style_height(&TextStyle::Small) + ITEM_SPACING_POINTS / 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let cells = [&PLAYED, &MODE, &PLAYERS, &ROUNDS, &RESULT].map(|entry| text(entry).to_string());
    label_cells(ui, rect, &cells, true);
}

/// The words of a row's five cells.
fn cells(row: &ReplayRow) -> [String; 5] {
    let played = row.played.map(played_text).unwrap_or_default();
    match &row.summary {
        ReplaySummary::Match {
            mode,
            players,
            rounds,
            first_round,
            result,
        } => [
            played,
            text(mode_entry(*mode)).to_string(),
            players_text(players),
            rounds_text(*first_round, *rounds),
            result_text(result),
        ],
        ReplaySummary::OtherVersion(version) => [
            played,
            String::new(),
            String::new(),
            String::new(),
            fill(&OTHER_VERSION, &[(NUMBER, version)]),
        ],
        ReplaySummary::Unreadable => [
            played,
            String::new(),
            String::new(),
            String::new(),
            text(&UNREADABLE).to_string(),
        ],
    }
}

/// A row that can be chosen: a stop when it is the group's current item.
/// The chosen row is drawn raised with an outline in the text colour.
fn row_control(ui: &mut Ui, sense: Sense, row: &ReplayRow, chosen: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_POINTS), sense);
    let words = cells(row);
    let label = words
        .iter()
        .map(String::as_str)
        .chain(row.place.folder())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    response.widget_info(|| WidgetInfo::selected(Role::ListItem, true, chosen, &label));
    if ui.is_rect_visible(rect) {
        if chosen {
            paint_control_box(
                ui.painter(),
                rect,
                colour(COLOURS.raised),
                outline_stroke(COLOURS.text),
            );
        }
        paint_cells(ui, rect, &words, TextStyle::Body, colour(COLOURS.text));
    }
    response
}

/// A row that cannot be chosen (section 10.1, "Disabled controls"): drawn
/// faded, and no stop.
fn disabled_row(ui: &mut Ui, row: &ReplayRow) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_POINTS), Sense::hover());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
    child.disable();
    label_cells(&mut child, rect, &cells(row), false);
}

/// The rectangles of the five columns across `rect`, each ending a gap
/// before the next.
fn column_rects(rect: Rect) -> [Rect; 5] {
    let inner = rect.shrink2(Vec2::new(ITEM_SPACING_POINTS, 0.0));
    let left = |share: f32| inner.left() + inner.width() * share;
    std::array::from_fn(|index| {
        let start = left(COLUMNS[index]);
        let end = COLUMNS
            .get(index + 1)
            .map_or(inner.right(), |share| left(*share) - ITEM_SPACING_POINTS);
        Rect::from_min_max(
            egui::pos2(start, rect.top()),
            egui::pos2(end.max(start), rect.bottom()),
        )
    })
}

/// Paints five cells in their columns across `rect`, each cut at the next
/// column: the cells of a row that can be chosen, which names itself with
/// all of them.
fn paint_cells(ui: &Ui, rect: Rect, cells: &[String; 5], style: TextStyle, ink: egui::Color32) {
    for (cell, words) in column_rects(rect).into_iter().zip(cells) {
        ui.painter_at(cell).text(
            egui::pos2(cell.left(), cell.center().y),
            Align2::LEFT_CENTER,
            words,
            font(&style),
            ink,
        );
    }
}

/// Adds five cells as labels in their columns across `rect`, each cut short
/// at the next column: the column headings and a row that cannot be
/// chosen, in small muted text when `muted`. A disabled `ui` draws them
/// faded.
fn label_cells(ui: &mut Ui, rect: Rect, cells: &[String; 5], muted: bool) {
    for (cell, words) in column_rects(rect).into_iter().zip(cells) {
        if words.is_empty() {
            continue;
        }
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(cell)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.set_clip_rect(cell.intersect(ui.clip_rect()));
                let words = if muted {
                    small_muted(words.as_str())
                } else {
                    RichText::new(words.as_str())
                };
                ui.add(egui::Label::new(words).truncate());
            },
        );
    }
}

/// Played: "13 Dec 2026, 14:05", English month abbreviations and a 24-hour
/// clock (section 10.16).
pub fn played_text(time: LocalTime) -> String {
    let month = usize::from(time.month)
        .checked_sub(1)
        .and_then(|index| MONTHS.get(index))
        .map_or("", text);
    fill(
        &PLAYED_AT,
        &[
            ("DAY", &time.day.to_string()),
            ("MON", month),
            ("YEAR", &time.year.to_string()),
            ("HH", &format!("{:02}", time.hour)),
            ("MM", &format!("{:02}", time.minute)),
        ],
    )
}

/// The words of a mode.
fn mode_entry(mode: ReplayMode) -> &'static TextEntry {
    match mode {
        ReplayMode::Duel => &MODE_DUEL,
        ReplayMode::DuelAgainstAi => &MODE_DUEL_AI,
        ReplayMode::FreeForAll => &MODE_FFA,
        ReplayMode::RoundRobin => &MODE_ROUND_ROBIN,
    }
}

/// A seat's name as it is shown: an empty one reads "Player" and the slot
/// number plus 1 (section 10.1).
fn shown_name(name: &ReplayName) -> String {
    display_name(&name.name, Slot(name.slot))
}

/// Players: "Kestrel vs Halcyon" in a duel, "4 players" in a larger match.
fn players_text(players: &ReplayPlayers) -> String {
    match players {
        ReplayPlayers::Duel([first, second]) => fill(
            &VERSUS,
            &[("A", &shown_name(first)), ("B", &shown_name(second))],
        ),
        ReplayPlayers::Count(count) => fill(&PLAYER_COUNT, &[(NUMBER, &count.to_string())]),
    }
}

/// Rounds: "6 rounds" or "1 round", and of a match that did not start in
/// round 1 which they are: "Rounds 3 to 6" or "Round 3".
fn rounds_text(first: u32, rounds: u32) -> String {
    let last = first.saturating_add(rounds.saturating_sub(1));
    match (first, rounds) {
        (1, 1) => text(&ONE_ROUND).to_string(),
        (1, _) | (_, 0) => fill(&ROUND_COUNT, &[(NUMBER, &rounds.to_string())]),
        (_, 1) => fill(&THE_ROUND, &[(NUMBER, &first.to_string())]),
        _ => fill(
            &ROUNDS_FROM_TO,
            &[("A", &first.to_string()), ("B", &last.to_string())],
        ),
    }
}

/// Result: "NAME won", "Draw", "Not finished" or "Could not be completed".
fn result_text(result: &ReplayResult) -> String {
    match result {
        ReplayResult::Won(winner) => fill(&WON, &[(NAME, &shown_name(winner))]),
        ReplayResult::Draw => text(&DRAW).to_string(),
        ReplayResult::NotFinished => text(&NOT_FINISHED).to_string(),
        ReplayResult::NotCompleted => text(&NOT_COMPLETED).to_string(),
    }
}

/// The words of the message line.
fn message_entry(message: ReplaysMessage) -> &'static TextEntry {
    match message {
        ReplaysMessage::Unreadable => &MESSAGE_UNREADABLE,
        ReplaysMessage::NotSaved => &MESSAGE_NOT_SAVED,
    }
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// The heading.
    pub const HEADING: TextEntry = entry("replays.heading", "Replays");
    /// The line under the heading.
    pub const KEPT_LINE: TextEntry = entry(
        "replays.kept_line",
        "Matches you saved stay until you delete them; the 20 newest of the others are kept.",
    );
    /// The group of `matches/kept/`.
    pub const SAVED: TextEntry = entry("replays.saved", "Saved");
    /// The group of `matches/`.
    pub const RECENT: TextEntry = entry("replays.recent", "Recent");
    /// The column headings.
    pub const PLAYED: TextEntry = entry("replays.column.played", "Played");
    /// The column headings.
    pub const MODE: TextEntry = entry("replays.column.mode", "Mode");
    /// The column headings.
    pub const PLAYERS: TextEntry = entry("replays.column.players", "Players");
    /// The column headings.
    pub const ROUNDS: TextEntry = entry("replays.column.rounds", "Rounds");
    /// The column headings.
    pub const RESULT: TextEntry = entry("replays.column.result", "Result");
    /// Saved with no files.
    pub const NO_SAVED: TextEntry = entry("replays.no_saved", "No saved matches yet.");
    /// Recent with no files.
    pub const NO_RECENT: TextEntry = entry("replays.no_recent", "No recent matches yet.");
    /// Until the files are read.
    pub const READING: TextEntry = entry("replays.reading", "Reading matches...");
    /// Played: DAY, MON (the month's abbreviation), YEAR, HH and MM.
    pub const PLAYED_AT: TextEntry = entry("replays.played_at", "DAY MON YEAR, HH:MM");
    /// The months' English abbreviations, January first.
    pub const MONTHS: [TextEntry; 12] = [
        entry("replays.month.1", "Jan"),
        entry("replays.month.2", "Feb"),
        entry("replays.month.3", "Mar"),
        entry("replays.month.4", "Apr"),
        entry("replays.month.5", "May"),
        entry("replays.month.6", "Jun"),
        entry("replays.month.7", "Jul"),
        entry("replays.month.8", "Aug"),
        entry("replays.month.9", "Sep"),
        entry("replays.month.10", "Oct"),
        entry("replays.month.11", "Nov"),
        entry("replays.month.12", "Dec"),
    ];
    /// Mode: a duel of two people.
    pub const MODE_DUEL: TextEntry = entry("replays.mode.duel", "Duel");
    /// Mode: a duel with an AI seat.
    pub const MODE_DUEL_AI: TextEntry = entry("replays.mode.duel_ai", "Duel against the AI");
    /// Mode: the free-for-all.
    pub const MODE_FFA: TextEntry = entry("replays.mode.ffa", "Free-for-all");
    /// Mode: the round robin.
    pub const MODE_ROUND_ROBIN: TextEntry = entry("replays.mode.round_robin", "Round robin");
    /// Players in a duel: A and B are the two seats' names.
    pub const VERSUS: TextEntry = entry("replays.players.versus", "A vs B");
    /// Players in a larger match.
    pub const PLAYER_COUNT: TextEntry = entry("replays.players.count", "N players");
    /// Rounds, more than one or none.
    pub const ROUND_COUNT: TextEntry = entry("replays.rounds.count", "N rounds");
    /// Rounds, one.
    pub const ONE_ROUND: TextEntry = entry("replays.rounds.one", "1 round");
    /// Rounds of a match that started from a situation: the first and the
    /// last.
    pub const ROUNDS_FROM_TO: TextEntry = entry("replays.rounds.from_to", "Rounds A to B");
    /// The same with one round.
    pub const THE_ROUND: TextEntry = entry("replays.rounds.the", "Round N");
    /// Result: a player won.
    pub const WON: TextEntry = entry("replays.result.won", "NAME won");
    /// Result: a draw.
    pub const DRAW: TextEntry = entry("replays.result.draw", "Draw");
    /// Result: `outcome` 0.
    pub const NOT_FINISHED: TextEntry = entry("replays.result.not_finished", "Not finished");
    /// Result: `outcome` 3.
    pub const NOT_COMPLETED: TextEntry =
        entry("replays.result.not_completed", "Could not be completed");
    /// Result of a file of another version, N being the version it names.
    pub const OTHER_VERSION: TextEntry = entry(
        "replays.result.other_version",
        "Made by version N: cannot be watched",
    );
    /// Result of a file that cannot be read.
    pub const UNREADABLE: TextEntry = entry("replays.result.unreadable", "Cannot be read");
    /// The message line: Watch failed, or the replay stopped on an unreadable part.
    pub const MESSAGE_UNREADABLE: TextEntry = entry(
        "replays.message.unreadable",
        "That match file could not be read.",
    );
    /// The message line: Save failed.
    pub const MESSAGE_NOT_SAVED: TextEntry =
        entry("replays.message.not_saved", "That match could not be saved.");
    /// Watch.
    pub const WATCH: TextEntry = entry("replays.watch", "Watch");
    /// Save.
    pub const SAVE: TextEntry = entry("replays.save", "Save");
    /// Open data folder.
    pub const OPEN_FOLDER: TextEntry = entry("replays.open_folder", "Open data folder");
    /// Back.
    pub const BACK: TextEntry = entry("replays.back", "Back");
}
