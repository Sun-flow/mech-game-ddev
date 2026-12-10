//! Effective stats (SPECS.md rule R8.1).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 14 fills them"
)]

use super::{EffectiveStats, TechMask};
use crate::data::{Tech, UnitKind, UnitStats};
use crate::rules::OwnedTech;

/// The techs of `kind` among a player's owned techs, in purchase order: the
/// order R8.1 applies them in.
pub fn techs_of_kind(owned: &[OwnedTech], kind: UnitKind) -> Vec<Tech> {
    todo!()
}

/// R8.1, before the division into per-tick speeds: the row of `kind` in
/// section 12.1 with `techs` applied in the order given, which is the order
/// the player bought them. Behaviour techs change nothing here. This is what
/// the interface shows beside the base value.
pub fn stats_with_techs(kind: UnitKind, techs: &[Tech]) -> UnitStats {
    todo!()
}

/// R8.1: the effective stats of `kind` for a player who bought `techs` for it
/// in that order: [`stats_with_techs`], then move speed and projectile speed
/// divided by the whole number 30 (R6.11).
pub fn effective_stats(kind: UnitKind, techs: &[Tech]) -> EffectiveStats {
    todo!()
}

/// The tech mask of section 6.5 for the techs a player owns for one kind.
pub fn tech_mask(techs: &[Tech]) -> TechMask {
    todo!()
}
