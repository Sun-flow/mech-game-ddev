//! An online match, headless (SPECS.md sections 7.1 to 7.3 and 7.5 to 7.12):
//! hosting and joining, lobby messages, relaying, confirmation between
//! clients, late and gone players, surrender, leaving, rematch and chat.
//!
//! Owned by package 23, which fills in every body in this folder and may add
//! private submodules beneath its files.
//!
//! This module stands between the transport and the match flow. Coming in,
//! it decodes what arrived, applies the checks of R7.3, R7.4 and R7.19 (and,
//! on the host, relays, R7.20), and hands the flow each message that is due
//! (`match_flow::receive`). Going out, it turns the messages the flow wrote
//! into transport requests: to the host, or as the host to every client. It
//! compares digests and tells the flow how a round's confirmation ended
//! (`match_flow::settle_round`), watches who is late and gone
//! (`match_flow::player_gone`), and asks for a mismatch report when one is
//! due.
//!
//! Against the AI there is no network session (section 4.3), and a match
//! runs without this module.

mod commands;
mod state;
mod traffic;
mod view;

pub(crate) use commands::command;
pub(crate) use commands::intercept;
pub(crate) use state::Online;
pub(crate) use traffic::receive;
pub(crate) use traffic::send;
pub(crate) use view::view;
