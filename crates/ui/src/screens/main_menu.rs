//! The main menu and the Join panel (SPECS.md sections 10.2 and 7.3).
//!
//! Hosting, joining and playing against the AI are commands to the session;
//! what they lead to (the lobby, or a failure) comes back in the view
//! (`OnlineView::hosting`, `joining` and `notice`). The clipboard, the
//! settings file and quitting are `game`'s, asked for with an `AppRequest`.

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_share;
#[cfg(test)]
mod tests_tutorial;

use egui::{
    Align, Area, Event, Frame, Id, Key, Layout, Order, Rect, RichText, ScrollArea, Ui, UiBuilder,
};
use protocol::event::JoinFailure;
use protocol::invite::parse_invite;
use session::Command;
use session::view::{HostingState, JoinState};

use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::controls::{alert_line, invite_font, invite_job, paint_underline, primary_button};
use crate::base::focus;
use crate::base::pieces::{
    CANCEL, MAX_NAME_CHARS, NUMBER, dialog_buttons, fill, kind_icon, question_over_screen,
    small_muted,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_HEIGHT_POINTS, HEADING_POINTS, ITEM_SPACING_POINTS,
    PANEL_MARGIN_POINTS, colour,
};
use crate::frame::AppRequest;

/// What the screen keeps from one frame to the next: whether the Join
/// panel is open and the text of its fields.
#[derive(Debug, Default)]
pub struct State {
    /// The Display name field's text.
    name: String,
    /// "Not now" took the tutorial's offer away: focus goes to Host match
    /// once the line is gone (section 10.2).
    focus_host: bool,
    /// The display name of the settings as the field last took it, so a
    /// change made elsewhere (the Settings screen) reaches the field.
    name_from_settings: Option<String>,
    /// The name last asked to be saved, so it is asked once.
    name_saved: Option<String>,
    /// The Join panel, while it is open.
    join: Option<JoinPanel>,
    /// The Invite code field's text, kept when the panel closes (section
    /// 7.3: after "Connection lost." "the Join panel keeps the invite").
    invite: String,
    /// The share prompt was answered (R22.2): it is not drawn again, also
    /// in the frame before `game` has taken the answer.
    share_answered: bool,
}

/// The Join panel while it is open.
#[derive(Debug, Default)]
struct JoinPanel {
    /// The control that opened it, which gets focus back when it closes.
    opener: Option<Id>,
    /// What the panel waits for from the clipboard, and since which frame.
    clipboard: Option<(ClipboardUse, u64)>,
    /// Where focus goes in the next frame.
    focus: Option<PanelFocus>,
    /// Whether Connect was pressed since the panel opened: only then are
    /// the session's "Connecting..." and failures this panel's.
    attempted: bool,
    /// Whether the field was edited since the last attempt: "Retry" goes
    /// back to "Connect" (section 10.2).
    edited: bool,
    /// The state of the attempt as last shown, to move focus when it
    /// changes.
    shown: Shown,
}

/// What a clipboard read is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ClipboardUse {
    /// The panel opened: a valid invite fills the field.
    Opening,
    /// Paste: whatever text it holds fills the field.
    Paste,
}

/// Where the panel puts focus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PanelFocus {
    Field,
    Connect,
    Cancel,
}

/// The state of an attempt as the panel shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Shown {
    #[default]
    Idle,
    Connecting,
    Failed,
}

/// The longest text the Invite code field takes: more than the longest
/// invite (R7.5: 3 characters and the base32 of 287 bytes, 463), so a
/// pasted text is cut only where it could not be an invite anyway.
const INVITE_FIELD_LIMIT: usize = 512;

/// The width of the column of buttons, in points.
const COLUMN_POINTS: f32 = 360.0;

/// The widest the Join panel grows, in points.
const PANEL_MAX_POINTS: f32 = 960.0;

/// The narrowest the Join panel is when it sits beside the buttons; in a
/// narrower window it is over them.
const PANEL_MIN_BESIDE_POINTS: f32 = 400.0;

