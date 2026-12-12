//! The input layer (SPECS.md section 5.4, step 1, and section 12.10): the
//! order a key press is handed on in, the actions it fires, the key capture
//! of the Controls page (section 10.9), and what the camera is given
//! (section 10.12). It knows no window: the event loop hands it key names
//! and positions.
//!
//! "What the interface does not use is translated through the input-action
//! table into actions" (section 5.4). Only Space and the arrow keys,
//! pressed without Ctrl or Alt, are both a binding's and a focused
//! control's to use (section 12.10, Q153 and Q156), and the interface says
//! which it used only in its pass of the frame (`UiOutput::keys_taken`).
//! So the action of such a press waits for that pass
//! ([`InputLayer::interface_used`]) and begins after it, unless the key
//! was taken; every other press fires as it arrives. Where a key has no
//! fixed meaning the interface does not list it, and its binding fires
//! whatever has focus: Space on the Build, Battle and Result screens with
//! the setting "Arrow keys move packs" off (Q216), and the arrow keys in
//! the field of the Build screen unless they move packs (Q222).

use camera::{CameraInput, ScreenPoint, ViewRect};
use settings::{Action, Bindings, InputContext, KeyChord, actions::is_active};

#[cfg(test)]
mod tests;

/// A key that went down.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeyPress {
    /// The key's physical name, as the window library names it.
    pub key: String,
    /// Whether Ctrl is held.
    pub ctrl: bool,
    /// Whether Alt is held.
    pub alt: bool,
    /// Whether the press is a repeat of a key that is held down.
    pub repeat: bool,
}

/// What decides where a key press goes and which actions may fire.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gate {
    /// The state of the game, for the "Active when" column.
    pub context: InputContext,
    /// Whether a text field has focus.
    pub text_field: bool,
    /// Whether a menu or a dialog is open.
    pub menu_open: bool,
}

/// Where a key press went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyRoute {
    /// Nothing else sees it.
    Swallowed,
    /// It was taken as this action before the interface, and goes no
    /// further.
    Before(Action),
    /// The interface sees it, and this action, if any, is bound to it. The
    /// action has fired, except on Space and the arrow keys pressed alone:
    /// there it fires after the interface's pass of this frame, and only
    /// when no focused control used the key (section 12.10).
    Interface(Option<Action>),
}

impl KeyRoute {
    /// Whether the character the key types reaches the interface. A key is
    /// an action's or the interface's to type with, never both: the press
    /// of a key that an action is bound to types nothing, so the T that
    /// opens the chat does not land in the chat's field. (While a text field has focus no
    /// action fires, and every key types.)
    pub fn types_text(self) -> bool {
        self == KeyRoute::Interface(None)
    }
}

/// The keys that are modifiers of a binding or have a fixed meaning as one
/// (section 12.10): pressed alone, none is the key a slot waits for.
const MODIFIER_KEYS: [&str; 6] = [
    "ControlLeft",
    "ControlRight",
    "AltLeft",
    "AltRight",
    "ShiftLeft",
    "ShiftRight",
];

/// The camera actions that last while their key is held (section 10.12).
const HELD_CAMERA_ACTIONS: [Action; 8] = [
    Action::CameraPanUp,
    Action::CameraPanDown,
    Action::CameraPanLeft,
    Action::CameraPanRight,
    Action::CameraRotateLeft,
    Action::CameraRotateRight,
    Action::CameraZoomIn,
    Action::CameraZoomOut,
];

