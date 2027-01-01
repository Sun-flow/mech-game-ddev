//! Settings and display modes (SPECS.md sections 10.9, 12.10 and 12.11): the
//! pages, staging and Apply (ST4), and rebinding.
//!
//! # How it works
//!
//! When the screen opens it copies the settings in effect into a staged copy.
//! Every change on the pages goes into that copy only (ST4): nothing takes
//! effect and nothing is written until Apply, which hands `game` the whole
//! staged copy with `AppRequest::ApplySettings`. A row is "changed" while its
//! staged value differs from the one in effect. What changes the settings in
//! effect from outside while the screen is open (`display.toggle_fullscreen`,
//! a display change that was reverted, the window's size) is followed in
//! every row the player has not changed.
//!
//! Rebinding asks `game` to capture the next key (`AppRequest::CaptureKey`)
//! and puts the key it hands back (`AppStatus::captured_key`) in the staged
//! bindings, by the rules of `settings::Bindings` (section 12.10).

mod rows;

#[cfg(test)]
mod tests;

use egui::accesskit::Role;
use egui::{
    Align, Align2, Layout, Rect, Response, RichText, Sense, TextStyle, Ui, UiBuilder, WidgetInfo,
};
use settings::{Action, BindError, KeyChord, Settings};

use self::rows::{Kind, Page, Row};
use crate::base::context::{ScreenContext, text};
use crate::base::controls::{self, Step, dialog, primary_button, slider, stepper};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{CANCEL, NUMBER, fill, key_label, small_muted};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, HEADING_POINTS, ITEM_SPACING_POINTS,
    PANEL_MARGIN_POINTS, SMALL_POINTS, colour, font, outline_stroke, paint_control_box,
    panel_frame,
};
use crate::frame::{AppRequest, AppStatus};

/// What the screen keeps from one frame to the next: the page, the staged
/// settings and the key slot that waits for a key.
#[derive(Debug, Default)]
pub struct State {
    /// The page list, a group: its current item is the page shown.
    pages: Group,
    /// The staged settings: the settings in effect when the screen opened,
    /// with the player's changes.
    staged: Settings,
    /// The settings in effect as the staging last saw them, so a change
    /// from outside can be told from the player's own.
    base: Settings,
    /// Whether the staging has started since the screen opened.
    started: bool,
    /// The question that is open, if one is.
    question: Option<Question>,
    /// The key slot waiting for a key (section 10.9, "Waiting for a key"),
    /// and the frame the key was asked for in.
    waiting: Option<Waiting>,
    /// A key that another action holds, waiting for Swap or Cancel.
    conflict: Option<Conflict>,
}

/// A question of the screen, each a dialog (section 10.9, "States").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Question {
    /// Back with changes: "Discard changes?".
    Discard,
    /// "Reset this page to its defaults?".
    ResetPage(Page),
    /// "Reset every setting to its defaults?".
    ResetAll,
}

/// A key slot waiting for a key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Waiting {
    action: Action,
    slot: usize,
    /// The frame `CaptureKey` was asked in: a key is taken from a later
    /// frame only.
    asked_in: u64,
    /// The last key pressed was a fixed key alone, which is refused.
    refused_fixed_key: bool,
}

/// A key another action holds (section 12.10, rebinding rules).
#[derive(Clone, PartialEq, Eq, Debug)]
struct Conflict {
    action: Action,
    slot: usize,
    chord: KeyChord,
    with: Action,
}

/// What the player asked for in a frame, carried out after the page is
/// drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Intent {
    Step(Row, Step),
    Set(Row, u32),
    Change(Action, usize),
    Clear(Action, usize),
    OpenDataFolder,
    ResetPage(Page),
    ResetAll,
    Apply,
    Back,
}

impl State {
    /// Starts staging from the settings in effect, as the screen opens.
    fn start(&mut self, effective: &Settings) {
        self.staged = effective.clone();
        self.base = effective.clone();
        self.started = true;
    }

    /// Follows a change of the settings in effect made from outside the
    /// screen, in every row whose staged value the player has not changed.
    fn follow(&mut self, effective: &Settings) {
        if *effective == self.base {
            return;
        }
        for row in Row::ALL {
            if row.differs(effective, &self.base) && !row.differs(&self.staged, &self.base) {
                row.copy(effective, &mut self.staged);
            }
        }
        self.base = effective.clone();
    }

    /// Whether any row is changed.
    fn any_changed(&self, effective: &Settings) -> bool {
        Row::ALL
            .into_iter()
            .any(|row| row.differs(&self.staged, effective))
    }

    /// The staged settings as Apply hands them over: with what the screen
    /// does not show (the window's size, the log folder) as it is in effect.
    fn to_apply(&self, effective: &Settings) -> Settings {
        let mut applied = self.staged.clone();
        applied.display.window_width = effective.display.window_width;
        applied.display.window_height = effective.display.window_height;
        applied
            .logging
            .log_dir
            .clone_from(&effective.logging.log_dir);
        applied.lobby.clone_from(&effective.lobby);
        applied
    }

    /// Stages the defaults of every row of `pages` that resets (section
    /// 10.9: "key bindings included, the display name not").
    fn reset(&mut self, pages: &[Page]) {
        let defaults = Settings::default();
        for row in Row::ALL {
            if pages.contains(&row.page()) && row.resets() {
                row.copy(&defaults, &mut self.staged);
            }
        }
    }
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let input = context.input;
    let effective = input.settings;
    let app = input.app;
    let ctx = context.egui.clone();
    if context.opened || !state.started {
        state.start(effective);
    }
    state.follow(effective);
    take_captured_key(state, app, &ctx, &mut context.out.requests);

    let mut intents = Vec::new();
    draw(context, state, &mut intents);

    let dialog_open = show_dialogs(context, state);
    if !dialog_open && focus::take_escape(&ctx) {
        intents.push(Intent::Back);
    }
    for intent in intents {
        carry_out(context, state, intent);
    }
}

