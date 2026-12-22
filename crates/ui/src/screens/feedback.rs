//! The Feedback screen (SPECS.md section 10.14).
//!
//! The router opens it with "Send feedback" on the Main menu, the Escape
//! menu and Game over, with the main menu's crash offer, and with
//! `feedback.open` on every screen while no text field has focus and no
//! dialog is showing; it sets [`State`] up for where it was opened
//! ([`State::opening`]). Like Settings, opened in a match it leaves the
//! match running underneath, and Cancel and Done return to where it was
//! opened.
//!
//! It holds three forms, "Your experience", "Balance and units" and "Report
//! a problem", each with its own answers while the screen is open. The
//! files it offers, the save, the upload and the browser come from `game`
//! through `AppStatus::feedback`; Send, "Save only", "Try again", "Send on
//! GitHub" and "Send it myself" are `AppRequest`s. Nothing is sent until
//! the player presses Send (R18.19).

use egui::accesskit::Role;
use egui::{
    Align2, Color32, EventFilter, Key, Modifiers, Rect, Response, RichText, ScrollArea, Sense,
    Shape, Stroke, StrokeKind, TextStyle, Ui, UiBuilder, WidgetInfo,
};
use protocol::feedback::{
    AttachmentType, FeedbackForm, FeedbackKind, FeedbackScreen, Ratings, Repeats, Severity,
};
use session::view::Place;
use sim::UnitKind;

use crate::base::context::{ScreenContext, text};
use crate::base::controls::{alert_line, dialog, primary_button, success_line};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    CANCEL, Looks, OFFERED_KINDS, fill, kind_name, offered_kinds, paint_kind_icon, small_muted,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_HEIGHT_POINTS, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS,
    PANEL_MARGIN_POINTS, colour, font,
};
use crate::frame::{AppRequest, FeedbackAnswers, FeedbackSave, FeedbackStatus, OfferedFile};

#[cfg(test)]
mod tests;

/// The most characters a long text takes (section 10.14): "What happened",
/// and the `details` text of the other two forms.
pub(crate) const LONG_TEXT_LIMIT: usize = 1_000;
/// The most characters every other text takes.
pub(crate) const SHORT_TEXT_LIMIT: usize = 500;
/// On the problem form the texts show their counts from 900 and from 450
/// characters on.
pub(crate) const PROBLEM_LONG_COUNT_FROM: usize = 900;
pub(crate) const PROBLEM_SHORT_COUNT_FROM: usize = 450;
/// On the experience and balance forms each text shows its count from this
/// many characters before its limit.
pub(crate) const COUNT_BEFORE_LIMIT: usize = 50;
/// The largest file a GitHub issue takes: 25 MB, read as 25,000,000 bytes
/// (section 10.14, Q226).
pub(crate) const GITHUB_FILE_LIMIT: u64 = 25_000_000;

/// The widest the form is drawn, in points.
const FORM_WIDTH_POINTS: f32 = 760.0;
/// The width of a rating row's name, in points.
const RATING_NAME_POINTS: f32 = 110.0;
/// The balance form's boxes of kinds stand in this many columns.
const KIND_COLUMNS: usize = 3;
/// The same, for widths.
const KIND_COLUMNS_WIDE: f32 = 3.0;
/// The side of a kind's check box, in points.
const KIND_BOX_POINTS: f32 = 18.0;

/// What the screen keeps from one frame to the next: the form shown, each
/// form's answers so far, the ticks and what is open.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The form shown; `None` is the one the screen opens on, "Your
    /// experience".
    form: Option<FeedbackForm>,
    /// Each form's own answers, kept while the screen is open.
    experience: Experience,
    balance: Balance,
    problem: Problem,
    /// The problem form as it opened, to tell whether an answer was given.
    problem_opening: Problem,
    /// The screen the form was opened over, by the rule of Where: `screen`
    /// of the experience and balance forms.
    opened_over: Option<FeedbackScreen>,
    /// The Form control, and one group per choice of the problem form and
    /// per rating row, in the order of the screen.
    form_group: Group,
    about: Group,
    how_bad: Group,
    place: Group,
    how_often: Group,
    ratings: [Group; 6],
    /// The balance form's two groups of kinds: too strong, too weak.
    kinds: [KindGroup; 2],
    /// The Attach ticks once the player has changed one: from then on they
    /// stay as they are, whichever form is shown (P60.4). Until then the
    /// ticks are those the form shown starts with.
    ticks: Option<Ticks>,
    /// The frame in which Send, "Save only" or "Try again" was pressed, and
    /// which, until `game` answers. `game` carries out the press before the
    /// next frame is drawn, so from then on the status is that of this
    /// press: working, or already its outcome when the worker was quick.
    asked: Option<(u64, Asked)>,
    /// The stage of the last frame, to tell when it changes.
    stage_tag: u8,
    /// Focus was put where the stage says since the stage changed.
    focus_given: bool,
    /// "Discard this feedback?" is open.
    asking_discard: bool,
}

/// The answers of "Your experience".
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Experience {
    ratings: Ratings,
    enjoyed: String,
    frustrated: String,
    details: String,
    wanted: String,
}

/// The answers of "Balance and units": one tick per kind in each group, in
/// the order of section 12.1.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Balance {
    too_strong: [bool; OFFERED_KINDS],
    too_weak: [bool; OFFERED_KINDS],
    details: String,
    wanted: String,
}

/// The answers of "Report a problem".
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Problem {
    kind: Option<FeedbackKind>,
    /// `None` is "Not sure".
    severity: Option<Severity>,
    screen: Option<FeedbackScreen>,
    repeats: Option<Repeats>,
    details: String,
    wanted: String,
}

/// The Attach ticks: one per offered file, in order, and the settings box.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Ticks {
    files: Vec<bool>,
    settings: bool,
}

/// One of the balance form's groups of kinds: a single stop whose boxes
/// the arrow keys move between.
#[derive(Clone, Copy, Debug, Default)]
struct KindGroup {
    group: Group,
    /// A box Up or Down moved to, which takes focus when it is next drawn.
    pending_focus: Option<usize>,
}

/// What the player pressed that `game` works on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Asked {
    /// Send or "Try again": "Sending...".
    Send,
    /// "Save only": "Saving...".
    Save,
}