/// The size of the title, a headline, in points: larger than a heading.
const TITLE_POINTS: f32 = HEADING_POINTS * 2.0;

/// The extra button of the debug tools (section 13.7). The debug screens are
/// in English only and not in the text table.
const SANDBOX: &str = "Sandbox";

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let joined = state
        .join
        .as_ref()
        .is_some_and(|panel| panel.shown == Shown::Connecting);
    if context.opened && joined {
        // Back from the lobby the panel's attempt led to: the panel is
        // closed, its text kept.
        state.join = None;
    }
    follow_settings_name(state, &context.input.settings.network.display_name);
    let asks = context.input.app.ask_share_matches && !state.share_answered;
    // The menu takes no input under the share prompt: the key or the click
    // that answers it does not clear the message line (section 10.2).
    if !asks {
        dismiss_notice_on_input(context);
    }
    if state.join.is_some() {
        take_clipboard(context, state);
    }

    let column = draw_menu(context, state);
    draw_version(context);
    draw_units_icon(context);

    if state.join.is_some() {
        context.out.menu_open = true;
        draw_join_panel(context, state, column);
    }
    if asks {
        draw_share_prompt(context, state);
    }
}

/// R22.2: the prompt that asks, when the game opens for the first time,
/// whether the player's finished matches may be sent to the game's
/// developers: a dialog over the menu with "Share matches" and "No thanks".
/// Focus starts on "No thanks", which Escape also answers, as in every
/// dialog (A179), so a key pressed to get on does not give consent. The
/// answer goes to `game`, which writes it to the settings file at once;
/// focus then goes back to where the menu started it.
fn draw_share_prompt(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    const NO: usize = 1;
    let id = Id::unique("main_menu_share_prompt");
    let buttons = [text(&SHARE_YES), text(&SHARE_NO)];
    let answer = question_over_screen(context, id, text(&SHARE_QUESTION), NO, |ui, opens| {
        ui.label(small_muted(text(&SHARE_NOTE)));
        ui.add_space(ITEM_SPACING_POINTS);
        dialog_buttons(ui, id, opens, &buttons, NO)
    });
    if let Some(pressed) = answer {
        state.share_answered = true;
        context.out.requests.push(AppRequest::AnswerShareMatches {
            share: pressed != NO,
        });
    }
}

/// The Display name field follows the settings while the player is not
/// changing it there.
fn follow_settings_name(state: &mut State, saved: &str) {
    if state.name_from_settings.as_deref() != Some(saved) {
        state.name = saved.to_string();
        state.name_from_settings = Some(saved.to_string());
    }
}

/// The message line under the title, if there is one (section 10.2).
fn notice(context: &ScreenContext<'_, '_>) -> Option<&'static TextEntry> {
    match context.input.view.online.notice {
        Some(JoinFailure::Closed) => Some(&NOTICE_CLOSED),
        Some(JoinFailure::Lost) => Some(&NOTICE_LOST),
        Some(other) => Some(failure_entry(other)),
        None => context
            .input
            .app
            .match_file_unreadable
            .then_some(&NOTICE_MATCH_FILE),
    }
}

/// Section 10.2: the message line is "cleared by the next key press or
/// click". The press or click still does what it does.
fn dismiss_notice_on_input(context: &mut ScreenContext<'_, '_>) {
    let online = context.input.view.online.notice.is_some();
    let file = context.input.app.match_file_unreadable;
    if !online && !file {
        return;
    }
    let pressed = context.egui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                Event::Key { pressed: true, .. } | Event::PointerButton { pressed: true, .. }
            )
        })
    });
    if pressed {
        if online {
            context.out.commands.push(Command::DismissNotice);
        }
        if file {
            context.out.requests.push(AppRequest::DismissNotice);
        }
    }
}