/// A key `game` captured for the slot that waits for one (section 10.9):
/// Escape cancels, a fixed key alone is refused and the wait goes on, a key
/// another action holds opens the conflict, any other key is staged.
fn take_captured_key(
    state: &mut State,
    app: &AppStatus<'_>,
    ctx: &egui::Context,
    requests: &mut Vec<AppRequest>,
) {
    let Some(waiting) = state.waiting else {
        return;
    };
    let frame = ctx.cumulative_frame_nr();
    let Some(chord) = app.captured_key.filter(|_| frame > waiting.asked_in) else {
        return;
    };
    if chord.is_fixed_alone() && chord.key == "Escape" {
        state.waiting = None;
        return;
    }
    let result = state.staged.controls.bindings.set(
        waiting.action,
        waiting.slot,
        Some(chord.clone()),
        app.debug_tools,
    );
    match result {
        Ok(()) => state.waiting = None,
        Err(BindError::Conflict { with, .. }) => {
            state.waiting = None;
            state.conflict = Some(Conflict {
                action: waiting.action,
                slot: waiting.slot,
                chord: chord.clone(),
                with,
            });
        }
        Err(BindError::FixedKey) => {
            state.waiting = Some(Waiting {
                asked_in: frame,
                refused_fixed_key: true,
                ..waiting
            });
            requests.push(AppRequest::CaptureKey);
        }
    }
}

/// Carries out one thing the player asked for.
fn carry_out(context: &mut ScreenContext<'_, '_>, state: &mut State, intent: Intent) {
    let effective = context.input.settings;
    let app = context.input.app;
    let requests = &mut context.out.requests;
    match intent {
        Intent::Step(row, step) => row.step(&mut state.staged, app, step),
        Intent::Set(row, value) => row.set_number(&mut state.staged, value),
        Intent::Change(action, slot) => {
            state.waiting = Some(Waiting {
                action,
                slot,
                asked_in: context.egui.cumulative_frame_nr(),
                refused_fixed_key: false,
            });
            requests.push(AppRequest::CaptureKey);
        }
        Intent::Clear(action, slot) => {
            // Emptying a slot never conflicts.
            let _ = state
                .staged
                .controls
                .bindings
                .set(action, slot, None, app.debug_tools);
        }
        Intent::OpenDataFolder => requests.push(AppRequest::OpenDataFolder),
        Intent::ResetPage(page) => state.question = Some(Question::ResetPage(page)),
        Intent::ResetAll => state.question = Some(Question::ResetAll),
        Intent::Apply => {
            if state.any_changed(effective) {
                let applied = state.to_apply(effective);
                state.base = applied.clone();
                requests.push(AppRequest::ApplySettings(Box::new(applied)));
            }
        }
        Intent::Back => {
            if state.any_changed(effective) {
                state.question = Some(Question::Discard);
            } else {
                leave(context, state);
            }
        }
    }
}

/// Back: returns to where the screen was opened, dropping the staging and
/// anything that was open.
fn leave(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    state.started = false;
    state.question = None;
    state.waiting = None;
    state.conflict = None;
    context.close();
}

// ---------------------------------------------------------------------------
// Dialogs.
// ---------------------------------------------------------------------------

/// Shows the dialog that is open, if any, and carries out its answer.
/// Returns whether one was open.
fn show_dialogs(context: &mut ScreenContext<'_, '_>, state: &mut State) -> bool {
    if let Some(seconds) = context.input.app.display_confirmation_s {
        let question = fill(&DISPLAY_QUESTION, &[(NUMBER, &seconds.to_string())]);
        let buttons = [text(&KEEP), text(&REVERT)];
        match dialog(context, "settings_display", &question, &buttons, 1) {
            Some(0) => context.out.requests.push(AppRequest::KeepDisplay),
            Some(_) => context.out.requests.push(AppRequest::RevertDisplay),
            None => {}
        }
        return true;
    }
    if let Some(waiting) = state.waiting {
        let mut message = fill(&WAITING, &[(ACTION, text(action_text(waiting.action)))]);
        if waiting.refused_fixed_key {
            message.push('\n');
            message.push_str(text(&FIXED_KEY_NOTE));
        }
        if dialog(context, "settings_key", &message, &[text(&CANCEL)], 0).is_some() {
            state.waiting = None;
            context.out.requests.push(AppRequest::CancelKeyCapture);
        }
        return true;
    }
    if let Some(conflict) = state.conflict.clone() {
        let message = fill(
            &CONFLICT,
            &[
                (KEY, &key_label(&conflict.chord)),
                (ACTION, text(action_text(conflict.with))),
            ],
        );
        let buttons = [text(&SWAP), text(&CANCEL)];
        if let Some(answer) = dialog(context, "settings_conflict", &message, &buttons, 1) {
            if answer == 0 {
                state.staged.controls.bindings.set_swapping(
                    conflict.action,
                    conflict.slot,
                    conflict.chord,
                    context.input.app.debug_tools,
                );
            }
            state.conflict = None;
        }
        return true;
    }
    let Some(question) = state.question else {
        return false;
    };
    match question {
        Question::Discard => {
            let buttons = [text(&DISCARD), text(&KEEP_EDITING)];
            match dialog(
                context,
                "settings_discard",
                text(&DISCARD_QUESTION),
                &buttons,
                1,
            ) {
                Some(0) => leave(context, state),
                Some(_) => state.question = None,
                None => {}
            }
        }
        Question::ResetPage(page) => {
            let asked = text(&RESET_PAGE_QUESTION);
            ask_reset(context, state, "settings_reset_page", asked, &[page]);
        }
        Question::ResetAll => {
            let asked = text(&RESET_ALL_QUESTION);
            ask_reset(context, state, "settings_reset_all", asked, &Page::ALL);
        }
    }
    true
}

/// Asks whether to reset `pages`, with Reset and Cancel, and on Reset puts
/// their staged values back to the defaults.
fn ask_reset(
    context: &mut ScreenContext<'_, '_>,
    state: &mut State,
    id: &str,
    asked: &str,
    pages: &[Page],
) {
    let buttons = [text(&RESET), text(&CANCEL)];
    if let Some(answer) = dialog(context, id, asked, &buttons, 1) {
        if answer == 0 {
            state.reset(pages);
        }
        state.question = None;
    }
}

