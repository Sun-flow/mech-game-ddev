//! The Build screen (SPECS.md sections 10.5 and 8.9). The draft plan is
//! `session`'s: this screen holds the selection and the placement ghost,
//! sends edits as `Command::Draft`, and hands the selection, the ghost and
//! the grid out in `UiOutput::world`.
//!
//! Owned by package 26, which fills in this file: the fields of [`State`],
//! the bodies of [`show`], [`ghost_starts_rotated`] and [`hint_line`], and
//! the entries of [`TEXT`]. The table of the hint line, [`HINT_LINE`],
//! belongs to the interface.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 26 fills them"
)]

use settings::{Action, Bindings};
use sim::Direction;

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

/// Section 10.5, "Placing": whether a fresh placement ghost starts rotated,
/// for a seat whose starting camera direction is `camera_up` (section 12.5:
/// the world direction that points up the screen). The ghost starts turned
/// so that the pack's width runs across the owner's screen: rotated where
/// the direction is along x, as for both seats of `duel`, and not rotated
/// where it is along y. `build.rotate` turns it from there as usual; the
/// rules of placement are not changed by it.
pub fn ghost_starts_rotated(camera_up: Direction) -> bool {
    todo!()
}

/// What names the control of one hint of the toolbar's hint line.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HintKey {
    /// A drag with the left button of the mouse, which is not rebindable
    /// (section 12.10): "Drag".
    Drag,
    /// The wheel of the mouse, which is not rebindable either: "Wheel".
    Wheel,
    /// The key bound to this action at that moment: the first of its two
    /// slots that holds one.
    Bound(Action),
}

/// What a hint says its control does.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HintEffect {
    /// "move".
    Move,
    /// "rotate".
    Rotate,
    /// "sell".
    Sell,
    /// "grid".
    Grid,
    /// "undo".
    Undo,
    /// "zoom".
    Zoom,
}

/// One hint of the toolbar's hint line: a control and what it does, shown as
/// "R: rotate".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Hint {
    /// What names the control.
    pub key: HintKey,
    /// What it does.
    pub effect: HintEffect,
}

/// Section 10.5, the toolbar: the hints of the hint line, in the order they
/// are shown. With the default keys the line reads "Drag: move · R: rotate ·
/// Delete: sell · G: grid · Ctrl+Z: undo · Wheel: zoom".
pub const HINT_LINE: [Hint; 6] = [
    Hint {
        key: HintKey::Drag,
        effect: HintEffect::Move,
    },
    Hint {
        key: HintKey::Bound(Action::BuildRotate),
        effect: HintEffect::Rotate,
    },
    Hint {
        key: HintKey::Bound(Action::BuildSell),
        effect: HintEffect::Sell,
    },
    Hint {
        key: HintKey::Bound(Action::BuildToggleGrid),
        effect: HintEffect::Grid,
    },
    Hint {
        key: HintKey::Bound(Action::BuildUndo),
        effect: HintEffect::Undo,
    },
    Hint {
        key: HintKey::Wheel,
        effect: HintEffect::Zoom,
    },
];

/// Section 10.5, the toolbar: the text of the hint line, built from
/// [`HINT_LINE`] with the keys bound at that moment (the bindings of the
/// settings in effect) and the words of the text table. It is one line of
/// small muted text between Sell and Lock in, cut at the end and never
/// wrapped where the toolbar is too narrow.
pub fn hint_line(bindings: &Bindings) -> String {
    todo!()
}

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[];
