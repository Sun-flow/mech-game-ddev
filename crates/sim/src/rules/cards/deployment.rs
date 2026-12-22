//! Deployment cards (SPECS.md section 20.8): what the cards of this category need, accept and do
//! when taken. Package 69 builds them: the packs per round (R20.20), the plan's `moves` (R20.23), `sells` (R20.24) and `beacon` (R20.25).

use super::{CardChoice, HeldCard, OfferedCard};
use crate::rules::plan::{PlanError, PlanFault, RoundPlan};
use crate::rules::{MatchState, PlayerState};

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside. No card of the category needs anything yet.
pub(super) fn can_take(_state: &MatchState, _player: &PlayerState, _offered: &OfferedCard) -> bool {
    true
}

/// R20.10 step 0a: whether `choice`, already found to hold what the
/// card's row asks for, is one `offered` accepts from `player`. Every
/// such choice is accepted yet.
pub(super) fn accepts(
    _state: &MatchState,
    _player: &PlayerState,
    _offered: &OfferedCard,
    _choice: &CardChoice,
) -> bool {
    true
}

/// R20.10 step 0a: what `held`, a card of this category that `player`
/// has just taken, does at once; the steps of R8.22 that follow read the
/// player it leaves. No card of the category acts when taken yet: it is
/// held, and that is all.
pub(super) fn when_taken(
    _state: &MatchState,
    _player: &mut PlayerState,
    _held: &HeldCard,
    _choice: &CardChoice,
) {
}

/// R8.22 step 1 (R20.20): the packs `player` may buy this round: "the
/// match's, plus 1 for each Extra Deployment held, plus 2 for each Rapid
/// Deployment taken this round".
///
/// Until package 69 builds the two cards, it is the match's.
pub(in crate::rules) fn packs_per_round(state: &MatchState, _player: &PlayerState) -> u32 {
    state.rules.packs_per_round
}

/// R20.10 step 0b for `sells` (R20.24).
///
/// Until package 69 builds selling, no player may sell a pack of an
/// earlier round, so a plan that names one is rejected with the reason
/// `sell` (R8.22).
pub(in crate::rules) fn check_sells(
    _state: &MatchState,
    _player: &PlayerState,
    plan: &RoundPlan,
) -> Result<(), PlanError> {
    if plan.sells.is_empty() {
        Ok(())
    } else {
        Err(PlanError::of_whole_plan(PlanFault::Sell))
    }
}

/// R20.10 step 0b for `moves` (R20.23).
///
/// Until package 69 builds Redeploy and Mobile Command, no player has a
/// move, so a plan that names one is rejected with the reason `move`
/// (R8.22).
pub(in crate::rules) fn check_moves(
    _state: &MatchState,
    _player: &PlayerState,
    plan: &RoundPlan,
) -> Result<(), PlanError> {
    if plan.moves.is_empty() {
        Ok(())
    } else {
        Err(PlanError::of_whole_plan(PlanFault::Move))
    }
}

/// R20.10 step 4b for `beacon` (R20.25).
///
/// Until package 69 builds the beacon cards, no player may draw one, so a
/// plan that holds one is rejected with the reason `beacon` (R8.22).
pub(in crate::rules) fn check_beacon(
    _state: &MatchState,
    _player: &PlayerState,
    plan: &RoundPlan,
) -> Result<(), PlanError> {
    if plan.beacon.is_empty() {
        Ok(())
    } else {
        Err(PlanError::of_whole_plan(PlanFault::Beacon))
    }
}
