//! Unit drops (SPECS.md section 20.5): what the cards of this category need, accept and do
//! when taken. Package 66 builds them: which kind a drop card accepts (R20.14), Heavy Drop's tech, and the plan's `drops`.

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

/// R20.10 steps 2 and 3 for `drops`: "The entries of `drops` are those the
/// player's cards give this round (R20.14, R20.17), or fewer".
///
/// Until package 66 builds the drops, no card gives one, so a plan that
/// names a drop is rejected with the reason `drop` (R8.22).
pub(in crate::rules) fn check_drops(
    _state: &MatchState,
    _player: &PlayerState,
    plan: &RoundPlan,
) -> Result<(), PlanError> {
    if plan.drops.is_empty() {
        Ok(())
    } else {
        Err(PlanError::of_whole_plan(PlanFault::Drop))
    }
}
