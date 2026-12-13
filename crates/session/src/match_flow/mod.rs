//! A match against the AI, headless (SPECS.md sections 4, 7.4, 7.5 and 7.7):
//! the lobby, the state machine, timers, the plan exchange, battle pacing
//! and speed, events, the match file's contents, and the fault-injection
//! hook.
//!
//! Owned by package 21, which fills in every body in this folder and may add
//! private submodules beneath its files. This file belongs to the interface:
//! it only lists the files and re-exports their items. [`ban_vote`] (R16.10),
//! [`damage_rows`] and [`at_battle_start`] are public because a replay in the
//! game works them out with the same code (section 13.3), as are the points of a free-for-all ([`points_gained`],
//! [`points_decision`], R16.3). The rules of a round robin
//! ([`PairingHistory`], [`create_board`], [`board_result`], [`counted_units`],
//! [`half_turned`]) and [`round_robin`] are public for the same reason and for
//! its screens (sections 16.3 and 16.8).

mod fault;
mod flow;
mod pacing;
mod record;

pub use fault::corrupt_if_due;
pub(crate) use flow::{Flow, advance, command, is_decided, planning, start_ai_only_match, view};
pub use flow::{OutHow, WentOut};
pub use flow::{
    PairingHistory, PointsGain, at_battle_start, ban_vote, board_result, counted_units,
    create_board, damage_rows, half_turned, points_decision, points_gained, round_robin,
};
pub use pacing::BattlePacer;

#[cfg(test)]
pub(crate) use flow::open_online_lobby_on;
pub(crate) use flow::{
    boards_created_from, first_phase, open_online_lobby, player_gone, receive, seat_joiner,
    settle_round,
};
pub(crate) use record::match_file;