/// The text the clipboard handed over, used for what it was read for: when
/// the panel opened, a valid invite fills the field and focus goes to
/// Connect; for Paste, its text fills the field. It is untrusted text
/// (R5.5): control characters are left out and it is cut to the field's
/// limit.
fn take_clipboard(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let frame = context.egui.cumulative_frame_nr();
    let Some(panel) = state.join.as_mut() else {
        return;
    };
    let Some((purpose, asked_in)) = panel.clipboard else {
        return;
    };
    if frame <= asked_in {
        return;
    }
    let Some(clipboard) = context.input.app.clipboard else {
        return;
    };
    panel.clipboard = None;
    let cleaned: String = clipboard
        .chars()
        .filter(|c| !c.is_control())
        .take(INVITE_FIELD_LIMIT)
        .collect();
    match purpose {
        ClipboardUse::Opening => {
            if parse_invite(&cleaned).is_ok() {
                state.invite = cleaned.split_whitespace().collect();
                panel.focus = Some(PanelFocus::Connect);
            }
        }
        ClipboardUse::Paste => {
            state.invite = cleaned.trim().to_string();
            panel.edited = true;
        }
    }
}

/// The title, the message line, the buttons and the name field, in one
/// column that scrolls in a small window. Returns the column's rectangle.
fn draw_menu(context: &mut ScreenContext<'_, '_>, state: &mut State) -> Rect {
    let input = context.input;
    let online = &input.view.online;
    let notice = notice(context);
    let looks = context.looks;
    let mut commands = Vec::new();
    let mut requests = Vec::new();
    let mut open_join = None;
    let mut open_settings = false;
    let mut open_feedback = false;
    let mut open_crash_feedback = false;
    let mut open_sandbox = false;
    let mut open_replays = false;
    let mut start_tutorial = false;
    let offer = !input.settings.interface.tutorial_seen;
    let start_on_offer = offer && context.opened && focus::focused(context.egui).is_none();
    if start_on_offer {
        focus::start_on_nothing(context.egui);
    }
    let whole = context.ui.max_rect().shrink(PANEL_MARGIN_POINTS);
    let width = COLUMN_POINTS.min(whole.width());
    let mut column = whole;
    context
        .ui
        .scope_builder(UiBuilder::new().max_rect(whole), |ui| {
            ScrollArea::vertical()
                .id_salt("main_menu")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.horizontal_wrapped(|ui| {
                        // Every kind in one row, as wide as the column.
                        let kinds = sim::UnitKind::COUNT as f32;
                        let gap = (width - kinds * BODY_POINTS) / (kinds - 1.0);
                        let spacing = &mut ui.spacing_mut().item_spacing.x;
                        *spacing = spacing.min(gap.floor()).max(0.0);
                        for kind in sim::UnitKind::ALL {
                            kind_icon(ui, &looks, kind, colour(COLOURS.muted_text));
                        }
                    });
                    ui.label(RichText::new(text(&TITLE)).size(TITLE_POINTS));
                    if let Some(entry) = notice {
                        alert_line(ui, text(entry));
                    }
                    // Section 10.2 (Q230): a start that found the last run
                    // had not closed cleanly offers a report until the
                    // player leaves the main menu.
                    if input.app.crash_offer {
                        alert_line(ui, text(&CRASHED));
                        let offer = ui.button(text(&SEND_FEEDBACK));
                        focus::scroll_into_view(&offer);
                        if offer.clicked() {
                            open_crash_feedback = true;
                        }
                    }
                    // Section 10.2 (UI26): the tutorial is offered until
                    // it has been finished, left or declined, and the
                    // menu's focus starts on "Play the tutorial".
                    if offer {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(text(&TUTORIAL_OFFER));
                            let play = ui.button(text(&TUTORIAL_PLAY));
                            focus::scroll_into_view(&play);
                            if start_on_offer {
                                play.request_focus();
                            }
                            if play.clicked() {
                                start_tutorial = true;
                            }
                            let not_now = ui.button(text(&TUTORIAL_NOT_NOW));
                            focus::scroll_into_view(&not_now);
                            if not_now.clicked() {
                                requests.push(AppRequest::TutorialSeen);
                                state.focus_host = true;
                            }
                        });
                    }
                    ui.add_space(ITEM_SPACING_POINTS);
                    // A button of the column: as wide as the column, and
                    // brought into view when it takes focus.
                    let button = |ui: &mut Ui, enabled: bool, words: &str| {
                        let button = egui::Button::new(words.to_string())
                            .min_size(egui::vec2(width, CONTROL_HEIGHT_POINTS));
                        let response = ui.add_enabled(enabled, button);
                        focus::scroll_into_view(&response);
                        response
                    };
                    let host = |commands: &mut Vec<Command>| {
                        commands.push(remember(input.settings));
                        commands.push(Command::Host {
                            name: state.name.clone(),
                        });
                    };
                    let hosting = online.hosting;
                    let host_button = button(ui, hosting != HostingState::Starting, text(&HOST));
                    if host_button.clicked() {
                        host(&mut commands);
                    }
                    if !offer && std::mem::take(&mut state.focus_host) {
                        host_button.request_focus();
                    }
                    if hosting == HostingState::Failed {
                        alert_line(ui, text(&HOST_FAILED));
                        let retry = ui.button(text(&RETRY));
                        focus::scroll_into_view(&retry);
                        if retry.clicked() {
                            host(&mut commands);
                        }
                    }
                    let join = button(ui, true, text(&JOIN));
                    if join.clicked() {
                        open_join = Some(join.id);
                    }
                    if button(ui, true, text(&PLAY_AI)).clicked() {
                        commands.push(remember(input.settings));
                        commands.push(Command::PlayAgainstAi {
                            name: state.name.clone(),
                        });
                    }
                    if button(ui, true, text(&TUTORIAL)).clicked() {
                        start_tutorial = true;
                    }
                    open_replays = button(ui, true, text(&REPLAYS)).clicked();
                    open_settings = button(ui, true, text(&SETTINGS)).clicked();
                    open_feedback = button(ui, true, text(&SEND_FEEDBACK)).clicked();
                    if input.app.debug_tools {
                        open_sandbox = button(ui, true, SANDBOX).clicked();
                    }
                    if button(ui, true, text(&QUIT)).clicked() {
                        requests.push(AppRequest::Quit);
                    }
                    ui.add_space(ITEM_SPACING_POINTS * 2.0);
                    let label = ui.label(small_muted(text(&DISPLAY_NAME)));
                    let field = egui::TextEdit::singleline(&mut state.name)
                        .id_salt("main_menu_name")
                        .char_limit(MAX_NAME_CHARS)
                        .desired_width(width)
                        .show(ui)
                        .response
                        .response
                        .labelled_by(label.id);
                    focus::scroll_into_view(&field);
                    // Section 10.2: "Enter, or moving focus away, saves".
                    let unsaved = state.name_from_settings.as_deref() != Some(&state.name)
                        && state.name_saved.as_deref() != Some(&state.name);
                    if field.lost_focus() && unsaved {
                        state.name_saved = Some(state.name.clone());
                        requests.push(AppRequest::SaveDisplayName(state.name.clone()));
                    }
                    column =
                        Rect::from_min_size(whole.min, egui::vec2(width, ui.min_rect().height()));
                });
        });
    if start_tutorial {
        // Section 10.17: `game` starts the tutorial's match.
        requests.push(AppRequest::StartTutorial {
            name: state.name.clone(),
        });
    }
    context.out.commands.extend(commands);
    context.out.requests.extend(requests);
    if let Some(opener) = open_join {
        state.join = Some(JoinPanel {
            opener: Some(opener),
            clipboard: Some((ClipboardUse::Opening, context.egui.cumulative_frame_nr())),
            focus: Some(PanelFocus::Field),
            ..JoinPanel::default()
        });
        context.out.requests.push(AppRequest::ReadClipboard);
    }
    if open_replays {
        context.open(Screen::Replays);
    }
    if open_settings {
        context.open(Screen::Settings);
    }
    if open_crash_feedback {
        context.open_feedback_after_crash();
    }
    if open_feedback {
        context.open(Screen::Feedback);
    }
    if open_sandbox {
        context.open(Screen::Sandbox);
    }
    column
}

