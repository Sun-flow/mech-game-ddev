//! The Lobby (SPECS.md section 10.3).
//!
//! The lobby is the host's (section 7.3): every change here is a command,
//! and what the seats, the settings and Start look like comes back in the
//! view (`LobbyView`). In an online lobby the router docks chat on the right
//! and the lobby lays out in the space left of it.

#[cfg(test)]
mod tests;

use egui::accesskit::Role;
use egui::{Align2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, WidgetInfo};
use protocol::message::{AiBuilder, LobbyState, MatchSettings, SeatKind, WALLS_OFF, WALLS_RANDOM};
use session::Command;
use session::StartBlocked;
use session::view::{LobbyView, Place, PlayMode};
use settings::TeamPatterns;
use sim::{LayoutId, Slot, WallLayoutId};

use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::controls::{
    Step, button_width, invite_job, paint_padlock, paint_tick, paint_underline, step_choice,
    stepper, success_line,
};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    Answer, Looks, NUMBER, TEAM_NAMES, confirmation_dialog, display_name, fill, paint_swatch,
    team_swatch,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, OUTLINE_POINTS,
    PANEL_MARGIN_POINTS, SMALL_POINTS, colour,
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
                        ui.label(RichText::new(text(&TITLE)).heading());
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
                                seat_list(ui, &looks, weight, lobby, &mut commands);
                            });
                            ui.add_space(spacing);
                            ui.vertical(|ui| {
                                ui.set_width(settings_width);
                                match_settings(ui, lobby, true, &mut commands);
                            });
                        });
                    } else {
                        seat_list(ui, &looks, weight, lobby, &mut commands);
                        ui.add_space(ITEM_SPACING_POINTS);
                        match_settings(ui, lobby, false, &mut commands);
                    }
                    ui.add_space(ITEM_SPACING_POINTS);
                    ui.label(RichText::new(text(&TEAM)).heading());
                    team_entries(ui, &looks, weight, lobby, &mut state.colours, &mut commands);
                    ui.add_space(ITEM_SPACING_POINTS);
                    bottom_row(ui, lobby, opened, &mut commands, &mut open_settings);
                });
        });

    for command in commands {
        match command {
            Pushed::Command(command) => context.out.commands.push(command),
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
    ui.label(
        RichText::new(text(&INVITE_CODE))
            .size(SMALL_POINTS)
            .color(colour(COLOURS.muted_text)),
    );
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
    ui.label(
        RichText::new(text(&SHARE))
            .size(SMALL_POINTS)
            .color(colour(COLOURS.muted_text)),
    );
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
    pushed: &mut Vec<Pushed>,
) {
    ui.label(RichText::new(text(&PLAYERS)).heading());
    for seat in &lobby.lobby.seats {
        if let Some(command) = seat_row(ui, looks, weight, lobby, seat) {
            pushed.push(Pushed::Command(command));
        }
    }
}

/// Whether the local player is the host of an online lobby, who adds and
/// removes AI seats (R16.9). Against the AI every other seat is an AI
/// already (section 16.4).
fn hosts_online(lobby: &LobbyView<'_>) -> bool {
    is_host(lobby) && lobby.mode == PlayMode::Online
}

/// One seat of the seat list: its number, the team swatch, the name, "host"
/// on seat 0 of an online lobby or "AI" after an AI's made-up name, READY or
/// "...", and the host's "Add AI" on an empty seat or "Remove" on an AI's
/// (sections 10.3 and 16.8). Returns the command a button asked for.
fn seat_row(
    ui: &mut Ui,
    looks: &Looks,
    weight: TeamPatterns,
    lobby: &LobbyView<'_>,
    seat: &protocol::message::Seat,
) -> Option<Command> {
    let slot = Slot(seat.slot);
    let mut asked = None;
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
                        ui.label(
                            RichText::new(text(&AI_MARK))
                                .size(SMALL_POINTS)
                                .color(colour(COLOURS.muted_text)),
                        );
                    }
                    SeatKind::Person => {
                        team_swatch(ui, looks, seat.colour, weight);
                        ui.label(display_name(&seat.name, slot));
                    }
                }
                if seat.slot == 0 && lobby.mode == PlayMode::Online {
                    ui.label(
                        RichText::new(text(&HOST))
                            .size(SMALL_POINTS)
                            .color(colour(COLOURS.muted_text)),
                    );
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
/// (section 16.4). `stacked` puts each label above its control, for the
/// column beside the seat list.
fn match_settings(ui: &mut Ui, lobby: &LobbyView<'_>, stacked: bool, pushed: &mut Vec<Pushed>) {
    ui.label(RichText::new(text(&MATCH_SETTINGS)).heading());
    let host = is_host(lobby);
    let settings = lobby.lobby.settings;
    let mut changed = None;
    let layout = lobby_layout(lobby);
    let owns = host || lobby.mode == PlayMode::AgainstAi;
    if let Some(step) = setting_row(ui, &MODE, text(mode_text(layout)), owns, stacked)
        && let Some(mode) = stepped_mode(lobby, step)
    {
        pushed.push(Pushed::Command(Command::SetLayout(mode)));
    }
    let order = layout.map_or_else(|| vec![WALLS_OFF, WALLS_RANDOM], walls_order);
    let walls_index = order
        .iter()
        .position(|&walls| walls == settings.walls)
        .unwrap_or(0);
    if let Some(step) = setting_row(ui, &WALLS, text(walls_text(settings.walls)), host, stacked) {
        let index = step_choice(walls_index, order.len(), step);
        changed = Some(MatchSettings {
            walls: order.get(index).copied().unwrap_or(WALLS_OFF),
            ..settings
        });
    }
    let on_off = |on: bool| text(if on { &ON } else { &OFF });
    if setting_row(ui, &DRAFT_BAN, on_off(settings.draft_ban), host, stacked).is_some() {
        changed = Some(MatchSettings {
            draft_ban: !settings.draft_ban,
            ..settings
        });
    }
    if has_ai_seat(lobby.lobby) {
        let words = text(match settings.ai_builder {
            AiBuilder::Random => &BUILDER_RANDOM,
            AiBuilder::CounterPicking => &BUILDER_COUNTER,
        });
        if setting_row(ui, &AI_BUILDER, words, host, stacked).is_some() {
            let ai_builder = match settings.ai_builder {
                AiBuilder::Random => AiBuilder::CounterPicking,
                AiBuilder::CounterPicking => AiBuilder::Random,
            };
            changed = Some(MatchSettings {
                ai_builder,
                ..settings
            });
        }
    }
    if let Some(settings) = changed {
        pushed.push(Pushed::Command(Command::SetMatchSettings(settings)));
    }
}

/// One match setting: its label and its value control, side by side, or
/// the label above the control when `stacked` (the mockup's column beside
/// the seat list). Returns the step asked for.
fn setting_row(
    ui: &mut Ui,
    label: &TextEntry,
    value: &str,
    enabled: bool,
    stacked: bool,
) -> Option<Step> {
    if stacked {
        let name = ui.label(
            RichText::new(text(label))
                .size(SMALL_POINTS)
                .color(colour(COLOURS.muted_text)),
        );
        let width = ui.available_width().min(SETTING_CONTROL_POINTS + 100.0);
        let step = stepper(ui, text(label), Some(name.id), value, enabled, width).1;
        ui.add_space(ITEM_SPACING_POINTS / 2.0);
        return step;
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
        stepper(
            ui,
            text(label),
            Some(name.id),
            value,
            enabled,
            control_width,
        )
        .1
    })
    .inner
}

