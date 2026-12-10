//! The pieces several screens share (SPECS.md sections 7.6, 10.1, 10.11,
//! 12.6 and 12.9): the team swatch, the kind icon, the LP strip, the banner
//! line, the confirmation dialog and the chat panel, with the base's part
//! of the text table.
//!
//! Owned by package 12, which writes the pieces and fills in [`TEXT`]. The
//! swatch and the icon are painted from `render`'s team and look tables
//! (UI8, UI9).

use super::text::TextEntry;

/// The base's part of the text table: the texts several screens share.
pub const TEXT: &[TextEntry] = &[];
