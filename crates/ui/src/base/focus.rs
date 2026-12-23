//! Focus and the keyboard rules that hold on every screen (SPECS.md sections
//! 10.1 and 11): where focus starts, how it moves, and what Enter and Escape
//! do.

use egui::{
    Context, EventFilter, FocusDirection, Id, Key, Modifiers, Rect, Response, Sense, Stroke,
    StrokeKind, Ui,
};

use super::theme::{COLOURS, CORNER_RADIUS_POINTS, colour};

/// Section 10.1 (W2) and R11.2: the width of the focus ring, in points, so
/// it scales with the interface: 2 pixels at 100%.
pub(crate) const RING_WIDTH_POINTS: f32 = 2.0;

/// R11.2: the ring is drawn around the control, one pixel away from it.
pub(crate) const RING_GAP_POINTS: f32 = 1.0;

/// The rectangle the focus ring is drawn on the outside of: the control's
/// own rectangle grown by the gap. The ring then covers the band from 1 to
/// 3 points outside the control.
pub(crate) fn ring_rect(control: Rect) -> Rect {
    control.expand(RING_GAP_POINTS)
}

/// Paints the focus ring around the control that has keyboard focus, in the
/// focus colour, on the layer the control is on, so it is never hidden by
/// what is under the control and never shows through a dialog over it. The
/// router calls it once a frame, after every screen and panel has drawn. A
/// screen never draws a ring of its own.
pub(crate) fn paint_ring(ctx: &Context) {
    if !ring_shown(ctx) {
        return;
    }
    let Some(id) = ctx.memory(|memory| memory.focused()) else {
        return;
    };
    let Some(response) = ctx.read_response(id) else {
        return;
    };
    if !response.rect.is_positive() {
        return;
    }
    let reach = RING_GAP_POINTS + RING_WIDTH_POINTS;
    let painter = ctx
        .layer_painter(response.layer_id)
        .with_clip_rect(response.interact_rect.expand(reach));
    painter.rect_stroke(
        ring_rect(response.rect),
        CORNER_RADIUS_POINTS + 1,
        Stroke::new(RING_WIDTH_POINTS, colour(COLOURS.focus_ring)),
        StrokeKind::Outside,
    );
}

/// Section 10.1, "Focus" (A155): whether the keyboard is in use, so the
/// focus ring shows. A screen that draws a mark of its own on a focused
/// item (a chart's cursor) draws it only while this is true.
pub(crate) fn ring_shown(ctx: &Context) -> bool {
    ctx.data(|data| {
        data.get_temp::<bool>(keyboard_in_use_id()).unwrap_or(false)
            || data.get_temp::<bool>(always_in_use_id()).unwrap_or(false)
    })
}

/// Marks the keyboard as in use, or not, until the next key or mouse
/// button press says otherwise ([`note_keyboard_use`]). Tests use it to
/// draw a screen as a keyboard player sees it.
#[cfg(test)]
pub(crate) fn set_keyboard_in_use(ctx: &Context, in_use: bool) {
    ctx.data_mut(|data| data.insert_temp(keyboard_in_use_id(), in_use));
}

/// Where the router keeps whether the keyboard is in use.
fn keyboard_in_use_id() -> Id {
    Id::unique("focus::keyboard_in_use")
}

/// Where the router keeps, each frame, whether the setting "Arrow keys
/// move packs" is on, when the keyboard always counts as in use.
fn always_in_use_id() -> Id {
    Id::unique("focus::always_in_use")
}

/// Section 10.1, "Focus" (A155): the router's start of a frame. The
/// keyboard is in use from a press of Tab or Shift+Tab, or of an arrow key
/// or Enter while a control has focus and `in_game` is false (no Build,
/// Battle or Result screen with nothing open over it, where the arrow
/// keys pan and Enter does not move focus), until the next press of a mouse
/// button; with `always` (the setting "Arrow keys move packs") it always
/// is.
pub(crate) fn note_keyboard_use(ctx: &Context, in_game: bool, always: bool) {
    let focused_now = focused(ctx).is_some();
    let was = ctx.data(|data| data.get_temp::<bool>(keyboard_in_use_id()).unwrap_or(false));
    let in_use = ctx.input(|input| keyboard_in_use_after(was, &input.events, focused_now, in_game));
    ctx.data_mut(|data| {
        data.insert_temp(keyboard_in_use_id(), in_use);
        data.insert_temp(always_in_use_id(), always);
    });
}