/// Whether a seat of the lobby is the AI's.
fn has_ai_seat(lobby: &LobbyState) -> bool {
    lobby.seats.iter().any(|seat| seat.kind == SeatKind::Ai)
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
    let item_width = (ui.available_width() / count as f32).min(ENTRY_MAX_POINTS);
    let item_height = ENTRY_SWATCH_POINTS + ITEM_SPACING_POINTS + SMALL_POINTS * 2.0 + 8.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (index, name) in TEAM_NAMES.iter().enumerate() {
            let entry = u8::try_from(index + 1).unwrap_or(1);
            let is_own = entry == own;
            let is_taken = taken(entry);
            let response = group.item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(item_width, item_height), sense);
                let label = entry_label(name, is_own, is_taken);
                response
                    .widget_info(|| WidgetInfo::selected(Role::RadioButton, true, is_own, &label));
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
    if let Some(team) = (looks.team)(entry) {
        paint_swatch(
            painter,
            swatch,
            team,
            &(looks.pattern)(
                team.pattern,
                weight,
                swatch.width() / 2.0 * ui.ctx().pixels_per_point(),
            ),
        );
    }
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
            }
            if let Err(blocked) = lobby.start {
                let reason = match blocked {
                    StartBlocked::SeatsNotFilled => &START_SEATS,
                    StartBlocked::NotAllReady => &START_READY,
                };
                ui.label(
                    RichText::new(text(reason))
                        .size(SMALL_POINTS)
                        .color(colour(COLOURS.muted_text)),
                );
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
    /// R16.9: the host's button on an empty seat.
    pub const ADD_AI: TextEntry = entry("lobby.add_ai", "Add AI");
    /// R16.9: the host's button on an AI's seat.
    pub const REMOVE_AI: TextEntry = entry("lobby.remove_ai", "Remove");
    /// Section 16.8 (Q285): the mark after an AI's made-up name.
    pub const AI_MARK: TextEntry = entry("lobby.ai_mark", "AI");
    /// A match setting.
    pub(crate) const DRAFT_BAN: TextEntry = entry("lobby.draft_ban", "Draft/ban");
    /// A match setting, with an AI seat only.
    pub(crate) const AI_BUILDER: TextEntry = entry("lobby.ai_builder", "AI builder");
    /// AI builder.
    pub(crate) const BUILDER_RANDOM: TextEntry = entry("lobby.ai_builder.random", "Random");
    /// AI builder.
    pub(crate) const BUILDER_COUNTER: TextEntry = entry("lobby.ai_builder.counter", "Counter-picking");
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
}
