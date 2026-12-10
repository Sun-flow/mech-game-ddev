//! The base of the interface: what every screen is built on (SPECS.md
//! sections 10.1, 10.11, 10.13, 11 and 12.12).
//!
//! This file and [`text`] are written by package 2. Every other file here is
//! package 12's, which fills it in before any screen package starts.
//!
//! | Module | Holds | Package |
//! | --- | --- | --- |
//! | [`text`] | The shape of the text table and the list of its parts | 2 |
//! | [`context`] | What a screen is handed each frame | 12 |
//! | [`router`] | [`router::Ui`]: which screen is up, and the frame's entry point | 12 |
//! | [`theme`] | Colours, type sizes and spacing | 12 |
//! | [`scale`] | Points, the interface scale and the layout rules of section 10.13 | 12 |
//! | [`focus`] | Focus and the keyboard rules of section 10.1 | 12 |
//! | [`pieces`] | The pieces several screens share, and their texts | 12 |
//! | [`access`] | The accessibility checks, as a harness every screen plugs into | 12 |

pub mod access;
pub mod context;
pub mod focus;
pub mod pieces;
pub mod router;
pub mod scale;
pub mod text;
pub mod theme;
