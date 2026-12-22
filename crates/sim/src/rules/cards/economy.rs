//! Economy cards (SPECS.md rule R20.11 and section 20.6): what the cards of this category need, accept and do
//! when taken. Package 66 builds them: the gold grants of R20.11, Bulk Order (R20.17) and the prices of R20.16, which are in `prices.rs`.

use super::{CardChoice, HeldCard, OfferedCard};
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
