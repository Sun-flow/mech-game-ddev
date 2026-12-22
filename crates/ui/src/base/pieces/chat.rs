//! Chat (SPECS.md section 10.11; R7.15): the closed state's fading lines
//! and the open panel, and in the lobby a panel docked on the right that is
//! always open (section 10.3). The router shows it over every screen whose view has
//! chat (the lobby and every screen of an online match, NE7) and opens it
//! on `chat.open`, on Enter while no control has focus, or on a click on
//! the chat area.

use egui::{
    Align, Align2, Event, Frame, Id, Key, Layout, Modifiers, Order, Sense, TextStyle, UiKind,
};
use protocol::message::SeatKind;
use session::Command;
use session::view::{ChatLine, ChatView, Place, View};
use settings::TeamPatterns;
use sim::Slot;

use super::{
    CHAT_COUNT, CHAT_FIELD, CHAT_MESSAGES, CHAT_MUTE, CHAT_MUTED, CHAT_TITLE, CHAT_UNMUTE, Looks,
    NAME, NUMBER, display_name, fill, mute_button, small_muted, team_swatch,
};
use crate::base::context::{ScreenContext, text};
use crate::base::focus;
use crate::base::scale::MATCH_BAR_HEIGHT_POINTS;
use crate::base::theme::{
    COLOURS, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, colour, font,
};

/// Section 10.11: in the closed state a new message stays for 8 s.
pub(crate) const CLOSED_SHOW_MS: u64 = 8_000;

/// How long a message of the closed state takes to fade out after its 8 s.
/// Section 10.11 does not say; one second.
pub(crate) const CLOSED_FADE_MS: u64 = 1_000;

/// How many messages the closed state shows at most, the newest last.
pub(crate) const CLOSED_LINES: usize = 5;

/// R7.15: "A message is at most 200 characters"; section 10.11: "The field
/// accepts 200 characters".
pub(crate) const MESSAGE_LIMIT: usize = protocol::message::MAX_CHAT_CHARS;

/// Section 10.11: the field "shows the count from 180 on".
pub(crate) const COUNT_FROM: usize = 180;

/// The width the open panel would like, in points; it is narrower in a
/// narrow window.
pub(crate) const PANEL_WIDTH_POINTS: f32 = 480.0;

/// How many lines of messages the open panel shows before its list scrolls.
pub(crate) const PANEL_LINES: f32 = 8.0;

/// One player of the chat: the open panel lists them, and a line names its
/// sender with their swatch.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct ChatPlayer {
    /// The player's slot.
    pub slot: Slot,
    /// The name as it is shown (section 10.1, "Names").
    pub name: String,
    /// The team entry 1 to 8.
    pub colour: u8,
}

/// The players of the lobby or the match of `view`, in slot order, with the
/// local player's slot: the AI and empty seats are not in a chat.
pub(crate) fn chat_players(view: &View<'_>) -> (Vec<ChatPlayer>, Option<Slot>) {
    match &view.place {
        Place::Menu => (Vec::new(), None),
        Place::Lobby(lobby) => (
            lobby
                .lobby
                .seats
                .iter()
                .filter(|seat| seat.kind == SeatKind::Person)
                .map(|seat| ChatPlayer {
                    slot: Slot(seat.slot),
                    name: display_name(&seat.name, Slot(seat.slot)),
                    colour: seat.colour,
                })
                .collect(),
            Some(lobby.local_slot),
        ),
        Place::Match(in_match) => (
            in_match
                .players
                .iter()
                .filter(|player| player.kind == SeatKind::Person)
                .map(|player| ChatPlayer {
                    slot: player.slot,
                    name: display_name(player.name, player.slot),
                    colour: player.colour,
                })
                .collect(),
            Some(in_match.local_slot),
        ),
    }
}

/// What the chat keeps between frames: whether the panel is open, the text
/// being typed, and what to give focus back to when it closes.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct ChatState {
    open: bool,
    draft: String,
    opener: Option<Id>,
    focus_field: bool,
    /// Whether the docked field had focus at the end of the last frame: the
    /// library drops focus on Escape before a frame is drawn, so this is how
    /// the docked chat knows the press was in its field.
    docked_field_had_focus: bool,
}

impl ChatState {
    /// Whether the panel is open.
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// The text in the field.
    #[cfg(test)]
    pub(crate) fn draft(&self) -> &str {
        &self.draft
    }

