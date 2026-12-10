//! What a screen is handed each frame.
//!
//! Owned by package 12, which may add to [`ScreenContext`] what its theme,
//! scale, focus and text lookup need a screen to reach. The three fields
//! here are the interface package 2 fixed: the screens' `show` functions
//! take this type.

use crate::frame::{UiInput, UiOutput};

/// What a screen draws into, reads and writes for one frame. A screen
/// shows what [`UiInput`] says and pushes what the player asks onto
/// [`UiOutput`]; it keeps its own state (what is open, staged or typed)
/// in its module's `State`.
#[derive(Debug)]
pub struct ScreenContext<'a, 'b> {
    /// The interface library's context for this frame.
    pub egui: &'a egui::Context,
    /// What the interface was given for this frame.
    pub input: &'a UiInput<'b>,
    /// What the frame returns, as far as it is gathered.
    pub out: &'a mut UiOutput,
}
