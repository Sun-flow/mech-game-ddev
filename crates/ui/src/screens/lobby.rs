//! The Lobby (SPECS.md section 10.3).
//!
//! The lobby is the host's (section 7.3): every change here is a command,
//! and what the seats, the settings and Start look like comes back in the
//! view (`LobbyView`). In an online lobby the router docks chat on the right
//! and the lobby lays out in the space left of it.

pub mod remembered;
#[cfg(test)]
mod tests;

use egui::accesskit::Role;
use egui::{
    Align2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo,
};
use protocol::message::{
    AiLevel, BANS_PER_PLAYER_CHOICES, BUILD_TIMER_NO_LIMIT, BUILD_TIMERS_S, GOLD_PER_ROUND_CHOICES,
    LONGEST_BATTLE_CHOICES_S, MAX_STARTING_LP, MatchSettings, PACKS_PER_ROUND_CHOICES,
    POINTS_TO_WIN_CHOICES, STARTING_GOLD_CHOICES, STARTING_LP_CHOICES, SeatKind, WALLS_OFF,
    WALLS_RANDOM,
};
use session::Command;
use session::StartBlocked;
use session::view::{LobbyView, Place, PlayMode, scores_points};
use settings::TeamPatterns;
use sim::{LayoutId, Slot, WallLayoutId};

use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::controls::{
    Choice, ListAsked, OpenList, Step, button_width, invite_job, paint_padlock, paint_tick,
    paint_underline, step_choice, stepper, stepper_with_list, success_line,
};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    Answer, Looks, MAX_NAME_CHARS, NAME, NUMBER, TEAM_NAMES, confirmation_dialog, display_name,
    fill, paint_entry_swatch, small_muted, team_swatch, text_width, thousands,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, OUTLINE_POINTS,
    PANEL_MARGIN_POINTS, SMALL_POINTS, colour, font,
};
use crate::frame::AppRequest;

/// What the screen keeps from one frame to the next: what is open and where
/// focus is.
#[derive(Debug, Default)]
pub struct State {
    /// The row of team entries, a group: arrow keys move, Enter picks.
    colours: Group,
    /// Leave was pressed and waits for its confirmation.
    confirm_leave: bool,
    /// The invite Copy last put on the clipboard, so "Copied to clipboard"
    /// shows beside it. Nothing is copied before Copy is pressed (treemom's
    /// answer on section 7.3).
    copied: Option<String>,
    /// What is open in the match settings: the fold "More settings", the
    /// Custom life points (A142), a list of values (A224).
    more: More,
    /// The field of the player's own name (section 10.3, A190).
    own_name: OwnName,
}

/// The text field in the player's own seat, which changes their display
/// name (section 10.3, A190).
#[derive(Debug, Default)]
struct OwnName {
    /// The field's text.
    text: String,
    /// The seat's name as the field last took it: the field follows the
    /// seat while it has no focus.
    seen: Option<String>,
    /// The field had focus last frame: its text is the player's.
    editing: bool,
    /// The name last sent and the seat's name it was sent over, so a name
    /// is sent once: losing focus can be reported in more than one frame.
    sent: Option<(String, String)>,
}

/// The fold "More settings", for this player only, the field of the Custom
/// starting life points, and the open list of a setting's values.
#[derive(Debug, Default)]
struct More {
    /// Whether the fold is open; closed when the lobby opens.
    open: bool,
    /// The list of a setting's values that is open (A224).
    list: Option<OpenList>,
    /// The host chose Custom while the life points are still one of the
    /// three choices.
    custom: bool,
    /// The text of the Custom number field while it is edited.
    custom_text: String,
    /// The Custom number field had focus last frame: its text is the
    /// player's, not the life points'.
    editing: bool,
}

/// The width of a match setting's label, in points.
const SETTING_LABEL_POINTS: f32 = 200.0;

/// The width of a match setting's control, in points.
const SETTING_CONTROL_POINTS: f32 = 260.0;

/// The widest the lobby's column grows, in points.
const COLUMN_MAX_POINTS: f32 = 1040.0;

/// The size of a team entry's swatch in the row of entries, in points.
const ENTRY_SWATCH_POINTS: f32 = 40.0;

/// The widest a team entry of the row is, in points.
const ENTRY_MAX_POINTS: f32 = 96.0;

/// The width at which the match settings stand beside the seat list
/// (section 16.8, Q275); in a narrower space they go below it.
const SIDE_BY_SIDE_POINTS: f32 = 720.0;

/// Section 16.8, Mode: the layouts the lobby offers, in the order the
/// setting steps through them (section 16.1).
const MODES: [LayoutId; 3] = [LayoutId::Duel, LayoutId::Ffa4, LayoutId::Rr8];

