//! The input layer (SPECS.md section 5.4, step 1, and section 12.10): the
//! order a key press is handed on in, the actions it fires, the key capture
//! of the Controls page (section 10.9), and what the camera is given
//! (section 10.12). It knows no window: the event loop hands it key names
//! and positions.

use camera::{CameraInput, ScreenPoint, ViewRect};
use settings::{Action, Bindings, InputContext, KeyChord};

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

/// The input layer's state between events.
#[derive(Debug, Default)]
pub struct InputLayer {}

impl InputLayer {
    /// An input layer with nothing held.
    pub fn new() -> InputLayer {
        InputLayer::default()
    }

    /// A key went down.
    pub fn key_pressed(&mut self, press: &KeyPress, bindings: &Bindings, gate: Gate) -> KeyRoute {
        let _ = (press, bindings, gate);
        todo!()
    }

    /// A key went up. Returns whether the interface sees the release.
    pub fn key_released(&mut self, key: &str) -> bool {
        let _ = key;
        todo!()
    }

    /// Section 10.9, "Waiting for a key": the next key press is captured.
    pub fn start_capture(&mut self) {
        todo!()
    }

    /// Stops waiting for a key.
    pub fn cancel_capture(&mut self) {
        todo!()
    }

    /// Whether the next key press will be captured.
    pub fn is_capturing(&self) -> bool {
        todo!()
    }

    /// The key that was captured since this was last asked.
    pub fn take_captured(&mut self) -> Option<KeyChord> {
        todo!()
    }

    /// The actions that began since this was last asked, in order.
    pub fn take_actions(&mut self) -> Vec<Action> {
        todo!()
    }

    /// The cursor moved; `None` when it left the window.
    pub fn cursor_moved(&mut self, position: Option<ScreenPoint>) {
        let _ = position;
        todo!()
    }

    /// The middle button went down or up.
    pub fn middle_button(&mut self, pressed: bool, arena: ViewRect, over_interface: bool) {
        let _ = (pressed, arena, over_interface);
        todo!()
    }

    /// The wheel turned by `notches`; positive zooms in.
    pub fn wheel(&mut self, notches: f32, arena: ViewRect, over_interface: bool) {
        let _ = (notches, arena, over_interface);
        todo!()
    }

    /// The window lost the keyboard focus.
    pub fn focus_lost(&mut self) {
        todo!()
    }

    /// The camera's input of this frame.
    pub fn camera_input(&mut self, gate: Gate, began: &[Action]) -> CameraInput {
        let _ = (gate, began);
        todo!()
    }
}