// ---------------------------------------------------------------------------
// Drawing.
// ---------------------------------------------------------------------------

/// The width of the page list, in points: a fifth of the window, kept
/// between these.
const PAGE_LIST_MIN_POINTS: f32 = 120.0;
const PAGE_LIST_MAX_POINTS: f32 = 240.0;

/// Draws the screen: the heading, the page list, the page and the buttons,
/// in that order, which is the order Tab visits them.
fn draw(context: &mut ScreenContext<'_, '_>, state: &mut State, intents: &mut Vec<Intent>) {
    let effective = context.input.settings;
    let app = context.input.app;
    let whole = context.ui.max_rect().shrink(PANEL_MARGIN_POINTS);
    let heading_height = HEADING_POINTS + ITEM_SPACING_POINTS * 2.0;
    let heading = Rect::from_min_size(whole.min, egui::vec2(whole.width(), heading_height));
    let buttons = Rect::from_min_max(
        egui::pos2(whole.left(), whole.bottom() - CONTROL_HEIGHT_POINTS),
        whole.max,
    );
    let middle = Rect::from_min_max(
        egui::pos2(whole.left(), heading.bottom()),
        egui::pos2(whole.right(), buttons.top() - PANEL_MARGIN_POINTS),
    );
    let list_width = (whole.width() * 0.2).clamp(PAGE_LIST_MIN_POINTS, PAGE_LIST_MAX_POINTS);
    let list = Rect::from_min_size(middle.min, egui::vec2(list_width, middle.height()));
    let page_rect = Rect::from_min_max(
        egui::pos2(list.right() + PANEL_MARGIN_POINTS, middle.top()),
        middle.max,
    );

    let ui = &mut *context.ui;
    in_rect(ui, heading, |ui| {
        ui.heading(text(&TITLE));
    });
    in_rect(ui, list, |ui| page_list(ui, state, effective));
    let page = Page::at(state.pages.current());
    in_rect(ui, page_rect, |ui| {
        panel_frame().show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.heading(text(page_text(page)));
            egui::ScrollArea::vertical()
                .id_salt(("settings_page", page as u8))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut drawer = PageDrawer {
                        staged: &mut state.staged,
                        effective,
                        app,
                        intents,
                    };
                    drawer.page(ui, page);
                });
        });
    });
    let changed = state.any_changed(effective);
    draw_buttons(ui, buttons, page, changed, intents);
}

/// The bottom row: the two reset buttons at the left; Apply, enabled when a
/// staged value differs, and Back at the right.
fn draw_buttons(ui: &mut Ui, buttons: Rect, page: Page, changed: bool, intents: &mut Vec<Intent>) {
    in_rect(ui, buttons, |ui| {
        ui.horizontal(|ui| {
            if ui.button(text(&RESET_PAGE)).clicked() {
                intents.push(Intent::ResetPage(page));
            }
            if ui.button(text(&RESET_ALL)).clicked() {
                intents.push(Intent::ResetAll);
            }
        });
    });
    // Apply and Back sit at the right edge, added after the reset buttons
    // so that Tab reaches them in reading order.
    let back_width = controls::button_width(ui, text(&BACK));
    let apply_width = controls::button_width(ui, text(&APPLY));
    let back_rect = Rect::from_min_max(
        egui::pos2(buttons.right() - back_width, buttons.top()),
        buttons.max,
    );
    let apply_rect = Rect::from_min_max(
        egui::pos2(
            back_rect.left() - ITEM_SPACING_POINTS - apply_width,
            buttons.top(),
        ),
        egui::pos2(back_rect.left() - ITEM_SPACING_POINTS, buttons.bottom()),
    );
    let apply = ui.put(apply_rect, |ui: &mut Ui| {
        ui.add_enabled(changed, primary_button(text(&APPLY)))
    });
    // Section 10.9 (A155): when Apply turns disabled while it has focus, as
    // after it is pressed, focus moves to Back instead of to nothing. The
    // library takes focus from a disabled control, so the frame it is
    // pressed in is the one to hand it over.
    let hand_to_back = apply.clicked() && apply.has_focus();
    if apply.clicked() {
        intents.push(Intent::Apply);
    }
    let back = ui.put(back_rect, egui::Button::new(text(&BACK)));
    if hand_to_back {
        back.request_focus();
    }
    if back.clicked() {
        intents.push(Intent::Back);
    }
}

/// Runs `add` in a region of its own at `rect`.
fn in_rect(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui)) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(rect.expand(focus::RING_WIDTH_POINTS + focus::RING_GAP_POINTS));
            add(ui);
        },
    );
}

/// The page list (section 10.9): one stop, Up and Down choose the page. A
/// page with a changed row carries a dot.
fn page_list(ui: &mut Ui, state: &mut State, effective: &Settings) {
    let count = Page::ALL.len();
    for (index, page) in Page::ALL.into_iter().enumerate() {
        let name = text(page_text(page));
        let changed = Row::of_page(page).any(|row| row.differs(&state.staged, effective));
        let current = state.pages.current();
        state
            .pages
            .item(ui, index, count, GroupAxis::Vertical, |ui, sense| {
                let size = egui::vec2(ui.available_width(), CONTROL_HEIGHT_POINTS);
                let (rect, response) = ui.allocate_exact_size(size, sense);
                let shown = index == current;
                response.widget_info(|| WidgetInfo::selected(Role::Tab, true, shown, name));
                if ui.is_rect_visible(rect) {
                    paint_page_item(ui, rect, name, shown, changed);
                }
                response
            });
    }
}

/// Paints one item of the page list: the page shown raised with a bar at
/// its left; a dot at the right of a page with changes.
fn paint_page_item(ui: &Ui, rect: Rect, name: &str, shown: bool, changed: bool) {
    let painter = ui.painter();
    let ink = if shown {
        paint_control_box(
            painter,
            rect,
            colour(COLOURS.raised),
            outline_stroke(CONTROL_OUTLINE),
        );
        let bar = Rect::from_min_size(rect.min, egui::vec2(4.0, rect.height()));
        painter.rect_filled(bar, 0.0, colour(COLOURS.text));
        colour(COLOURS.text)
    } else {
        colour(COLOURS.muted_text)
    };
    painter.text(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        font(&TextStyle::Body),
        ink,
    );
    if changed {
        painter.circle_filled(
            egui::pos2(rect.right() - 12.0, rect.center().y),
            3.5,
            colour(COLOURS.accent),
        );
    }
}