    /// Opens the panel with focus in the input field (section 10.11),
    /// remembering what had focus. The text the opening key typed this
    /// frame is dropped, so `T` does not put a "t" in the field.
    pub(crate) fn open(&mut self, ctx: &egui::Context) {
        if self.open {
            return;
        }
        self.open = true;
        self.opener = focus::focused(ctx);
        self.focus_field = true;
        drop_typed_text(ctx);
    }

    /// Puts focus in the field of the chat docked in the lobby (section
    /// 10.3), as `chat.open` or Enter with nothing focused ask. The text the
    /// key typed this frame is dropped, as in [`ChatState::open`].
    pub(crate) fn focus_docked_field(&mut self, ctx: &egui::Context) {
        if !self.focus_field {
            self.opener = focus::focused(ctx);
        }
        self.focus_field = true;
        drop_typed_text(ctx);
    }

    /// Closes the panel and gives focus back to what had it (R11.6). The
    /// text in the field is kept.
    pub(crate) fn close(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        self.open = false;
        self.focus_field = false;
        focus::restore(ctx, self.opener.take());
    }
}

/// How much of a message of the closed state shows at `now_ms`: fully for
/// 8 s after it arrived, then fading to nothing over [`CLOSED_FADE_MS`];
/// with reduced motion it disappears at 8 s without fading (W5).
pub(crate) fn closed_opacity(line: &ChatLine, now_ms: u64, reduced_motion: bool) -> f32 {
    let age = now_ms.saturating_sub(line.at_ms);
    if age < CLOSED_SHOW_MS {
        1.0
    } else if reduced_motion || age >= CLOSED_SHOW_MS + CLOSED_FADE_MS {
        0.0
    } else {
        let faded = (age - CLOSED_SHOW_MS) as f32 / CLOSED_FADE_MS as f32;
        1.0 - faded
    }
}

/// The name of a slot among the chat's players.
fn sender_name(players: &[ChatPlayer], slot: Slot) -> (String, u8) {
    players
        .iter()
        .find(|player| player.slot == slot)
        .map_or_else(
            || (display_name("", slot), 0),
            |player| (player.name.clone(), player.colour),
        )
}

/// How far above the bottom of the window the chat sits: above the bottom
/// row of a match screen, or the panel margin in the lobby.
fn bottom_inset(view: &View<'_>) -> f32 {
    match view.place {
        Place::Match(_) => MATCH_BAR_HEIGHT_POINTS + ITEM_SPACING_POINTS,
        _ => PANEL_MARGIN_POINTS,
    }
}

/// Shows the chat for one frame: nothing where the view has no chat, the
/// fading lines while it is closed, the panel while it is open. A message
/// sent and a mute changed go out as commands.
pub(crate) fn show_chat(context: &mut ScreenContext<'_, '_>, state: &mut ChatState) {
    let ctx = context.egui.clone();
    let Some(chat) = context.input.view.online.chat else {
        state.close(&ctx);
        return;
    };
    let (players, local) = chat_players(context.input.view);
    if state.open {
        show_panel(context, state, &chat, &players, local);
    } else {
        show_closed(context, state, &chat, &players);
    }
}

/// The id of the closed chat lines' area.
fn closed_area_id() -> Id {
    Id::unique("chat_closed")
}

/// Where the closed chat lines were drawn in the last frame: the top of
/// their area, in points, or `None` while no line shows. A screen that
/// puts something at the lower left above the chat (the Battle screen's
/// unit counts, section 10.6) reads it.
pub(crate) fn closed_chat_top(ctx: &egui::Context) -> Option<f32> {
    ctx.memory(|memory| {
        let layer = egui::LayerId::new(Order::Middle, closed_area_id());
        if memory.areas().visible_last_frame(&layer) {
            memory.area_rect(closed_area_id()).map(|rect| rect.top())
        } else {
            None
        }
    })
}

/// Section 10.11 (A158): a screen whose arena view does not start at the
/// window's left edge (the Build screen, with the shop at its left) says
/// where it starts, in points, each frame before chat is drawn; the closed
/// lines then sit at the lower left of the arena view, clear of the shop.
/// `raise` is what stands under the chat in that corner, the Sell button of
/// section 20.10, in points: the closed lines and the open panel stand that
/// much higher.
pub(crate) fn set_chat_corner(ctx: &egui::Context, left: f32, raise: f32) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|data| data.insert_temp(chat_corner_id(), (left, raise, frame)));
}

