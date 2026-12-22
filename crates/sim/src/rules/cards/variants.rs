//! Variants (SPECS.md section 20.9): what the cards of this category need,
//! accept and do when taken, which is nothing: a variant "is in the pool
//! whatever the armies hold" (R20.3), and is only held. What it does in the
//! battle is in `attack::variants` (section 8.5) and `ground` (section 8.6).

use super::{CardChoice, HeldCard, OfferedCard};
use crate::rules::{MatchState, PlayerState};

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside. No card of the category needs anything.
pub(super) fn can_take(_state: &MatchState, _player: &PlayerState, _offered: &OfferedCard) -> bool {
    true
}

/// R20.10 step 0a: whether `choice`, already found to hold what the
/// card's row asks for, is one `offered` accepts from `player`. A variant's
/// row asks for nothing, so there is nothing to refuse.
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
/// player it leaves. A variant does nothing then: the battle asks which
/// variants a player holds.
pub(super) fn when_taken(
    _state: &MatchState,
    _player: &mut PlayerState,
    _held: &HeldCard,
    _choice: &CardChoice,
) {
}
