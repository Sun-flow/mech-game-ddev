//! What a pack, a tech and a level cost a player (SPECS.md rule R20.16).
//!
//! Plan checking (R8.22 steps 4 and 5) and what a pack records as `paid`
//! (R20.9) read every price here, and so can a screen or the AI that shows
//! or weighs one. Until package 66 builds the cards that change a price
//! (Surplus Stock, Mass-Produced, Elite, Standardized Manufacturing,
//! Research Grant, Field Research, Field Academy), each is the price of
//! sections 12.2, 12.4 and R17.10, with the setting on as with it off.

use crate::data::{UnitKind, pack};
use crate::num::UnitId;
use crate::rules::{OwnedTech, PlayerState, techs_cost};

/// R20.16, a pack: what one pack of `kind` costs `player`: "the cost of
/// section 12.2", then the player's cards.
pub fn pack_price(_player: &PlayerState, kind: UnitKind) -> u32 {
    pack(kind).cost
}

/// R20.16, a level (R17.10): what one level of a pack of `kind` costs
/// `player`: "the pack's cost of section 12.2", then the player's cards.
pub fn level_price(_player: &PlayerState, kind: UnitKind) -> u32 {
    pack(kind).cost
}

/// [`level_price`] for the pack of `player` named `named` by a plan's
/// `levels`; nothing for an entry that names no pack, which the levels'
/// check refuses.
pub(in crate::rules) fn level_price_of(player: &PlayerState, named: UnitId) -> u32 {
    player
        .placed_pack(named)
        .map_or(0, |placed| level_price(player, placed.kind))
}

/// R20.16, a tech (R8.22 step 4): the summed price for `player` of buying
/// the techs `bought`, in that order: each by how many techs and tech
/// levels the player then owns for its kind, then the player's cards.
/// `None` when the sum does not fit.
pub fn techs_price(player: &PlayerState, bought: &[OwnedTech]) -> Option<u32> {
    techs_cost(&player.techs, bought)
}
