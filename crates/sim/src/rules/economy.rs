//! Gold, tech cost and army value (SPECS.md rules R8.20, R8.22 and R8.26).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 15 fills them"
)]

use super::{MatchState, PlayerState};

/// R8.20: the gold each player receives at the start of the build phase of
/// round `round` (1, 2, ...): 200 x `round`.
pub fn round_gold(round: u32) -> u32 {
    todo!()
}

/// R8.20: starts the build phase of the next round: the round number goes up
/// by 1 and every player receives that round's gold, added to what they kept
/// (domain rule 12).
pub fn begin_round(state: &mut MatchState) {
    todo!()
}

/// R8.22 step 4: the cost of a tech for a kind the player already owns
/// `owned_for_kind` techs for: 200 + 200 x `owned_for_kind` (domain rule 8).
pub fn tech_cost(owned_for_kind: u32) -> u32 {
    todo!()
}

/// R8.26: a player's army value: the summed cost of all their placed packs.
/// It is shown, not used by any rule.
pub fn army_value(player: &PlayerState) -> u32 {
    todo!()
}
