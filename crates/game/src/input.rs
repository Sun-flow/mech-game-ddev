//! The input layer (SPECS.md section 5.4, step 1, and section 12.10): the
//! order a key press is handed on in, the actions it fires, the key capture
//! of the Controls page (section 10.9), and what the camera is given
//! (section 10.12). It knows no window: the event loop hands it key names
//! and positions.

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
    /// The interface sees it; what the interface does not use fired this
    /// action, if any.
    Interface(Option<Action>),
}

impl KeyRoute {
    /// Whether the character the key types reaches the interface. A key is
    /// an action's or the interface's to type with, never both: the press
    /// that fired an action types nothing, so the T that opens the chat
    /// does not land in the chat's field. (While a text field has focus no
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

/// The input layer's state between events.
#[derive(Debug, Default)]
pub struct InputLayer {
    /// Whether the next key press is captured for the Controls page.
    capturing: bool,
    /// The captured key, until the next frame takes it.
    captured: Option<KeyChord>,
    /// The actions that began since the last frame, in order.
    began: Vec<Action>,
    /// The held camera actions, each with the key that holds it.
    held: Vec<(String, Action)>,
    /// The keys that are down and whose press the interface did not see:
    /// their repeats and their release are kept from it too.
    taken: Vec<String>,
    /// Where the cursor is, while it is inside the window.
    cursor: Option<ScreenPoint>,
    /// Whether the middle button drags the camera.
    dragging: bool,
    /// The wheel notches since the last frame.
    notches: f32,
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
    /// `display.toggle_fullscreen` fires.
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
                self.begin(action, &press.key);
                self.taken.push(press.key.clone());
                KeyRoute::Before(action)
            }
            _ => {
                let fired = bound
                    .filter(|&action| !gate.menu_open || action == Action::DisplayToggleFullscreen);
                if let Some(action) = fired {
                    self.begin(action, &press.key);
                }
                KeyRoute::Interface(fired)
            }
        }
    }

    /// A key went up. Returns whether the interface sees the release: it
    /// does not when it did not see the press.
    pub fn key_released(&mut self, key: &str) -> bool {
        self.held.retain(|(held, _)| held != key);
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
        self.dragging = pressed && !over_interface && self.cursor_is_in(arena);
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
        self.taken.clear();
        self.dragging = false;
        self.notches = 0.0;
    }

    /// The camera's input of this frame: the held actions, the presses
    /// among the actions that `began` this frame (a zoom key that was
    /// pressed counts as held for this frame), the wheel, the drag and the
    /// cursor. Nothing while a menu, a dialog or a text field has the
    /// input (W6), or in a state where the camera actions are not active.
    pub fn camera_input(&mut self, gate: Gate, began: &[Action]) -> CameraInput {
        let zoom_notches = std::mem::take(&mut self.notches);
        let camera_applies = is_active(Action::CameraPanUp, gate.context);
        if gate.text_field || gate.menu_open || !camera_applies {
            return CameraInput::default();
        }
        let held = |action: Action| self.held.iter().any(|(_, held)| *held == action);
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
            drag: self.cursor.filter(|_| self.dragging),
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

    /// An action began with the press of `key`.
    fn begin(&mut self, action: Action, key: &str) {
        self.began.push(action);
        if HELD_CAMERA_ACTIONS.contains(&action) {
            self.held.retain(|(held, _)| held != key);
            self.held.push((key.to_string(), action));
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