/// The four About choices, in the order of the form.
const ABOUT_KINDS: [FeedbackKind; 4] = [
    FeedbackKind::Bug,
    FeedbackKind::Crash,
    FeedbackKind::Net,
    FeedbackKind::Perf,
];
/// The index of "Not sure" among How bad's items.
const NOT_SURE_INDEX: usize = Severity::ALL.len();
/// The index of "Skip" among a rating row's items.
const SKIP_INDEX: usize = 5;
/// The rating rows in the order of the screen, as indexes into
/// `Ratings::NAMES`: Fun, Feel, Balance, Interface, Look, Performance.
const RATING_ROWS: [usize; 6] = [5, 1, 0, 2, 3, 4];

impl State {
    /// The screen as it opens (section 10.14), on "Your experience" with
    /// nothing answered. The problem form waits with nothing chosen, How
    /// bad "Not sure", How often "Not tried again" and Where set to
    /// `screen`. From the crash offer (`after_crash`) the screen opens on
    /// "Report a problem" with About "Crash or freeze" and Where
    /// "Somewhere else".
    pub(crate) fn opening(screen: FeedbackScreen, after_crash: bool) -> State {
        let (form, kind, screen) = if after_crash {
            (
                FeedbackForm::Problem,
                Some(FeedbackKind::Crash),
                FeedbackScreen::Other,
            )
        } else {
            (FeedbackForm::Experience, None, screen)
        };
        let problem = Problem {
            kind,
            severity: None,
            screen: Some(screen),
            repeats: Some(Repeats::NotTried),
            details: String::new(),
            wanted: String::new(),
        };
        let position = |found: Option<usize>| Group::starting_at(found.unwrap_or(0));
        State {
            form: Some(form),
            form_group: position(FeedbackForm::ALL.iter().position(|each| *each == form)),
            about: position(
                kind.and_then(|kind| ABOUT_KINDS.iter().position(|each| *each == kind)),
            ),
            how_bad: Group::starting_at(NOT_SURE_INDEX),
            place: position(FeedbackScreen::ALL.iter().position(|each| *each == screen)),
            how_often: position(
                Repeats::ALL
                    .iter()
                    .position(|each| *each == Repeats::NotTried),
            ),
            ratings: [Group::starting_at(SKIP_INDEX); 6],
            problem_opening: problem.clone(),
            problem,
            opened_over: Some(screen),
            ..State::default()
        }
    }

    /// The form shown.
    fn shown(&self) -> FeedbackForm {
        self.form.unwrap_or(FeedbackForm::Experience)
    }

    /// About and Where of the problem form as they stand.
    #[cfg(test)]
    pub(crate) fn about_and_where(&self) -> (Option<FeedbackKind>, Option<FeedbackScreen>) {
        (self.problem.kind, self.problem.screen)
    }

    /// The form shown.
    #[cfg(test)]
    pub(crate) fn form_shown(&self) -> FeedbackForm {
        self.shown()
    }

    /// Whether a form holds a choice or some text given since the screen
    /// opened, or a tick was changed: Cancel and Escape then ask first.
    fn has_answers(&self, offered: &[OfferedFile]) -> bool {
        let ticks_changed = self
            .ticks
            .as_ref()
            .is_some_and(|ticks| *ticks != starting_ticks(self.shown(), offered));
        self.experience != Experience::default()
            || self.balance != Balance::default()
            || self.problem != self.problem_opening
            || ticks_changed
    }

    /// The ticks as they stand: the player's once one was changed,
    /// otherwise those the form shown starts with (P60.4).
    fn ticks(&self, offered: &[OfferedFile]) -> Ticks {
        self.ticks
            .clone()
            .filter(|ticks| ticks.files.len() == offered.len())
            .unwrap_or_else(|| starting_ticks(self.shown(), offered))
    }

    /// Whether the form shown can be sent (section 10.14, "Not ready"): the
    /// experience form once one rating is given or one text is not empty,
    /// the balance form once one box is ticked or one text is not empty,
    /// the problem form once About is chosen.
    fn ready(&self) -> bool {
        let any_text = |texts: &[&String]| texts.iter().any(|text| !text.is_empty());
        match self.shown() {
            FeedbackForm::Experience => {
                let form = &self.experience;
                form.ratings != Ratings::default()
                    || any_text(&[&form.enjoyed, &form.frustrated, &form.details, &form.wanted])
            }
            FeedbackForm::Balance => {
                let form = &self.balance;
                form.too_strong.contains(&true)
                    || form.too_weak.contains(&true)
                    || any_text(&[&form.details, &form.wanted])
            }
            FeedbackForm::Problem => self.problem.kind.is_some(),
        }
    }

    /// What Send and "Save only" hand to `game`: the answers of the form
    /// shown, and the ticks. `None` while the form cannot be sent.
    fn answers_for_save(&self, offered: &[OfferedFile]) -> Option<FeedbackAnswers> {
        if !self.ready() {
            return None;
        }
        let ticks = self.ticks(offered);
        let opened_over = self.opened_over.unwrap_or(FeedbackScreen::Other);
        let blank = FeedbackAnswers {
            form: self.shown(),
            kind: FeedbackKind::Experience,
            severity: None,
            screen: opened_over,
            repeats: None,
            ratings: Ratings::default(),
            details: String::new(),
            wanted: String::new(),
            enjoyed: String::new(),
            frustrated: String::new(),
            too_strong: Vec::new(),
            too_weak: Vec::new(),
            attach: ticks.files,
            settings: ticks.settings,
        };
        let ticked = |boxes: &[bool; OFFERED_KINDS]| -> Vec<UnitKind> {
            offered_kinds()
                .into_iter()
                .zip(boxes)
                .filter_map(|(kind, ticked)| ticked.then_some(kind))
                .collect()
        };
        Some(match self.shown() {
            FeedbackForm::Experience => {
                let form = self.experience.clone();
                FeedbackAnswers {
                    ratings: form.ratings,
                    enjoyed: form.enjoyed,
                    frustrated: form.frustrated,
                    details: form.details,
                    wanted: form.wanted,
                    ..blank
                }
            }
            FeedbackForm::Balance => FeedbackAnswers {
                kind: FeedbackKind::Balance,
                too_strong: ticked(&self.balance.too_strong),
                too_weak: ticked(&self.balance.too_weak),
                details: self.balance.details.clone(),
                wanted: self.balance.wanted.clone(),
                ..blank
            },
            FeedbackForm::Problem => FeedbackAnswers {
                kind: self.problem.kind?,
                severity: self.problem.severity,
                screen: self.problem.screen.unwrap_or(FeedbackScreen::Other),
                repeats: self.problem.repeats,
                details: self.problem.details.clone(),
                wanted: self.problem.wanted.clone(),
                ..blank
            },
        })
    }
}