/// Section 10.3 with R16.1 and section 16.8, Terrain walls: the values of
/// the `walls` setting in the order the lobby offers them on `layout`: Off,
/// Random, then the wall layouts that layout allows, in ascending number
/// ("Terrain walls lists only the wall layouts of the chosen mode").
pub(crate) fn walls_order(layout: LayoutId) -> Vec<u8> {
    let allowed = sim::data::layout(layout).walls_allowed;
    [WALLS_OFF, WALLS_RANDOM]
        .into_iter()
        .chain(allowed.iter().map(|WallLayoutId(number)| *number))
        .collect()
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let Place::Lobby(lobby) = &context.input.view.place else {
        return;
    };
    let local = local_seat(lobby);
    if context.opened {
        state.confirm_leave = false;
        state.more = More::default();
        state.own_name = OwnName::default();
        if let Some(seat) = local {
            state
                .colours
                .set_current(usize::from(seat.colour.clamp(1, 8)) - 1);
        }
    }
    let opened = context.opened;
    if opened {
        // treemom's answer on section 10.3: focus starts on Ready, as in
        // the approved mockup, not on the first control.
        focus::start_on_nothing(context.ui.ctx());
    }

    let mut commands = Vec::new();
    let mut leave = false;
    let mut open_settings = false;
    let invite = shown_invite(context, lobby);
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    // The space the router leaves: in an online lobby chat is docked on the
    // right (section 10.3), and the lobby lays out left of it.
    let whole = context
        .ui
        .available_rect_before_wrap()
        .shrink(PANEL_MARGIN_POINTS);
    context
        .ui
        .scope_builder(egui::UiBuilder::new().max_rect(whole), |ui| {
            ScrollArea::vertical()
                .id_salt("lobby")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(whole.width().min(COLUMN_MAX_POINTS));
                    ui.horizontal(|ui| {
                        let button = ui.button(text(&LEAVE));
                        focus::scroll_into_view(&button);
                        leave |= button.clicked();
                        ui.add_space(ITEM_SPACING_POINTS * 2.0);
                        ui.heading(text(&TITLE));
                    });
                    if let Some(invite) = invite
                        && invite_block(ui, invite, state.copied.as_deref() == Some(invite))
                    {
                        context_copy(&mut commands, invite);
                    }
                    ui.add_space(ITEM_SPACING_POINTS);
                    // Section 16.8 (Q275): the seats are one list in seat
                    // order, with the match settings beside it where there
                    // is room, and below it where there is not.
                    let width = ui.available_width();
                    if width >= SIDE_BY_SIDE_POINTS {
                        let spacing = ITEM_SPACING_POINTS * 3.0;
                        let seats_width = (width - spacing) * 0.55;
                        let settings_width = width - spacing - seats_width;
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(seats_width);
                                seat_list(
                                    ui,
                                    &looks,
                                    weight,
                                    lobby,
                                    &mut state.own_name,
                                    &mut commands,
                                );
                            });
                            ui.add_space(spacing);
                            ui.vertical(|ui| {
                                ui.set_width(settings_width);
                                match_settings(ui, lobby, true, &mut state.more, &mut commands);
                            });
                        });
                    } else {
                        seat_list(
                            ui,
                            &looks,
                            weight,
                            lobby,
                            &mut state.own_name,
                            &mut commands,
                        );
                        ui.add_space(ITEM_SPACING_POINTS);
                        match_settings(ui, lobby, false, &mut state.more, &mut commands);
                    }
                    ui.add_space(ITEM_SPACING_POINTS);
                    ui.heading(text(&TEAM));
                    team_entries(ui, &looks, weight, lobby, &mut state.colours, &mut commands);
                    ui.add_space(ITEM_SPACING_POINTS);
                    bottom_row(ui, lobby, opened, &mut commands, &mut open_settings);
                });
        });

    for command in commands {
        match command {
            Pushed::Command(command) => context.out.commands.push(command),
            Pushed::Request(request) => context.out.requests.push(request),
            Pushed::Copy(invite) => {
                state.copied = Some(invite.clone());
                context
                    .out
                    .requests
                    .push(AppRequest::CopyToClipboard(invite));
            }
        }
    }
    if open_settings {
        context.open(Screen::Settings);
    }
    if leave {
        state.confirm_leave = true;
    }
    if state.confirm_leave {
        let question = if is_host(lobby) && lobby.mode == PlayMode::Online {
            &CONFIRM_CLOSE
        } else {
            &CONFIRM_LEAVE
        };
        // A confirmation (section 10.10): the action, then Cancel, with
        // focus on Cancel and Escape as Cancel.
        match confirmation_dialog(context, "lobby_leave", text(question), text(&LEAVE)) {
            Answer::Confirmed => {
                state.confirm_leave = false;
                context.out.commands.push(Command::Leave);
            }
            Answer::Cancelled => state.confirm_leave = false,
            Answer::Waiting => {}
        }
    } else if focus::take_escape(context.egui) {
        // Section 10.3: Escape is Leave, which then asks.
        state.confirm_leave = true;
    }
}

/// What a frame of the lobby asks for, gathered while it draws.
enum Pushed {
    Command(Command),
    Copy(String),
    Request(AppRequest),
}

/// Pushes a copy of the invite.
fn context_copy(pushed: &mut Vec<Pushed>, invite: &str) {
    pushed.push(Pushed::Copy(invite.to_string()));
}

/// The seat of the local player.
fn local_seat<'v>(lobby: &'v LobbyView<'_>) -> Option<&'v protocol::message::Seat> {
    lobby
        .lobby
        .seats
        .iter()
        .find(|seat| seat.slot == lobby.local_slot.0)
}

/// Whether the local player is the host: slot 0 (section 7.3).
fn is_host(lobby: &LobbyView<'_>) -> bool {
    lobby.local_slot == Slot(0)
}

/// The invite the lobby shows: the host's, online only (section 10.3).
fn shown_invite<'v>(context: &ScreenContext<'_, 'v>, lobby: &LobbyView<'_>) -> Option<&'v str> {
    let online = lobby.mode == PlayMode::Online && is_host(lobby);
    context.input.view.online.invite.filter(|_| online)
}

/// The invite code with Copy and "Share this code" (section 10.3). Returns
/// whether Copy was pressed.
fn invite_block(ui: &mut Ui, invite: &str, copied: bool) -> bool {
    ui.label(small_muted(text(&INVITE_CODE)));
    let width = ui.available_width();
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(invite_job(invite, width)));
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, invite));
    if ui.is_rect_visible(rect) {
        ui.painter()
            .galley(rect.min, galley, colour(COLOURS.accent));
        paint_underline(ui.painter(), rect);
    }
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    ui.label(small_muted(text(&SHARE)));
    ui.horizontal(|ui| {
        let copy = ui.button(text(&COPY));
        focus::scroll_into_view(&copy);
        if copied {
            success_line(ui, text(&COPIED));
        }
        copy.clicked()
    })
    .inner
}

/// The heading and one row per seat, in seat order: as many seats as the
/// mode has (section 16.8).
fn seat_list(
    ui: &mut Ui,
    looks: &Looks,
    weight: TeamPatterns,
    lobby: &LobbyView<'_>,
    own_name: &mut OwnName,
    pushed: &mut Vec<Pushed>,
) {
    ui.heading(text(&PLAYERS));
    for seat in &lobby.lobby.seats {
        if let Some(command) = seat_row(ui, looks, weight, lobby, seat, own_name, pushed) {
            pushed.push(Pushed::Command(command));
        }
    }
}

/// The widest the field of the player's own name is, in points.
const OWN_NAME_POINTS: f32 = 220.0;

/// Section 10.3 (A190): the player's own name as a text field. It holds
/// the seat's name and follows it while it has no focus; Enter, or moving
/// focus away, sends what was typed if it differs from the seat's name, and
/// asks for it to be saved in the settings file as the main menu's field
/// does (section 10.2).
fn own_name_field(
    ui: &mut Ui,
    seat: &protocol::message::Seat,
    own: &mut OwnName,
    pushed: &mut Vec<Pushed>,
) {
    let slot = Slot(seat.slot);
    let shown = display_name(&seat.name, slot);
    if !own.editing && own.seen.as_deref() != Some(&shown) {
        own.text.clone_from(&shown);
        own.seen = Some(shown.clone());
    }
    // Escape in the field puts the seat's name back and sends nothing; the
    // press is taken, so it does not ask to leave the lobby. egui takes
    // focus from a field on Escape before the frame.
    let cancelled = own.editing && focus::take_escape(ui.ctx());
    if cancelled {
        own.text.clone_from(&shown);
    }
    let width = OWN_NAME_POINTS.min(ui.available_width() * 0.5);
    let field = egui::TextEdit::singleline(&mut own.text)
        .id_salt("lobby_own_name")
        .char_limit(MAX_NAME_CHARS)
        .desired_width(width)
        .show(ui)
        .response
        .response;
    // The seat row has no room for a label of its own, so the field is
    // named for a screen reader and the checks of R11.8 here.
    ui.ctx().accesskit_node_builder(field.id, |node| {
        node.set_label(text(&OWN_NAME));
    });
    let field = field.on_hover_text(text(&OWN_NAME));
    focus::scroll_into_view(&field);
    own.editing = field.has_focus();
    if field.lost_focus() && !cancelled {
        let typed = own.text.trim().to_string();
        // What the lobby will show: an empty name is "Player" and the
        // seat's number (section 7.3).
        let cleaned = display_name(&typed, slot);
        own.text.clone_from(&cleaned);
        // The field keeps what was typed until the seat's name changes.
        own.seen = Some(shown.clone());
        let sending = (cleaned.clone(), shown.clone());
        if cleaned != shown && own.sent.as_ref() != Some(&sending) {
            own.sent = Some(sending);
            pushed.push(Pushed::Command(Command::SetName(typed.clone())));
            pushed.push(Pushed::Request(AppRequest::SaveDisplayName(typed)));
        }
    }
}

