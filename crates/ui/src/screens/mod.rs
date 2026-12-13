//! The screens, one module each (SPECS.md section 10).
//!
//! Written by package 2. Every module has the same three things, which the
//! router and the text table rely on: `State`, what the screen keeps from
//! one frame to the next, starting as its default; `show`, which draws the
//! screen for one frame; and `TEXT`, its part of the text table (the debug
//! screen has none). A screen package changes only its own modules.
//!
//! | Module | Screen | Package |
//! | --- | --- | --- |
//! | [`main_menu`] | 10.2 Main menu and the Join panel | 25 |
//! | [`lobby`] | 10.3 Lobby | 25 |
//! | [`draft_ban`] | 10.4 Draft/ban | 27 |
//! | [`build`] | 10.5 Build | 26 |
//! | [`battle`] | 10.6 Battle | 27 |
//! | [`round_result`] | 10.7 Round result | 27 |
//! | [`game_over`] | 10.8 Game over | 27 |
//! | [`settings`] | 10.9 Settings and display modes | 25 |
//! | [`escape_menu`] | 10.10 Escape menu | 27 |
//! | [`feedback`] | 10.14 Feedback | 36 |
//! | [`units`] | 10.15 Units | playtest 1 |
//! | [`replays`] | 10.16 Replays | playtest 2 |
//! | [`sandbox`] | 13.7 Sandbox | 31 |

pub mod battle;
pub mod build;
pub mod draft_ban;
pub mod escape_menu;
pub mod feedback;
pub mod game_over;
pub mod lobby;
pub mod main_menu;
pub mod replays;
pub mod round_result;
pub mod sandbox;
pub mod settings;
pub(crate) mod units;