/// Where [`set_chat_corner`] keeps its values.
fn chat_corner_id() -> Id {
    Id::unique("chat_corner")
}

/// The left edge of the closed lines this frame and how much the chat is
/// raised: what the screen said this frame, else the window's edge and 0.
fn chat_corner(ctx: &egui::Context) -> (f32, f32) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data(|data| data.get_temp::<(f32, f32, u64)>(chat_corner_id()))
        .filter(|(_, _, at)| *at == frame)
        .map_or((0.0, 0.0), |(left, raise, _)| (left, raise))
}

/// The closed state: new messages at the lower left, each as swatch, name
/// and text, for 8 s, then fading out. A click on them opens the panel.
fn show_closed(
    context: &mut ScreenContext<'_, '_>,
    state: &mut ChatState,
    chat: &ChatView<'_>,
    players: &[ChatPlayer],
) {
    let ctx = context.egui.clone();
    let now = context.input.now_ms;
    let reduced = context.input.settings.interface.reduced_motion;
    let weight = context.input.settings.interface.team_patterns;
    let looks = context.looks;
    let recent: Vec<(&ChatLine, f32)> = chat
        .lines
        .iter()
        .map(|line| (line, closed_opacity(line, now, reduced)))
        .filter(|(_, opacity)| *opacity > 0.0)
        .collect();
    let recent = &recent[recent.len().saturating_sub(CLOSED_LINES)..];
    if recent.is_empty() {
        return;
    }
    let (left, raise) = chat_corner(&ctx);
    let inset = bottom_inset(context.input.view) + raise;
    let clicked = egui::Area::new(closed_area_id())
        .order(Order::Middle)
        .anchor(
            Align2::LEFT_BOTTOM,
            egui::vec2(left + PANEL_MARGIN_POINTS, -inset),
        )
        .interactable(true)
        .show(&ctx, |ui| {
            for (line, opacity) in recent {
                ui.scope(|ui| {
                    ui.multiply_opacity(*opacity);
                    Frame::new()
                        .fill(colour(COLOURS.panel))
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .corner_radius(CORNER_RADIUS_POINTS)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                message(ui, players, &looks, weight, line, small_muted)
                            });
                        });
                });
            }
            let area = ui.min_rect();
            ui.interact(area, Id::unique("chat_closed_click"), Sense::CLICK)
                .clicked()
        })
        .inner;
    if clicked {
        state.open(&ctx);
    }
}

/// The open panel: the players with their Mute buttons, the last 50
/// messages, and the input field. Tab stays inside it (section 10.1).
fn show_panel(
    context: &mut ScreenContext<'_, '_>,
    state: &mut ChatState,
    chat: &ChatView<'_>,
    players: &[ChatPlayer],
    local: Option<Slot>,
) {
    let ctx = context.egui.clone();
    let weight = context.input.settings.interface.team_patterns;
    let looks = context.looks;
    let inset = bottom_inset(context.input.view) + chat_corner(&ctx).1;
    let id = Id::unique("chat_panel");
    let list_id = id.with("messages");
    let field_id = id.with("field");
    let area = egui::Area::new(id)
        .kind(UiKind::Modal)
        .order(Order::Foreground)
        .anchor(Align2::LEFT_BOTTOM, egui::vec2(PANEL_MARGIN_POINTS, -inset))
        .interactable(true);
    ctx.memory_mut(|memory| memory.set_modal_layer(area.layer()));

    let escape = focus::take_escape(&ctx);
    let scroll = list_scroll(&ctx, list_id);
    let content = ctx.content_rect();
    let width = PANEL_WIDTH_POINTS.min(content.width() - 2.0 * PANEL_MARGIN_POINTS);
    let line_height =
        ctx.fonts_mut(|fonts| fonts.row_height(&font(&TextStyle::Body))) + ITEM_SPACING_POINTS;
    let list_height =
        (line_height * PANEL_LINES).min((content.height() - inset - 220.0).max(line_height * 2.0));

    let parts = PanelParts {
        chat,
        players,
        local,
        looks,
        weight,
        list_id,
        field_id,
        list_height,
        scroll,
    };
    let (mute_changes, send) = area
        .show(&ctx, |ui| {
            Frame::window(ui.style())
                .show(ui, |ui| {
                    ui.set_width(width.max(0.0));
                    panel_body(ui, state, &parts)
                })
                .inner
        })
        .inner;

    hand_over(context, state, mute_changes, send);
    if send {
        // Section 10.11: "Enter sends the text and closes the panel (with an
        // empty field it only closes)".
        state.close(&ctx);
    } else if escape {
        state.close(&ctx);
    }
}

