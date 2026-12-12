//! The Feedback screen (SPECS.md section 10.14).
//!
//! Owned by package 36, which fills in this file: the fields of [`State`],
//! the body of [`show`] and the entries of [`TEXT`].
//!
//! The router opens it with "Send feedback" on the Main menu, the Escape
//! menu and Game over, with the main menu's crash offer, and with
//! `feedback.open` on every screen while no text field has focus and no
//! dialog is showing; it sets [`State`] up for where it was opened
//! ([`State::opening`]). Like Settings, opened in a match it leaves the
//! match running underneath, and Cancel and Done return to where it was
//! opened. The files it offers, the save and the browser come from `game`
//! through `AppStatus::feedback`; Save, "Send on GitHub" and "Send it
//! myself" are `AppRequest`s.

use egui::accesskit::Role;
use egui::{Rect, Response, RichText, ScrollArea, Sense, Ui, UiBuilder, WidgetInfo};
use protocol::feedback::{
    AttachmentType, FeedbackKind, FeedbackScreen, Ratings, Repeats, Severity,
};

use super::settings::shared::{alert_line, dialog, primary_button};
use crate::base::context::{ScreenContext, text};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{CANCEL, fill};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, colour,
};
use crate::frame::{AppRequest, FeedbackAnswers, FeedbackSave, FeedbackStatus, OfferedFile};

#[cfg(test)]
mod tests;

/// The most characters the first text takes (section 10.14).
pub const DETAILS_LIMIT: usize = 1_000;
/// From this many characters on, the first text shows its count.
pub const DETAILS_COUNT_FROM: usize = 900;
/// The most characters the second text takes.
pub const WANTED_LIMIT: usize = 500;
/// From this many characters on, the second text shows its count.
pub const WANTED_COUNT_FROM: usize = 450;
/// The largest file a GitHub issue takes: 25 MB, read as 25,000,000 bytes
/// (section 10.14, Q226).
pub const GITHUB_FILE_LIMIT: u64 = 25_000_000;

/// The widest the form is drawn, in points.
const FORM_WIDTH_POINTS: f32 = 760.0;
/// The width of a rating row's name, in points.
const RATING_NAME_POINTS: f32 = 110.0;

/// What the screen keeps from one frame to the next: the answers so far and
/// what is open.
#[derive(Debug, Default)]
pub struct State {
    /// The answers.
    answers: Answers,
    /// The answers as the form opened, to tell whether any was given.
    opening: Answers,
    /// One group per choice of section 10.14: About, How bad, Where, How
    /// often and the six ratings.
    about: Group,
    how_bad: Group,
    place: Group,
    how_often: Group,
    ratings: [Group; 6],
    /// The ticks of the offered files, once they are known; `None` until
    /// `game` has listed them.
    attach: Option<Vec<bool>>,
    /// Whether "Settings (without your name)" is ticked.
    settings: bool,
    /// The frame in which Save was pressed, until `game` answers. `game`
    /// carries out the press before the next frame is drawn, so from then
    /// on the status is that of this save: Saving, or already its outcome
    /// when the worker was quick.
    save_asked: Option<u64>,
    /// Focus was put on "Send on GitHub" after the save.
    saved_focus_given: bool,
    /// "Discard this feedback?" is open.
    asking_discard: bool,
}

/// The choices and texts of the form.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Answers {
    kind: Option<FeedbackKind>,
    /// `None` is "Not sure".
    severity: Option<Severity>,
    screen: Option<FeedbackScreen>,
    repeats: Option<Repeats>,
    ratings: Ratings,
    details: String,
    wanted: String,
}

/// The four problems come first among About's choices.
const PROBLEM_COUNT: usize = 4;
/// The index of "Not sure" among How bad's items.
const NOT_SURE_INDEX: usize = Severity::ALL.len();
/// The index of "Skip" among a rating row's items.
const SKIP_INDEX: usize = 5;

