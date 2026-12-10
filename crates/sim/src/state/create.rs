//! Creating a battle (SPECS.md rules R8.14 and R8.23).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 14 fills them"
)]

use super::BattleState;
use crate::data::UnitKind;
use crate::num::Vec2;
use crate::rules::MatchState;

/// R8.14: creates the battle state from the match state (the layout, the
/// wall layout in use, and every player's slot, team, placed packs from every
/// round so far and techs) and the round seed. Every placed pack's units are
/// created at the positions of R8.23 with the IDs of R8.22; the unit list is
/// sorted by ID; the generator is seeded (R6.23); every team's distance field
/// is built; `tick` is 0.
pub fn create_battle(match_state: &MatchState, round_seed: u64) -> BattleState {
    todo!()
}

/// R8.23: where the units of a pack of `kind` stand, for a pack centred on
/// `centre`, in unit order: item n is unit number n of the pack (row r,
/// column c, n = r x columns + c), which gets the ID `first_unit_id + n`.
pub fn pack_unit_positions(kind: UnitKind, centre: Vec2, rotated: bool) -> Vec<Vec2> {
    todo!()
}
