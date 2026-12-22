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
/// Deployment taken this round". `player` is the player as step 0 of
/// R8.22 leaves them, who holds the card the plan takes
/// ([`player_for_plan`](crate::rules::player_for_plan)).
///
/// Until package 69 builds the two cards, it is the match's.
pub fn packs_per_round(state: &MatchState, _player: &PlayerState) -> u32 {
    state.rules.packs_per_round
}

/// R20.24: the packs `player` may sell this round: "a player may sell 1
/// pack a round (Q452), and 2 more with Recycler held". The plan's `sells`
/// and its drops sold (R20.10) count against it together. `player` is the
/// player as step 0 of R8.22 leaves them, as for [`packs_per_round`].
///
/// Until package 69 builds selling, it is none: [`check_sells`] rejects a
/// plan that names a sell, and no drop can be sold.
pub fn sells_per_round(_state: &MatchState, _player: &PlayerState) -> u32 {
    0
}

/// R20.10 step 0b for `sells` (R20.24): each pack sold leaves `player`,
/// who gains its `paid` (R20.9). Returns the sells the player has left
/// this round, [`sells_per_round`] less the plan's `sells`, which the
/// drops sold count against (R20.10 steps 2 and 3).
///
/// Until package 69 builds selling, no player may sell a pack of an
/// earlier round, so a plan that names one is rejected with the reason
/// `sell` (R8.22), `player` is not changed, and what is left is all of
/// [`sells_per_round`].
pub(in crate::rules) fn check_sells(
    state: &MatchState,
    player: &mut PlayerState,
    plan: &RoundPlan,
) -> Result<u32, PlanError> {
    if plan.sells.is_empty() {
        Ok(sells_per_round(state, player))
    } else {
        Err(PlanError::of_whole_plan(PlanFault::Sell))
    }
}

/// R20.10 step 0b for `moves` (R20.23): each pack moved has its new
/// centre and rotation in `player`, whom the placements of step 3 then
/// read.
///
/// Until package 69 builds Redeploy and Mobile Command, no player has a
/// move, so a plan that names one is rejected with the reason `move`
/// (R8.22), and `player` is not changed.
pub(in crate::rules) fn check_moves(
    _state: &MatchState,
    _player: &mut PlayerState,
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
