//! The Battle screen (SPECS.md section 10.6).
//!
//! Owned by package 27, which fills in this file: the fields of [`State`],
//! the body of [`show`] and the entries of [`TEXT`].

#![expect(
    unused_variables,
    reason = "the body is a placeholder until package 27 fills it"
)]

use crate::base::context::ScreenContext;
use crate::base::text::TextEntry;

/// What the screen keeps from one frame to the next: the damage
/// numbers that are still shown.
#[derive(Debug, Default)]
pub struct State {
    _private: (),
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {}

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[];