/// Section 12.11 (A142): hands the session the host's remembered match
/// settings from the settings file, before a lobby opens.
fn remember(settings: &settings::Settings) -> Command {
    Command::Remember(Box::new(super::lobby::remembered::remembered_settings(
        &settings.lobby,
    )))
}

/// The game version in the lower right corner, in small muted text.
fn draw_version(context: &mut ScreenContext<'_, '_>) {
    let words = fill(&VERSION, &[(NUMBER, context.input.app.game_version)]);
    let corner = context.ui.max_rect().shrink(PANEL_MARGIN_POINTS);
    let text = small_muted(words);
    let galley = egui::WidgetText::from(text.clone()).into_galley(
        context.ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Small,
    );
    let rect = Rect::from_min_max(corner.right_bottom() - galley.size(), corner.right_bottom());
    context.ui.put(rect, egui::Label::new(text));
}

/// Section 10.2: the Units icon in the top right corner, the last stop of
/// the Tab order, which opens the Units guide (section 10.15).
fn draw_units_icon(context: &mut ScreenContext<'_, '_>) {
    let rect = crate::screens::units::corner_rect(context.ui.max_rect());
    let pressed = context
        .ui
        .scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            crate::base::pieces::units_icon_button(ui, false)
        })
        .inner;
    if pressed.clicked() {
        context.open(Screen::Units);
    }
}

