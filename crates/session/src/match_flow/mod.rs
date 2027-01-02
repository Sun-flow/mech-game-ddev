//! A match against the AI, headless (SPECS.md sections 4, 7.4, 7.5 and 7.7):
//! the lobby, the state machine, timers, the plan exchange, battle pacing
//! and speed, events, the match file's contents, and the fault-injection
//! hook.
//!
//! This file belongs to the interface: it only lists the files and re-exports
//! their items. [`damage_rows`], [`at_battle_start`] and [`round_spending`] are
//! public because a replay in the game works its charts and its "Spent" lines
//! out with the same code (section 13.3).
//! [`ban_vote`] (R16.10) and the points of a free-for-all ([`points_gained`],
//! [`points_decision`], R16.3) are public because the harness's own replay
//! needs them; the stepper of [`crate::replay`] reads them from inside the
//! crate. The rules of a round robin ([`PairingHistory`], [`create_board`],
//! [`board_result`], [`counted_units`], [`half_turned`]) and [`round_robin`]
//! are public for the harness's replay and scenarios, for what the replay in
//! the game shows of a board, and for the round robin's screens (sections 16.3
//! and 16.8). [`scores_points`] and [`is_round_robin`], the two facts of a
//! layout by which the modes differ, are public because the view hands them
//! on to the screens and the game. The rules of a round's boards in every
//! mode ([`boards_of_round`], [`board_number`], [`starting_board`],
//! [`create_round_battle`], [`result_on`], [`counted`], [`attempt_digest`],
//! with [`Fought`]) are public because the stepper and the replay in the
//! game use them as the live match does. [`ai_opponent`] (R19.5) is public
//! because the harness's replay makes an AI's plans again with the opponent
//! the live match gave it.

mod fault;
mod flow;
mod pacing;
mod record;

pub use fault::corrupt_if_due;
pub(crate) use flow::Flow;
pub use flow::Fought;
pub use flow::OutHow;
pub use flow::PairingHistory;
pub use flow::PointsGain;
pub use flow::WentOut;
pub(crate) use flow::absent_players_forfeit;
pub(crate) use flow::advance;
pub use flow::ai_opponent;
pub use flow::at_battle_start;
pub use flow::attempt_digest;
pub use flow::ban_vote;
pub use flow::board_number;
pub use flow::board_result;
pub use flow::boards_of_round;
pub(crate) use flow::command;
pub use flow::counted;
pub use flow::counted_units;
pub use flow::create_board;
pub use flow::create_round_battle;
pub use flow::damage_rows;
pub use flow::deal_round_offer;
pub(crate) use flow::deal_situation_offer;
pub(crate) use flow::give_gold_of_cards;
pub use flow::half_turned;
pub use flow::is_round_robin;
pub use flow::match_bans;
pub use flow::pack_damage;
pub(crate) use flow::picture_planning;
pub(crate) use flow::planning;
pub use flow::points_decision;
pub use flow::points_gained;
pub use flow::result_on;
pub use flow::round_robin;
pub use flow::round_spending;
pub use flow::scores_points;
pub use flow::seed_for_next_offer;
pub(crate) use flow::start_ai_only_match;
pub(crate) use flow::start_next_match_from;
pub use flow::starting_board;
pub(crate) use flow::view;
pub use pacing::BattlePacer;

pub(crate) use flow::At;
pub(crate) use flow::MatchSnap;
#[cfg(test)]
pub(crate) use flow::PlayerSnap;
pub(crate) use flow::Step;
pub(crate) use flow::at;
pub(crate) use flow::boards_created_from;
pub(crate) use flow::confirmation_of;
pub(crate) use flow::context;
pub(crate) use flow::first_phase_awaited;
pub(crate) use flow::has_person;
pub(crate) use flow::lobby_state;
pub(crate) use flow::match_id;
pub(crate) use flow::match_status;
pub(crate) use flow::open_online_lobby;
#[cfg(test)]
pub(crate) use flow::open_online_lobby_on;
pub(crate) use flow::others_are_gone;
pub(crate) use flow::out_player_may_follow;
pub(crate) use flow::phase_that_follows;
pub(crate) use flow::player_gone;
pub(crate) use flow::receive;
pub(crate) use flow::seat_joiner;
pub(crate) use flow::settle_round;
pub(crate) use flow::shares;
pub(crate) use flow::snapshot;
pub(crate) use record::match_file;