/// [`note_keyboard_use`]'s rule on one frame's `events`: whether the
/// keyboard is in use after them, given whether it was, whether a control
/// had focus, and whether the frame is on Build, Battle or Result with
/// nothing open over them.
pub(crate) fn keyboard_in_use_after(
    was: bool,
    events: &[egui::Event],
    focused: bool,
    in_game: bool,
) -> bool {
    let mut in_use = was;
    for event in events {
        match event {
            egui::Event::PointerButton { pressed: true, .. } => in_use = false,
            egui::Event::Key {
                key, pressed: true, ..
            } => match key {
                Key::Tab => in_use = true,
                Key::Enter | Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
                    if focused && !in_game =>
                {
                    in_use = true;
                }
                _ => {}
            },
            _ => {}
        }
    }
    in_use
}

/// The control that has keyboard focus, if one has.
pub(crate) fn focused(ctx: &Context) -> Option<Id> {
    ctx.memory(|memory| memory.focused())
}

/// Section 10.1, "Focus": "When a screen opens, focus is on its first
/// control unless stated." Takes focus from whatever had it and gives it to
/// the first control that is added after this call in this frame, in
/// reading order. The router calls it when a screen, a dialog or a panel
/// opens, just before drawing it.
pub(crate) fn start_on_first_control(ctx: &Context) {
    clear(ctx);
    ctx.memory_mut(|memory| memory.move_focus(FocusDirection::Next));
}

/// For a screen that opens with no control focused (section 12.10: the
/// Battle screen). Called by the screen in the frame it opens, before it
/// adds its first control, it undoes [`start_on_first_control`].
pub(crate) fn start_on_nothing(ctx: &Context) {
    clear(ctx);
    ctx.memory_mut(|memory| memory.move_focus(FocusDirection::None));
}

/// For a screen that opens with focus on a control that is not its first
/// (section 10.1, W2; Q216: "the Build screen opens with focus on the
/// field"). Called by the screen in the frame it opens, before it adds its
/// first control, it undoes [`start_on_first_control`] and gives focus to
/// the control `id`, which the screen adds in the same frame.
pub(crate) fn start_on(ctx: &Context, id: Id) {
    start_on_nothing(ctx);
    ctx.memory_mut(|memory| memory.request_focus(id));
}

/// Takes keyboard focus from whatever control has it.
pub(crate) fn clear(ctx: &Context) {
    ctx.memory_mut(|memory| {
        if let Some(id) = memory.focused() {
            memory.surrender_focus(id);
        }
    });
}

/// R11.6 (W6): Escape closes the open menu, panel or dialog "and returns
/// focus to the control it came from". What opened it remembers
/// [`focused`] when it opens and hands it back here when it closes. With
/// `None` (nothing was focused, or it was opened by a key) focus is cleared.
///
/// The request is made again at the end of the next frame if focus was lost
/// on the way: the library keeps a closing dialog's layer as the modal one
/// for one more frame, and in that frame takes focus from any control
/// behind it, the opener among them. [`end_frame`] makes the second request.
pub(crate) fn restore(ctx: &Context, opener: Option<Id>) {
    match opener {
        Some(id) => {
            ctx.memory_mut(|memory| memory.request_focus(id));
            let pending = PendingRestore {
                id,
                frame: ctx.cumulative_frame_nr(),
            };
            ctx.data_mut(|data| data.insert_temp(pending_restore_id(), pending));
            ctx.request_repaint();
        }
        None => {
            ctx.data_mut(|data| data.remove::<PendingRestore>(pending_restore_id()));
            clear(ctx);
        }
    }
}

/// A control focus was given back to, in a frame, and must still have it at
/// the end of the next.
#[derive(Clone, Copy, Debug)]
struct PendingRestore {
    id: Id,
    frame: u64,
}

/// Where [`PendingRestore`] is kept.
fn pending_restore_id() -> Id {
    Id::unique("focus_pending_restore")
}