impl State {
    /// The form as it opens (section 10.14): nothing chosen, How bad "Not
    /// sure", How often "Not tried again", every rating "Skip", empty texts,
    /// Where set to `screen`; from the crash offer (`after_crash`), About is
    /// "Crash or freeze" and Where "Somewhere else".
    pub fn opening(screen: FeedbackScreen, after_crash: bool) -> State {
        let (kind, screen) = if after_crash {
            (Some(FeedbackKind::Crash), FeedbackScreen::Other)
        } else {
            (None, screen)
        };
        let answers = Answers {
            kind,
            severity: None,
            screen: Some(screen),
            repeats: Some(Repeats::NotTried),
            ratings: Ratings::default(),
            details: String::new(),
            wanted: String::new(),
        };
        let index_of = |kinds: &[FeedbackKind]| {
            kind.and_then(|kind| kinds.iter().position(|each| *each == kind))
                .unwrap_or(0)
        };
        State {
            about: Group::starting_at(index_of(&FeedbackKind::ALL)),
            how_bad: Group::starting_at(NOT_SURE_INDEX),
            place: Group::starting_at(
                FeedbackScreen::ALL
                    .iter()
                    .position(|each| *each == screen)
                    .unwrap_or(0),
            ),
            how_often: Group::starting_at(
                Repeats::ALL
                    .iter()
                    .position(|each| *each == Repeats::NotTried)
                    .unwrap_or(0),
            ),
            ratings: [Group::starting_at(SKIP_INDEX); 6],
            opening: answers.clone(),
            answers,
            attach: None,
            settings: true,
            save_asked: None,
            saved_focus_given: false,
            asking_discard: false,
        }
    }

    /// About and Where as they stand.
    #[cfg(test)]
    pub(crate) fn about_and_where(&self) -> (Option<FeedbackKind>, Option<FeedbackScreen>) {
        (self.answers.kind, self.answers.screen)
    }

    /// Whether a choice was made or some text typed since the form opened:
    /// Cancel and Escape then ask first.
    fn has_answers(&self, offered: &[OfferedFile]) -> bool {
        let ticks_changed = self
            .attach
            .as_ref()
            .is_some_and(|ticks| *ticks != default_ticks(offered));
        self.answers != self.opening || ticks_changed || !self.settings
    }

    /// What Save hands to `game`.
    fn answers_for_save(&self, kind: FeedbackKind, offered: &[OfferedFile]) -> FeedbackAnswers {
        FeedbackAnswers {
            kind,
            severity: self.answers.severity,
            screen: self.answers.screen.unwrap_or(FeedbackScreen::Other),
            repeats: self.answers.repeats,
            ratings: self.answers.ratings,
            details: self.answers.details.clone(),
            wanted: self.answers.wanted.clone(),
            attach: self
                .attach
                .clone()
                .unwrap_or_else(|| default_ticks(offered)),
            settings: self.settings,
        }
    }
}

/// Every offered file ticked, except a diagnostics log that holds network
/// addresses (Q227).
fn default_ticks(offered: &[OfferedFile]) -> Vec<bool> {
    offered.iter().map(|file| !file.holds_addresses).collect()
}

/// Whether the About choice is one of the four problems.
fn is_problem(kind: Option<FeedbackKind>) -> bool {
    kind.is_some_and(FeedbackKind::is_problem)
}

/// How the bottom of the form stands this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    /// Save and Cancel; Save waits for About.
    Answering,
    /// "Saving...": Save and Cancel disabled.
    Saving,
    /// Saved: the two ways to send it, and Done.
    Saved { bytes: u64 },
}

/// What the player asked this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Intent {
    Save,
    Cancel,
    SendOnGitHub,
    SendMyself,
    Done,
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    context.out.menu_open = true;
    let status = context.input.app.feedback;
    if state
        .attach
        .as_ref()
        .is_none_or(|ticks| ticks.len() != status.offered.len())
    {
        state.attach = Some(default_ticks(status.offered));
    }
    if state
        .save_asked
        .is_some_and(|asked| context.egui.cumulative_frame_nr() > asked)
        && !matches!(status.save, FeedbackSave::Idle)
    {
        state.save_asked = None;
    }
    let stage = match status.save {
        FeedbackSave::Saved { bytes, .. } => Stage::Saved { bytes },
        FeedbackSave::Saving => Stage::Saving,
        _ if state.save_asked.is_some() => Stage::Saving,
        _ => Stage::Answering,
    };

    let mut intents = Vec::new();
    draw(context, state, &status, stage, &mut intents);

    let ctx = context.egui.clone();
    if state.asking_discard {
        let buttons = [text(&DISCARD), text(&KEEP_EDITING)];
        match dialog(
            context,
            "feedback_discard",
            text(&DISCARD_QUESTION),
            &buttons,
            1,
        ) {
            Some(0) => {
                state.asking_discard = false;
                context.close();
            }
            Some(_) => state.asking_discard = false,
            None => {}
        }
    } else if focus::take_escape(&ctx) {
        // Escape is Cancel's key, and Done's once saved; while saving
        // neither is enabled, and the press does nothing.
        match stage {
            Stage::Answering => intents.push(Intent::Cancel),
            Stage::Saving => {}
            Stage::Saved { .. } => intents.push(Intent::Done),
        }
    }
    for intent in intents {
        carry_out(context, state, status.offered, intent);
    }
}

