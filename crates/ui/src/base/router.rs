//! The screen router and the frame's entry point (SPECS.md sections 5.4 and
//! 10.1).
//!
//! Owned by package 12, which fills in every body in this file and chooses
//! the private fields of [`Ui`]: the state of each screen module, which
//! screen is open over which (Settings and the Escape menu, the Sandbox),
//! and what the base keeps between frames. It registers every screen
//! module, each of which is empty until its own package fills it.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 12 fills them"
)]

use crate::frame::{UiInput, UiOutput};

/// The interface: every screen's state between frames. `game` makes one at
/// start and calls [`Ui::frame`] once a frame.
#[derive(Debug)]
pub struct Ui {
    _private: (),
}

impl Ui {
    /// The interface as it is at start: the main menu, with nothing open.
    #[expect(
        clippy::new_without_default,
        reason = "package 12 decides whether the interface has a default"
    )]
    pub fn new() -> Ui {
        todo!()
    }

    /// Section 5.4, step 4: one frame of the interface, drawn into `ctx`
    /// between the caller's begin and end of the library's frame. It shows
    /// the screen of the view's place (`Screen::for_place`), with Settings,
    /// the Escape menu, chat and the debug tools over it as they are open,
    /// and returns what the player asked for. It changes nothing but its own
    /// state: the match changes only through the commands it returns (CA4,
    /// ST5).
    pub fn frame(&mut self, ctx: &egui::Context, input: &UiInput<'_>) -> UiOutput {
        todo!()
    }
}
