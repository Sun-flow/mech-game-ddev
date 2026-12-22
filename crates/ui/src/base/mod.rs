//! The base of the interface: what every screen is built on (SPECS.md
//! sections 10.1, 10.11, 10.13, 11 and 12.12).
//!
//! The table of colours in [`theme`] and the fixed measures in [`scale`] are
//! the interface's.
//!
//! | Module | Holds |
//! | --- | --- |
//! | [`text`] | The shape of the text table and the list of its parts |
//! | [`context`] | What a screen is handed each frame |
//! | [`router`] | [`router::Ui`]: which screen is up, and the frame's entry point |
//! | [`theme`] | Colours (the table of section 12.12, with the tier stripes), type sizes and spacing |
//! | [`scale`] | Points, the interface scale and the layout rules of section 10.13; the fixed measures of the match screens |
//! | [`focus`] | Focus and the keyboard rules of section 10.1 |
//! | [`pieces`] | The pieces several screens share, and their texts |
//! | `card_icons` | The icons of the reinforcement cards' categories |
//! | `card_texts` | The names and texts of the reinforcement cards |
//! | `controls` | The stepper, the primary button, the alert and success lines, the invite code |
//! | `access` | The accessibility checks, as a harness every screen plugs into; compiled for tests only |

#[cfg(test)]
pub(crate) mod access;
pub(crate) mod card_icons;
pub(crate) mod card_texts;
pub mod context;
pub(crate) mod controls;
pub(crate) mod focus;
pub(crate) mod pieces;
pub(crate) mod router;
pub mod scale;
pub mod text;
pub mod theme;

/// Section 13.1 (Q296): the texts of the message box `game` shows when the
/// game cannot start, the base's only texts used outside `ui`.
pub use pieces::CANNOT_START;
pub use pieces::CANNOT_START_LOG;
