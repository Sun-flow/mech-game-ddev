//! The match rules outside a battle (SPECS.md sections 8.8 to 8.11): the
//! match state, the economy, plan validation, bans, the round result and the
//! end of the match.
//!
//! Owned by package 15, which fills in every body in this folder. `session`
//! keeps the match state and calls these functions; every client applies the
//! same functions to the same inputs, so every client reaches the same state.

mod bans;
mod economy;
mod match_state;
mod plan;
mod result;

pub use bans::{apply_bans, is_banned, validate_ban_list};
pub use economy::{army_value, begin_round, round_gold, tech_cost};
pub use match_state::{
    MatchState, OwnedTech, PackTotals, PlacedPack, PlayerState, StatTotals, new_match,
};
pub use plan::{
    PlacementFault, PlanError, PlanFault, PlannedPack, PlannedTech, RoundPlan, TechFault,
    apply_plan, check_placement, pack_box, rects_overlap, validate_plan,
};
pub use result::{
    LpLoss, MatchDecision, RoundOutcome, RoundResult, apply_round_result, match_decision, put_out,
    record_statistics, round_result,
};