/// Whether the local player is the host of an online lobby, who adds and
/// removes AI seats (R16.9). Against the AI every other seat is an AI
/// already (section 16.4).
fn hosts_online(lobby: &LobbyView<'_>) -> bool {
    is_host(lobby) && lobby.mode == PlayMode::Online
}

/// Whether the local player owns the lobby: the host, or the player against
/// the AI (section 4.4). The owner changes the level of each AI seat
/// (R19.2).
fn owns(lobby: &LobbyView<'_>) -> bool {
    is_host(lobby) || lobby.mode == PlayMode::AgainstAi
}

/// R19.1: the levels a lobby offers, in the order the control goes round.
const AI_LEVELS: [AiLevel; 3] = [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard];

/// The width of the control of an AI seat's level, in points.
const AI_LEVEL_POINTS: f32 = 150.0;

/// The least width at which the control stands on the seat's own line, in
/// points: its two arrows and the longest level name. With less room after
/// the name it goes on a line of its own under the seat (section 10.3).
const AI_LEVEL_LEAST_POINTS: f32 = 120.0;

/// The name of a level as the lobby shows it; `None` for the random
/// builder, which no lobby offers (R19.1) and no seat of a lobby holds.
fn level_text(level: AiLevel) -> Option<&'static TextEntry> {
    match level {
        AiLevel::Easy => Some(&AI_LEVEL_NAMES[0]),
        AiLevel::Medium => Some(&AI_LEVEL_NAMES[1]),
        AiLevel::Hard => Some(&AI_LEVEL_NAMES[2]),
        AiLevel::Random => None,
    }
}

/// Section 10.3 (R19.2): the level of an AI seat, after its name. For the
/// owner of the lobby it is a value control like a match setting's, named
/// "Level of" and the AI's name: Left and Right or a click go round Easy,
/// Medium, Hard. Everyone else reads it as text. A change goes to the
/// session, and to the settings file as the level a new AI seat starts
/// at.
fn ai_level(
    ui: &mut Ui,
    lobby: &LobbyView<'_>,
    seat: &protocol::message::Seat,
    pushed: &mut Vec<Pushed>,
    width: f32,
) {
    let Some(shown) = level_text(seat.level) else {
        return;
    };
    if !owns(lobby) {
        ui.label(small_muted(text(shown)));
        return;
    }
    let slot = Slot(seat.slot);
    let label = fill(&AI_LEVEL, &[(NAME, &display_name(&seat.name, slot))]);
    let (response, step) = stepper(ui, &label, None, text(shown), true, width);
    response.on_hover_text(label);
    if let Some(step) = step {
        let level = cycle(&AI_LEVELS, seat.level, step);
        pushed.push(Pushed::Command(Command::SetAiLevel { slot, level }));
        if let Some(level) = remembered::file_level(level) {
            pushed.push(Pushed::Request(AppRequest::RememberAiLevel(level)));
        }
    }
}

/// The width the right end of a seat's line takes, in points: the host's
/// Remove on an AI seat, and READY with its tick or "...", each with the
/// space before it. The level control of an AI seat must end before it.
fn seat_end_width(ui: &Ui, lobby: &LobbyView<'_>, seat: &protocol::message::Seat) -> f32 {
    let gap = ui.spacing().item_spacing.x;
    let mut width = 0.0;
    if seat.kind == SeatKind::Ai && hosts_online(lobby) {
        width += button_width(ui, text(&REMOVE_AI)) + ITEM_SPACING_POINTS + 2.0 * gap;
    }
    let body = font(&TextStyle::Body);
    width += if seat.ready {
        text_width(ui, text(&READY_MARK), body) + 16.0 + 2.0 * gap
    } else {
        text_width(ui, text(&NOT_READY_MARK), body) + gap
    };
    width
}

/// One seat of the seat list: its number, the team swatch, the name, "host"
/// on seat 0 of an online lobby or "AI" and the seat's level after an AI's
/// made-up name (R19.2), READY or "...", and the host's "Add AI" on an empty
/// seat or "Remove" on an AI's (sections 10.3 and 16.8). Returns the command
/// a button asked for.
fn seat_row(
    ui: &mut Ui,
    looks: &Looks,
    weight: TeamPatterns,
    lobby: &LobbyView<'_>,
    seat: &protocol::message::Seat,
    own_name: &mut OwnName,
    pushed: &mut Vec<Pushed>,
) -> Option<Command> {
    let slot = Slot(seat.slot);
    let mut asked = None;
    // The owner's level control, when the seat's own line has no room for
    // it between the name and the line's right end.
    let mut level_below = false;
    egui::Frame::new()
        .fill(colour(COLOURS.panel))
        .corner_radius(CORNER_RADIUS_POINTS)
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(fill(
                        &SEAT,
                        &[(NUMBER, &(u32::from(seat.slot) + 1).to_string())],
                    ))
                    .size(SMALL_POINTS)
                    .color(colour(COLOURS.muted_text)),
                );
                match seat.kind {
                    SeatKind::Empty => {
                        team_swatch(ui, looks, 0, weight);
                        ui.label(
                            RichText::new(text(&EMPTY_SEAT)).color(colour(COLOURS.muted_text)),
                        );
                        if hosts_online(lobby) {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let add = ui.button(text(&ADD_AI));
                                    focus::scroll_into_view(&add);
                                    if add.clicked() {
                                        asked = Some(Command::AddAi { slot });
                                    }
                                },
                            );
                        }
                        return;
                    }
                    // Section 16.4: an AI has a made-up name and reads "AI"
                    // after it, where a person's seat reads "host" (Q285,
                    // A136).
                    SeatKind::Ai => {
                        team_swatch(ui, looks, seat.colour, weight);
                        ui.label(display_name(&seat.name, slot));
                        ui.label(small_muted(text(&AI_MARK)));
                        let room = ui.available_width()
                            - seat_end_width(ui, lobby, seat)
                            - ui.spacing().item_spacing.x;
                        if !owns(lobby) || room >= AI_LEVEL_LEAST_POINTS {
                            ai_level(ui, lobby, seat, pushed, room.min(AI_LEVEL_POINTS));
                        } else {
                            level_below = true;
                        }
                    }
                    SeatKind::Person => {
                        team_swatch(ui, looks, seat.colour, weight);
                        if slot == lobby.local_slot {
                            own_name_field(ui, seat, own_name, pushed);
                        } else {
                            ui.label(display_name(&seat.name, slot));
                        }
                    }
                }
                if seat.slot == 0 && lobby.mode == PlayMode::Online {
                    ui.label(small_muted(text(&HOST)));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if seat.kind == SeatKind::Ai && hosts_online(lobby) {
                        let remove = ui.button(text(&REMOVE_AI));
                        focus::scroll_into_view(&remove);
                        if remove.clicked() {
                            asked = Some(Command::RemoveAi { slot });
                        }
                        ui.add_space(ITEM_SPACING_POINTS);
                    }
                    if seat.ready {
                        ui.label(RichText::new(text(&READY_MARK)).color(colour(COLOURS.success)));
                        let (rect, _) =
                            ui.allocate_exact_size(egui::Vec2::splat(16.0), Sense::hover());
                        paint_tick(ui.painter(), rect, colour(COLOURS.success));
                    } else {
                        ui.label(
                            RichText::new(text(&NOT_READY_MARK)).color(colour(COLOURS.muted_text)),
                        );
                    }
                });
            });
            if level_below {
                ui.horizontal(|ui| {
                    let width = AI_LEVEL_POINTS.min(ui.available_width());
                    ai_level(ui, lobby, seat, pushed, width);
                });
            }
        });
    asked
}