/// The end of every frame, after every screen, dialog and panel has drawn:
/// finishes a [`restore`] from the frame before and paints the focus ring.
/// The router calls it; a screen never does.
pub(crate) fn end_frame(ctx: &Context) {
    let pending = ctx.data(|data| data.get_temp::<PendingRestore>(pending_restore_id()));
    if let Some(pending) = pending
        && ctx.cumulative_frame_nr() > pending.frame
    {
        ctx.data_mut(|data| data.remove::<PendingRestore>(pending_restore_id()));
        if focused(ctx).is_none() && ctx.read_response(pending.id).is_some() {
            ctx.memory_mut(|memory| memory.request_focus(pending.id));
            ctx.request_repaint();
        }
    }
    paint_ring(ctx);
}

/// Section 12.10 (Q153): a focused control holds `keys` this frame, so
/// they are not the camera's while they are pressed or held. A group holds
/// the arrow keys of its axis while its current item has focus (done by
/// [`Group::item`]); the field of the Build screen holds all four while
/// they move packs, and otherwise does not use them (Q222). The router
/// lists the held keys that are pressed or down in `UiOutput::keys_taken`
/// at the end of the frame.
pub(crate) fn hold_keys(ctx: &Context, keys: &[Key]) {
    ctx.data_mut(|data| {
        let held = data.get_temp_mut_or_default::<Vec<Key>>(held_keys_id());
        for key in keys {
            if !held.contains(key) {
                held.push(*key);
            }
        }
    });
}

/// Section 12.10 (Q156): the focused control `id` senses clicks but does
/// not use Space, whose binding then fires (by default it recentres the
/// camera): the field of the Build screen, which takes focus on a click
/// (section 10.5). Called each frame it has focus. It matters where Space
/// activates: on the Build screen, with the setting "Arrow keys move
/// packs" on (Q216).
pub(crate) fn leave_space(ctx: &Context, id: Id) {
    ctx.data_mut(|data| data.insert_temp(leaves_space_id(), id));
}

/// Where a frame's [`hold_keys`] are kept until the router reads them.
fn held_keys_id() -> Id {
    Id::unique("focus::held_keys")
}

/// Where a frame's [`leave_space`] is kept until the router reads it.
fn leaves_space_id() -> Id {
    Id::unique("focus::leaves_space")
}

/// The keys `keys_taken` can hold: Space and the arrow keys, with the
/// names the settings file gives them. `game` reads the names as
/// [`crate::frame::TAKEABLE_KEYS`].
pub(crate) const TAKEABLE: [(Key, &str); 5] = [
    (Key::Space, "Space"),
    (Key::ArrowUp, "ArrowUp"),
    (Key::ArrowDown, "ArrowDown"),
    (Key::ArrowLeft, "ArrowLeft"),
    (Key::ArrowRight, "ArrowRight"),
];

/// The router's start of a frame for [`keys_taken`]: the control that had
/// focus as the frame began, the one Space activates this frame.
pub(crate) fn focus_at_start(ctx: &Context) -> Option<Id> {
    focused(ctx)
}

/// Section 12.10 (Q216): "On the Build, Battle and Result screens Space
/// activates nothing: it never presses, toggles or steps the focused
/// control there". Takes this frame's presses of Space, with or without a
/// modifier, from the events the library hands out, so no control drawn
/// after the call is activated by them. The router calls it before it
/// draws such a screen, and then passes [`keys_taken`] no control for
/// Space, so `game` fires the key's binding whatever has focus.
pub(crate) fn drop_space_presses(ctx: &Context) {
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key {
                    key: Key::Space,
                    pressed: true,
                    ..
                }
            )
        });
    });
}