/// What a page is drawn from and pushes onto.
struct PageDrawer<'a, 'b> {
    staged: &'a mut Settings,
    effective: &'a Settings,
    app: &'a AppStatus<'b>,
    intents: &'a mut Vec<Intent>,
}

impl PageDrawer<'_, '_> {
    fn page(&mut self, ui: &mut Ui, page: Page) {
        match page {
            Page::Display => {
                for row in Row::of_page(page) {
                    if row.shown(self.staged) {
                        self.row(ui, row);
                    }
                    if row == Row::Mode && !self.app.exclusive_available {
                        ui.label(
                            RichText::new(text(&EXCLUSIVE_UNAVAILABLE))
                                .color(colour(COLOURS.muted_text)),
                        );
                    }
                }
            }
            Page::Controls => {
                self.bindings(ui);
                ui.add_space(ITEM_SPACING_POINTS);
                for row in Row::of_page(page).filter(|row| *row != Row::Bindings) {
                    self.row(ui, row);
                }
                fixed_keys(ui);
            }
            Page::Interface => {
                for row in Row::of_page(page) {
                    self.row(ui, row);
                }
            }
            Page::Network => {
                self.row(ui, Row::DisplayName);
                self.row(ui, Row::ShareMatches);
                ui.add_space(ITEM_SPACING_POINTS);
                ui.label(RichText::new(text(&ADVANCED)).strong());
                self.row(ui, Row::Relay);
            }
            Page::Logging => {
                for row in Row::of_page(page) {
                    self.row(ui, row);
                }
                ui.add_space(ITEM_SPACING_POINTS);
                let open = ui.button(text(&OPEN_DATA_FOLDER));
                focus::scroll_into_view(&open);
                if open.clicked() {
                    self.intents.push(Intent::OpenDataFolder);
                }
                let folder = if self.app.log_dir_custom {
                    &LOG_FOLDER_CUSTOM
                } else {
                    &LOG_FOLDER_DEFAULT
                };
                ui.label(text(folder));
            }
        }
    }

    /// One setting: its label (with the "changed" mark) and its control.
    fn row(&mut self, ui: &mut Ui, row: Row) {
        let width = ui.available_width();
        let label_width = (width * 0.45).min(280.0);
        let control_width = (width - label_width - ITEM_SPACING_POINTS).clamp(0.0, 320.0);
        let changed = row.differs(self.staged, self.effective);
        ui.horizontal(|ui| {
            let label = ui
                .allocate_ui_with_layout(
                    egui::vec2(label_width, CONTROL_HEIGHT_POINTS),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(label_width);
                        let label = ui.label(text(row_text(row)));
                        if let Some(note) = row_note(row) {
                            ui.label(small_muted(text(note)));
                        }
                        if changed {
                            changed_mark(ui);
                        }
                        label
                    },
                )
                .inner;
            match row.kind() {
                Kind::Choice => {
                    let value = row.value_text(self.staged, self.app);
                    let name = text(row_text(row));
                    let (_, step) = stepper(ui, name, Some(label.id), &value, true, control_width);
                    if let Some(step) = step {
                        self.intents.push(Intent::Step(row, step));
                    }
                }
                // Section 10.9 (A183): a number is set on a slider.
                Kind::Number(range) => {
                    let words = row.value_text(self.staged, self.app);
                    let name = text(row_text(row));
                    let value = row.number(self.staged);
                    let (_, set) = slider(
                        ui,
                        name,
                        Some(label.id),
                        &words,
                        range,
                        value,
                        control_width,
                    );
                    if let Some(value) = set {
                        self.intents.push(Intent::Set(row, value));
                    }
                }
                Kind::Text(limit) => {
                    if let Some(field) = row.text_mut(self.staged) {
                        let response = egui::TextEdit::singleline(field)
                            .id_salt(("settings_text", row as u8))
                            .char_limit(limit)
                            .desired_width(control_width)
                            .show(ui)
                            .response
                            .response
                            .labelled_by(label.id);
                        focus::scroll_into_view(&response);
                    }
                }
                Kind::Bindings => {}
            }
        });
        ui.add_space(ITEM_SPACING_POINTS / 2.0);
    }

    /// The key-binding list (sections 10.9 and 12.10): every action with
    /// its two key slots, each with Change and Clear. Where the page is too
    /// narrow for one line an action's slots go under its name, and in a
    /// narrower one each slot has a line of its own.
    fn bindings(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let key_width = 88.0;
        let change = controls::button_width(ui, text(&CHANGE));
        let clear = controls::button_width(ui, text(&CLEAR));
        let slot_width = key_width + change + clear + ITEM_SPACING_POINTS * 2.0;
        let label_width = 220.0;
        let one_line = width >= label_width + 2.0 * slot_width + 3.0 * ITEM_SPACING_POINTS;
        let slots_on_one_line = width >= 2.0 * slot_width + ITEM_SPACING_POINTS;
        if one_line {
            ui.horizontal(|ui| {
                column_heading(ui, text(&COLUMN_ACTION), label_width);
                column_heading(ui, text(&COLUMN_FIRST), slot_width);
                column_heading(ui, text(&COLUMN_SECOND), slot_width);
            });
        }
        for action in Action::ALL {
            let changed = self.staged.controls.bindings.of(action)
                != self.effective.controls.bindings.of(action);
            let name = |ui: &mut Ui| {
                ui.horizontal(|ui| {
                    ui.set_min_width(label_width);
                    ui.label(text(action_text(action)));
                    if changed {
                        changed_mark(ui);
                    }
                });
            };
            if one_line {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(label_width, CONTROL_HEIGHT_POINTS),
                        Layout::left_to_right(Align::Center),
                        name,
                    );
                    for slot in 0..2 {
                        self.slot(ui, action, slot, key_width);
                    }
                });
            } else if slots_on_one_line {
                name(ui);
                ui.horizontal(|ui| {
                    for slot in 0..2 {
                        self.slot(ui, action, slot, key_width);
                    }
                });
            } else {
                name(ui);
                for slot in 0..2 {
                    ui.horizontal(|ui| self.slot(ui, action, slot, key_width));
                }
            }
            ui.add_space(ITEM_SPACING_POINTS / 2.0);
        }
    }

    /// One key slot: the key (or "none"), Change, and Clear, which is
    /// disabled while the slot is empty.
    fn slot(&mut self, ui: &mut Ui, action: Action, slot: usize, key_width: f32) {
        let chord = self.staged.controls.bindings.of(action)[slot].as_ref();
        key_box(ui, chord, key_width);
        let change = ui.button(text(&CHANGE));
        focus::scroll_into_view(&change);
        if change.clicked() {
            self.intents.push(Intent::Change(action, slot));
        }
        let clear = ui.add_enabled(chord.is_some(), egui::Button::new(text(&CLEAR)));
        focus::scroll_into_view(&clear);
        if clear.clicked() {
            self.intents.push(Intent::Clear(action, slot));
        }
        ui.add_space(ITEM_SPACING_POINTS);
    }
}

