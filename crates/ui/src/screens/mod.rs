//! The screens, one module each (SPECS.md section 10).
//!
//! Every module has the same three things, which the
//! router and the text table rely on: `State`, what the screen keeps from
//! one frame to the next, starting as its default; `show`, which draws the
//! screen for one frame; and `TEXT`, its part of the text table (the debug
//! screen has none).
//!
//! | Module | Screen |
//! | --- | --- |
//! | [`main_menu`] | 10.2 Main menu and the Join panel |
//! | [`lobby`] | 10.3 Lobby |
//! | [`draft_ban`] | 10.4 Draft/ban |
//! | [`build`] | 10.5 Build |
//! | [`battle`] | 10.6 Battle |
//! | [`round_result`] | 10.7 Round result |
//! | [`game_over`] | 10.8 Game over |
//! | [`settings`] | 10.9 Settings and display modes |
//! | [`escape_menu`] | 10.10 Escape menu |
//! | [`feedback`] | 10.14 Feedback |
//! | [`units`] | 10.15 Units |
//! | [`replays`] | 10.16 Replays |
//! | [`sandbox`] | 13.7 Sandbox |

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