/// The layout of the lobby, when it is one of section 16.1's.
fn lobby_layout(lobby: &LobbyView<'_>) -> Option<LayoutId> {
    LayoutId::from_number(lobby.lobby.layout)
}

/// Section 16.8, Mode: the layout one step from the lobby's that can be
/// chosen now (section 16.5), stepping over those that cannot; `None` when
/// none but the lobby's own can.
fn stepped_mode(lobby: &LobbyView<'_>, step: Step) -> Option<LayoutId> {
    let current = lobby_layout(lobby);
    let start = MODES
        .iter()
        .position(|&mode| Some(mode) == current)
        .unwrap_or(0);
    let mut index = start;
    for _ in 1..MODES.len() {
        index = step_choice(index, MODES.len(), step);
        let mode = MODES[index];
        if Some(mode) != current && lobby.can_choose_layout(mode) {
            return Some(mode);
        }
    }
    None
}

/// The name of a layout as the Mode setting shows it (section 16.1).
fn mode_text(layout: Option<LayoutId>) -> &'static TextEntry {
    match layout {
        Some(LayoutId::Ffa4) => &MODE_NAMES[1],
        Some(LayoutId::Rr8) => &MODE_NAMES[2],
        // The layout `test-8` is in no lobby but the tests' (section
        // 16.5).
        Some(LayoutId::Duel | LayoutId::Test8) | None => &MODE_NAMES[0],
    }
}

/// The match settings (section 10.3): the host edits them, Left and Right or
/// Space change one, and each change goes to every player at once; the
/// others see the host's values, disabled. Mode comes first (section
/// 16.8); whoever owns the lobby chooses it, the player against the AI too
/// (section 16.4). Mode, Build timer, Terrain walls and Draft/ban stand in
/// the list, the rest under the fold "More settings" (A142). `stacked` puts
/// each label above its control, for the column beside the seat list.
fn match_settings(
    ui: &mut Ui,
    lobby: &LobbyView<'_>,
    stacked: bool,
    more: &mut More,
    pushed: &mut Vec<Pushed>,
) {
    ui.heading(text(&MATCH_SETTINGS));
    let host = is_host(lobby);
    let settings = lobby.lobby.settings;
    let mut changed = None;
    let layout = lobby_layout(lobby);
    let owns = host || lobby.mode == PlayMode::AgainstAi;
    let modes = MODES.map(|mode| Choice {
        words: text(mode_text(Some(mode))),
        enabled: Some(mode) == layout || lobby.can_choose_layout(mode),
    });
    let mode_index = MODES.iter().position(|&mode| Some(mode) == layout);
    let values = (modes.as_slice(), mode_index.unwrap_or(0));
    let mode = match listed_row(ui, &MODE, values, owns, stacked, &mut more.list) {
        Some(ListAsked::Step(step)) => stepped_mode(lobby, step),
        Some(ListAsked::Value(index)) => MODES.get(index).copied(),
        None => None,
    };
    if let Some(mode) = mode {
        pushed.push(Pushed::Command(Command::SetLayout(mode)));
    }
    let timer = time_text(settings.build_timer_s);
    if let Some(step) = setting_row(ui, &BUILD_TIMER, &timer, host, stacked) {
        changed = Some(MatchSettings {
            build_timer_s: cycle(&BUILD_TIMERS_S, settings.build_timer_s, step),
            ..settings
        });
    }
    let order = layout.map_or_else(|| vec![WALLS_OFF, WALLS_RANDOM], walls_order);
    let walls_index = order
        .iter()
        .position(|&walls| walls == settings.walls)
        .unwrap_or(0);
    let walls: Vec<_> = order
        .iter()
        .map(|&walls| Choice {
            words: text(walls_text(walls)),
            enabled: true,
        })
        .collect();
    let values = (walls.as_slice(), walls_index);
    if let Some(asked) = listed_row(ui, &WALLS, values, host, stacked, &mut more.list) {
        let index = match asked {
            ListAsked::Step(step) => step_choice(walls_index, order.len(), step),
            ListAsked::Value(index) => index,
        };
        changed = Some(MatchSettings {
            walls: order.get(index).copied().unwrap_or(WALLS_OFF),
            ..settings
        });
    }
    if setting_row(ui, &DRAFT_BAN, on_off(settings.draft_ban), host, stacked).is_some() {
        changed = Some(MatchSettings {
            draft_ban: !settings.draft_ban,
            ..settings
        });
    }
    let shown = Shown {
        points: layout.is_some_and(scores_points),
        bans: settings.draft_ban,
    };
    // The summary wraps inside the column instead of running past it
    // (section 10.13; vs-3).
    let header = egui::CollapsingHeader::new(more_heading(&settings, shown))
        .id_salt("lobby_more_settings")
        .wrap_mode(egui::TextWrapMode::Wrap)
        .open(Some(more.open))
        .show(ui, |ui| {
            if let Some(more_changed) = more_settings(ui, settings, shown, host, stacked, more) {
                changed = Some(more_changed);
            }
        });
    focus::scroll_into_view(&header.header_response);
    if header.header_response.clicked() {
        more.open = !more.open;
    }
    if let Some(settings) = changed {
        pushed.push(Pushed::Command(Command::SetMatchSettings(settings)));
    }
}

/// Which settings of the fold the lobby shows besides those always there.
#[derive(Clone, Copy)]
struct Shown {
    /// Points to win, in place of the starting life points: a free-for-all.
    points: bool,
    /// Bans per player: Draft/ban is on.
    bans: bool,
}

