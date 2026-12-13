//! A match against the AI, headless (SPECS.md sections 4, 7.4, 7.5 and 7.7):
//! the lobby, the state machine, timers, the plan exchange, battle pacing
//! and speed, events, the match file's contents, and the fault-injection
//! hook.
//!
//! Owned by package 21, which fills in every body in this folder and may add
//! private submodules beneath its files. This file belongs to the interface:
//! it only lists the files and re-exports their items. [`ban_vote`] (R16.10),
//! [`points_gained`] and [`points_decision`] (R16.3), [`damage_rows`] and
//! [`at_battle_start`] are public because a replay in the game works them
//! out with the same code (section 13.3).

mod fault;
mod flow;
mod pacing;
mod record;

pub use fault::corrupt_if_due;
pub(crate) use flow::{Flow, advance, command, is_decided, planning, start_ai_only_match, view};
pub use flow::{
    PointsGain, at_battle_start, ban_vote, damage_rows, points_decision, points_gained,
};
pub use pacing::BattlePacer;

#[cfg(test)]
pub(crate) use flow::open_online_lobby_on;
pub(crate) use flow::{
    first_phase, open_online_lobby, player_gone, receive, seat_joiner, settle_round,
};
pub(crate) use record::match_file;