/// The router's end of a frame (section 12.10, Q153 and Q156): the Space
/// and arrow keys a focused control used, pressed or held this frame,
/// each once, in the order of [`TAKEABLE`]. Space counts when it was
/// pressed without Ctrl or Alt and `focus_at_start` is an enabled control
/// that senses clicks (Space presses, toggles or steps it) and did not
/// [`leave_space`]; the router passes no control where Space activates
/// nothing (Q216; [`drop_space_presses`]). An arrow key counts when a
/// focused control held it and it was pressed or is down. Clears what the
/// frame held.
pub(crate) fn keys_taken(ctx: &Context, focus_at_start: Option<Id>) -> Vec<settings::KeyChord> {
    let held = ctx.data_mut(|data| {
        let held = data.remove_temp::<Vec<Key>>(held_keys_id());
        let leaves = data.get_temp::<Id>(leaves_space_id());
        data.remove::<Id>(leaves_space_id());
        (held.unwrap_or_default(), leaves)
    });
    let (held, leaves_space) = held;
    let space_owner = focus_at_start.filter(|&id| {
        Some(id) != leaves_space
            && ctx
                .read_response(id)
                .is_some_and(|response| response.enabled() && response.sense.senses_click())
    });
    ctx.input(|input| {
        // The raw events: a control that used a press took it from the
        // events the library hands out, not from these.
        let pressed = |wanted: Key| {
            input.raw.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key, pressed: true, modifiers, .. }
                    if *key == wanted && !modifiers.ctrl && !modifiers.alt && !modifiers.command)
            })
        };
        TAKEABLE
            .iter()
            .filter(|&&(key, _)| {
                if key == Key::Space {
                    space_owner.is_some() && pressed(key)
                } else {
                    held.contains(&key) && (pressed(key) || input.keys_down.contains(&key))
                }
            })
            .map(|&(_, name)| settings::KeyChord {
                key: name.to_string(),
                ctrl: false,
                alt: false,
            })
            .collect()
    })
}

/// Whether Escape was pressed this frame, taking the press so nothing drawn
/// after the caller sees it. Escape "goes back, cancels, or opens the
/// escape menu" (section 10.1): whatever uses a press for itself takes it,
/// and the router opens the escape menu, closes Settings or the escape menu,
/// with a press nothing took.
pub(crate) fn take_escape(ctx: &Context) -> bool {
    ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
}

/// Whether Escape was pressed this frame and nothing has taken it yet. It
/// does not take the press.
pub(crate) fn escape_pressed(ctx: &Context) -> bool {
    ctx.input(|input| input.key_pressed(Key::Escape))
}

/// Brings a control that has just been given keyboard focus into view, in
/// the list that scrolls around it (section 10.13: a list that does not fit
/// "scrolls, by wheel and by arrow keys"). A screen calls it for each
/// control of a scrolling list.
pub(crate) fn scroll_into_view(response: &Response) {
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
}

/// Section 10.1 (W7) and R11.7: a control without a visible text label
/// names itself with a tooltip, and the tooltip "also appears when the
/// control has keyboard focus". The text is also the control's name for the
/// accessibility checks (R11.8 c). A disabled control shows it on hover.
pub(crate) fn tooltip(response: Response, text: &str) -> Response {
    let response = response.on_hover_text(text).on_disabled_hover_text(text);
    if response.has_focus() && !response.hovered() {
        response.show_tooltip_text(text);
    }
    response
}

/// How the arrow keys move inside a group.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum GroupAxis {
    /// Left and Right: a row of cards or swatches.
    Horizontal,
    /// Up and Down: a list.
    Vertical,
}

/// Section 10.1, "Keyboard": a group is a single stop. "Inside a group the
/// arrow keys move between its items or change its value, and Tab leaves
/// it." A screen keeps one in its state per group and adds every item
/// through [`Group::item`]; only the current item is a stop, so Tab lands
/// on it and leaves after it, and the arrows move the current item and its
/// focus along the group. A click makes the clicked item current.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub(crate) struct Group {
    current: usize,
    pending_focus: bool,
}

impl Group {
    /// A group whose current item is `current`.
    pub(crate) fn starting_at(current: usize) -> Group {
        Group {
            current,
            pending_focus: false,
        }
    }

    /// The current item: the one Tab lands on.
    pub(crate) fn current(&self) -> usize {
        self.current
    }

    /// Makes `index` the current item without moving focus.
    pub(crate) fn set_current(&mut self, index: usize) {
        self.current = index;
    }

    /// Gives focus to the current item when it is next added.
    pub(crate) fn focus_current(&mut self) {
        self.pending_focus = true;
    }