/// The settings under the fold, in the order of section 10.3. Returns the
/// settings as the host changed them.
fn more_settings(
    ui: &mut Ui,
    settings: MatchSettings,
    shown: Shown,
    host: bool,
    stacked: bool,
    more: &mut More,
) -> Option<MatchSettings> {
    let mut changed = None;
    let last = if settings.last_player_timer {
        time_text(60)
    } else {
        text(&OFF).to_string()
    };
    if setting_row(ui, &LAST_PLAYER_TIMER, &last, host, stacked).is_some() {
        changed = Some(MatchSettings {
            last_player_timer: !settings.last_player_timer,
            ..settings
        });
    }
    if shown.points {
        let points = thousands(i64::from(settings.points_to_win));
        if let Some(step) = setting_row(ui, &POINTS_TO_WIN, &points, host, stacked) {
            changed = Some(MatchSettings {
                points_to_win: cycle(&POINTS_TO_WIN_CHOICES, settings.points_to_win, step),
                ..settings
            });
        }
    } else if let Some(lp) = starting_lp(ui, settings.starting_lp, host, stacked, more) {
        changed = Some(MatchSettings {
            starting_lp: lp,
            ..settings
        });
    }
    if shown.bans {
        let bans = settings.bans_per_player.to_string();
        if let Some(step) = setting_row(ui, &BANS_PER_PLAYER, &bans, host, stacked) {
            changed = Some(MatchSettings {
                bans_per_player: cycle(&BANS_PER_PLAYER_CHOICES, settings.bans_per_player, step),
                ..settings
            });
        }
    }
    let gold = gold_text(settings.gold_per_round);
    if let Some(step) = setting_row(ui, &GOLD_PER_ROUND, &gold, host, stacked) {
        changed = Some(MatchSettings {
            gold_per_round: cycle(&GOLD_PER_ROUND_CHOICES, settings.gold_per_round, step),
            ..settings
        });
    }
    let starting_gold = settings.starting_gold.to_string();
    if let Some(step) = setting_row(ui, &STARTING_GOLD, &starting_gold, host, stacked) {
        changed = Some(MatchSettings {
            starting_gold: cycle(&STARTING_GOLD_CHOICES, settings.starting_gold, step),
            ..settings
        });
    }
    let packs = settings.packs_per_round.to_string();
    if let Some(step) = setting_row(ui, &PACKS_PER_ROUND, &packs, host, stacked) {
        changed = Some(MatchSettings {
            packs_per_round: cycle(&PACKS_PER_ROUND_CHOICES, settings.packs_per_round, step),
            ..settings
        });
    }
    let longest = time_text(settings.longest_battle_s);
    if let Some(step) = setting_row(ui, &LONGEST_BATTLE, &longest, host, stacked) {
        changed = Some(MatchSettings {
            longest_battle_s: cycle(&LONGEST_BATTLE_CHOICES_S, settings.longest_battle_s, step),
            ..settings
        });
    }
    let cards = on_off(settings.cards);
    if setting_row(ui, &REINFORCEMENT_CARDS, cards, host, stacked).is_some() {
        changed = Some(MatchSettings {
            cards: !settings.cards,
            ..settings
        });
    }
    changed
}

/// Starting life points: 1,500, 3,000, 5,000 or Custom, with Custom's
/// number field, which takes 1 to 10,000 and clamps anything outside.
/// Returns the life points the host chose.
fn starting_lp(ui: &mut Ui, lp: u16, host: bool, stacked: bool, more: &mut More) -> Option<u16> {
    let custom_index = STARTING_LP_CHOICES.len();
    let index = STARTING_LP_CHOICES
        .iter()
        .position(|&choice| choice == lp)
        .filter(|_| !more.custom)
        .unwrap_or(custom_index);
    let value = match STARTING_LP_CHOICES.get(index) {
        Some(&choice) => thousands(i64::from(choice)),
        None => text(&CUSTOM).to_string(),
    };
    let mut chosen = None;
    if let Some(step) = setting_row(ui, &STARTING_LP, &value, host, stacked) {
        let next = step_choice(index, custom_index + 1, step);
        match STARTING_LP_CHOICES.get(next) {
            Some(&choice) => {
                more.custom = false;
                chosen = Some(choice);
            }
            None => {
                // Nothing is sent until a number is typed; the next frame
                // shows Custom and its field.
                more.custom = true;
                ui.ctx().request_repaint();
            }
        }
    }
    let is_custom = more.custom || !STARTING_LP_CHOICES.contains(&lp);
    if !is_custom {
        return chosen;
    }
    if !more.editing {
        more.custom_text = lp.to_string();
    }
    let field = ui
        .horizontal(|ui| {
            let label = ui.label(small_muted(text(&CUSTOM_LP)));
            ui.add_enabled(
                host,
                egui::TextEdit::singleline(&mut more.custom_text)
                    .id_salt("lobby_custom_lp")
                    .char_limit(6)
                    .desired_width(SETTING_LABEL_POINTS / 2.0),
            )
            .labelled_by(label.id)
        })
        .inner;
    focus::scroll_into_view(&field);
    more.editing = field.has_focus();
    more.custom_text
        .retain(|character| character.is_ascii_digit());
    if field.lost_focus() {
        // Section 10.3: a value outside 1 to 10,000 is clamped to it;
        // nothing typed keeps the value.
        if let Ok(typed) = more.custom_text.parse::<u32>() {
            let clamped = typed.clamp(1, u32::from(MAX_STARTING_LP));
            let clamped = u16::try_from(clamped).unwrap_or(MAX_STARTING_LP);
            more.custom_text = clamped.to_string();
            if clamped != lp {
                chosen = Some(clamped);
            }
        } else {
            more.custom_text = lp.to_string();
        }
    }
    chosen
}

/// The heading of the fold: "More settings", and after it the settings in
/// it that differ from where an online lobby starts (section 10.3).
fn more_heading(settings: &MatchSettings, shown: Shown) -> String {
    let start = MatchSettings::online_start();
    let mut differs: Vec<(&TextEntry, String)> = Vec::new();
    if settings.last_player_timer != start.last_player_timer {
        differs.push((&LAST_PLAYER_TIMER, time_text(60)));
    }
    if shown.points && settings.points_to_win != start.points_to_win {
        differs.push((&POINTS_TO_WIN, thousands(i64::from(settings.points_to_win))));
    }
    if !shown.points && settings.starting_lp != start.starting_lp {
        differs.push((&STARTING_LP, thousands(i64::from(settings.starting_lp))));
    }
    if shown.bans && settings.bans_per_player != start.bans_per_player {
        differs.push((&BANS_PER_PLAYER, settings.bans_per_player.to_string()));
    }
    if settings.gold_per_round != start.gold_per_round {
        differs.push((&GOLD_PER_ROUND, gold_text(settings.gold_per_round)));
    }
    if settings.starting_gold != start.starting_gold {
        differs.push((&STARTING_GOLD, settings.starting_gold.to_string()));
    }
    if settings.packs_per_round != start.packs_per_round {
        differs.push((&PACKS_PER_ROUND, settings.packs_per_round.to_string()));
    }
    if settings.longest_battle_s != start.longest_battle_s {
        differs.push((&LONGEST_BATTLE, time_text(settings.longest_battle_s)));
    }
    if settings.cards != start.cards {
        differs.push((&REINFORCEMENT_CARDS, on_off(settings.cards).to_string()));
    }
    if differs.is_empty() {
        return text(&MORE_SETTINGS).to_string();
    }
    let list = differs
        .into_iter()
        .map(|(name, value)| fill(&MORE_ITEM, &[(SETTING, text(name)), (VALUE, &value)]))
        .reduce(|list, item| fill(&MORE_LIST_NEXT, &[(LIST, &list), (ITEM, &item)]))
        .unwrap_or_default();
    fill(&MORE_SETTINGS_DIFFER, &[(LIST, &list)])
}