/// Carries out what the player asked.
fn carry_out(
    context: &mut ScreenContext<'_, '_>,
    state: &mut State,
    offered: &[OfferedFile],
    intent: Intent,
) {
    match intent {
        Intent::Save => {
            if let Some(kind) = state.answers.kind {
                let answers = state.answers_for_save(kind, offered);
                context
                    .out
                    .requests
                    .push(AppRequest::SaveFeedback(Box::new(answers)));
                state.save_asked = Some(context.egui.cumulative_frame_nr());
                state.saved_focus_given = false;
            }
        }
        Intent::Cancel => {
            if state.has_answers(offered) {
                state.asking_discard = true;
                context.egui.request_repaint();
            } else {
                context.close();
            }
        }
        Intent::SendOnGitHub => context.out.requests.push(AppRequest::SendFeedbackOnGitHub),
        Intent::SendMyself => context.out.requests.push(AppRequest::ShowFeedbackFile),
        Intent::Done => context.close(),
    }
}

/// The size in KB, rounded up, as the form shows it.
fn kilobytes(bytes: u64) -> String {
    bytes.div_ceil(1024).to_string()
}

/// Draws the heading, the form and its buttons, in one column that
/// scrolls.
fn draw(
    context: &mut ScreenContext<'_, '_>,
    state: &mut State,
    status: &FeedbackStatus<'_>,
    stage: Stage,
    intents: &mut Vec<Intent>,
) {
    let whole = context.ui.max_rect().shrink(PANEL_MARGIN_POINTS);
    let width = FORM_WIDTH_POINTS.min(whole.width());
    let column = Rect::from_min_size(
        egui::pos2(whole.center().x - width / 2.0, whole.top()),
        egui::vec2(width, whole.height()),
    );
    // Nothing on the form changes while it is saving or once saved.
    let answering = stage == Stage::Answering;
    context
        .ui
        .scope_builder(UiBuilder::new().max_rect(column), |ui| {
            ui.label(RichText::new(text(&HEADING)).heading());
            ui.label(text(&INTRO));
            ui.add_space(ITEM_SPACING_POINTS);
            ScrollArea::vertical()
                .id_salt("feedback")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.add_enabled_ui(answering, |ui| {
                        draw_choices(ui, state);
                        draw_texts(ui, state);
                        draw_attach(ui, state, status.offered);
                    });
                    ui.add_space(ITEM_SPACING_POINTS);
                    draw_bottom(ui, state, status, stage, intents);
                });
        });
}

/// One item of a choice group: a button drawn pressed in while chosen,
/// a radio button to the accessibility tree, named `label`.
fn choice_item(ui: &mut Ui, sense: Sense, words: &str, label: &str, chosen: bool) -> Response {
    let response = ui.add(
        egui::Button::selectable(chosen, words.to_string())
            .sense(sense)
            .min_size(egui::vec2(CONTROL_HEIGHT_POINTS, CONTROL_HEIGHT_POINTS)),
    );
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, chosen, label));
    response
}

/// The label over a group or a field.
fn group_label(ui: &mut Ui, entry: &TextEntry) -> Response {
    ui.label(RichText::new(text(entry)).strong())
}

/// How a choice group is drawn besides its items.
#[derive(Clone, Copy, Default)]
struct GroupLook<'h> {
    /// Rows that start with a small label: the index of the row's first
    /// item and the label. Without any, the items are one row that wraps.
    rows: &'h [(usize, &'h str)],
    /// An item that names itself further with a tooltip.
    hint: Option<(usize, &'h str)>,
}

/// Adds every item of a choice group, `names[index]` (`labels[index]` to
/// the accessibility tree) and whether it is chosen; returns the index
/// chosen this frame by a click, Enter, Space or the arrow keys.
fn choice_group(
    ui: &mut Ui,
    group: &mut Group,
    names: &[String],
    labels: &[String],
    chosen: Option<usize>,
    look: GroupLook<'_>,
) -> Option<usize> {
    let count = names.len();
    let before = group.current();
    let mut picked = None;
    let whole = [(0, "")];
    let rows = if look.rows.is_empty() {
        &whole[..]
    } else {
        look.rows
    };
    for (row, &(first, label)) in rows.iter().enumerate() {
        let end = rows.get(row + 1).map_or(count, |next| next.0);
        ui.horizontal_wrapped(|ui| {
            if !label.is_empty() {
                ui.label(
                    RichText::new(label)
                        .small()
                        .color(colour(COLOURS.muted_text)),
                );
            }
            for index in first..end {
                let words = &names[index];
                let response = group.item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                    choice_item(ui, sense, words, &labels[index], chosen == Some(index))
                });
                let response = match look.hint {
                    Some((at, hint)) if at == index => focus::tooltip(response, hint),
                    _ => response,
                };
                if response.clicked() {
                    picked = Some(index);
                }
            }
        });
    }
    // The arrow keys move the current item, and choose it (section 10.14:
    // "arrow keys inside the group ... Chooses").
    if group.current() != before && ui.is_enabled() {
        picked = Some(group.current());
    }
    picked
}

