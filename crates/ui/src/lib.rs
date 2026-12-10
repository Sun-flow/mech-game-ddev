//! Every screen of the interface, the theme and the text table (SPECS.md
//! sections 10 to 12).
//!
//! Once a frame `game` calls [`Ui::frame`] with the session's view, the
//! settings, the camera and what only `game` knows; the interface draws its
//! screens into the interface library's context and returns the commands for
//! `session`, the requests for `game`, and what it wants of the camera and
//! of the world's drawing (section 5.4, steps 4 and 5). It holds no game
//! rule and no match data of its own: what it shows comes from the view,
//! and what the player asks goes out as a command (CA4, ST5). It never reads
//! a clock (R5.3), a file, the window or the network.
//!
//! It knows `sim` and `protocol` (read-only types), `session` (the view and
//! the commands), `settings`, `camera`, and of `render` the look and team
//! tables only (section 5.1): a kind icon and a team swatch are painted from
//! the same rows the world is drawn from (UI8, UI9).
//!
//! # Modules and the packages that own them
//!
//! Package 2 wrote every public type and signature and every `mod.rs`. Each
//! later package fills in its own files and changes nothing outside them; it
//! may add private submodules beneath a file it owns. An interface changes
//! only in a pull request of its own (section 15.6).
//!
//! | Module | Holds | Package |
//! | --- | --- | --- |
//! | `screen` | The screen list and which screen each state of the match shows | 2 |
//! | [`frame`] | What a frame is given and what it returns: plain data | 2 |
//! | [`base::text`] | The shape of the text table and its parts | 2 |
//! | [`base`], the other files | Theme, scale, focus, the router, shared pieces, the accessibility harness | 12 |
//! | [`screens::main_menu`], [`screens::lobby`], [`screens::settings`] | The screens outside a match | 25 |
//! | [`screens::build`] | The Build screen | 26 |
//! | [`screens::draft_ban`], [`screens::battle`], [`screens::round_result`], [`screens::game_over`], [`screens::escape_menu`] | The other match screens | 27 |
//! | [`debug`] | The requests and choices of the debug tools | 2 |
//! | [`debug::overlay`], [`debug::panel`], [`screens::sandbox`] | The debug tools | 31 |
//!
//! Package 32, the accessibility pass, goes over every screen once they all
//! exist.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod base;
pub mod debug;
pub mod frame;
mod screen;
pub mod screens;

pub use base::router::Ui;
pub use screen::Screen;
