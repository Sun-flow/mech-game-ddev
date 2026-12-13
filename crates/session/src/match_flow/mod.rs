//! A match against the AI, headless (SPECS.md sections 4, 7.4, 7.5 and 7.7):
//! the lobby, the state machine, timers, the plan exchange, battle pacing
//! and speed, events, the match file's contents, and the fault-injection
//! hook.
//!
//! Owned by package 21, which fills in every body in this folder and may add
//! private submodules beneath its files. This file belongs to the interface:
//! it only lists the files and re-exports their items.
//!
//! | File | Holds |
//! | --- | --- |
//! | `flow.rs` | The state of the lobby and the match, and the functions [`crate::Session`] and [`crate::online`] call into; the ban vote ([`ban_vote`], R16.10), which a replay works out with the same code; what the charts of the result screens show ([`damage_rows`], [`at_battle_start`]), which a replay in the game works out with the same code (section 13.3); the rules of a round robin ([`PairingHistory`], [`create_board`], [`board_result`], [`counted_units`]: R16.4 to R16.6) and what its screens are shown ([`round_robin`], section 16.8) |
//! | `pacing.rs` | Battle pacing: ticks per frame from real time (section 5.4, step 3) |
//! | `record.rs` | The match file's contents (section 13.3) |
//! | `fault.rs` | The fault-injection hook (section 13.7) |

mod fault;
mod flow;
mod pacing;
mod record;

pub use fault::corrupt_if_due;
pub(crate) use flow::{Flow, advance, command, planning, start_ai_only_match, view};
pub use flow::{
    PairingHistory, at_battle_start, ban_vote, board_result, counted_units, create_board,
    damage_rows, half_turned, round_robin,
};
pub use pacing::BattlePacer;

// What package 23 calls. Nothing outside this folder names these until then,
// and this file is not edited again, so the lint is allowed, not expected.
#[allow(
    unused_imports,
    reason = "called by the online module from package 23 on"
)]
pub(crate) use flow::{
    Planning, boards_created_from, open_online_lobby, open_online_lobby_on, player_gone, receive,
    seat_joiner, settle_round,
};
#[allow(
    unused_imports,
    reason = "called by the online module from package 23 on"
)]
pub(crate) use record::match_file;