/// About, How bad, Where, How often and the ratings.
fn draw_choices(ui: &mut Ui, state: &mut State) {
    // About: the four problems, then the five kinds of feedback, one group.
    group_label(ui, &ABOUT);
    let kinds: Vec<String> = KIND_NAMES
        .iter()
        .map(|name| text(name).to_string())
        .collect();
    let chosen = state
        .answers
        .kind
        .and_then(|kind| FeedbackKind::ALL.iter().position(|each| *each == kind));
    let feel = FeedbackKind::ALL
        .iter()
        .position(|kind| *kind == FeedbackKind::Feel)
        .unwrap_or(0);
    if let Some(index) = choice_group(
        ui,
        &mut state.about,
        &kinds,
        &kinds,
        chosen,
        GroupLook {
            rows: &[(0, text(&PROBLEMS)), (PROBLEM_COUNT, text(&FEEDBACK))],
            hint: Some((feel, text(&FEEL_HINT))),
        },
    ) {
        state.answers.kind = FeedbackKind::ALL.get(index).copied();
    }
    let problem = is_problem(state.answers.kind);
    ui.add_space(ITEM_SPACING_POINTS);

    // How bad and How often: only for the four problems.
    ui.add_enabled_ui(problem, |ui| {
        group_label(ui, &HOW_BAD);
        let mut names: Vec<String> = SEVERITY_NAMES
            .iter()
            .map(|name| text(name).to_string())
            .collect();
        names.push(text(&NOT_SURE).to_string());
        let chosen = Some(
            state
                .answers
                .severity
                .and_then(|severity| Severity::ALL.iter().position(|each| *each == severity))
                .unwrap_or(NOT_SURE_INDEX),
        );
        if let Some(index) = choice_group(
            ui,
            &mut state.how_bad,
            &names,
            &names,
            chosen,
            GroupLook::default(),
        ) {
            state.answers.severity = Severity::ALL.get(index).copied();
        }
    });
    ui.add_space(ITEM_SPACING_POINTS);

    group_label(ui, &WHERE);
    let names: Vec<String> = SCREEN_NAMES
        .iter()
        .map(|name| text(name).to_string())
        .collect();
    let chosen = state
        .answers
        .screen
        .and_then(|screen| FeedbackScreen::ALL.iter().position(|each| *each == screen));
    if let Some(index) = choice_group(
        ui,
        &mut state.place,
        &names,
        &names,
        chosen,
        GroupLook::default(),
    ) {
        state.answers.screen = FeedbackScreen::ALL.get(index).copied();
    }
    ui.add_space(ITEM_SPACING_POINTS);

    ui.add_enabled_ui(problem, |ui| {
        group_label(ui, &HOW_OFTEN);
        let names: Vec<String> = REPEATS_NAMES
            .iter()
            .map(|name| text(name).to_string())
            .collect();
        let chosen = state
            .answers
            .repeats
            .and_then(|repeats| Repeats::ALL.iter().position(|each| *each == repeats));
        if let Some(index) = choice_group(
            ui,
            &mut state.how_often,
            &names,
            &names,
            chosen,
            GroupLook::default(),
        ) {
            state.answers.repeats = Repeats::ALL.get(index).copied();
        }
    });
    ui.add_space(ITEM_SPACING_POINTS);

    group_label(ui, &RATINGS);
    let values = state.answers.ratings.values();
    for (row, name) in RATING_NAMES.iter().enumerate() {
        let row_name = text(name);
        let words: Vec<String> = (1..=5)
            .map(|value: u8| value.to_string())
            .chain(std::iter::once(text(&SKIP).to_string()))
            .collect();
        let labels: Vec<String> = words
            .iter()
            .enumerate()
            .map(|(index, words)| match index {
                0 => format!("{row_name}: {words}, {}", text(&POOR)),
                4 => format!("{row_name}: {words}, {}", text(&GREAT)),
                _ => format!("{row_name}: {words}"),
            })
            .collect();
        let chosen = Some(values[row].map_or(SKIP_INDEX, |value| usize::from(value) - 1));
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(RATING_NAME_POINTS, CONTROL_HEIGHT_POINTS),
                Sense::hover(),
            );
            ui.put(rect, egui::Label::new(row_name));
            ui.label(
                RichText::new(text(&POOR))
                    .small()
                    .color(colour(COLOURS.muted_text)),
            );
            picked = choice_group(
                ui,
                &mut state.ratings[row],
                &words,
                &labels,
                chosen,
                GroupLook::default(),
            );
        });
        if let Some(index) = picked {
            let value = (index < SKIP_INDEX).then(|| u8::try_from(index + 1).unwrap_or(5));
            state.answers.ratings.set(row, value);
        }
    }
    ui.label(
        RichText::new(format!("1 {}, 5 {}", text(&POOR), text(&GREAT)))
            .small()
            .color(colour(COLOURS.muted_text)),
    );
}