/// The placeholders of the fold's heading.
const SETTING: &str = "SETTING";
const VALUE: &str = "VALUE";
const LIST: &str = "LIST";
const ITEM: &str = "ITEM";

/// "Off" or "On".
fn on_off(on: bool) -> &'static str {
    text(if on { &ON } else { &OFF })
}

/// A time of the match settings: "30 s", "90 s", "2 min", or "No limit"
/// for 0 (section 10.3).
fn time_text(seconds: u16) -> String {
    if seconds == BUILD_TIMER_NO_LIMIT {
        return text(&NO_LIMIT).to_string();
    }
    if seconds > 90 && seconds.is_multiple_of(60) {
        return fill(&MINUTES, &[(NUMBER, &(seconds / 60).to_string())]);
    }
    fill(&SECONDS, &[(NUMBER, &seconds.to_string())])
}

/// Gold per round: "200 x round".
fn gold_text(gold: u16) -> String {
    fill(&GOLD_TIMES_ROUND, &[(NUMBER, &gold.to_string())])
}

/// The value after `current` in `choices`, going round (section 10.3);
/// from a value not in the list, the first.
fn cycle<T: Copy + PartialEq>(choices: &[T], current: T, step: Step) -> T {
    let Some(index) = choices.iter().position(|&choice| choice == current) else {
        return choices.first().copied().unwrap_or(current);
    };
    choices
        .get(step_choice(index, choices.len(), step))
        .copied()
        .unwrap_or(current)
}

/// One match setting: its label and its value control. Returns the step
/// asked for.
fn setting_row(
    ui: &mut Ui,
    label: &TextEntry,
    value: &str,
    enabled: bool,
    stacked: bool,
) -> Option<Step> {
    labelled_row(ui, label, stacked, |ui, name, width| {
        stepper(ui, text(label), Some(name), value, enabled, width).1
    })
}

/// The same for a setting whose bar opens the list of its values (A224):
/// `values` are they and the index of the one it has.
fn listed_row(
    ui: &mut Ui,
    label: &TextEntry,
    values: (&[Choice<'_>], usize),
    enabled: bool,
    stacked: bool,
    open: &mut Option<OpenList>,
) -> Option<ListAsked> {
    labelled_row(ui, label, stacked, |ui, name, width| {
        stepper_with_list(ui, (text(label), name), values, enabled, width, open)
    })
}

/// A setting's label with its control, which `control` adds from the
/// label's id and the width it has: side by side, or the label above the
/// control when `stacked` (the mockup's column beside the seat list).
fn labelled_row<R>(
    ui: &mut Ui,
    label: &TextEntry,
    stacked: bool,
    control: impl FnOnce(&mut Ui, egui::Id, f32) -> R,
) -> R {
    if stacked {
        let name = ui.label(small_muted(text(label)));
        let width = ui.available_width().min(SETTING_CONTROL_POINTS + 100.0);
        let asked = control(ui, name.id, width);
        ui.add_space(ITEM_SPACING_POINTS / 2.0);
        return asked;
    }
    ui.horizontal(|ui| {
        let width = ui.available_width();
        let label_width = SETTING_LABEL_POINTS.min(width * 0.4);
        let control_width = SETTING_CONTROL_POINTS.min(width - label_width - ITEM_SPACING_POINTS);
        let name = ui
            .allocate_ui_with_layout(
                egui::vec2(label_width, CONTROL_HEIGHT_POINTS),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_width(label_width);
                    ui.label(text(label))
                },
            )
            .inner;
        control(ui, name.id, control_width)
    })
    .inner
}

/// The name of a `walls` value as the lobby shows it: wall layouts 1 to 5
/// of section 12.5 and 7 and 8 of section 16.1.
fn walls_text(walls: u8) -> &'static TextEntry {
    match walls {
        WALLS_RANDOM => &WALLS_RANDOM_TEXT,
        1..=5 => &WALL_LAYOUTS[usize::from(walls) - 1],
        7 => &WALL_LAYOUT_7,
        8 => &WALL_LAYOUT_8,
        _ => &OFF,
    }
}

/// The eight team entries as a row of swatches (section 10.3): one stop,
/// the arrow keys move along it and Enter or a click picks an entry. The
/// local player's entry is marked "yours"; one another seat holds is marked
/// "taken" and cannot be picked.
fn team_entries(
    ui: &mut Ui,
    looks: &Looks,
    weight: TeamPatterns,
    lobby: &LobbyView<'_>,
    group: &mut Group,
    pushed: &mut Vec<Pushed>,
) {
    let own = local_seat(lobby).map_or(0, |seat| seat.colour);
    let taken = |entry: u8| {
        lobby.lobby.seats.iter().any(|seat| {
            seat.slot != lobby.local_slot.0 && seat.kind != SeatKind::Empty && seat.colour == entry
        })
    };
    let count = TEAM_NAMES.len();
    // The entries share one row; where a name would not fit its entry (a
    // narrow column at a large interface scale) they take two rows, so no
    // name runs into the next (section 10.13).
    let width_of = |words: &str| text_width(ui, words, egui::FontId::proportional(SMALL_POINTS));
    let marks = [&YOURS, &TAKEN]
        .iter()
        .map(|mark| SMALL_POINTS + 4.0 + width_of(text(mark)));
    let widest = TEAM_NAMES
        .iter()
        .map(|name| width_of(text(name)))
        .chain(marks)
        .fold(0.0, f32::max)
        + 8.0;
    let per_row = if ui.available_width() / count as f32 >= widest {
        count
    } else {
        count.div_ceil(2)
    };
    let item_width = (ui.available_width() / per_row as f32).min(ENTRY_MAX_POINTS);
    let item_height = ENTRY_SWATCH_POINTS + ITEM_SPACING_POINTS + SMALL_POINTS * 2.0 + 8.0;
    for row in 0..count.div_ceil(per_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, name) in TEAM_NAMES
                .iter()
                .enumerate()
                .skip(row * per_row)
                .take(per_row)
            {
                let entry = u8::try_from(index + 1).unwrap_or(1);
                let is_own = entry == own;
                let is_taken = taken(entry);
                let response = group.item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(item_width, item_height), sense);
                    let label = entry_label(name, is_own, is_taken);
                    response.widget_info(|| {
                        WidgetInfo::selected(Role::RadioButton, true, is_own, &label)
                    });
                    if ui.is_rect_visible(rect) {
                        paint_entry(ui, looks, weight, rect, entry, text(name), is_own, is_taken);
                    }
                    response
                });
                if response.clicked() && !is_taken && !is_own {
                    pushed.push(Pushed::Command(Command::SetColour(entry)));
                }
            }
        });
    }
}

/// The name a team entry goes by, with its state in words.
fn entry_label(name: &TextEntry, own: bool, taken: bool) -> String {
    let mark = if own {
        Some(&YOURS)
    } else if taken {
        Some(&TAKEN)
    } else {
        None
    };
    match mark {
        Some(mark) => format!("{}, {}", text(name), text(mark)),
        None => text(name).to_string(),
    }
}