/// The key a slot holds, in the monospace font, or "none" in muted text, on
/// a sunken box. It takes no input.
fn key_box(ui: &mut Ui, chord: Option<&KeyChord>, width: f32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, CONTROL_HEIGHT_POINTS), Sense::hover());
    let words = chord.map_or_else(|| text(&KEY_NONE).to_string(), key_label);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        paint_control_box(
            painter,
            rect,
            colour(COLOURS.background),
            outline_stroke(CONTROL_OUTLINE),
        );
        let (style, ink) = if chord.is_some() {
            (TextStyle::Monospace, colour(COLOURS.text))
        } else {
            (TextStyle::Body, colour(COLOURS.muted_text))
        };
        painter
            .with_clip_rect(painter.clip_rect().intersect(rect))
            .text(
                rect.center(),
                Align2::CENTER_CENTER,
                &words,
                font(&style),
                ink,
            );
    }
    response
}

/// The fixed keys and buttons, read-only (section 12.10: "shown in the list
/// but not rebindable").
fn fixed_keys(ui: &mut Ui) {
    ui.add_space(ITEM_SPACING_POINTS);
    ui.label(RichText::new(text(&FIXED_KEYS)).strong());
    let width = ui.available_width();
    let key_width = (width * 0.3).min(180.0);
    for (keys, meaning) in &FIXED {
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(key_width, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(key_width);
                    ui.label(text(keys));
                },
            );
            ui.add(egui::Label::new(text(meaning)).wrap());
        });
    }
}

/// A heading of a column: small muted text in a cell of `width`.
fn column_heading(ui: &mut Ui, words: &str, width: f32) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, SMALL_POINTS),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_width(width);
            ui.label(small_muted(words));
        },
    );
}

/// The mark of a changed row (section 10.9): a dot and the word "changed",
/// in the accent colour.
fn changed_mark(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, SMALL_POINTS), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 3.5, colour(COLOURS.accent));
        ui.label(
            RichText::new(text(&CHANGED))
                .size(SMALL_POINTS)
                .color(colour(COLOURS.accent)),
        );
    });
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

/// The placeholder of an action's name: "Press a key for ACTION.".
const ACTION: &str = "ACTION";