    /// Adds item `index` of `count`. `add` adds the item's control with the
    /// sense it is given: a stop for the current item, clickable only for
    /// the others. Returns the control's response.
    pub(crate) fn item(
        &mut self,
        ui: &mut Ui,
        index: usize,
        count: usize,
        axis: GroupAxis,
        add: impl FnOnce(&mut Ui, Sense) -> Response,
    ) -> Response {
        let is_current = index == self.current.min(count.saturating_sub(1));
        let sense = if is_current {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = add(ui, sense);
        if is_current && self.pending_focus {
            response.request_focus();
            self.pending_focus = false;
        }
        if response.clicked() && !is_current {
            self.current = index;
            self.pending_focus = true;
        }
        if is_current && response.has_focus() {
            self.follow_arrows(ui.ctx(), response.id, count, axis);
        }
        scroll_into_view(&response);
        response
    }

    /// Keeps the arrow keys of `axis` for the group while its current item
    /// has focus, and moves the current item by them.
    fn follow_arrows(&mut self, ctx: &Context, id: Id, count: usize, axis: GroupAxis) {
        let filter = EventFilter {
            horizontal_arrows: axis == GroupAxis::Horizontal,
            vertical_arrows: axis == GroupAxis::Vertical,
            ..EventFilter::default()
        };
        ctx.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
        let (back, forward) = match axis {
            GroupAxis::Horizontal => (Key::ArrowLeft, Key::ArrowRight),
            GroupAxis::Vertical => (Key::ArrowUp, Key::ArrowDown),
        };
        hold_keys(ctx, &[back, forward]);
        let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let last = count.saturating_sub(1);
        let before = self.current;
        if take(back) {
            self.current = self.current.saturating_sub(1);
        }
        if take(forward) {
            self.current = (self.current + 1).min(last);
        }
        if self.current != before {
            self.pending_focus = true;
        }
    }
}

#[cfg(test)]
mod tests;

/// Section 12.10 (Q171): W, A, S and D do what Up, Left, Down and Right do
/// inside a menu or a group, on every screen but Build, Battle and Result
/// and in every menu and dialog open over those, never while a text field
/// has focus. The interface library moves focus with the arrow keys before
/// a frame is drawn, so the letters are turned into arrows as the input
/// arrives, by this plugin on the library's context. Whether they are, the
/// router decides at the end of each frame for the next
/// ([`set_wasd_moves`]).
#[derive(Debug, Default)]
pub(crate) struct WasdAsArrows;

/// Where the router keeps, between frames, whether W, A, S and D move.
fn wasd_moves_id() -> Id {
    Id::unique("focus::wasd_moves")
}

/// Sets whether, from the next frame, W, A, S and D move as the arrow keys
/// do, and puts [`WasdAsArrows`] on the context if it is not there yet.
pub(crate) fn set_wasd_moves(ctx: &Context, moves: bool) {
    ctx.add_plugin(WasdAsArrows);
    ctx.data_mut(|data| data.insert_temp(wasd_moves_id(), moves));
}

/// The arrow key a letter stands for: W up, A left, S down, D right.
fn arrow_for(key: Key) -> Option<Key> {
    match key {
        Key::W => Some(Key::ArrowUp),
        Key::A => Some(Key::ArrowLeft),
        Key::S => Some(Key::ArrowDown),
        Key::D => Some(Key::ArrowRight),
        _ => None,
    }
}

impl egui::plugin::Plugin for WasdAsArrows {
    fn debug_name(&self) -> &'static str {
        "wasd_as_arrows"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut egui::RawInput) {
        let moves = ctx.data(|data| data.get_temp::<bool>(wasd_moves_id()).unwrap_or(false));
        if !moves {
            return;
        }
        for event in &mut input.events {
            if let egui::Event::Key {
                key,
                physical_key,
                modifiers,
                ..
            } = event
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.command
                && let Some(arrow) = arrow_for(*key)
            {
                *key = arrow;
                *physical_key = Some(arrow);
            }
        }
        // The letter's text would reach nothing: no text field has focus.
        input.events.retain(|event| {
            !matches!(event, egui::Event::Text(text)
                if matches!(text.as_str(), "w" | "a" | "s" | "d" | "W" | "A" | "S" | "D"))
        });
    }
}