/// The words of a failure of section 7.3.
fn failure_entry(failure: JoinFailure) -> &'static TextEntry {
    match failure {
        JoinFailure::InvalidInvite => &FAILED_INVALID,
        JoinFailure::Unreachable => &FAILED_UNREACHABLE,
        JoinFailure::Version => &FAILED_VERSION,
        JoinFailure::Full => &FAILED_FULL,
        JoinFailure::Started => &FAILED_STARTED,
        JoinFailure::Closed => &NOTICE_CLOSED,
        JoinFailure::Lost => &NOTICE_LOST,
    }
}

/// The message of a failure, with the two versions in the version message:
/// the host's, or "another version" when it gave none or one that is not
/// at most 32 bytes of printable ASCII (section 7.3).
pub(crate) fn failure_text(failure: JoinFailure, host_version: Option<&str>, ours: &str) -> String {
    let entry = failure_entry(failure);
    if failure != JoinFailure::Version {
        return text(entry).to_string();
    }
    let host = host_version
        .filter(|version| {
            version.len() <= 32
                && version
                    .bytes()
                    .all(|byte| byte.is_ascii_graphic() || byte == b' ')
        })
        .unwrap_or_else(|| text(&ANOTHER_VERSION));
    fill(entry, &[("X", host), ("Y", ours)])
}

