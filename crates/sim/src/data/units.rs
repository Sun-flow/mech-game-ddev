//! The unit table (SPECS.md section 12.1).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 4 fills them"
)]

use super::{ProjectileKind, UnitKind};
use crate::num::Fx;

/// One row of the unit table of section 12.1: a kind's stats before techs.
/// Distances are arena units and speeds are arena units per second.
///
/// The same type holds a kind's stats with techs applied but speeds still per
/// second ([`crate::state::stats_with_techs`]), which is what the interface
/// shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UnitStats {
    /// Maximum HP.
    pub hp: Fx,
    /// Damage of one attack.
    pub damage: Fx,
    /// Attack range.
    pub range: Fx,
    /// Minimum range; 0 for none.
    pub min_range: Fx,
    /// Attacks per second.
    pub attacks_per_second: Fx,
    /// The projectile it fires; `None` is the table's "none": the kind
    /// attacks in melee.
    pub projectile: Option<ProjectileKind>,
    /// Projectile speed per second; 0 for a melee kind.
    pub projectile_speed: Fx,
    /// Move speed per second.
    pub move_speed: Fx,
    /// The unit's radius.
    pub radius: Fx,
    /// Armour: subtracted from each hit (R8.12).
    pub armour: Fx,
    /// Splash radius; 0 for none.
    pub splash_radius: Fx,
    /// Barrier radius; 0 for none.
    pub barrier_radius: Fx,
    /// Barrier HP; 0 for none.
    pub barrier_hp: Fx,
}

/// The row of `kind` in the table of section 12.1.
pub fn unit_stats(kind: UnitKind) -> &'static UnitStats {
    todo!()
}