/// The keys that a focused control of the interface may use although an
/// action is bound to them (section 12.10, Q153, Q156 and Q216): the keys
/// `UiOutput::keys_taken` can list, by their physical names.
const INTERFACE_KEYS: [&str; 5] = ["Space", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"];

/// A press of one of the [`INTERFACE_KEYS`], alone, whose action waits for
/// the interface's pass of the frame. Its action therefore begins one frame
/// after the actions of other keys pressed in the same frame, even ones
/// pressed after it.
#[derive(Debug)]
struct Waiting {
    key: String,
    action: Action,
    /// Whether the key is still down.
    down: bool,
    /// Whether a menu or dialog was already open when the key went down:
    /// only then does `display.toggle_fullscreen` fire under the menu. A
    /// press that a control used to open a menu is that control's.
    under_menu: bool,
}

/// A camera action that lasts while its key is held.
#[derive(Debug)]
struct Held {
    key: String,
    action: Action,
    /// Whether the key was pressed with Ctrl or Alt: then the interface
    /// never saw it, and cannot have it.
    before_interface: bool,
}

/// The input layer's state between events.
#[derive(Debug, Default)]
pub struct InputLayer {
    /// Whether the next key press is captured for the Controls page.
    capturing: bool,
    /// The captured key, until the next frame takes it.
    captured: Option<KeyChord>,
    /// The actions that began since the last frame, in order.
    began: Vec<Action>,
    /// The presses whose action waits for the interface's pass, in order.
    waiting: Vec<Waiting>,
    /// The held camera actions, each with the key that holds it.
    held: Vec<Held>,
    /// The keys a focused control used in the interface's last pass: no
    /// held action lasts by them while they are listed.
    interface_keys: Vec<String>,
    /// The keys that are down and whose press the interface did not see:
    /// their repeats and their release are kept from it too.
    taken: Vec<String>,
    /// Where the cursor is, while it is inside the window.
    cursor: Option<ScreenPoint>,
    /// Whether the middle and the right button are held in a drag of the
    /// camera, in that order: the drag lasts while either is (section
    /// 10.12; A123).
    drag_buttons: [bool; 2],
    /// The wheel notches since the last frame.
    notches: f32,
}

/// The actions that fire under an open menu: `display.toggle_fullscreen`,
/// and `feedback.open`, which opens the Feedback screen "on every screen
/// while no text field has focus and no dialog is showing" (section 10.14,
/// Q229); the interface decides whether a dialog shows.
fn fires_under_menu(action: Action) -> bool {
    matches!(
        action,
        Action::DisplayToggleFullscreen | Action::FeedbackOpen
    )
}

impl InputLayer {
    /// An input layer with nothing held.
    pub fn new() -> InputLayer {
        InputLayer::default()
    }

    /// A key went down: section 5.4, step 1. A key that is being captured
    /// reaches nothing else. Otherwise, unless a text field has focus or a
    /// menu is open, a press with Ctrl or Alt that matches the binding of
    /// an active action is that action and goes no further. Every other
    /// press is the interface's to see, and fires the action bound to it
    /// unless a text field has focus; under an open menu only
    /// `display.toggle_fullscreen` and `feedback.open` fire. The action of Space or an arrow
    /// key pressed alone waits for [`InputLayer::interface_used`].
    pub fn key_pressed(&mut self, press: &KeyPress, bindings: &Bindings, gate: Gate) -> KeyRoute {
        if self.capturing {
            self.capture(press);
            return KeyRoute::Swallowed;
        }
        if press.repeat {
            return if self.is_taken(&press.key) {
                KeyRoute::Swallowed
            } else {
                KeyRoute::Interface(None)
            };
        }
        self.taken.retain(|taken| *taken != press.key);
        if gate.text_field {
            return KeyRoute::Interface(None);
        }
        let chord = KeyChord {
            key: press.key.clone(),
            ctrl: press.ctrl,
            alt: press.alt,
        };
        let bound = bindings.action_for(&chord, gate.context);
        match bound {
            Some(action) if (press.ctrl || press.alt) && !gate.menu_open => {
                self.begin(action, &press.key, true);
                self.taken.push(press.key.clone());
                KeyRoute::Before(action)
            }
            _ => {
                let fired = bound.filter(|&action| !gate.menu_open || fires_under_menu(action));
                let interface_first =
                    !press.ctrl && !press.alt && INTERFACE_KEYS.contains(&press.key.as_str());
                match fired {
                    // A focused control may use this key: the interface
                    // says so in this frame's pass.
                    Some(action) if interface_first => self.waiting.push(Waiting {
                        key: press.key.clone(),
                        action,
                        down: true,
                        under_menu: gate.menu_open,
                    }),
                    Some(action) => self.begin(action, &press.key, false),
                    None => {}
                }
                KeyRoute::Interface(fired)
            }
        }
    }

    /// The interface's pass of this frame is over (section 5.4; section
    /// 12.10, Q153 and Q156): `keys_taken` are the keys a focused control
    /// used in it, as `UiOutput::keys_taken` lists them, and `text_field`
    /// and `menu_open` say what has the input after it.
    ///
    /// The presses of Space and the arrow keys that waited for the pass are
    /// settled: a press whose key was taken is the control's and fires
    /// nothing, then or later; so does a press after which a text field has
    /// focus or a menu is open, when no action fires (the list is empty
    /// then), `display.toggle_fullscreen` under a menu excepted. Every
    /// other press begins its action now, for the next frame to carry out,
    /// like the commands of the same pass. A key that is held does not hold
    /// its camera action while it is listed.
    pub fn interface_used(&mut self, keys_taken: &[KeyChord], text_field: bool, menu_open: bool) {
        self.interface_keys = keys_taken
            .iter()
            .filter(|chord| !chord.ctrl && !chord.alt)
            .map(|chord| chord.key.clone())
            .collect();
        for press in std::mem::take(&mut self.waiting) {
            let taken = self.interface_keys.contains(&press.key);
            let fires_anyway = press.under_menu && fires_under_menu(press.action);
            let swallowed = text_field || (menu_open && !fires_anyway);
            if taken || swallowed {
                continue;
            }
            self.began.push(press.action);
            if press.down {
                self.hold(press.action, &press.key, false);
            }
        }
    }

    /// A key went up. Returns whether the interface sees the release: it
    /// does not when it did not see the press.
    pub fn key_released(&mut self, key: &str) -> bool {
        self.held.retain(|held| held.key != key);
        for press in &mut self.waiting {
            press.down &= press.key != key;
        }
        let was_taken = self.is_taken(key);
        self.taken.retain(|taken| taken != key);
        !was_taken
    }

    /// Section 10.9, "Waiting for a key": the next key press is captured.
    pub fn start_capture(&mut self) {
        self.capturing = true;
    }

    /// Stops waiting for a key.
    pub fn cancel_capture(&mut self) {
        self.capturing = false;
    }

    /// Whether the next key press will be captured.
    #[cfg(test)]
    pub fn is_capturing(&self) -> bool {
        self.capturing
    }

    /// The key that was captured since this was last asked: it is handed to
    /// the interface for one frame.
    pub fn take_captured(&mut self) -> Option<KeyChord> {
        self.captured.take()
    }

    /// The actions that began since this was last asked, in order.
    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.began)
    }

    /// The cursor moved; `None` when it left the window.
    pub fn cursor_moved(&mut self, position: Option<ScreenPoint>) {
        self.cursor = position;
    }

    /// The middle button went down or up. A press on the arena view, where
    /// nothing of the interface floats over it, starts a drag of the
    /// camera; the release ends it.
    pub fn middle_button(&mut self, pressed: bool, arena: ViewRect, over_interface: bool) {
        self.drag_button(0, pressed, arena, over_interface);
    }

    /// The right button went down or up: it drags the camera as the middle
    /// button does (section 10.12; A123).
    pub fn right_button(&mut self, pressed: bool, arena: ViewRect, over_interface: bool) {
        self.drag_button(1, pressed, arena, over_interface);
    }

    /// One of the two buttons that drag the camera went down or up. A press
    /// starts a drag only on open arena; while a drag is under way a press
    /// of the other button joins it wherever the cursor is, and the drag
    /// lasts until both are released (section 10.12, A123).
    fn drag_button(&mut self, button: usize, pressed: bool, arena: ViewRect, over_interface: bool) {
        self.drag_buttons[button] =
            pressed && (self.is_dragging() || (!over_interface && self.cursor_is_in(arena)));
    }

    fn is_dragging(&self) -> bool {
        self.drag_buttons.iter().any(|&held| held)
    }

    /// Whether the cursor is inside one of `rects`: the parts of the arena
    /// view that the interface covers (`UiOutput::arena_covers`).
    pub fn cursor_is_in_any(&self, rects: &[ViewRect]) -> bool {
        rects.iter().any(|&rect| self.cursor_is_in(rect))
    }

    /// The wheel turned by `notches`; positive zooms in. It zooms the
    /// camera while the cursor is on the arena view and nothing of the
    /// interface floats under it.
    pub fn wheel(&mut self, notches: f32, arena: ViewRect, over_interface: bool) {
        if !over_interface && self.cursor_is_in(arena) {
            self.notches += notches;
        }
    }

    /// The window lost the keyboard focus: no key or button counts as held
    /// any more, because its release may never arrive.
    pub fn focus_lost(&mut self) {
        self.held.clear();
        for press in &mut self.waiting {
            press.down = false;
        }
        self.taken.clear();
        self.drag_buttons = [false; 2];
        self.notches = 0.0;
    }

    /// The camera's input of this frame: the held actions, the presses
    /// among the actions that `began` this frame (a zoom key that was
    /// pressed counts as held for this frame), the wheel, the drag and the
    /// cursor. Nothing while a menu, a dialog or a text field has the
    /// input (W6), or in a state where the camera actions are not active.
    /// A key that a focused control of the interface used in its last pass
    /// holds no action (section 12.10).
    pub fn camera_input(&mut self, gate: Gate, began: &[Action]) -> CameraInput {
        let zoom_notches = std::mem::take(&mut self.notches);
        let camera_applies = is_active(Action::CameraPanUp, gate.context);
        if gate.text_field || gate.menu_open || !camera_applies {
            return CameraInput::default();
        }
        let held = |action: Action| {
            self.held.iter().any(|held| {
                held.action == action
                    && (held.before_interface || !self.interface_keys.contains(&held.key))
            })
        };
        CameraInput {
            pan_up: held(Action::CameraPanUp),
            pan_down: held(Action::CameraPanDown),
            pan_left: held(Action::CameraPanLeft),
            pan_right: held(Action::CameraPanRight),
            rotate_left: held(Action::CameraRotateLeft),
            rotate_right: held(Action::CameraRotateRight),
            // "A zoom key steps at once when pressed": also when it was
            // let go again before this frame.
            zoom_in: held(Action::CameraZoomIn) || began.contains(&Action::CameraZoomIn),
            zoom_out: held(Action::CameraZoomOut) || began.contains(&Action::CameraZoomOut),
            zoom_notches,
            recentre: began.contains(&Action::CameraRecentre),
            reset_rotation: began.contains(&Action::CameraResetRotation),
            drag: self.cursor.filter(|_| self.is_dragging()),
            cursor: self.cursor,
        }
    }

    /// Takes a key press for the slot that waits for one. A modifier alone
    /// and a key that repeats are not that key: the wait goes on.
    fn capture(&mut self, press: &KeyPress) {
        if press.repeat || MODIFIER_KEYS.contains(&press.key.as_str()) {
            return;
        }
        self.capturing = false;
        self.captured = Some(KeyChord {
            key: press.key.clone(),
            ctrl: press.ctrl,
            alt: press.alt,
        });
        self.taken.push(press.key.clone());
    }

    /// An action began with the press of `key`, which stays down.
    fn begin(&mut self, action: Action, key: &str, before_interface: bool) {
        self.began.push(action);
        self.hold(action, key, before_interface);
    }

    /// A camera action that lasts while its key is held is held by `key`.
    fn hold(&mut self, action: Action, key: &str, before_interface: bool) {
        if HELD_CAMERA_ACTIONS.contains(&action) {
            self.held.retain(|held| held.key != key);
            self.held.push(Held {
                key: key.to_string(),
                action,
                before_interface,
            });
        }
    }

    fn is_taken(&self, key: &str) -> bool {
        self.taken.iter().any(|taken| taken == key)
    }

    fn cursor_is_in(&self, view: ViewRect) -> bool {
        self.cursor.is_some_and(|cursor| {
            (view.x..view.x + view.width).contains(&cursor.x)
                && (view.y..view.y + view.height).contains(&cursor.y)
        })
    }
}