/// The Join panel (section 10.2), over the screen beside the buttons, or
/// over them in a narrow window. Tab stays inside it; Escape is Cancel.
fn draw_join_panel(context: &mut ScreenContext<'_, '_>, state: &mut State, column: Rect) {
    let ctx = context.egui.clone();
    let online = &context.input.view.online;
    let window = context.ui.max_rect();
    let Some(panel) = state.join.as_mut() else {
        return;
    };
    let joining = if panel.attempted {
        online.joining
    } else {
        JoinState::Idle
    };
    let shown = follow_join(panel, joining);
    let (left, top, width) = join_panel_place(window, column);
    let escape = focus::take_escape(&ctx);
    let id = Id::unique("main_menu_join_panel");
    let mut connect = false;
    let mut cancel = escape;
    let mut paste = false;
    egui::Modal::new(id)
        .area(
            Area::new(id)
                .kind(egui::UiKind::Modal)
                .order(Order::Foreground)
                .fixed_pos(egui::pos2(left, top))
                .interactable(true),
        )
        .backdrop_color(egui::Color32::TRANSPARENT)
        .frame(Frame::window(&ctx.global_style()))
        .show(&ctx, |ui| {
            ui.set_width(width - PANEL_MARGIN_POINTS * 2.0);
            ui.heading(text(&JOIN_TITLE));
            let wanted = panel.focus;
            if shown == Shown::Connecting {
                ui.label(text(&CONNECTING));
                let cancel_button = ui.button(text(&CANCEL));
                if wanted.is_some() {
                    give_focus(&mut panel.focus, &cancel_button);
                }
                cancel |= cancel_button.clicked();
                return;
            }
            let label = ui.label(small_muted(text(&INVITE_CODE)));
            let paste_width = crate::base::controls::button_width(ui, text(&PASTE));
            let field_width = (ui.available_width() - paste_width - ITEM_SPACING_POINTS)
                .max(CONTROL_HEIGHT_POINTS);
            let (field, paste_button) = ui
                .horizontal_top(|ui| {
                    let field = invite_field(ui, &mut state.invite, field_width, label.id);
                    let paste_button = ui.button(text(&PASTE));
                    (field, paste_button)
                })
                .inner;
            if field.changed() {
                panel.edited = true;
            }
            if field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                connect = true;
            }
            paste = paste_button.clicked();
            ui.add_space(ITEM_SPACING_POINTS);
            if let JoinState::Failed {
                failure,
                host_version,
            } = joining
            {
                let message = failure_text(failure, host_version, context.input.app.game_version);
                alert_line(ui, &message);
            }
            ui.add_space(ITEM_SPACING_POINTS);
            let retry = matches!(
                joining,
                JoinState::Failed {
                    failure: JoinFailure::Unreachable,
                    ..
                }
            ) && !panel.edited;
            let words = if retry { text(&RETRY) } else { text(&CONNECT) };
            let (connect_button, cancel_button) = ui
                .with_layout(Layout::left_to_right(Align::Center), |ui| {
                    (ui.add(primary_button(words)), ui.button(text(&CANCEL)))
                })
                .inner;
            match wanted {
                Some(PanelFocus::Field) => give_focus(&mut panel.focus, &field),
                Some(PanelFocus::Connect) => give_focus(&mut panel.focus, &connect_button),
                Some(PanelFocus::Cancel) => give_focus(&mut panel.focus, &cancel_button),
                None => {}
            }
            connect |= connect_button.clicked();
            cancel |= cancel_button.clicked();
        });

    if cancel {
        if shown == Shown::Connecting {
            context.out.commands.push(Command::CancelJoin);
        }
        let opener = panel.opener;
        state.join = None;
        focus::restore(&ctx, opener);
        return;
    }
    if paste {
        panel.clipboard = Some((ClipboardUse::Paste, ctx.cumulative_frame_nr()));
        context.out.requests.push(AppRequest::ReadClipboard);
    }
    if connect {
        panel.attempted = true;
        panel.edited = false;
        panel.shown = Shown::Idle;
        context.out.commands.push(Command::Join {
            invite: state.invite.clone(),
            name: state.name.clone(),
        });
    }
}

/// What the Join panel shows for `joining`, noted in the panel. When that
/// changes, focus goes where the player acts next: Cancel while connecting,
/// Connect (it reads "Retry") after a host that could not be reached, the
/// field after any other failure.
fn follow_join(panel: &mut JoinPanel, joining: JoinState) -> Shown {
    let shown = match joining {
        JoinState::Idle => Shown::Idle,
        JoinState::Connecting => Shown::Connecting,
        JoinState::Failed { .. } => Shown::Failed,
    };
    if shown != panel.shown {
        panel.focus = match (shown, joining) {
            (Shown::Connecting, _) => Some(PanelFocus::Cancel),
            (
                Shown::Failed,
                JoinState::Failed {
                    failure: JoinFailure::Unreachable,
                    ..
                },
            ) => Some(PanelFocus::Connect),
            (Shown::Failed, _) => Some(PanelFocus::Field),
            _ => panel.focus,
        };
        panel.shown = shown;
    }
    shown
}

