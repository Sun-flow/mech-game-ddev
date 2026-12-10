//! The Build screen (SPECS.md sections 10.5 and 8.9). The draft plan is
//! `session`'s: this screen holds the selection and the placement ghost,
//! sends edits as `Command::Draft`, and hands the selection, the ghost and
//! the grid out in `UiOutput::world`.
//!
//! Owned by package 26, which fills in this file: the fields of [`State`],
//! the body of [`show`] and the entries of [`TEXT`].

#![expect(
    unused_variables,
    reason = "the body is a placeholder until package 26 fills it"
)]

use crate::base::context::ScreenContext;
use crate::base::text::TextEntry;

/// What the screen keeps from one frame to the next: the selection,
/// the pack being placed and the card that is open.
#[derive(Debug, Default)]
pub struct State {
    _private: (),
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {}

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[];