/// The chat of the lobby (section 10.11, "In the lobby"; A105): a panel
/// docked on the right edge and always shown, with the same players,
/// messages and field as the open panel. It does not dim or cover the
/// lobby, whose controls stay usable. Enter in the field sends the text and
/// keeps focus in the field; Escape in the field gives focus back to the
/// control that had it before, or to none. It is 480 points wide, or half
/// the window where that is narrower, so the lobby keeps room at a large
/// interface scale. The router draws it before the lobby, so the lobby lays
/// out in the space left of it.
pub(crate) fn show_docked_chat(context: &mut ScreenContext<'_, '_>, state: &mut ChatState) {
    let ctx = context.egui.clone();
    let Some(chat) = context.input.view.online.chat else {
        return;
    };
    let (players, local) = chat_players(context.input.view);
    let weight = context.input.settings.interface.team_patterns;
    let looks = context.looks;
    let id = Id::unique("chat_docked");
    let list_id = id.with("messages");
    let field_id = id.with("field");
    let escape = state.docked_field_had_focus && focus::take_escape(&ctx);
    let scroll = list_scroll(&ctx, list_id);
    let content = ctx.content_rect();
    let width = PANEL_WIDTH_POINTS.min(content.width() / 2.0);
    let line_height =
        ctx.fonts_mut(|fonts| fonts.row_height(&font(&TextStyle::Body))) + ITEM_SPACING_POINTS;
    let list_height = (content.height() - 260.0).max(line_height * 2.0);
    let parts = PanelParts {
        chat: &chat,
        players: &players,
        local,
        looks,
        weight,
        list_id,
        field_id,
        list_height,
        scroll,
    };
    let (mute_changes, send) = egui::Panel::right(id)
        .resizable(false)
        .exact_size(width)
        .show(context.ui, |ui| panel_body(ui, state, &parts))
        .inner;
    hand_over(context, state, mute_changes, send);
    if send {
        state.focus_field = true;
        ctx.request_repaint();
    } else if escape {
        state.focus_field = false;
        // Escape gives focus back to the control that had it before chat
        // took it, or to none; the panel stays (section 10.11).
        focus::restore(&ctx, state.opener.take());
    }
    state.docked_field_had_focus = ctx.memory(|memory| memory.has_focus(field_id));
}

/// Drops the text typed this frame, so the key that puts focus in the
/// chat field does not also type its letter there.
fn drop_typed_text(ctx: &egui::Context) {
    ctx.input_mut(|input| {
        input
            .events
            .retain(|event| !matches!(event, Event::Text(_)))
    });
}

/// Hands what the panel's body gathered to the session, for the open panel
/// and the docked one: a mute command for each player whose Mute button
/// was used, then, when Enter was pressed, the field's text as a chat
/// message unless it is blank. The field is emptied; the session trims and
/// cleans the text.
fn hand_over(
    context: &mut ScreenContext<'_, '_>,
    state: &mut ChatState,
    mute_changes: Vec<(Slot, bool)>,
    send: bool,
) {
    for (slot, muted) in mute_changes {
        context.out.commands.push(Command::SetMuted { slot, muted });
    }
    if send {
        let message = std::mem::take(&mut state.draft);
        if !message.trim().is_empty() {
            context.out.commands.push(Command::SendChat(message));
        }
    }
}

/// What the panel's body is drawn from.
struct PanelParts<'p, 'v> {
    chat: &'p ChatView<'v>,
    players: &'p [ChatPlayer],
    local: Option<Slot>,
    looks: Looks,
    weight: TeamPatterns,
    list_id: Id,
    field_id: Id,
    list_height: f32,
    scroll: f32,
}