/// Where the Join panel stands in `window`, as its left edge, its top and
/// its width: beside the buttons' `column` when there is room, over them in
/// a narrow window (section 10.2).
fn join_panel_place(window: Rect, column: Rect) -> (f32, f32, f32) {
    let beside = column.right() + PANEL_MARGIN_POINTS * 2.0;
    let room_beside = window.right() - PANEL_MARGIN_POINTS - beside;
    let (left, width) = if room_beside >= PANEL_MIN_BESIDE_POINTS {
        (beside, room_beside.min(PANEL_MAX_POINTS))
    } else {
        let width = window.width() - PANEL_MARGIN_POINTS * 2.0;
        (window.left() + PANEL_MARGIN_POINTS, width)
    };
    let top = (window.top() + window.height() * 0.15).min(column.top() + TITLE_POINTS * 2.0);
    (left, top, width)
}

/// The invite code's field, `width` wide and named by the label `label`:
/// the code in the accent colour over an underline, on two lines when it
/// does not fit one.
fn invite_field(ui: &mut Ui, invite: &mut String, width: f32, label: Id) -> egui::Response {
    let wraps = fits_two_lines(ui, invite, width);
    let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, wrap: f32| {
        let job = if wraps {
            invite_job(buffer.as_str(), wrap)
        } else {
            invite_job(buffer.as_str(), f32::INFINITY)
        };
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let field = egui::TextEdit::singleline(invite)
        .id_salt("main_menu_invite")
        .font(invite_font())
        .text_color(colour(COLOURS.accent))
        .frame(Frame::NONE)
        .clip_text(!wraps)
        .char_limit(INVITE_FIELD_LIMIT)
        .desired_width(width)
        .layouter(&mut layouter)
        .show(ui)
        .response
        .response
        .labelled_by(label);
    paint_underline(ui.painter(), field.rect);
    field
}

/// Moves focus to `target` and keeps asking until it has it: a panel
/// that has just opened takes focus a frame later.
fn give_focus(wanted: &mut Option<PanelFocus>, target: &egui::Response) {
    if target.has_focus() {
        *wanted = None;
    } else {
        target.request_focus();
    }
}

/// Whether the code fits the field in two lines (section 10.2: it "wraps
/// onto a second line where it does not fit"). A longer text, such as an
/// invite with a long relay address, is shown on one line that scrolls
/// sideways, so the panel keeps every control in view (section 10.13).
fn fits_two_lines(ui: &Ui, code: &str, width: f32) -> bool {
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(invite_job(code, width)));
    galley.rows.len() <= 2
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// The title.
    pub(crate) const TITLE: TextEntry = entry("main_menu.title", "Mech Game Dev");
    /// Host match.
    pub(crate) const HOST: TextEntry = entry("main_menu.host", "Host match");
    /// Join match.
    pub(crate) const JOIN: TextEntry = entry("main_menu.join", "Join match");
    /// Play against the AI.
    pub(crate) const PLAY_AI: TextEntry = entry("main_menu.play_ai", "Play against the AI");
    /// Tutorial (section 10.17).
    pub(crate) const TUTORIAL: TextEntry = entry("main_menu.tutorial", "Tutorial");
    /// Section 10.2 (UI26): the line that offers the tutorial until it has
    /// been finished, left or declined.
    pub(crate) const TUTORIAL_OFFER: TextEntry = entry(
        "main_menu.tutorial.offer",
        "New here? The tutorial takes about five minutes.",
    );
    /// The offer's first button.
    pub(crate) const TUTORIAL_PLAY: TextEntry =
        entry("main_menu.tutorial.play", "Play the tutorial");
    /// The offer's second button.
    pub(crate) const TUTORIAL_NOT_NOW: TextEntry =
        entry("main_menu.tutorial.not_now", "Not now");
    /// Replays (section 10.16).
    pub(crate) const REPLAYS: TextEntry = entry("main_menu.replays", "Replays");
    /// Settings.
    pub(crate) const SETTINGS: TextEntry = entry("main_menu.settings", "Settings");
    /// Send feedback (section 10.14), also after the crash line.
    pub(crate) const SEND_FEEDBACK: TextEntry = entry("main_menu.send_feedback", "Send feedback");
    /// Section 10.2 (Q230): the line at a start that found the last run had not
    /// closed cleanly.
    pub(crate) const CRASHED: TextEntry = entry(
        "main_menu.crashed",
        "The game closed unexpectedly last time.",
    );
    /// R22.2: the prompt at the game's first start.
    pub(crate) const SHARE_QUESTION: TextEntry = entry(
        "main_menu.share.question",
        "Share your finished matches with the game's developers, for improving and balancing the game?",
    );
    /// The prompt's small text: what is sent, and where the setting is.
    pub(crate) const SHARE_NOTE: TextEntry = entry(
        "main_menu.share.note",
        "A match is sent with the display names of the players who share, and without chat. You can change this in Settings, under Network.",
    );
    /// The prompt's yes.
    pub(crate) const SHARE_YES: TextEntry = entry("main_menu.share.yes", "Share matches");
    /// The prompt's no.
    pub(crate) const SHARE_NO: TextEntry = entry("main_menu.share.no", "No thanks");
    /// Quit.
    pub(crate) const QUIT: TextEntry = entry("main_menu.quit", "Quit");
    /// The game version in a corner.
    pub(crate) const VERSION: TextEntry = entry("main_menu.version", "Version N");
    /// The Display name field's label.
    pub(crate) const DISPLAY_NAME: TextEntry = entry("main_menu.display_name", "Display name");
    /// "Hosting failed", under Host match.
    pub(crate) const HOST_FAILED: TextEntry = entry(
        "main_menu.host_failed",
        "Could not start a session. Check your connection.",
    );
    /// Retry: under Host match after hosting failed, and Connect after the host
    /// could not be reached.
    pub(crate) const RETRY: TextEntry = entry("main_menu.retry", "Retry");
    /// The message line: "The host closed the lobby.".
    pub(crate) const NOTICE_CLOSED: TextEntry =
        entry("main_menu.notice.closed", "The host closed the lobby.");
    /// The message line: "Connection lost.".
    pub(crate) const NOTICE_LOST: TextEntry = entry("main_menu.notice.lost", "Connection lost.");
    /// The message line: a match file could not be read.
    pub(crate) const NOTICE_MATCH_FILE: TextEntry = entry(
        "main_menu.notice.match_file",
        "That match file could not be read.",
    );
    /// The Join panel's heading.
    pub(crate) const JOIN_TITLE: TextEntry = entry("main_menu.join.title", "Join match");
    /// The Join panel's field label.
    pub(crate) const INVITE_CODE: TextEntry = entry("main_menu.join.invite_code", "Invite code");
    /// The Join panel's Paste.
    pub(crate) const PASTE: TextEntry = entry("main_menu.join.paste", "Paste");
    /// The Join panel's Connect.
    pub(crate) const CONNECT: TextEntry = entry("main_menu.join.connect", "Connect");
    /// The Join panel while connecting.
    pub(crate) const CONNECTING: TextEntry = entry("main_menu.join.connecting", "Connecting...");
    /// Section 7.3: the text is not a valid invite.
    pub(crate) const FAILED_INVALID: TextEntry = entry(
        "main_menu.join.invalid",
        "That code is not valid. Check that you copied all of it.",
    );
    /// Section 7.3: no connection or no `Welcome` within 20 s.
    pub(crate) const FAILED_UNREACHABLE: TextEntry = entry(
        "main_menu.join.unreachable",
        "Could not reach the host. They may have closed the game.",
    );
    /// Section 7.3: `Refuse` 1, or a protocol version difference. X is the
    /// host's version and Y this game's.
    pub(crate) const FAILED_VERSION: TextEntry = entry(
        "main_menu.join.version",
        "The host is on version X and you are on version Y. Both players need the same version.",
    );
    /// Section 7.3: what stands for X when the host gave no version.
    pub(crate) const ANOTHER_VERSION: TextEntry =
        entry("main_menu.join.another_version", "another version");
    /// Section 7.3: `Refuse` 2.
    pub(crate) const FAILED_FULL: TextEntry = entry("main_menu.join.full", "That match is full.");
    /// Section 7.3: `Refuse` 3.
    pub(crate) const FAILED_STARTED: TextEntry =
        entry("main_menu.join.started", "That match has already started.");
}