/// The ticks a form starts with (section 10.14, "Attach"). On the problem
/// form every box is ticked, except a diagnostics log that holds network
/// addresses (Q227). On the experience and balance forms the match file
/// and the settings box are ticked, and every log and mismatch report is
/// not (P60.4).
fn starting_ticks(form: FeedbackForm, offered: &[OfferedFile]) -> Ticks {
    let files = offered
        .iter()
        .map(|file| match form {
            FeedbackForm::Problem => !file.holds_addresses,
            FeedbackForm::Experience | FeedbackForm::Balance => file.kind == AttachmentType::Match,
        })
        .collect();
    Ticks {
        files,
        settings: true,
    }
}

/// How the bottom of the screen stands this frame (section 10.14,
/// "States").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage<'a> {
    /// Send, "Save only" and Cancel; the first two wait for an answer.
    Answering,
    /// "Sending..." or "Saving...": the three buttons disabled.
    Working(Asked),
    /// Sent: Done.
    Sent { file: &'a str },
    /// Not sent: "Try again", the two other ways to send it, and Done.
    NotSent { file: &'a str, bytes: u64 },
    /// Saved, but too large to send: Send, the two other ways, and Done;
    /// the answers can be changed.
    TooLarge { file: &'a str, bytes: u64 },
    /// Saved by "Save only": the two ways to send it, and Done.
    Saved { file: &'a str, bytes: u64 },
}

impl Stage<'_> {
    /// A number that differs between the stages, whatever they hold.
    fn tag(self) -> u8 {
        match self {
            Stage::Answering => 0,
            Stage::Working(_) => 1,
            Stage::Sent { .. } => 2,
            Stage::NotSent { .. } => 3,
            Stage::TooLarge { .. } => 4,
            Stage::Saved { .. } => 5,
        }
    }

    /// Whether the answers can be changed: while answering, and after a
    /// file too large to send (P60.5). Otherwise the form stays as it is
    /// until Done.
    fn editable(self) -> bool {
        matches!(self, Stage::Answering | Stage::TooLarge { .. })
    }
}

/// What the player asked this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Intent {
    Send,
    SaveOnly,
    TryAgain,
    Cancel,
    SendOnGitHub,
    SendMyself,
    Done,
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub(crate) fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    context.out.menu_open = true;
    let status = context.input.app.feedback;
    if state
        .asked
        .is_some_and(|(asked, _)| context.egui.cumulative_frame_nr() > asked)
        && !matches!(status.save, FeedbackSave::Idle)
    {
        state.asked = None;
    }
    let stage = match (state.asked, status.save) {
        (Some((_, asked)), _) => Stage::Working(asked),
        (None, FeedbackSave::Saving) => Stage::Working(Asked::Save),
        (None, FeedbackSave::Sending) => Stage::Working(Asked::Send),
        (None, FeedbackSave::Sent { file }) => Stage::Sent { file },
        (None, FeedbackSave::NotSent { file, bytes }) => Stage::NotSent { file, bytes },
        (None, FeedbackSave::TooLarge { file, bytes }) => Stage::TooLarge { file, bytes },
        (None, FeedbackSave::Saved { file, bytes }) => Stage::Saved { file, bytes },
        (None, FeedbackSave::Idle | FeedbackSave::NotSaved) => Stage::Answering,
    };
    if stage.tag() != state.stage_tag {
        state.stage_tag = stage.tag();
        state.focus_given = false;
    }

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
        // Escape is Cancel's key, and Done's once there is a file; while
        // sending or saving neither is enabled, and the press does nothing.
        match stage {
            Stage::Answering => intents.push(Intent::Cancel),
            Stage::Working(_) => {}
            _ => intents.push(Intent::Done),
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
    let frame = context.egui.cumulative_frame_nr();
    match intent {
        Intent::Send | Intent::SaveOnly => {
            if let Some(answers) = state.answers_for_save(offered) {
                let answers = Box::new(answers);
                let (request, asked) = if intent == Intent::Send {
                    (AppRequest::SendFeedback(answers), Asked::Send)
                } else {
                    (AppRequest::SaveFeedback(answers), Asked::Save)
                };
                context.out.requests.push(request);
                state.asked = Some((frame, asked));
            }
        }
        Intent::TryAgain => {
            context.out.requests.push(AppRequest::SendFeedbackAgain);
            state.asked = Some((frame, Asked::Send));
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

/// The colour of the kinds' shapes on the balance form: the local player's
/// team colour in a match, otherwise the first team entry's, as in the
/// Units guide.
fn icon_fill(context: &ScreenContext<'_, '_>) -> Color32 {
    let entry = match &context.input.view.place {
        Place::Match(in_match) => in_match
            .players
            .iter()
            .find(|player| player.slot == in_match.local_slot)
            .map_or(1, |player| player.colour),
        _ => 1,
    };
    (context.looks.team)(entry).map_or(colour(COLOURS.text), |row| colour(row.colour))
}

/// Draws the heading, the Form control, the form shown and the buttons, in
/// one column that scrolls.
fn draw(
    context: &mut ScreenContext<'_, '_>,
    state: &mut State,
    status: &FeedbackStatus<'_>,
    stage: Stage<'_>,
    intents: &mut Vec<Intent>,
) {
    let whole = context.ui.max_rect().shrink(PANEL_MARGIN_POINTS);
    let width = FORM_WIDTH_POINTS.min(whole.width());
    let column = Rect::from_min_size(
        egui::pos2(whole.center().x - width / 2.0, whole.top()),
        egui::vec2(width, whole.height()),
    );
    let looks = context.looks;
    let fill_colour = icon_fill(context);
    let intro = if status.can_send {
        &INTRO
    } else {
        &INTRO_NO_SERVICE
    };
    context
        .ui
        .scope_builder(UiBuilder::new().max_rect(column), |ui| {
            ui.heading(text(&HEADING));
            ui.label(text(intro));
            ui.add_space(ITEM_SPACING_POINTS);
            ScrollArea::vertical()
                .id_salt("feedback")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.add_enabled_ui(stage.editable(), |ui| {
                        draw_form_choice(ui, state);
                        match state.shown() {
                            FeedbackForm::Experience => draw_experience(ui, state),
                            FeedbackForm::Balance => draw_balance(ui, state, &looks, fill_colour),
                            FeedbackForm::Problem => draw_problem(ui, state),
                        }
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

/// Adds every item of a choice group in one row that wraps, `names[index]`
/// (`labels[index]` to the accessibility tree) and whether it is chosen;
/// returns the index chosen this frame by a click, Enter, Space or the
/// arrow keys.
fn choice_group(
    ui: &mut Ui,
    group: &mut Group,
    names: &[String],
    labels: &[String],
    chosen: Option<usize>,
) -> Option<usize> {
    let count = names.len();
    let before = group.current();
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        for (index, words) in names.iter().enumerate() {
            let response = group.item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                choice_item(ui, sense, words, &labels[index], chosen == Some(index))
            });
            if response.clicked() {
                picked = Some(index);
            }
        }
    });
    // The arrow keys move the current item, and choose it (section 10.14:
    // "arrow keys inside the group ... Chooses").
    if group.current() != before && ui.is_enabled() {
        picked = Some(group.current());
    }
    picked
}

/// One question answered with one of a list: the choice group of `names`,
/// one for each of `values` in the same order, with `answer` shown as the
/// chosen one and the player's pick put into it. `unsure` adds a last
/// choice that stands for no answer and is the chosen one while there is
/// none ("Not sure").
fn answer_group<T: Copy + PartialEq>(
    ui: &mut Ui,
    group: &mut Group,
    (names, values): (&[TextEntry], &[T]),
    answer: &mut Option<T>,
    unsure: Option<&TextEntry>,
) {
    let mut words: Vec<String> = names.iter().map(|name| text(name).to_string()).collect();
    words.extend(unsure.map(|name| text(name).to_string()));
    let held = answer.and_then(|answer| values.iter().position(|each| *each == answer));
    let chosen = if unsure.is_some() {
        Some(held.unwrap_or(values.len()))
    } else {
        held
    };
    if let Some(index) = choice_group(ui, group, &words, &words, chosen) {
        *answer = values.get(index).copied();
    }
}

/// The control "Form": the three forms, one group. Changing it shows the
/// other form's own answers.
fn draw_form_choice(ui: &mut Ui, state: &mut State) {
    group_label(ui, &FORM);
    let mut form = Some(state.shown());
    answer_group(
        ui,
        &mut state.form_group,
        (&FORM_NAMES, &FeedbackForm::ALL),
        &mut form,
        None,
    );
    state.form = form;
    ui.add_space(ITEM_SPACING_POINTS);
}

/// "Your experience": the six ratings and the four texts.
fn draw_experience(ui: &mut Ui, state: &mut State) {
    draw_ratings(ui, state);
    let width = ui.available_width();
    let form = &mut state.experience;
    let fields = [
        (
            &ENJOYED,
            &mut form.enjoyed,
            "feedback_enjoyed",
            SHORT_TEXT_LIMIT,
            3,
        ),
        (
            &FRUSTRATED,
            &mut form.frustrated,
            "feedback_frustrated",
            SHORT_TEXT_LIMIT,
            3,
        ),
        (
            &EXPERIENCE_DETAILS,
            &mut form.details,
            "feedback_experience_details",
            LONG_TEXT_LIMIT,
            5,
        ),
        (
            &EXPERIENCE_WANTED,
            &mut form.wanted,
            "feedback_experience_wanted",
            SHORT_TEXT_LIMIT,
            3,
        ),
    ];
    for (index, (label, value, id_salt, limit, rows)) in fields.into_iter().enumerate() {
        ui.add_space(ITEM_SPACING_POINTS);
        let label = group_label(ui, label);
        let count_from = limit - COUNT_BEFORE_LIMIT;
        text_field(
            ui,
            value,
            id_salt,
            label.id,
            width,
            (limit, count_from, rows),
        );
        if index == 0 {
            ui.label(small_muted(text(&NO_PERSONAL_DETAILS)));
        }
    }
}

/// The six ratings: a row each of 1 to 5 and Skip, between "poor" and
/// "great".
fn draw_ratings(ui: &mut Ui, state: &mut State) {
    group_label(ui, &RATINGS);
    let values = state.experience.ratings.values();
    for (row, &rating) in RATING_ROWS.iter().enumerate() {
        let row_name = text(&RATING_NAMES[rating]);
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
        let chosen = Some(values[rating].map_or(SKIP_INDEX, |value| usize::from(value) - 1));
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(RATING_NAME_POINTS, CONTROL_HEIGHT_POINTS),
                Sense::hover(),
            );
            ui.put(rect, egui::Label::new(row_name));
            ui.label(small_muted(text(&POOR)));
            picked = choice_group(ui, &mut state.ratings[row], &words, &labels, chosen);
        });
        if let Some(index) = picked {
            let value = (index < SKIP_INDEX).then(|| u8::try_from(index + 1).unwrap_or(5));
            state.experience.ratings.set(rating, value);
        }
    }
    ui.label(small_muted(format!(
        "1 {}, 5 {}",
        text(&POOR),
        text(&GREAT)
    )));
}

/// "Balance and units": the two groups of kinds and the two texts.
fn draw_balance(ui: &mut Ui, state: &mut State, looks: &Looks, fill_colour: Color32) {
    let [strong, weak] = &mut state.kinds;
    group_label(ui, &TOO_STRONG);
    kinds_group(
        ui,
        (looks, fill_colour),
        strong,
        &mut state.balance.too_strong,
        &TOO_STRONG_BOX,
    );
    ui.add_space(ITEM_SPACING_POINTS);
    group_label(ui, &TOO_WEAK);
    kinds_group(
        ui,
        (looks, fill_colour),
        weak,
        &mut state.balance.too_weak,
        &TOO_WEAK_BOX,
    );
    let width = ui.available_width();
    ui.add_space(ITEM_SPACING_POINTS);
    let label = group_label(ui, &BALANCE_DETAILS);
    text_field(
        ui,
        &mut state.balance.details,
        "feedback_balance_details",
        label.id,
        width,
        (LONG_TEXT_LIMIT, LONG_TEXT_LIMIT - COUNT_BEFORE_LIMIT, 5),
    );
    ui.label(small_muted(text(&NO_PERSONAL_DETAILS)));
    ui.add_space(ITEM_SPACING_POINTS);
    let label = group_label(ui, &BALANCE_WANTED);
    text_field(
        ui,
        &mut state.balance.wanted,
        "feedback_balance_wanted",
        label.id,
        width,
        (SHORT_TEXT_LIMIT, SHORT_TEXT_LIMIT - COUNT_BEFORE_LIMIT, 3),
    );
}

/// One group of the balance form: a check box per kind, in the order of
/// section 12.1, each with the kind's shape and name, in three columns.
/// The group is one stop: Left and Right move to the box before and after,
/// Up and Down to the one above and below, and Space, Enter or a click
/// ticks or unticks.
fn kinds_group(
    ui: &mut Ui,
    (looks, fill_colour): (&Looks, Color32),
    group: &mut KindGroup,
    ticked: &mut [bool; OFFERED_KINDS],
    box_name: &TextEntry,
) {
    let count = OFFERED_KINDS;
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - gap * (KIND_COLUMNS_WIDE - 1.0)) / KIND_COLUMNS_WIDE)
        .floor()
        .max(CONTROL_HEIGHT_POINTS);
    let mut focused = None;
    for row in offered_kinds().chunks(KIND_COLUMNS) {
        ui.horizontal(|ui| {
            for &kind in row {
                let index = kind as usize;
                let is_ticked = ticked[index];
                let label = fill(box_name, &[("KIND", kind_name(kind))]);
                let response =
                    group
                        .group
                        .item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                            kind_box(
                                ui,
                                sense,
                                (looks, fill_colour),
                                kind,
                                is_ticked,
                                &label,
                                width,
                            )
                        });
                if group.pending_focus == Some(index) {
                    response.request_focus();
                    group.pending_focus = None;
                }
                if response.clicked() {
                    ticked[index] = !is_ticked;
                }
                if index == group.group.current() && response.has_focus() {
                    focused = Some(response.id);
                }
            }
        });
    }
    // Up and Down, while the group's current box has focus: the group keeps
    // them from moving focus out of it, and moves by a row.
    let Some(id) = focused.filter(|_| ui.is_enabled()) else {
        return;
    };
    let ctx = ui.ctx();
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        ..EventFilter::default()
    };
    ctx.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    focus::hold_keys(ctx, &[Key::ArrowUp, Key::ArrowDown]);
    let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let current = group.group.current();
    let mut target = current;
    if take(Key::ArrowUp) && target >= KIND_COLUMNS {
        target -= KIND_COLUMNS;
    }
    if take(Key::ArrowDown) && target + KIND_COLUMNS < count {
        target += KIND_COLUMNS;
    }
    if target != current {
        group.group.set_current(target);
        group.pending_focus = Some(target);
        ctx.request_repaint();
    }
}

