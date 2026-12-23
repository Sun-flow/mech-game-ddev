//! Army-wide cards (SPECS.md section 20.7): what the cards of this category need, accept and do
//! when taken. They act in the battle: their stat changes when it is created (R20.19, `state/stats.rs`), their rules during it (R20.21, `attack/`). Drilled Crews (R20.18) is in `rules/experience.rs`.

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
