//! The match rules outside a battle (SPECS.md sections 8.8 to 8.11): the
//! match state, the economy, plan validation, bans, the round result and the
//! end of the match.
//!
//! `session` keeps the match state and calls these functions; every client
//! applies the same functions to the same inputs, so every client reaches the
//! same state.

mod bans;
mod economy;
mod experience;
mod match_state;
mod plan;
mod result;

pub use bans::apply_bans;
pub use bans::is_banned;
pub use bans::validate_ban_list;
pub use bans::validate_ban_list_up_to;
pub use economy::army_value;
pub use economy::begin_round;
pub use economy::tech_cost;
pub use economy::techs_cost;
pub use experience::after_levels;
pub use experience::can_level;
pub use experience::kill_experience;
pub use experience::level_threshold;
pub use experience::pack_experience;
pub use experience::record_experience;
pub use match_state::MatchRules;
pub use match_state::MatchState;
pub use match_state::OwnedTech;
pub use match_state::PackTotals;
pub use match_state::PlacedPack;
pub use match_state::PlayerState;
pub use match_state::StatTotals;
pub use match_state::new_match;
pub use match_state::new_match_with;
pub use plan::LevelFault;
pub use plan::PlacementFault;
pub(crate) use plan::PlanError;
pub use plan::PlanFault;
pub use plan::PlannedPack;
pub use plan::PlannedTech;
pub use plan::RoundPlan;
pub use plan::TechFault;
pub use plan::apply_plan;
pub use plan::check_placement;
pub use plan::own_pack_boxes;
pub use plan::pack_box;
pub use plan::rects_overlap;
pub use plan::validate_plan;
pub use result::LpLoss;
pub use result::MatchDecision;
pub use result::RoundOutcome;
pub use result::RoundResult;
pub use result::apply_round_result;
pub use result::match_decision;
pub use result::put_out;
pub use result::record_statistics;
pub use result::round_result;
pub use result::unit_value;