/// The body of the panel, open over a screen or docked in the lobby: the
/// players with their Mute buttons, the messages, the field and its count.
/// Returns the mutes the player changed and whether Enter was pressed in
/// the field.
fn panel_body(
    ui: &mut egui::Ui,
    state: &mut ChatState,
    parts: &PanelParts<'_, '_>,
) -> (Vec<(Slot, bool)>, bool) {
    let chat = parts.chat;
    let players = parts.players;
    let local = parts.local;
    let looks = parts.looks;
    let weight = parts.weight;
    let list_id = parts.list_id;
    let field_id = parts.field_id;
    let list_height = parts.list_height;
    let scroll = parts.scroll;
    let mut mute_changes = Vec::new();
    let mut send = false;
    ui.heading(text(&CHAT_TITLE));
    for player in players {
        ui.horizontal(|ui| {
            team_swatch(ui, &looks, player.colour, weight);
            ui.label(player.name.as_str());
            let muted = chat
                .muted
                .get(usize::from(player.slot.0))
                .copied()
                .unwrap_or(false);
            if muted {
                ui.label(small_muted(text(&CHAT_MUTED)));
            }
            if Some(player.slot) != local {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let tooltip = fill(
                        if muted { &CHAT_UNMUTE } else { &CHAT_MUTE },
                        &[(NAME, &player.name)],
                    );
                    let button = mute_button(ui, Sense::click(), muted, &tooltip);
                    focus::scroll_into_view(&button);
                    if button.clicked() {
                        mute_changes.push((player.slot, !muted));
                    }
                });
            }
        });
    }
    ui.separator();
    messages(
        ui,
        chat,
        players,
        &looks,
        weight,
        list_id,
        list_height,
        scroll,
    );
    let field = egui::TextEdit::singleline(&mut state.draft)
        .id(field_id)
        .char_limit(MESSAGE_LIMIT)
        .hint_text(text(&CHAT_FIELD))
        .desired_width(f32::INFINITY)
        .show(ui)
        .response
        .response;
    let field = focus::tooltip(field, text(&CHAT_FIELD));
    if state.focus_field {
        field.request_focus();
        state.focus_field = false;
    }
    let count = state.draft.chars().count();
    if count >= COUNT_FROM {
        ui.label(small_muted(fill(
            &CHAT_COUNT,
            &[(NUMBER, &count.to_string())],
        )));
    }
    if field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
        send = true;
    }
    (mute_changes, send)
}

/// The scroll the arrow keys ask of the list of messages this frame, while
/// the list has focus: Up shows older messages, Down newer ones, one line a
/// press. The arrows are kept for the list while it has focus.
fn list_scroll(ctx: &egui::Context, list_id: Id) -> f32 {
    if !ctx.memory(|memory| memory.has_focus(list_id)) {
        return 0.0;
    }
    let filter = egui::EventFilter {
        vertical_arrows: true,
        ..egui::EventFilter::default()
    };
    ctx.memory_mut(|memory| memory.set_focus_lock_filter(list_id, filter));
    let line =
        ctx.fonts_mut(|fonts| fonts.row_height(&font(&TextStyle::Body))) + ITEM_SPACING_POINTS;
    let mut scroll = 0.0;
    if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowUp)) {
        scroll += line;
    }
    if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowDown)) {
        scroll -= line;
    }
    scroll
}

/// One message in a row, as the closed lines and the panel's list both
/// write it: the sender's swatch, their name in small muted text, the text.
/// `small` is which of the two small muted texts the caller writes the name
/// in: the closed lines name the text style, the panel's list the size.
fn message(
    ui: &mut egui::Ui,
    players: &[ChatPlayer],
    looks: &super::Looks,
    weight: settings::TeamPatterns,
    line: &ChatLine,
    small: fn(String) -> egui::RichText,
) {
    let (name, entry) = sender_name(players, line.from);
    team_swatch(ui, looks, entry, weight);
    ui.label(small(name));
    ui.label(line.text.as_str());
}

/// The list of messages: a stop of its own, scrolled by the wheel and, while
/// it has focus, by the arrow keys; the newest at the bottom.
#[expect(
    clippy::too_many_arguments,
    reason = "one list with the few things it is drawn from"
)]
fn messages(
    ui: &mut egui::Ui,
    chat: &ChatView<'_>,
    players: &[ChatPlayer],
    looks: &super::Looks,
    weight: settings::TeamPatterns,
    list_id: Id,
    height: f32,
    scroll: f32,
) {
    let output = egui::ScrollArea::vertical()
        .id_salt(list_id)
        .max_height(height)
        .min_scrolled_height(height)
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if scroll != 0.0 {
                ui.scroll_with_delta(egui::vec2(0.0, scroll));
            }
            for line in chat.lines {
                ui.horizontal_wrapped(|ui| {
                    message(ui, players, looks, weight, line, small_muted);
                });
            }
        });
    let list = ui.interact(output.inner_rect, list_id, Sense::FOCUSABLE);
    list.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::List, true, text(&CHAT_MESSAGES))
    });
    let _ = focus::tooltip(list, text(&CHAT_MESSAGES));
}
