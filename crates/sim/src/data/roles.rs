//! What the AI reads of each kind: its role, whether it is fast or
//! long-range, and the counter table (SPECS.md sections 12.15 and 12.16,
//! rules R19.10 and R19.16). No battle reads any of it.

use super::UnitKind;

/// R19.10: the role of a kind, which gives the row the AI places it in.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Role {
    /// Chaff.
    Screen,
    /// Sentinel, Bruiser, Dragoon, Berserker, Scout.
    Front,
    /// Shield.
    Support,
    /// Striker, Ranger, Skirmisher, Interceptor, Echo, Seeder.
    Line,
    /// Artillery, Sniper.
    Back,
}

impl Role {
    /// Section 12.15: the role's row depth, the distance from the front
    /// edge of the AI's deploy zone (R19.7) at which a pack of it is first
    /// tried (R19.14).
    pub fn row_depth(self) -> i32 {
        match self {
            Role::Screen => 40,
            Role::Front => 110,
            Role::Support => 180,
            Role::Line => 260,
            Role::Back => 400,
        }
    }
}

/// Section 12.15: the role of `kind`.
pub fn role(kind: UnitKind) -> Role {
    match kind {
        UnitKind::Chaff => Role::Screen,
        UnitKind::Sentinel
        | UnitKind::Bruiser
        | UnitKind::Dragoon
        | UnitKind::Berserker
        | UnitKind::Scout => Role::Front,
        UnitKind::Shield => Role::Support,
        UnitKind::Striker
        | UnitKind::Ranger
        | UnitKind::Skirmisher
        | UnitKind::Interceptor
        | UnitKind::Echo
        | UnitKind::Seeder => Role::Line,
        UnitKind::Artillery | UnitKind::Sniper => Role::Back,
    }
}

/// Section 12.15: whether `kind` is one of the fast kinds, which the AI may
/// send to a flank (R19.15): Scout, Skirmisher and Berserker.
pub fn is_fast(kind: UnitKind) -> bool {
    matches!(
        kind,
        UnitKind::Scout | UnitKind::Skirmisher | UnitKind::Berserker
    )
}

/// Section 12.15: whether `kind` is one of the long-range kinds, a pack of
/// which can stand exposed (R19.15): Ranger, Artillery, Sniper, Interceptor
/// and Echo.
pub fn is_long_range(kind: UnitKind) -> bool {
    matches!(
        kind,
        UnitKind::Ranger
            | UnitKind::Artillery
            | UnitKind::Sniper
            | UnitKind::Interceptor
            | UnitKind::Echo
    )
}

/// Section 12.16: the counter table's number for `kind` against `against`,
/// from -2 to +2, and 0 against itself (R19.16).
pub fn counter(kind: UnitKind, against: UnitKind) -> i8 {
    COUNTERS[kind as usize][against as usize]
}

/// The table of section 12.16: a row per kind and a column per kind, both
/// in the order of section 12.1. It is banded from `mech-harness balance
/// matrix --seeds 2`, and a balance change runs the matrix again (R19.16).
static COUNTERS: [[i8; UnitKind::COUNT]; UnitKind::COUNT] = [
    // Str Sen Ran Sco Bru Art Cha Sni Ski Dra Ber Shi Int Ech See
    [0, 2, 0, -2, 2, -2, -2, -2, -2, -2, -2, 2, 2, 2, 2],
    [-2, 0, -2, -2, -2, 2, 2, 0, 2, -2, -2, 2, 2, 2, 2],
    [0, 2, 0, -2, 2, -2, -2, 2, -2, -2, -2, 2, 2, 2, 2],
    [2, 2, 2, 0, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2],
    [-2, 2, -2, -2, 0, 2, 2, 2, 2, -2, -2, 2, 2, 2, 2],
    [2, -2, 2, -2, -2, 0, -2, -2, 0, -2, -2, -2, -2, 2, 2],
    [2, -2, 2, -2, -2, 2, 0, 2, 2, -2, -2, 2, 2, 2, 2],
    [2, 0, -2, -2, -2, 2, -2, 0, -2, -2, -2, 2, 2, 2, 2],
    [2, -2, 2, 0, -2, 0, -2, 2, 0, -2, -2, 2, 2, 2, 2],
    [2, 2, 2, -2, 2, 2, 2, 2, 2, 0, -2, 2, 2, 2, 2],
    [2, 2, 2, -2, 2, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2],
    [-2, -2, -2, -2, -2, 2, -2, -2, -2, -2, -2, 0, -2, 2, 2],
    [-2, -2, -2, -2, -2, 2, -2, -2, -2, -2, -2, 2, 0, 2, 2],
    [-2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, 0, 2],
    [-2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, 0],
];