/// Paints one team entry: the swatch (outlined when it is the player's
/// own), its name, and "yours" with a tick or "taken" with a padlock.
#[expect(
    clippy::too_many_arguments,
    reason = "one entry with the few facts it is painted from"
)]
fn paint_entry(
    ui: &Ui,
    looks: &Looks,
    weight: TeamPatterns,
    rect: Rect,
    entry: u8,
    name: &str,
    own: bool,
    taken: bool,
) {
    let painter = ui.painter();
    let size = ENTRY_SWATCH_POINTS.min(rect.width() - 8.0).max(8.0);
    let swatch = Rect::from_min_size(
        egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
        egui::Vec2::splat(size),
    );
    paint_entry_swatch(painter, swatch, looks, entry, weight);
    if own {
        painter.rect_stroke(
            swatch.expand(3.0),
            2,
            Stroke::new(OUTLINE_POINTS * 2.0, colour(COLOURS.text)),
            StrokeKind::Inside,
        );
    }
    let small = egui::FontId::proportional(SMALL_POINTS);
    let text_left = swatch.left();
    let name_top = swatch.bottom() + 6.0;
    let clipped = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    clipped.text(
        egui::pos2(text_left, name_top),
        Align2::LEFT_TOP,
        name,
        small.clone(),
        colour(COLOURS.text),
    );
    let mark_top = name_top + SMALL_POINTS + 3.0;
    let mark_rect = Rect::from_min_size(
        egui::pos2(text_left, mark_top),
        egui::Vec2::splat(SMALL_POINTS),
    );
    let (words, ink) = if own {
        paint_tick(&clipped, mark_rect, colour(COLOURS.text));
        (text(&YOURS), colour(COLOURS.text))
    } else if taken {
        paint_padlock(&clipped, mark_rect, colour(COLOURS.muted_text));
        (text(&TAKEN), colour(COLOURS.muted_text))
    } else {
        return;
    };
    clipped.text(
        egui::pos2(mark_rect.right() + 4.0, mark_top),
        Align2::LEFT_TOP,
        words,
        small,
        ink,
    );
}

/// Section 10.3 (Q324): Ready, always drawn as a button, with or without
/// focus. While the player is ready it is drawn selected, with the tick of
/// section 10.1 in its left padding (the button keeps room for it either
/// way, so it does not change width when pressed); pressed again, the
/// player is not ready.
fn ready_button(ui: &mut Ui, ready: bool) -> egui::Response {
    let words = text(&READY);
    let width = button_width(ui, words) + 2.0 * READY_TICK_POINTS;
    let response = ui.add(
        egui::Button::new(words)
            .selected(ready)
            .min_size(egui::vec2(width, 0.0)),
    );
    if ready {
        let mark = egui::Rect::from_center_size(
            egui::pos2(
                response.rect.left() + READY_TICK_POINTS,
                response.rect.center().y,
            ),
            egui::Vec2::splat(READY_TICK_POINTS),
        );
        paint_tick(ui.painter(), mark, colour(COLOURS.text));
    }
    response
}

/// The tick on a pressed Ready button, as the Build toolbar's Grid button
/// draws it.
const READY_TICK_POINTS: f32 = 12.0;