/// The two texts, with their counts near their limits.
fn draw_texts(ui: &mut Ui, state: &mut State) {
    let problem = is_problem(state.answers.kind);
    let (first, second) = if problem {
        (&WHAT_HAPPENED, &WHAT_EXPECTED)
    } else {
        (&WHAT_DO_YOU_THINK, &WHAT_BETTER)
    };
    let width = ui.available_width();
    ui.add_space(ITEM_SPACING_POINTS);
    let label = group_label(ui, first);
    text_field(
        ui,
        &mut state.answers.details,
        "feedback_details",
        label.id,
        width,
        (DETAILS_LIMIT, DETAILS_COUNT_FROM, 5),
    );
    ui.label(
        RichText::new(text(&NO_PERSONAL_DETAILS))
            .small()
            .color(colour(COLOURS.muted_text)),
    );
    ui.add_space(ITEM_SPACING_POINTS);
    let label = group_label(ui, second);
    text_field(
        ui,
        &mut state.answers.wanted,
        "feedback_wanted",
        label.id,
        width,
        (WANTED_LIMIT, WANTED_COUNT_FROM, 3),
    );
}

/// A text field of several lines: Tab leaves it, Enter starts a new line;
/// up to `limit` characters, the count shown from `count_from` on.
fn text_field(
    ui: &mut Ui,
    value: &mut String,
    id_salt: &str,
    label: egui::Id,
    width: f32,
    (limit, count_from, rows): (usize, usize, usize),
) {
    let field = egui::TextEdit::multiline(value)
        .id_salt(id_salt)
        .char_limit(limit)
        .desired_rows(rows)
        .desired_width(width)
        .lock_focus(false)
        .show(ui)
        .response
        .response
        .labelled_by(label);
    focus::scroll_into_view(&field);
    let count = value.chars().count();
    if count >= count_from {
        ui.label(
            RichText::new(fill(
                &COUNT,
                &[("N", &count.to_string()), ("LIMIT", &limit.to_string())],
            ))
            .small()
            .color(colour(COLOURS.muted_text)),
        );
    }
}

/// The name of an offered file's kind.
fn kind_entry(kind: AttachmentType) -> &'static TextEntry {
    match kind {
        AttachmentType::Events => &FILE_KINDS[0],
        AttachmentType::Diagnostics => &FILE_KINDS[1],
        AttachmentType::Match => &FILE_KINDS[2],
        AttachmentType::Report => &FILE_KINDS[3],
    }
}

/// Attach: a box per offered file, then the settings box.
fn draw_attach(ui: &mut Ui, state: &mut State, offered: &[OfferedFile]) {
    ui.add_space(ITEM_SPACING_POINTS);
    group_label(ui, &ATTACH);
    if offered.is_empty() {
        ui.label(text(&NO_LOGS));
    }
    let ticks = state.attach.get_or_insert_with(|| default_ticks(offered));
    for (file, ticked) in offered.iter().zip(ticks.iter_mut()) {
        let words = fill(
            &FILE_BOX,
            &[
                ("KIND", text(kind_entry(file.kind))),
                ("FILE", &file.name),
                ("N", &kilobytes(file.bytes)),
            ],
        );
        let response = ui.checkbox(ticked, words);
        focus::scroll_into_view(&response);
        if file.holds_addresses {
            alert_line(ui, text(&HOLDS_ADDRESSES));
        }
    }
    let response = ui.checkbox(&mut state.settings, text(&SETTINGS_BOX));
    focus::scroll_into_view(&response);
}

