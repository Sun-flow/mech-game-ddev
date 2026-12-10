//! The pieces several screens share (SPECS.md sections 7.6, 10.1, 10.11,
//! 12.6 and 12.9): the team swatch, the kind icon, the LP strip, the banner
//! line, the confirmation dialog and the chat panel, with the base's part
//! of the text table.
//!
//! Owned by package 12, which writes the pieces and fills in [`TEXT`]. The
//! swatch and the icon are painted from `render`'s team and look tables
//! (UI8, UI9).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 12 fills them"
)]

use settings::KeyChord;

use super::text::TextEntry;

/// The label of a key chord as a player reads it, for the Build screen's hint
/// line and tooltips (section 10.5) and the Controls page (section 10.9):
/// "R" for `KeyR`, "Ctrl+Z" for `Ctrl+KeyZ`. One function, so every screen
/// names a key the same way.
pub fn key_label(chord: &KeyChord) -> String {
    todo!()
}

/// The base's part of the text table: the texts several screens share.
pub const TEXT: &[TextEntry] = &[];
