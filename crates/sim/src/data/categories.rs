//! The four categories of kinds (SPECS.md section 8.12).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 4 fills them"
)]

use super::UnitKind;

/// The category of a kind, which the counter-picking builder of R8.33 and the
/// interface read.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Category {
    /// Sentinel, Bruiser, Dragoon.
    Frontline,
    /// Striker, Ranger, Artillery, Sniper.
    Ranged,
    /// Shield, Interceptor.
    Support,
    /// Chaff, Skirmisher, Scout, Berserker.
    Swarm,
}

/// The category of `kind` (R8.33).
pub fn category(kind: UnitKind) -> Category {
    todo!()
}
