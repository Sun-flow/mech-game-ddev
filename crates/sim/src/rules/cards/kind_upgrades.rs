//! Kind upgrades (SPECS.md sections 20.6 and 20.7): what the cards of this
//! category need, accept and do when taken. Elite and Veteran are here
//! (R20.18; what an Elite pack costs is in `prices.rs`); the stat changes of
//! R20.19 are package 67's and read the held cards when a battle is created.

use super::{CardChoice, HeldCard, OfferedCard};
use crate::data::card_economy::ELITE_LEVEL;
use crate::data::{Card, UnitKind};
use crate::rules::{MatchState, PlayerState};

/// R17.6, R20.18: the level at which a pack of `kind` that `player` buys is
/// placed: 1, or 2 with Elite held for the kind.
pub(in crate::rules) fn bought_level(player: &PlayerState, kind: UnitKind) -> u32 {
    if player.holds_for(Card::Elite, kind) {
        ELITE_LEVEL
    } else {
        1
    }
}

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside. Elite and Veteran need nothing: with no pack of
/// the kind Veteran "costs nothing and does nothing" (R20.18).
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
/// player it leaves. Veteran adds 1 to the `level` of every pack of its kind
/// "placed in earlier rounds", "without taking experience from it"
/// (R20.18), and nothing to its `paid` (R20.9).
pub(super) fn when_taken(
    _state: &MatchState,
    player: &mut PlayerState,
    held: &HeldCard,
    _choice: &CardChoice,
) {
    if held.card != Card::Veteran {
        return;
    }
    // The player's placed packs are all of earlier rounds: this round's are
    // in the plan, not in the match state yet.
    for placed in &mut player.packs {
        if Some(placed.kind) == held.kind {
            placed.level = placed.level.saturating_add(1);
        }
    }
}