/// One kind's check box: the box, the kind's shape and its name. A check
/// box to the accessibility tree, named `label`.
fn kind_box(
    ui: &mut Ui,
    sense: Sense,
    (looks, fill_colour): (&Looks, Color32),
    kind: UnitKind,
    ticked: bool,
    label: &str,
    width: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, CONTROL_HEIGHT_POINTS), sense);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, ticked, label));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let painter = ui.painter();
        let middle = rect.center().y;
        let square = Rect::from_center_size(
            egui::pos2(rect.left() + KIND_BOX_POINTS / 2.0 + 2.0, middle),
            egui::Vec2::splat(KIND_BOX_POINTS),
        );
        painter.rect(
            square,
            CORNER_RADIUS_POINTS,
            visuals.bg_fill,
            visuals.fg_stroke,
            StrokeKind::Inside,
        );
        if ticked {
            let inner = square.shrink(4.0);
            painter.add(Shape::line(
                vec![
                    egui::pos2(inner.left(), inner.center().y),
                    egui::pos2(inner.center().x - 1.0, inner.bottom()),
                    egui::pos2(inner.right(), inner.top()),
                ],
                Stroke::new(2.0, visuals.fg_stroke.color),
            ));
        }
        let icon = Rect::from_center_size(
            egui::pos2(
                square.right() + ITEM_SPACING_POINTS + BODY_POINTS / 2.0,
                middle,
            ),
            egui::Vec2::splat(BODY_POINTS),
        );
        paint_kind_icon(painter, icon, &(looks.kind)(kind), fill_colour);
        painter.text(
            egui::pos2(icon.right() + ITEM_SPACING_POINTS, middle),
            Align2::LEFT_CENTER,
            kind_name(kind),
            font(&TextStyle::Body),
            visuals.text_color(),
        );
    }
    response
}

