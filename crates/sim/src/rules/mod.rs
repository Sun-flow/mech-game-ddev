//! The match rules outside a battle (SPECS.md sections 8.8 to 8.11): the
//! match state, the economy, the reinforcement cards' offer and taking
//! (R20.2 to R20.10), plan validation, bans, the round result and the end
//! of the match.
//!
//! `session` keeps the match state and calls these functions; every client
//! applies the same functions to the same inputs, so every client reaches the
//! same state.

mod bans;
mod cards;
mod economy;
mod experience;
mod match_state;
mod plan;
mod result;
pub mod situation;

pub use bans::apply_bans;
pub use bans::is_banned;
pub use bans::validate_ban_list;
pub use bans::validate_ban_list_up_to;
pub use cards::CardChoice;
pub use cards::GivenDrop;
pub use cards::HeldCard;
pub use cards::Offer;
pub use cards::OfferedCard;
pub use cards::bought_level;
pub use cards::can_be_cross_trained;
pub use cards::can_take;
pub use cards::card_cost;
pub use cards::deal_offer;
pub use cards::draw_offer;
pub use cards::drop_paid;
pub use cards::drops_given;
pub use cards::grant_card_gold;
pub use cards::has_beacon;
pub use cards::has_offer;
pub use cards::level_price;
pub use cards::may_place_beacon;
pub use cards::moves_per_round;
pub use cards::next_tech_price;
pub use cards::open_kinds;
pub use cards::pack_price;
pub use cards::packs_per_round;
pub use cards::pool;
pub use cards::sells_per_round;
pub use cards::tech_applies_for;
pub use cards::techs_price;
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
pub use match_state::GoldSpent;
pub use match_state::MatchRules;
pub use match_state::MatchState;
pub use match_state::OwnedTech;
pub use match_state::PackTotals;
pub use match_state::PlacedPack;
pub use match_state::PlayerState;
pub use match_state::StatTotals;
pub use match_state::new_match;
pub use match_state::new_match_with;
pub use plan::BeaconFault;
pub use plan::LevelFault;
pub use plan::MoveFault;
pub use plan::PlacementFault;
pub(crate) use plan::PlanError;
pub use plan::PlanFault;
pub use plan::PlannedBeacon;
pub use plan::PlannedDrop;
pub use plan::PlannedMove;
pub use plan::PlannedPack;
pub use plan::PlannedTech;
pub use plan::RoundPlan;
pub use plan::SellFault;
pub use plan::TechFault;
pub use plan::apply_plan;
pub use plan::check_placement;
pub use plan::check_placement_for;
pub use plan::check_placement_with;
pub use plan::own_pack_boxes;
pub use plan::pack_box;
pub use plan::pack_boxes_of;
pub use plan::player_after_plan;
pub use plan::player_for_plan;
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