/// Ready (focused when the lobby opens), Start match (the host's) with the
/// reason it is disabled, and Settings.
fn bottom_row(
    ui: &mut Ui,
    lobby: &LobbyView<'_>,
    opened: bool,
    pushed: &mut Vec<Pushed>,
    open_settings: &mut bool,
) {
    let ready = local_seat(lobby).is_some_and(|seat| seat.ready);
    ui.horizontal_wrapped(|ui| {
        let button = ready_button(ui, ready);
        if opened {
            button.request_focus();
        }
        focus::scroll_into_view(&button);
        if button.clicked() {
            pushed.push(Pushed::Command(Command::SetReady(!ready)));
        }
        if is_host(lobby) {
            let start = ui.add_enabled(lobby.start.is_ok(), egui::Button::new(text(&START)));
            focus::scroll_into_view(&start);
            if start.clicked() {
                pushed.push(Pushed::Command(Command::StartMatch));
                // Section 12.11 (A142): the settings the match starts with
                // are remembered for this kind of lobby and mode.
                if let Some(mode) = lobby_layout(lobby).and_then(remembered::lobby_mode) {
                    pushed.push(Pushed::Request(AppRequest::RememberMatchSettings {
                        against_ai: lobby.mode == PlayMode::AgainstAi,
                        mode,
                        settings: lobby.lobby.settings,
                    }));
                }
            }
            if let Err(blocked) = lobby.start {
                let reason = match blocked {
                    StartBlocked::SeatsNotFilled => &START_SEATS,
                    StartBlocked::NotAllReady => &START_READY,
                };
                ui.label(small_muted(text(reason)));
            }
        }
        let settings = ui.button(text(&SETTINGS));
        focus::scroll_into_view(&settings);
        if settings.clicked() {
            *open_settings = true;
        }
    });
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// The screen's heading.
    pub(crate) const TITLE: TextEntry = entry("lobby.title", "Lobby");
    /// Leave, and the action of its confirmation.
    pub(crate) const LEAVE: TextEntry = entry("lobby.leave", "Leave");
    /// Leave's question for a joiner and against the AI.
    pub(crate) const CONFIRM_LEAVE: TextEntry = entry("lobby.confirm_leave", "Leave the lobby?");
    /// Leave's question for the host of an online lobby.
    pub(crate) const CONFIRM_CLOSE: TextEntry = entry(
        "lobby.confirm_close",
        "Close the lobby? The other player returns to the main menu.",
    );
    /// The invite's label.
    pub(crate) const INVITE_CODE: TextEntry = entry("lobby.invite_code", "Invite code");
    /// Copy.
    pub(crate) const COPY: TextEntry = entry("lobby.copy", "Copy");
    /// After copying.
    pub(crate) const COPIED: TextEntry = entry("lobby.copied", "Copied to clipboard");
    /// Under the invite.
    pub(crate) const SHARE: TextEntry = entry("lobby.share", "Share this code");
    /// The seat list's heading.
    pub(crate) const PLAYERS: TextEntry = entry("lobby.players", "Players");
    /// A seat's number.
    pub(crate) const SEAT: TextEntry = entry("lobby.seat", "Seat N");
    /// The mark on seat 0.
    pub(crate) const HOST: TextEntry = entry("lobby.host", "host");
    /// A ready seat.
    pub(crate) const READY_MARK: TextEntry = entry("lobby.ready_mark", "READY");
    /// A seat that is not ready.
    pub(crate) const NOT_READY_MARK: TextEntry = entry("lobby.not_ready_mark", "...");
    /// An empty seat.
    pub(crate) const EMPTY_SEAT: TextEntry = entry("lobby.empty_seat", "Waiting for a player...");
    /// The match settings' heading.
    pub(crate) const MATCH_SETTINGS: TextEntry = entry("lobby.match_settings", "Match settings");
    /// A match setting.
    pub(crate) const WALLS: TextEntry = entry("lobby.walls", "Terrain walls");
    /// Terrain walls: random.
    pub(crate) const WALLS_RANDOM_TEXT: TextEntry = entry("lobby.walls.random", "Random");
    /// Terrain walls: the five layouts of section 12.5, in order.
    pub(crate) const WALL_LAYOUTS: [TextEntry; 5] = [
        entry("lobby.walls.1", "Centre block"),
        entry("lobby.walls.2", "Two pillars"),
        entry("lobby.walls.3", "Three blocks"),
        entry("lobby.walls.4", "Offset pair"),
        entry("lobby.walls.5", "Two bars"),
    ];
    /// Section 16.1: wall layout 7 of `ffa-4`.
    pub const WALL_LAYOUT_7: TextEntry = entry("lobby.walls.7", "Centre block");
    /// Section 16.1: wall layout 8 of `ffa-4`.
    pub const WALL_LAYOUT_8: TextEntry = entry("lobby.walls.8", "Four pillars");
    /// Section 16.8: the first match setting.
    pub const MODE: TextEntry = entry("lobby.mode", "Mode");
    /// Section 16.1: the modes' names, in the order of the setting: the
    /// duel, `ffa-4` and `rr-8`.
    pub const MODE_NAMES: [TextEntry; 3] = [
        entry("lobby.mode.duel", "Duel (2 players)"),
        entry("lobby.mode.ffa", "Free-for-all (4 players)"),
        entry("lobby.mode.rr", "Round robin (8 players)"),
    ];
    /// Section 10.3 (A190): the name of the field of the player's own
    /// name.
    pub const OWN_NAME: TextEntry = entry("lobby.own_name", "Your display name");
    /// R16.9: the host's button on an empty seat.
    pub const ADD_AI: TextEntry = entry("lobby.add_ai", "Add AI");
    /// R16.9: the host's button on an AI's seat.
    pub const REMOVE_AI: TextEntry = entry("lobby.remove_ai", "Remove");
    /// Section 16.8 (Q285): the mark after an AI's made-up name.
    pub const AI_MARK: TextEntry = entry("lobby.ai_mark", "AI");
    /// R19.2: the name of the control of an AI seat's level; NAME is the
    /// AI's name.
    pub const AI_LEVEL: TextEntry = entry("lobby.ai_level", "Level of NAME");
    /// R19.1: the levels' names, in the order the control goes round.
    pub const AI_LEVEL_NAMES: [TextEntry; 3] = [
        entry("lobby.ai_level.easy", "Easy"),
        entry("lobby.ai_level.medium", "Medium"),
        entry("lobby.ai_level.hard", "Hard"),
    ];
    /// A match setting.
    pub(crate) const DRAFT_BAN: TextEntry = entry("lobby.draft_ban", "Draft/ban");
    /// Off: no walls, draft/ban off.
    pub(crate) const OFF: TextEntry = entry("lobby.off", "Off");
    /// On: draft/ban on.
    pub(crate) const ON: TextEntry = entry("lobby.on", "On");
    /// The row of team entries' heading.
    pub(crate) const TEAM: TextEntry = entry("lobby.team", "Team colour and pattern");
    /// The local player's entry.
    pub(crate) const YOURS: TextEntry = entry("lobby.team.yours", "yours");
    /// An entry another player holds.
    pub(crate) const TAKEN: TextEntry = entry("lobby.team.taken", "taken");
    /// Ready.
    pub(crate) const READY: TextEntry = entry("lobby.ready", "Ready");
    /// Start match.
    pub(crate) const START: TextEntry = entry("lobby.start", "Start match");
    /// Why Start is disabled: an empty seat.
    pub(crate) const START_SEATS: TextEntry =
        entry("lobby.start.seats", "Waiting for all seats to be filled");
    /// Why Start is disabled: a seat not ready.
    pub(crate) const START_READY: TextEntry =
        entry("lobby.start.ready", "Waiting for all players to be ready");
    /// Settings.
    pub(crate) const SETTINGS: TextEntry = entry("lobby.settings", "Settings");
    /// Section 4.4 (A142): a match setting.
    pub(crate) const BUILD_TIMER: TextEntry = entry("lobby.build_timer", "Build timer");
    /// A time of seconds.
    pub(crate) const SECONDS: TextEntry = entry("lobby.seconds", "N s");
    /// A time of minutes.
    pub(crate) const MINUTES: TextEntry = entry("lobby.minutes", "N min");
    /// Build timer: none.
    pub(crate) const NO_LIMIT: TextEntry = entry("lobby.no_limit", "No limit");
    /// The fold of the other settings.
    pub(crate) const MORE_SETTINGS: TextEntry = entry("lobby.more", "More settings");
    /// The fold's heading when settings in it differ from where an online
    /// lobby starts: LIST is the list of them.
    pub(crate) const MORE_SETTINGS_DIFFER: TextEntry =
        entry("lobby.more.differ", "More settings (LIST)");
    /// One item of that list.
    pub(crate) const MORE_ITEM: TextEntry = entry("lobby.more.item", "SETTING VALUE");
    /// That list with one more item.
    pub(crate) const MORE_LIST_NEXT: TextEntry = entry("lobby.more.next", "LIST, ITEM");
    /// A match setting.
    pub(crate) const LAST_PLAYER_TIMER: TextEntry =
        entry("lobby.last_player_timer", "Last player timer");
    /// A match setting, outside a free-for-all.
    pub(crate) const STARTING_LP: TextEntry = entry("lobby.starting_lp", "Starting life points");
    /// Starting life points: any number.
    pub(crate) const CUSTOM: TextEntry = entry("lobby.starting_lp.custom", "Custom");
    /// The label of Custom's number field.
    pub(crate) const CUSTOM_LP: TextEntry =
        entry("lobby.starting_lp.field", "Life points (1 to 10,000)");
    /// A match setting, in a free-for-all.
    pub(crate) const POINTS_TO_WIN: TextEntry = entry("lobby.points_to_win", "Points to win");
    /// A match setting, with Draft/ban on.
    pub(crate) const BANS_PER_PLAYER: TextEntry = entry("lobby.bans_per_player", "Bans per player");
    /// A match setting.
    pub(crate) const GOLD_PER_ROUND: TextEntry = entry("lobby.gold_per_round", "Gold per round");
    /// Gold per round's value.
    pub(crate) const GOLD_TIMES_ROUND: TextEntry = entry("lobby.gold_per_round.value", "N x round");
    /// A match setting (R17.13).
    pub(crate) const STARTING_GOLD: TextEntry = entry("lobby.starting_gold", "Starting gold");
    /// A match setting.
    pub(crate) const PACKS_PER_ROUND: TextEntry = entry("lobby.packs_per_round", "Packs per round");
    /// A match setting.
    pub(crate) const LONGEST_BATTLE: TextEntry = entry("lobby.longest_battle", "Longest battle");
    /// Section 20.10, "Lobby" (R20.1).
    pub(crate) const REINFORCEMENT_CARDS: TextEntry =
        entry("lobby.reinforcement_cards", "Reinforcement cards");
}