/// The placeholder of a key: "KEY is already used by ACTION.".
const KEY: &str = "KEY";

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// The screen's heading.
    pub(crate) const TITLE: TextEntry = entry("settings.title", "Settings");
    /// The page list.
    pub(crate) const PAGE_DISPLAY: TextEntry = entry("settings.page.display", "Display");
    /// The page list.
    pub(crate) const PAGE_CONTROLS: TextEntry = entry("settings.page.controls", "Controls");
    /// The page list.
    pub(crate) const PAGE_INTERFACE: TextEntry = entry("settings.page.interface", "Interface");
    /// The page list.
    pub(crate) const PAGE_NETWORK: TextEntry = entry("settings.page.network", "Network");
    /// The page list.
    pub(crate) const PAGE_LOGGING: TextEntry = entry("settings.page.logging", "Logging");
    /// "Reset this page" on each page.
    pub(crate) const RESET_PAGE: TextEntry = entry("settings.reset_page", "Reset this page");
    /// "Reset everything".
    pub(crate) const RESET_ALL: TextEntry = entry("settings.reset_all", "Reset everything");
    /// Apply.
    pub(crate) const APPLY: TextEntry = entry("settings.apply", "Apply");
    /// Back.
    pub(crate) const BACK: TextEntry = entry("settings.back", "Back");
    /// The mark of a changed row.
    pub(crate) const CHANGED: TextEntry = entry("settings.changed", "changed");

    /// Display.
    pub(crate) const MODE: TextEntry = entry("settings.mode", "Mode");
    /// Display.
    pub(crate) const MONITOR: TextEntry = entry("settings.monitor", "Monitor");
    /// Display, exclusive mode only.
    pub(crate) const RESOLUTION: TextEntry = entry("settings.resolution", "Resolution and refresh rate");
    /// Display.
    pub(crate) const VSYNC: TextEntry = entry("settings.vsync", "Vertical sync");
    /// Display.
    pub(crate) const FRAME_CAP: TextEntry = entry("settings.frame_cap", "Frame-rate cap");
    /// Display.
    pub(crate) const INTERFACE_SCALE: TextEntry = entry("settings.interface_scale", "Interface scale");
    /// Display: "Exclusive mode unavailable (Wayland)".
    pub(crate) const EXCLUSIVE_UNAVAILABLE: TextEntry = entry(
        "settings.exclusive_unavailable",
        "Exclusive fullscreen is not available on this display system.",
    );
    /// A display mode.
    pub(crate) const MODE_WINDOWED: TextEntry = entry("settings.mode.windowed", "Windowed");
    /// A display mode.
    pub(crate) const MODE_BORDERLESS: TextEntry = entry("settings.mode.borderless", "Borderless");
    /// A display mode.
    pub(crate) const MODE_EXCLUSIVE: TextEntry = entry("settings.mode.exclusive", "Exclusive");
    /// The monitor setting's empty value, the primary monitor.
    pub(crate) const PRIMARY_MONITOR: TextEntry = entry("settings.monitor.primary", "Primary monitor");
    /// The resolution setting's zero value, the monitor's current mode.
    pub(crate) const CURRENT_MODE: TextEntry = entry("settings.resolution.current", "Current mode");
    /// A video mode: width, height and refresh rate.
    pub(crate) const VIDEO_MODE: TextEntry = entry("settings.resolution.mode", "W x H, R Hz");
    /// A video mode whose monitor reports no refresh rate: width and height.
    pub(crate) const VIDEO_MODE_NO_RATE: TextEntry =
        entry("settings.resolution.mode_no_rate", "W x H");

    /// Controls.
    pub(crate) const PAN_SPEED: TextEntry = entry("settings.pan_speed", "Pan speed");
    /// Controls.
    pub(crate) const ZOOM_SPEED: TextEntry = entry("settings.zoom_speed", "Zoom speed");
    /// Controls.
    pub(crate) const ROTATION_SPEED: TextEntry = entry("settings.rotation_speed", "Rotation speed");
    /// Controls.
    pub(crate) const EDGE_SCROLLING: TextEntry = entry("settings.edge_scrolling", "Edge scrolling");
    /// Controls.
    pub(crate) const CAMERA_EASING: TextEntry = entry("settings.camera_easing", "Camera easing");
    /// Controls: the accessibility setting of section 12.11 (Q148).
    pub(crate) const ARROWS_MOVE_PACKS: TextEntry =
        entry("settings.arrows_move_packs", "Arrow keys move packs");
    /// Controls: the line under "Arrow keys move packs" (section 10.9).
    pub(crate) const ARROWS_MOVE_PACKS_NOTE: TextEntry = entry(
        "settings.arrows_move_packs.note",
        "Accessibility: on the Build screen the arrow keys move the selected packs, not the camera",
    );
    /// Controls: the heading of the key list's first column.
    pub(crate) const COLUMN_ACTION: TextEntry = entry("settings.column.action", "Action");
    /// Controls: the first key slot.
    pub(crate) const COLUMN_FIRST: TextEntry = entry("settings.column.first", "First key");
    /// Controls: the second key slot.
    pub(crate) const COLUMN_SECOND: TextEntry = entry("settings.column.second", "Second key");
    /// Controls: an empty key slot.
    pub(crate) const KEY_NONE: TextEntry = entry("settings.key.none", "none");
    /// Controls: a key slot's Change.
    pub(crate) const CHANGE: TextEntry = entry("settings.key.change", "Change");
    /// Controls: a key slot's Clear.
    pub(crate) const CLEAR: TextEntry = entry("settings.key.clear", "Clear");
    /// Controls: the heading of the fixed keys.
    pub(crate) const FIXED_KEYS: TextEntry = entry("settings.fixed", "Fixed keys and buttons");

    /// Interface.
    pub(crate) const REDUCED_MOTION: TextEntry = entry("settings.reduced_motion", "Reduced motion");
    /// Interface.
    pub(crate) const TEAM_PATTERNS: TextEntry = entry("settings.team_patterns", "Team patterns");
    /// Interface.
    pub(crate) const HEALTH_BARS: TextEntry = entry("settings.health_bars", "Health bars");
    /// Interface.
    pub(crate) const DAMAGE_NUMBERS: TextEntry = entry("settings.damage_numbers", "Damage numbers");
    /// Interface (section 10.5; A196).
    pub(crate) const PACK_NAMES: TextEntry = entry("settings.pack_names", "Pack names");
    /// Interface: the line under "Pack names" (section 10.9).
    pub(crate) const PACK_NAMES_NOTE: TextEntry = entry(
        "settings.pack_names.note",
        "On the Build screen, write each pack's name above it",
    );
    /// Interface (section 10.1, "The timer alert").
    pub(crate) const TIMER_ALERT: TextEntry = entry("settings.timer_alert", "Timer alert");
    /// Interface: the line under "Timer alert" (section 10.9).
    pub(crate) const TIMER_ALERT_NOTE: TextEntry = entry(
        "settings.timer_alert.note",
        "A large countdown for the last 15 seconds of a timer",
    );
    /// Team patterns.
    pub(crate) const PATTERNS_NORMAL: TextEntry = entry("settings.team_patterns.normal", "Normal");
    /// Team patterns.
    pub(crate) const PATTERNS_BOLD: TextEntry = entry("settings.team_patterns.bold", "Bold");
    /// Health bars.
    pub(crate) const HEALTH_ALWAYS: TextEntry = entry("settings.health_bars.always", "Always");
    /// Health bars.
    pub(crate) const HEALTH_IMPAIRED: TextEntry = entry("settings.health_bars.impaired", "Impaired");
    /// Health bars.
    pub(crate) const HEALTH_NEVER: TextEntry = entry("settings.health_bars.never", "Never");

    /// Network.
    pub(crate) const DISPLAY_NAME: TextEntry = entry("settings.display_name", "Display name");
    /// Network (R22.1).
    pub(crate) const SHARE_MATCHES: TextEntry = entry("settings.share_matches", "Share matches");
    /// Network: the line under "Share matches" (section 10.9).
    pub(crate) const SHARE_MATCHES_NOTE: TextEntry = entry(
        "settings.share_matches.note",
        "Send each finished match to the game's developers, without names, so the AI can learn from real armies",
    );
    /// Network: the heading the relay address is under.
    pub(crate) const ADVANCED: TextEntry = entry("settings.advanced", "Advanced");
    /// Network, under "Advanced".
    pub(crate) const RELAY: TextEntry = entry("settings.relay", "Relay address");

    /// Logging.
    pub(crate) const EVENT_LEVEL: TextEntry = entry("settings.event_level", "Game event level");
    /// Logging.
    pub(crate) const DIAG_LEVEL: TextEntry = entry("settings.diag_level", "Diagnostics level");
    /// Logging.
    pub(crate) const NETWORK_DIAGNOSTICS: TextEntry =
        entry("settings.network_diagnostics", "Network diagnostics");
    /// Logging: what network diagnostics does, under its name.
    pub(crate) const NETWORK_DIAGNOSTICS_NOTE: TextEntry = entry(
        "settings.network_diagnostics.note",
        "Records network addresses in the diagnostics log",
    );
    /// Logging.
    pub(crate) const OPEN_DATA_FOLDER: TextEntry = entry("settings.open_data_folder", "Open data folder");
    /// Logging: the log folder is the default one.
    pub(crate) const LOG_FOLDER_DEFAULT: TextEntry =
        entry("settings.log_folder.default", "Log folder: default");
    /// Logging: the log folder was set in the file or with `--log-dir`.
    pub(crate) const LOG_FOLDER_CUSTOM: TextEntry =
        entry("settings.log_folder.custom", "Log folder: custom");
    /// Game event level.
    pub(crate) const EVENTS_NORMAL: TextEntry = entry("settings.event_level.normal", "Normal");
    /// Game event level.
    pub(crate) const EVENTS_DETAIL: TextEntry = entry("settings.event_level.detail", "Detail");
    /// Diagnostics level.
    pub(crate) const DIAG_ERROR: TextEntry = entry("settings.diag_level.error", "Error");
    /// Diagnostics level.
    pub(crate) const DIAG_WARN: TextEntry = entry("settings.diag_level.warn", "Warn");
    /// Diagnostics level.
    pub(crate) const DIAG_INFO: TextEntry = entry("settings.diag_level.info", "Info");
    /// Diagnostics level.
    pub(crate) const DIAG_DEBUG: TextEntry = entry("settings.diag_level.debug", "Debug");

    /// A switch that is off; also the frame-rate cap's "Off".
    pub(crate) const OFF: TextEntry = entry("settings.off", "Off");
    /// A switch that is on.
    pub(crate) const ON: TextEntry = entry("settings.on", "On");
    /// A percentage: interface scale, pan and zoom speed.
    pub(crate) const UNIT_PERCENT: TextEntry = entry("settings.unit.percent", "N%");
    /// The rotation speed.
    pub(crate) const UNIT_DEGREES: TextEntry = entry("settings.unit.degrees", "N° per second");
    /// The camera easing.
    pub(crate) const UNIT_MS: TextEntry = entry("settings.unit.ms", "N ms");
    /// The frame-rate cap.
    pub(crate) const UNIT_FPS: TextEntry = entry("settings.unit.fps", "N fps");

    /// "Changed: ... Back asks".
    pub(crate) const DISCARD_QUESTION: TextEntry = entry("settings.discard.question", "Discard changes?");
    /// The discard question's action.
    pub(crate) const DISCARD: TextEntry = entry("settings.discard", "Discard");
    /// The discard question's other button, focused.
    pub(crate) const KEEP_EDITING: TextEntry = entry("settings.keep_editing", "Keep editing");
    /// "Reset this page" asks.
    pub(crate) const RESET_PAGE_QUESTION: TextEntry = entry(
        "settings.reset_page.question",
        "Reset this page to its defaults?",
    );
    /// "Reset everything" asks.
    pub(crate) const RESET_ALL_QUESTION: TextEntry = entry(
        "settings.reset_all.question",
        "Reset every setting to its defaults?",
    );
    /// The reset questions' action.
    pub(crate) const RESET: TextEntry = entry("settings.reset", "Reset");
    /// "Display change applied", with the seconds left.
    pub(crate) const DISPLAY_QUESTION: TextEntry = entry(
        "settings.display.question",
        "Keep these settings? The display changed. Reverting in N seconds.",
    );
    /// The display question's Keep.
    pub(crate) const KEEP: TextEntry = entry("settings.display.keep", "Keep");
    /// The display question's Revert, focused.
    pub(crate) const REVERT: TextEntry = entry("settings.display.revert", "Revert");
    /// "Waiting for a key (rebinding)".
    pub(crate) const WAITING: TextEntry = entry(
        "settings.key.waiting",
        "Press a key for ACTION. Escape cancels.",
    );
    /// A fixed key pressed alone while waiting for a key.
    pub(crate) const FIXED_KEY_NOTE: TextEntry = entry(
        "settings.key.fixed",
        "Tab, Enter, Space, Escape and the arrow keys need Ctrl or Alt.",
    );
    /// "On a conflict the page names the other action".
    pub(crate) const CONFLICT: TextEntry =
        entry("settings.key.conflict", "KEY is already used by ACTION.");
    /// The conflict's action.
    pub(crate) const SWAP: TextEntry = entry("settings.key.swap", "Swap");

    /// The names of the actions of section 12.10, in the order of
    /// `Action::ALL`.
    pub(crate) const ACTION_NAMES: [TextEntry; Action::COUNT] = [
        entry("settings.action.camera_pan_up", "Pan camera up"),
        entry("settings.action.camera_pan_down", "Pan camera down"),
        entry("settings.action.camera_pan_left", "Pan camera left"),
        entry("settings.action.camera_pan_right", "Pan camera right"),
        entry("settings.action.camera_rotate_left", "Rotate camera left"),
        entry("settings.action.camera_rotate_right", "Rotate camera right"),
        entry("settings.action.camera_zoom_in", "Zoom in"),
        entry("settings.action.camera_zoom_out", "Zoom out"),
        entry("settings.action.camera_recentre", "Recentre camera"),
        entry(
            "settings.action.camera_reset_rotation",
            "Reset camera rotation",
        ),
        entry("settings.action.build_rotate", "Rotate pack"),
        entry("settings.action.build_refund", "Refund pack"),
        entry("settings.action.build_sell_pack", "Sell pack"),
        entry("settings.action.build_undo", "Undo"),
        entry("settings.action.build_toggle_grid", "Show or hide grid"),
        entry("settings.action.build_next_pack", "Next pack"),
        entry("settings.action.build_previous_pack", "Previous pack"),
        entry("settings.action.build_lock_in", "Lock in"),
        entry("settings.action.build_cards", "Show or hide cards"),
        entry("settings.action.battle_speed_up", "Battle speed up"),
        entry("settings.action.battle_speed_down", "Battle speed down"),
        entry("settings.action.battle_inspect_next", "Inspect next unit"),
        entry(
            "settings.action.battle_inspect_previous",
            "Inspect previous unit",
        ),
        entry("settings.action.battle_next_board", "Next board"),
        entry("settings.action.battle_previous_board", "Previous board"),
        entry("settings.action.chat_open", "Open chat"),
        entry("settings.action.gameover_rematch", "Rematch"),
        entry(
            "settings.action.display_toggle_fullscreen",
            "Toggle fullscreen",
        ),
        entry("settings.action.feedback_open", "Send feedback"),
        entry("settings.action.debug_overlay", "Debug overlay"),
        entry("settings.action.debug_panel", "Debug panel"),
    ];

    /// The fixed keys and buttons of section 12.10, each with what it does.
    pub(crate) const FIXED: [(TextEntry, TextEntry); 10] = [
        (
            entry("settings.fixed.tab", "Tab and Shift+Tab"),
            entry(
                "settings.fixed.tab.meaning",
                "The next and the previous control",
            ),
        ),
        (
            entry("settings.fixed.enter", "Enter"),
            entry("settings.fixed.enter.meaning", "Activate"),
        ),
        (
            entry("settings.fixed.space", "Space"),
            entry(
                "settings.fixed.space.meaning",
                "Activate in menus and dialogs; in a match, recentre the camera unless \"Arrow keys move packs\" is on",
            ),
        ),
        (
            entry("settings.fixed.escape", "Escape"),
            entry(
                "settings.fixed.escape.meaning",
                "Back, cancel, clear the selection, or the escape menu",
            ),
        ),
        (
            entry("settings.fixed.arrows", "Arrow keys"),
            entry(
                "settings.fixed.arrows.meaning",
                "Move inside a menu or a group, or change a value; on the field, pan the camera, or with \"Arrow keys move packs\" on, move the selected packs by 10, and pan the camera while none can be moved",
            ),
        ),
        (
            entry("settings.fixed.shift", "Shift"),
            entry(
                "settings.fixed.shift.meaning",
                "With the arrow keys moving packs, a step of 1; with Next pack, Previous pack, a click or a drag box, add to the selection",
            ),
        ),
        (
            entry("settings.fixed.left_button", "Left button"),
            entry(
                "settings.fixed.left_button.meaning",
                "Buy from the shop, select, drag and grab; a drag that starts on empty ground draws the selection box; a click on a selected pack grabs it, and the next click puts it down",
            ),
        ),
        (
            entry("settings.fixed.middle_button", "Middle button"),
            entry(
                "settings.fixed.middle_button.meaning",
                "Drag the camera; a click turns the packs you are grabbing or dragging",
            ),
        ),
        (
            entry("settings.fixed.right_button", "Right button"),
            entry(
                "settings.fixed.right_button.meaning",
                "Drag the camera; on the Build screen a click clears the selection, or sets grabbed packs back where they were",
            ),
        ),
        (
            entry("settings.fixed.wheel", "Wheel"),
            entry(
                "settings.fixed.wheel.meaning",
                "Scroll the panel or list under the cursor; zoom over the arena",
            ),
        ),
    ];
}