/// The message line and the buttons: Save and Cancel; once saved, the two
/// ways to send the file, each with its line, and Done.
fn draw_bottom(
    ui: &mut Ui,
    state: &mut State,
    status: &FeedbackStatus<'_>,
    stage: Stage,
    intents: &mut Vec<Intent>,
) {
    let saved_name = match status.save {
        FeedbackSave::Saved { file, .. } => Some(file),
        _ => None,
    };
    // The message line.
    match (stage, status.save) {
        (Stage::Saving, _) => {
            ui.label(text(&SAVING));
        }
        (Stage::Saved { .. }, _) if status.browser_failed => alert_line(ui, text(&BROWSER_FAILED)),
        (Stage::Saved { bytes }, _) => {
            ui.label(fill(
                &SAVED,
                &[
                    ("FILE", saved_name.unwrap_or_default()),
                    ("N", &kilobytes(bytes)),
                ],
            ));
        }
        (Stage::Answering, FeedbackSave::NotSaved) => alert_line(ui, text(&NOT_SAVED)),
        _ => {}
    }
    ui.add_space(ITEM_SPACING_POINTS);
    match stage {
        Stage::Answering | Stage::Saving => {
            let answering = stage == Stage::Answering;
            ui.horizontal(|ui| {
                let ready = answering && state.answers.kind.is_some();
                let save = ui.add_enabled(ready, primary_button(text(&SAVE)));
                let save = if answering && !ready {
                    focus::tooltip(save, text(&CHOOSE_FIRST))
                } else {
                    save
                };
                focus::scroll_into_view(&save);
                if save.clicked() {
                    intents.push(Intent::Save);
                }
                let cancel = ui.add_enabled(answering, egui::Button::new(text(&CANCEL)));
                focus::scroll_into_view(&cancel);
                if cancel.clicked() {
                    intents.push(Intent::Cancel);
                }
            });
        }
        Stage::Saved { bytes } => {
            let name = saved_name.unwrap_or_default();
            let fits = bytes <= GITHUB_FILE_LIMIT;
            let github = ui.add_enabled(fits, primary_button(text(&SEND_ON_GITHUB)));
            focus::scroll_into_view(&github);
            if github.clicked() {
                intents.push(Intent::SendOnGitHub);
            }
            let line = if fits {
                fill(&GITHUB_LINE, &[("FILE", name)])
            } else {
                text(&TOO_LARGE).to_string()
            };
            ui.label(
                RichText::new(line)
                    .small()
                    .color(colour(COLOURS.muted_text)),
            );
            let myself = ui.button(text(&SEND_MYSELF));
            focus::scroll_into_view(&myself);
            if myself.clicked() {
                intents.push(Intent::SendMyself);
            }
            ui.label(
                RichText::new(text(&MYSELF_LINE))
                    .small()
                    .color(colour(COLOURS.muted_text)),
            );
            ui.add_space(ITEM_SPACING_POINTS);
            let done = ui.button(text(&DONE));
            focus::scroll_into_view(&done);
            if done.clicked() {
                intents.push(Intent::Done);
            }
            // Section 10.14: focus on "Send on GitHub" once saved (on "Send
            // it myself" when the file is too large for an issue).
            if !state.saved_focus_given {
                let first = if fits { &github } else { &myself };
                first.request_focus();
                state.saved_focus_given = true;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

const fn entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

/// The heading.
pub const HEADING: TextEntry = entry("feedback.heading", "Feedback");
/// The line under the heading.
pub const INTRO: TextEntry = entry(
    "feedback.intro",
    "The game sends nothing. It saves a file, and you choose how to send it.",
);
/// About.
pub const ABOUT: TextEntry = entry("feedback.about", "About");
/// The first half of About's choices.
pub const PROBLEMS: TextEntry = entry("feedback.about.problems", "Problems");
/// The second half of About's choices.
pub const FEEDBACK: TextEntry = entry("feedback.about.feedback", "Feedback");
/// About's choices, in the order of `FeedbackKind::ALL`.
pub const KIND_NAMES: [TextEntry; 9] = [
    entry("feedback.kind.bug", "Bug"),
    entry("feedback.kind.crash", "Crash or freeze"),
    entry("feedback.kind.net", "Connection or results"),
    entry("feedback.kind.perf", "Slow or stuttering"),
    entry("feedback.kind.balance", "Balance"),
    entry("feedback.kind.feel", "Feel"),
    entry("feedback.kind.interface", "Interface"),
    entry("feedback.kind.idea", "Idea"),
    entry("feedback.kind.general", "General"),
];
/// What "Feel" covers, its tooltip.
pub const FEEL_HINT: TextEntry = entry("feedback.kind.feel.hint", "Controls, camera, pace");
/// How bad.
pub const HOW_BAD: TextEntry = entry("feedback.how_bad", "How bad");
/// How bad's choices, in the order of `Severity::ALL`.
pub const SEVERITY_NAMES: [TextEntry; 4] = [
    entry("feedback.severity.sev1", "Can't play"),
    entry("feedback.severity.sev2", "Wrong, but I can play"),
    entry("feedback.severity.sev3", "A problem with a way round"),
    entry("feedback.severity.sev4", "Only looks wrong"),
];
/// How bad's last choice, written as `null`.
pub const NOT_SURE: TextEntry = entry("feedback.severity.not_sure", "Not sure");
/// Where.
pub const WHERE: TextEntry = entry("feedback.where", "Where");
/// Where's choices, in the order of `FeedbackScreen::ALL`.
pub const SCREEN_NAMES: [TextEntry; 11] = [
    entry("feedback.screen.main_menu", "Main menu"),
    entry("feedback.screen.lobby", "Lobby"),
    entry("feedback.screen.draft_ban", "Draft/ban"),
    entry("feedback.screen.build", "Build"),
    entry("feedback.screen.battle", "Battle"),
    entry("feedback.screen.result", "Round result"),
    entry("feedback.screen.game_over", "Game over"),
    entry("feedback.screen.settings", "Settings"),
    entry("feedback.screen.replay", "Replay"),
    entry("feedback.screen.other", "Somewhere else"),
    entry("feedback.screen.all", "The whole game"),
];
/// How often.
pub const HOW_OFTEN: TextEntry = entry("feedback.how_often", "How often");
/// How often's choices, in the order of `Repeats::ALL`.
pub const REPEATS_NAMES: [TextEntry; 4] = [
    entry("feedback.repeats.always", "Every time"),
    entry("feedback.repeats.sometimes", "Sometimes"),
    entry("feedback.repeats.once", "Once"),
    entry("feedback.repeats.not_tried", "Not tried again"),
];
/// The heading of the ratings.
pub const RATINGS: TextEntry = entry("feedback.ratings", "How is it so far? (optional)");
/// The six rows of the ratings, in the order of `Ratings::NAMES`.
pub const RATING_NAMES: [TextEntry; 6] = [
    entry("feedback.rating.balance", "Balance"),
    entry("feedback.rating.feel", "Feel"),
    entry("feedback.rating.interface", "Interface"),
    entry("feedback.rating.look", "Look"),
    entry("feedback.rating.performance", "Performance"),
    entry("feedback.rating.fun", "Fun"),
];
/// What a rating of 1 means.
pub const POOR: TextEntry = entry("feedback.rating.poor", "Poor");
/// What a rating of 5 means.
pub const GREAT: TextEntry = entry("feedback.rating.great", "Great");
/// A rating's last choice, written as `null`.
pub const SKIP: TextEntry = entry("feedback.rating.skip", "Skip");
/// The first text, for a problem.
pub const WHAT_HAPPENED: TextEntry = entry("feedback.details.problem", "What happened");
/// The first text, otherwise.
pub const WHAT_DO_YOU_THINK: TextEntry = entry("feedback.details.feedback", "What do you think");
/// The second text, for a problem.
pub const WHAT_EXPECTED: TextEntry = entry("feedback.wanted.problem", "What you expected");
/// The second text, otherwise.
pub const WHAT_BETTER: TextEntry = entry("feedback.wanted.feedback", "What would make it better");
/// The count of characters under a text, from near its limit on. N is the
/// count and LIMIT the most the field takes.
pub const COUNT: TextEntry = entry("feedback.count", "N of LIMIT characters");
/// Under the first text.
pub const NO_PERSONAL_DETAILS: TextEntry = entry(
    "feedback.no_personal_details",
    "Please write no names, addresses or other personal details.",
);
/// Attach.
pub const ATTACH: TextEntry = entry("feedback.attach", "Attach");
/// The kinds of the offered files, in the order of `AttachmentType`:
/// events, diagnostics, match, report.
pub const FILE_KINDS: [TextEntry; 4] = [
    entry("feedback.file.events", "Event log"),
    entry("feedback.file.diagnostics", "Diagnostics log"),
    entry("feedback.file.match", "Match file"),
    entry("feedback.file.report", "Mismatch report"),
];
/// One offered file's box: its kind, its file name and its size in KB
/// rounded up.
pub const FILE_BOX: TextEntry = entry("feedback.file.box", "KIND: FILE (N KB)");
/// The mark of a diagnostics log that holds network addresses.
pub const HOLDS_ADDRESSES: TextEntry = entry("feedback.file.addresses", "Holds network addresses");
/// The last box.
pub const SETTINGS_BOX: TextEntry = entry("feedback.settings", "Settings (without your name)");
/// With no file to offer.
pub const NO_LOGS: TextEntry = entry("feedback.no_logs", "No logs to attach.");
/// Save.
pub const SAVE: TextEntry = entry("feedback.save", "Save");
/// Save's tooltip while it is disabled.
pub const CHOOSE_FIRST: TextEntry =
    entry("feedback.choose_first", "Choose what this is about first");
/// The message line while saving.
pub const SAVING: TextEntry = entry("feedback.saving", "Saving...");
/// The message line once saved. FILE is the file name only.
pub const SAVED: TextEntry = entry(
    "feedback.saved",
    "Saved as FILE (N KB). How do you want to send it?",
);
/// The message line when the save failed.
pub const NOT_SAVED: TextEntry = entry("feedback.not_saved", "The file could not be saved.");
/// "Send on GitHub".
pub const SEND_ON_GITHUB: TextEntry = entry("feedback.github", "Send on GitHub");
/// The line of "Send on GitHub". FILE is the file name only.
pub const GITHUB_LINE: TextEntry = entry(
    "feedback.github.line",
    "Opens a public page in your browser. Your GitHub name shows with what you post. Drag FILE into it.",
);
/// Why "Send on GitHub" is disabled for a file over 25 MB.
pub const TOO_LARGE: TextEntry = entry(
    "feedback.github.too_large",
    "Too large for a GitHub issue. Send it yourself.",
);
/// "Send it myself".
pub const SEND_MYSELF: TextEntry = entry("feedback.myself", "Send it myself");
/// The line of "Send it myself".
pub const MYSELF_LINE: TextEntry = entry(
    "feedback.myself.line",
    "Shows the file. Send it the way your build's instructions say, for example attached to an email or a message.",
);
/// Done.
pub const DONE: TextEntry = entry("feedback.done", "Done");
/// The message line when the browser could not be started.
pub const BROWSER_FAILED: TextEntry =
    entry("feedback.browser_failed", "Could not open the browser.");
/// Cancel or Escape after a choice or some text.
pub const DISCARD_QUESTION: TextEntry =
    entry("feedback.discard.question", "Discard this feedback?");
/// The question's action.
pub const DISCARD: TextEntry = entry("feedback.discard", "Discard");
/// The question's safe answer.
pub const KEEP_EDITING: TextEntry = entry("feedback.keep_editing", "Keep editing");
/// Section 13.10: the ending of a text shortened to fit the address of a
/// new issue.
pub const CUT: TextEntry = entry(
    "feedback.github.cut",
    "(cut: the whole text is in the file)",
);
/// Section 13.10: the last line of a new issue. FILE is the feedback
/// file's name.
pub const ATTACH_HERE: TextEntry = entry(
    "feedback.github.attach_here",
    "Attach FILE here: drag it from the folder the game showed into this box.",
);

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[
    HEADING,
    INTRO,
    ABOUT,
    PROBLEMS,
    FEEDBACK,
    KIND_NAMES[0],
    KIND_NAMES[1],
    KIND_NAMES[2],
    KIND_NAMES[3],
    KIND_NAMES[4],
    KIND_NAMES[5],
    KIND_NAMES[6],
    KIND_NAMES[7],
    KIND_NAMES[8],
    FEEL_HINT,
    HOW_BAD,
    SEVERITY_NAMES[0],
    SEVERITY_NAMES[1],
    SEVERITY_NAMES[2],
    SEVERITY_NAMES[3],
    NOT_SURE,
    WHERE,
    SCREEN_NAMES[0],
    SCREEN_NAMES[1],
    SCREEN_NAMES[2],
    SCREEN_NAMES[3],
    SCREEN_NAMES[4],
    SCREEN_NAMES[5],
    SCREEN_NAMES[6],
    SCREEN_NAMES[7],
    SCREEN_NAMES[8],
    SCREEN_NAMES[9],
    SCREEN_NAMES[10],
    HOW_OFTEN,
    REPEATS_NAMES[0],
    REPEATS_NAMES[1],
    REPEATS_NAMES[2],
    REPEATS_NAMES[3],
    RATINGS,
    RATING_NAMES[0],
    RATING_NAMES[1],
    RATING_NAMES[2],
    RATING_NAMES[3],
    RATING_NAMES[4],
    RATING_NAMES[5],
    POOR,
    GREAT,
    SKIP,
    WHAT_HAPPENED,
    WHAT_DO_YOU_THINK,
    WHAT_EXPECTED,
    WHAT_BETTER,
    COUNT,
    NO_PERSONAL_DETAILS,
    ATTACH,
    FILE_KINDS[0],
    FILE_KINDS[1],
    FILE_KINDS[2],
    FILE_KINDS[3],
    FILE_BOX,
    HOLDS_ADDRESSES,
    SETTINGS_BOX,
    NO_LOGS,
    SAVE,
    CHOOSE_FIRST,
    SAVING,
    SAVED,
    NOT_SAVED,
    SEND_ON_GITHUB,
    GITHUB_LINE,
    TOO_LARGE,
    SEND_MYSELF,
    MYSELF_LINE,
    DONE,
    BROWSER_FAILED,
    DISCARD_QUESTION,
    DISCARD,
    KEEP_EDITING,
    CUT,
    ATTACH_HERE,
];