/// "Report a problem": About, How bad, Where, How often and the two texts.
fn draw_problem(ui: &mut Ui, state: &mut State) {
    let form = &mut state.problem;
    group_label(ui, &ABOUT);
    answer_group(
        ui,
        &mut state.about,
        (&KIND_NAMES, &ABOUT_KINDS),
        &mut form.kind,
        None,
    );
    ui.add_space(ITEM_SPACING_POINTS);

    group_label(ui, &HOW_BAD);
    answer_group(
        ui,
        &mut state.how_bad,
        (&SEVERITY_NAMES, &Severity::ALL),
        &mut form.severity,
        Some(&NOT_SURE),
    );
    ui.add_space(ITEM_SPACING_POINTS);

    group_label(ui, &WHERE);
    answer_group(
        ui,
        &mut state.place,
        (&SCREEN_NAMES, &FeedbackScreen::ALL),
        &mut form.screen,
        None,
    );
    ui.add_space(ITEM_SPACING_POINTS);

    group_label(ui, &HOW_OFTEN);
    answer_group(
        ui,
        &mut state.how_often,
        (&REPEATS_NAMES, &Repeats::ALL),
        &mut form.repeats,
        None,
    );

    let width = ui.available_width();
    ui.add_space(ITEM_SPACING_POINTS);
    let label = group_label(ui, &WHAT_HAPPENED);
    text_field(
        ui,
        &mut form.details,
        "feedback_details",
        label.id,
        width,
        (LONG_TEXT_LIMIT, PROBLEM_LONG_COUNT_FROM, 5),
    );
    ui.label(small_muted(text(&NO_PERSONAL_DETAILS)));
    ui.add_space(ITEM_SPACING_POINTS);
    let label = group_label(ui, &WHAT_EXPECTED);
    text_field(
        ui,
        &mut form.wanted,
        "feedback_wanted",
        label.id,
        width,
        (SHORT_TEXT_LIMIT, PROBLEM_SHORT_COUNT_FROM, 3),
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
        ui.label(small_muted(fill(
            &COUNT,
            &[("N", &count.to_string()), ("LIMIT", &limit.to_string())],
        )));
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

/// Attach: a box per offered file, then the settings box. The ticks are one
/// set, shared by the three forms; the first change of a tick fixes them
/// as they then stand (P60.4).
fn draw_attach(ui: &mut Ui, state: &mut State, offered: &[OfferedFile]) {
    ui.add_space(ITEM_SPACING_POINTS);
    group_label(ui, &ATTACH);
    if offered.is_empty() {
        ui.label(text(&NO_LOGS));
    }
    let before = state.ticks(offered);
    let mut ticks = before.clone();
    for (file, ticked) in offered.iter().zip(ticks.files.iter_mut()) {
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
    let response = ui.checkbox(&mut ticks.settings, text(&SETTINGS_BOX));
    focus::scroll_into_view(&response);
    if ticks != before {
        state.ticks = Some(ticks);
    }
}

/// The message line and the buttons of the stage (section 10.14,
/// "States").
fn draw_bottom(
    ui: &mut Ui,
    state: &mut State,
    status: &FeedbackStatus<'_>,
    stage: Stage<'_>,
    intents: &mut Vec<Intent>,
) {
    let file_words = |entry: &TextEntry, file: &str| fill(entry, &[("FILE", file)]);
    let mut first = None;
    match stage {
        Stage::Answering | Stage::Working(_) => {
            match stage {
                Stage::Working(Asked::Send) => {
                    ui.label(text(&SENDING));
                }
                Stage::Working(Asked::Save) => {
                    ui.label(text(&SAVING));
                }
                _ if status.save == FeedbackSave::NotSaved => alert_line(ui, text(&NOT_SAVED)),
                _ => {}
            }
            ui.add_space(ITEM_SPACING_POINTS);
            draw_answering_buttons(ui, state, status.can_send, stage, intents);
        }
        Stage::Sent { file } => {
            success_line(ui, &file_words(&SENT, file));
            ui.add_space(ITEM_SPACING_POINTS);
            first = Some(done_button(ui, intents));
        }
        Stage::NotSent { file, bytes } => {
            alert_line(ui, &file_words(&NOT_SENT, file));
            browser_line(ui, status);
            ui.add_space(ITEM_SPACING_POINTS);
            let again = ui.add(primary_button(text(&TRY_AGAIN)));
            focus::scroll_into_view(&again);
            if again.clicked() {
                intents.push(Intent::TryAgain);
            }
            draw_other_ways(ui, file, bytes, false, intents);
            done_button(ui, intents);
            first = Some(again);
        }
        Stage::TooLarge { file, bytes } => {
            alert_line(ui, &file_words(&TOO_LARGE_TO_SEND, file));
            browser_line(ui, status);
            ui.add_space(ITEM_SPACING_POINTS);
            let send = send_button(ui, state, &SEND, (true, true), Intent::Send, intents);
            draw_other_ways(ui, file, bytes, false, intents);
            done_button(ui, intents);
            first = Some(send);
        }
        Stage::Saved { file, bytes } => {
            if status.browser_failed {
                browser_line(ui, status);
            } else {
                ui.label(fill(&SAVED, &[("FILE", file), ("N", &kilobytes(bytes))]));
            }
            ui.add_space(ITEM_SPACING_POINTS);
            let way = draw_other_ways(ui, file, bytes, true, intents);
            done_button(ui, intents);
            first = Some(way);
        }
    }
    // Section 10.14: focus on Done once sent, on "Try again" when not sent,
    // on "Send on GitHub" once saved.
    if let Some(first) = first
        && !state.focus_given
    {
        first.request_focus();
        // The button stands under the form, which may reach below the
        // window.
        first.scroll_to_me(None);
        state.focus_given = true;
    }
}

/// "Could not open the browser.", when "Send on GitHub" could not start it.
fn browser_line(ui: &mut Ui, status: &FeedbackStatus<'_>) {
    if status.browser_failed {
        alert_line(ui, text(&BROWSER_FAILED));
    }
}

/// Send or a button like it: enabled when `enabled` and the form shown can
/// be sent; until it can, its tooltip says what is missing. `primary` draws
/// it as the screen's main button.
fn send_button(
    ui: &mut Ui,
    state: &State,
    name: &TextEntry,
    (enabled, primary): (bool, bool),
    intent: Intent,
    intents: &mut Vec<Intent>,
) -> Response {
    let ready = state.ready();
    let button = if primary {
        primary_button(text(name))
    } else {
        egui::Button::new(text(name))
    };
    let response = ui.add_enabled(enabled && ready, button);
    let response = if enabled && !ready {
        let missing = match state.shown() {
            FeedbackForm::Problem => &CHOOSE_FIRST,
            FeedbackForm::Experience | FeedbackForm::Balance => &ANSWER_FIRST,
        };
        focus::tooltip(response, text(missing))
    } else {
        response
    };
    focus::scroll_into_view(&response);
    if response.clicked() {
        intents.push(intent);
    }
    response
}

/// Send, "Save only" and Cancel, all off while the file is being sent or
/// saved. A build with no service address has no Send, and its other
/// button reads Save (P60.5).
fn draw_answering_buttons(
    ui: &mut Ui,
    state: &State,
    can_send: bool,
    stage: Stage<'_>,
    intents: &mut Vec<Intent>,
) {
    let answering = stage == Stage::Answering;
    ui.horizontal(|ui| {
        if can_send {
            send_button(ui, state, &SEND, (answering, true), Intent::Send, intents);
            send_button(
                ui,
                state,
                &SAVE_ONLY,
                (answering, false),
                Intent::SaveOnly,
                intents,
            );
        } else {
            send_button(
                ui,
                state,
                &SAVE,
                (answering, true),
                Intent::SaveOnly,
                intents,
            );
        }
        let cancel = ui.add_enabled(answering, egui::Button::new(text(&CANCEL)));
        focus::scroll_into_view(&cancel);
        if cancel.clicked() {
            intents.push(Intent::Cancel);
        }
    });
}

/// "Send on GitHub" and "Send it myself", each with its line. `primary`
/// draws the first as the screen's main button. Returns the first of them
/// that can be pressed.
fn draw_other_ways(
    ui: &mut Ui,
    saved_name: &str,
    bytes: u64,
    primary: bool,
    intents: &mut Vec<Intent>,
) -> Response {
    let fits = bytes <= GITHUB_FILE_LIMIT;
    let button = if primary {
        primary_button(text(&SEND_ON_GITHUB))
    } else {
        egui::Button::new(text(&SEND_ON_GITHUB))
    };
    let github = ui.add_enabled(fits, button);
    focus::scroll_into_view(&github);
    if github.clicked() {
        intents.push(Intent::SendOnGitHub);
    }
    let line = if fits {
        fill(&GITHUB_LINE, &[("FILE", saved_name)])
    } else {
        text(&TOO_LARGE).to_string()
    };
    ui.label(small_muted(line));
    let myself = ui.button(text(&SEND_MYSELF));
    focus::scroll_into_view(&myself);
    if myself.clicked() {
        intents.push(Intent::SendMyself);
    }
    ui.label(small_muted(text(&MYSELF_LINE)));
    ui.add_space(ITEM_SPACING_POINTS);
    if fits { github } else { myself }
}

/// Done.
fn done_button(ui: &mut Ui, intents: &mut Vec<Intent>) -> Response {
    let done = ui.button(text(&DONE));
    focus::scroll_into_view(&done);
    if done.clicked() {
        intents.push(Intent::Done);
    }
    done
}

/// A kind's name in English, as the address of a new issue lists the
/// balance form's kinds (section 13.10).
pub fn kind_label(kind: UnitKind) -> &'static str {
    crate::base::pieces::KIND_NAMES[kind as usize].english
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

texts! {
    /// The screen's part of the text table.
    pub(crate) const TEXT;

    /// The heading.
    pub(crate) const HEADING: TextEntry = entry("feedback.heading", "Feedback");
    /// The line under the heading.
    pub(crate) const INTRO: TextEntry = entry(
        "feedback.intro",
        "Send uploads your answers and the files you tick to the game's developers. Nothing is sent until you press Send.",
    );
    /// The line under the heading in a build with no service address
    /// (R18.16).
    pub(crate) const INTRO_NO_SERVICE: TextEntry = entry(
        "feedback.intro.no_service",
        "The game sends nothing. It saves a file, and you choose how to send it.",
    );
    /// The control that chooses the form.
    pub(crate) const FORM: TextEntry = entry("feedback.form", "Form");
    /// The three forms, in the order of `FeedbackForm::ALL`.
    pub(crate) const FORM_NAMES: [TextEntry; 3] = [
        entry("feedback.form.experience", "Your experience"),
        entry("feedback.form.balance", "Balance and units"),
        entry("feedback.form.problem", "Report a problem"),
    ];
    /// The heading of the experience form's ratings.
    pub(crate) const RATINGS: TextEntry = entry("feedback.ratings", "How was it? (optional)");
    /// The six ratings, in the order of `Ratings::NAMES`; the screen lists
    /// them Fun first.
    pub(crate) const RATING_NAMES: [TextEntry; 6] = [
        entry("feedback.rating.balance", "Balance"),
        entry("feedback.rating.feel", "Feel"),
        entry("feedback.rating.interface", "Interface"),
        entry("feedback.rating.look", "Look"),
        entry("feedback.rating.performance", "Performance"),
        entry("feedback.rating.fun", "Fun"),
    ];
    /// What a rating of 1 means.
    pub(crate) const POOR: TextEntry = entry("feedback.rating.poor", "Poor");
    /// What a rating of 5 means.
    pub(crate) const GREAT: TextEntry = entry("feedback.rating.great", "Great");
    /// A rating's last choice, written as `null`.
    pub(crate) const SKIP: TextEntry = entry("feedback.rating.skip", "Skip");
    /// The experience form's first text, written as `enjoyed`.
    pub const ENJOYED: TextEntry = entry("feedback.experience.enjoyed", "What did you enjoy?");
    /// The experience form's second text, written as `frustrated`.
    pub const FRUSTRATED: TextEntry = entry(
        "feedback.experience.frustrated",
        "What frustrated or confused you?",
    );
    /// The experience form's third text, written as `details`.
    pub const EXPERIENCE_DETAILS: TextEntry = entry(
        "feedback.experience.details",
        "Anything specific about the game, the interface, balance or bugs?",
    );
    /// The experience form's fourth text, written as `wanted`.
    pub const EXPERIENCE_WANTED: TextEntry = entry(
        "feedback.experience.wanted",
        "What would you like added or changed?",
    );
    /// The balance form's first group of kinds.
    pub(crate) const TOO_STRONG: TextEntry =
        entry("feedback.balance.too_strong", "Which units felt too strong?");
    /// The balance form's second group of kinds.
    pub(crate) const TOO_WEAK: TextEntry =
        entry("feedback.balance.too_weak", "Which units felt too weak?");
    /// The name of a box of the first group, for a screen reader and the
    /// tests: the two groups hold boxes of the same kinds. KIND is the
    /// kind's name.
    pub(crate) const TOO_STRONG_BOX: TextEntry =
        entry("feedback.balance.too_strong.box", "Too strong: KIND");
    /// The name of a box of the second group.
    pub(crate) const TOO_WEAK_BOX: TextEntry =
        entry("feedback.balance.too_weak.box", "Too weak: KIND");
    /// The balance form's first text, written as `details`.
    pub const BALANCE_DETAILS: TextEntry =
        entry("feedback.balance.details", "Why? Which matchups?");
    /// The balance form's second text, written as `wanted`.
    pub const BALANCE_WANTED: TextEntry =
        entry("feedback.balance.wanted", "What would you change?");
    /// About, on the problem form.
    pub(crate) const ABOUT: TextEntry = entry("feedback.about", "About");
    /// About's choices, in the order of the form: `BUG`, `CRASH`, `NET`,
    /// `PERF`.
    pub(crate) const KIND_NAMES: [TextEntry; 4] = [
        entry("feedback.kind.bug", "Bug"),
        entry("feedback.kind.crash", "Crash or freeze"),
        entry("feedback.kind.net", "Connection or results"),
        entry("feedback.kind.perf", "Slow or stuttering"),
    ];
    /// How bad.
    pub(crate) const HOW_BAD: TextEntry = entry("feedback.how_bad", "How bad");
    /// How bad's choices, in the order of `Severity::ALL`.
    pub(crate) const SEVERITY_NAMES: [TextEntry; 4] = [
        entry("feedback.severity.sev1", "Can't play"),
        entry("feedback.severity.sev2", "Wrong, but I can play"),
        entry("feedback.severity.sev3", "A problem with a way round"),
        entry("feedback.severity.sev4", "Only looks wrong"),
    ];
    /// How bad's last choice, written as `null`.
    pub(crate) const NOT_SURE: TextEntry = entry("feedback.severity.not_sure", "Not sure");
    /// Where.
    pub(crate) const WHERE: TextEntry = entry("feedback.where", "Where");
    /// Where's choices, in the order of `FeedbackScreen::ALL`.
    pub(crate) const SCREEN_NAMES: [TextEntry; 11] = [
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
    pub(crate) const HOW_OFTEN: TextEntry = entry("feedback.how_often", "How often");
    /// How often's choices, in the order of `Repeats::ALL`.
    pub(crate) const REPEATS_NAMES: [TextEntry; 4] = [
        entry("feedback.repeats.always", "Every time"),
        entry("feedback.repeats.sometimes", "Sometimes"),
        entry("feedback.repeats.once", "Once"),
        entry("feedback.repeats.not_tried", "Not tried again"),
    ];
    /// The problem form's first text, written as `details`.
    pub const WHAT_HAPPENED: TextEntry = entry("feedback.details.problem", "What happened");
    /// The problem form's second text, written as `wanted`.
    pub const WHAT_EXPECTED: TextEntry = entry("feedback.wanted.problem", "What you expected");
    /// The count of characters under a text, from near its limit on. N is the
    /// count and LIMIT the most the field takes.
    pub(crate) const COUNT: TextEntry = entry("feedback.count", "N of LIMIT characters");
    /// Under each form's first text.
    pub(crate) const NO_PERSONAL_DETAILS: TextEntry = entry(
        "feedback.no_personal_details",
        "Please write no names, addresses or other personal details.",
    );
    /// Attach.
    pub(crate) const ATTACH: TextEntry = entry("feedback.attach", "Attach");
    /// The kinds of the offered files, in the order of `AttachmentType`:
    /// events, diagnostics, match, report.
    pub(crate) const FILE_KINDS: [TextEntry; 4] = [
        entry("feedback.file.events", "Event log"),
        entry("feedback.file.diagnostics", "Diagnostics log"),
        entry("feedback.file.match", "Match file"),
        entry("feedback.file.report", "Mismatch report"),
    ];
    /// One offered file's box: its kind, its file name and its size in KB
    /// rounded up.
    pub(crate) const FILE_BOX: TextEntry = entry("feedback.file.box", "KIND: FILE (N KB)");
    /// The mark of a diagnostics log that holds network addresses.
    pub(crate) const HOLDS_ADDRESSES: TextEntry =
        entry("feedback.file.addresses", "Holds network addresses");
    /// The last box.
    pub(crate) const SETTINGS_BOX: TextEntry = entry("feedback.settings", "Settings (without your name)");
    /// With no file to offer.
    pub(crate) const NO_LOGS: TextEntry = entry("feedback.no_logs", "No logs to attach.");
    /// Send: saves the file and uploads it (R18.15).
    pub(crate) const SEND: TextEntry = entry("feedback.send", "Send");
    /// "Save only": saves the file and sends nothing.
    pub(crate) const SAVE_ONLY: TextEntry = entry("feedback.save_only", "Save only");
    /// What "Save only" reads in a build with no service address, which has
    /// no Send (P60.5).
    pub(crate) const SAVE: TextEntry = entry("feedback.save", "Save");
    /// The tooltip of Send and "Save only" while the experience or the
    /// balance form cannot be sent.
    pub(crate) const ANSWER_FIRST: TextEntry =
        entry("feedback.answer_first", "Answer at least one question first");
    /// Their tooltip while the problem form cannot be sent.
    pub(crate) const CHOOSE_FIRST: TextEntry =
        entry("feedback.choose_first", "Choose what this is about first");
    /// The message line while the file is saved and uploaded.
    pub(crate) const SENDING: TextEntry = entry("feedback.sending", "Sending...");
    /// The message line once sent. FILE is the file name only.
    pub(crate) const SENT: TextEntry = entry(
        "feedback.sent",
        "Sent. Thank you. A copy is saved as FILE.",
    );
    /// The message line when the upload failed. FILE is the file name only.
    pub(crate) const NOT_SENT: TextEntry = entry(
        "feedback.not_sent",
        "Could not send it. It is saved as FILE.",
    );
    /// Uploads the same file again.
    pub(crate) const TRY_AGAIN: TextEntry = entry("feedback.try_again", "Try again");
    /// The message line for a saved file over the upload limit. FILE is the
    /// file name only.
    pub(crate) const TOO_LARGE_TO_SEND: TextEntry = entry(
        "feedback.too_large_to_send",
        "Saved as FILE, but it is too large to send. Send it yourself, or untick a log and send again.",
    );
    /// The message line while "Save only" saves.
    pub(crate) const SAVING: TextEntry = entry("feedback.saving", "Saving...");
    /// The message line once "Save only" has saved. FILE is the file name
    /// only.
    pub(crate) const SAVED: TextEntry = entry(
        "feedback.saved",
        "Saved as FILE (N KB). How do you want to send it?",
    );
    /// The message line when the save failed.
    pub(crate) const NOT_SAVED: TextEntry = entry("feedback.not_saved", "The file could not be saved.");
    /// "Send on GitHub".
    pub(crate) const SEND_ON_GITHUB: TextEntry = entry("feedback.github", "Send on GitHub");
    /// The line of "Send on GitHub". FILE is the file name only.
    pub(crate) const GITHUB_LINE: TextEntry = entry(
        "feedback.github.line",
        "Opens a public page in your browser. Your GitHub name shows with what you post. Drag FILE into it.",
    );
    /// Why "Send on GitHub" is disabled for a file over 25 MB.
    pub(crate) const TOO_LARGE: TextEntry = entry(
        "feedback.github.too_large",
        "Too large for a GitHub issue. Send it yourself.",
    );
    /// "Send it myself".
    pub(crate) const SEND_MYSELF: TextEntry = entry("feedback.myself", "Send it myself");
    /// The line of "Send it myself".
    pub(crate) const MYSELF_LINE: TextEntry = entry(
        "feedback.myself.line",
        "Shows the file. Send it the way your build's instructions say, for example attached to an email or a message.",
    );
    /// Done.
    pub(crate) const DONE: TextEntry = entry("feedback.done", "Done");
    /// The message line when the browser could not be started.
    pub(crate) const BROWSER_FAILED: TextEntry =
        entry("feedback.browser_failed", "Could not open the browser.");
    /// Cancel or Escape after a choice or some text.
    pub(crate) const DISCARD_QUESTION: TextEntry =
        entry("feedback.discard.question", "Discard this feedback?");
    /// The question's action.
    pub(crate) const DISCARD: TextEntry = entry("feedback.discard", "Discard");
    /// The question's safe answer.
    pub(crate) const KEEP_EDITING: TextEntry = entry("feedback.keep_editing", "Keep editing");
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
}