/// The words of a page's name.
fn page_text(page: Page) -> &'static TextEntry {
    match page {
        Page::Display => &PAGE_DISPLAY,
        Page::Controls => &PAGE_CONTROLS,
        Page::Interface => &PAGE_INTERFACE,
        Page::Network => &PAGE_NETWORK,
        Page::Logging => &PAGE_LOGGING,
    }
}

/// The line under a row's name, for the rows that have one (section 10.9).
fn row_note(row: Row) -> Option<&'static TextEntry> {
    match row {
        Row::ArrowsMovePacks => Some(&ARROWS_MOVE_PACKS_NOTE),
        Row::TimerAlert => Some(&TIMER_ALERT_NOTE),
        Row::NetworkDiagnostics => Some(&NETWORK_DIAGNOSTICS_NOTE),
        Row::PackNames => Some(&PACK_NAMES_NOTE),
        Row::ShareMatches => Some(&SHARE_MATCHES_NOTE),
        _ => None,
    }
}

/// The label of a row.
fn row_text(row: Row) -> &'static TextEntry {
    match row {
        Row::Mode => &MODE,
        Row::Monitor => &MONITOR,
        Row::Resolution => &RESOLUTION,
        Row::Vsync => &VSYNC,
        Row::FrameCap => &FRAME_CAP,
        Row::InterfaceScale => &INTERFACE_SCALE,
        Row::Bindings => &PAGE_CONTROLS,
        Row::PanSpeed => &PAN_SPEED,
        Row::ZoomSpeed => &ZOOM_SPEED,
        Row::RotationSpeed => &ROTATION_SPEED,
        Row::EdgeScrolling => &EDGE_SCROLLING,
        Row::CameraEasing => &CAMERA_EASING,
        Row::ArrowsMovePacks => &ARROWS_MOVE_PACKS,
        Row::ReducedMotion => &REDUCED_MOTION,
        Row::TeamPatterns => &TEAM_PATTERNS,
        Row::HealthBars => &HEALTH_BARS,
        Row::DamageNumbers => &DAMAGE_NUMBERS,
        Row::PackNames => &PACK_NAMES,
        Row::TimerAlert => &TIMER_ALERT,
        Row::DisplayName => &DISPLAY_NAME,
        Row::ShareMatches => &SHARE_MATCHES,
        Row::Relay => &RELAY,
        Row::EventLevel => &EVENT_LEVEL,
        Row::DiagLevel => &DIAG_LEVEL,
        Row::NetworkDiagnostics => &NETWORK_DIAGNOSTICS,
    }
}

/// The name of an action as the Controls page shows it.
fn action_text(action: Action) -> &'static TextEntry {
    &ACTION_NAMES[action as usize]
}
