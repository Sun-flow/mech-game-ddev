//! What the AI reads of each kind: its role, its row depth, whether it is
//! fast or long-range, and the counter table (SPECS.md sections 12.15 and 12.16,
//! rules R19.10 and R19.16). No battle reads any of it.

use super::{UnitKind, unit_stats};
use crate::Fx;

/// R19.10: the role of a kind, which gives the row the AI places it in.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Role {
    /// Chaff.
    Screen,
    /// Sentinel, Bruiser, Dragoon, Berserker, Scout.
    Front,
    /// Shield, Summoner.
    Support,
    /// Striker, Ranger, Skirmisher, Interceptor, Echo, Seeder.
    Line,
    /// Artillery, Sniper.
    Back,
}

impl Role {
    /// Section 12.15: the role's row depth, which a melee kind of the role
    /// has ([`row_depth`]); `None` for a role whose kinds are all ranged and
    /// stand by their range.
    pub fn row_depth(self) -> Option<i32> {
        match self {
            Role::Screen => Some(40),
            Role::Front => Some(FRONT_DEPTH),
            Role::Support => Some(180),
            Role::Line | Role::Back => None,
        }
    }
}

/// Section 12.15: the Front row's depth.
const FRONT_DEPTH: i32 = 110;

/// R19.10: the range that puts a kind that is not melee in the Front row.
const FRONT_RANGE: i32 = 100;

/// R19.10: the least range of a long-range kind.
const LONG_RANGE: i32 = 250;

/// R19.10 (A215, A226): the row depth of `kind`, the least distance from
/// the front edge of the AI's deploy zone (R19.7) at which a pack of it is
/// tried (R19.14). A melee kind has its role's; a kind that is not melee has
/// 110 + (r - 100) x 5/4, rounded down, whatever its role, where r is
/// `range`, the range the AI reads for the kind. The Summoner, which attacks
/// nothing and has no range, stands in its role's row until package 79
/// writes its row of section 12.15 (P76.3).
pub fn row_depth(kind: UnitKind, range: Fx) -> i32 {
    let attacks_from_range = unit_stats(kind).projectile.is_some() && !kind.summons();
    match (attacks_from_range, role(kind).row_depth()) {
        (false, Some(depth)) => depth,
        _ => FRONT_DEPTH + ((range.floor() - FRONT_RANGE) * 5).div_euclid(4),
    }
}

/// Section 12.15: the role of `kind`. The Thrall, a spawned kind, has none
/// (R21.13): nothing asks for it, and it is answered as its Summoner.
pub fn role(kind: UnitKind) -> Role {
    match kind {
        UnitKind::Chaff => Role::Screen,
        UnitKind::Sentinel
        | UnitKind::Bruiser
        | UnitKind::Dragoon
        | UnitKind::Berserker
        | UnitKind::Scout => Role::Front,
        UnitKind::Shield | UnitKind::Summoner | UnitKind::Thrall => Role::Support,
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

/// R19.10 (A215): whether `kind` is long-range, a pack of which can stand
/// exposed (R19.15): its range of section 12.1 is 250 or more. They are the
/// Ranger, the Artillery, the Sniper and the Interceptor (section 12.15).
pub fn is_long_range(kind: UnitKind) -> bool {
    unit_stats(kind).range >= super::whole(LONG_RANGE)
}

/// Section 12.16: the counter table's number for `kind` against `against`,
/// from -2 to +2, and 0 against itself (R19.16).
pub fn counter(kind: UnitKind, against: UnitKind) -> i8 {
    // The Thrall has no row and no column (R21.13).
    COUNTERS
        .get(kind as usize)
        .and_then(|row| row.get(against as usize))
        .copied()
        .unwrap_or(0)
}

/// The table of section 12.16: a row per kind and a column per kind, both
/// in the order of section 12.1. It is banded from `mech-harness balance
/// matrix --seeds 2`, and a balance change runs the matrix again (R19.16).
///
/// The Summoner's row and column are 0 until package 79 runs the matrix
/// with it (section 21.12): the AI reads no counter for or against it.
static COUNTERS: [[i8; UnitKind::COUNT]; UnitKind::COUNT] = [
    // Str Sen Ran Sco Bru Art Cha Sni Ski Dra Ber Shi Int Ech See Sum
    [0, 2, 0, -2, 2, -2, -2, -2, -2, 0, -2, 2, 2, 2, 2, 0],
    [-2, 0, -2, -2, -2, 2, 2, 0, 2, -2, -2, 2, 2, 0, 2, 0],
    [0, 2, 0, -2, 2, -2, -2, 2, -2, -2, -2, 2, 2, 2, 2, 0],
    [2, 2, 2, 0, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 0],
    [-2, 2, -2, -2, 0, 2, 2, 2, 2, -2, -2, 2, 2, 2, 2, 0],
    [2, -2, 2, -2, -2, 0, -2, -2, 0, -2, -2, -2, -2, 2, 2, 0],
    [2, -2, 2, -2, -2, 2, 0, 2, 2, -2, -2, 2, 2, -2, 2, 0],
    [2, 0, -2, -2, -2, 2, -2, 0, -2, -2, -2, 2, 2, 2, 2, 0],
    [2, -2, 2, 0, -2, 0, -2, 2, 0, -2, -2, 2, 2, -2, 2, 0],
    [0, 2, 2, -2, 2, 2, 2, 2, 2, 0, -2, 2, 2, 2, 2, 0],
    [2, 2, 2, -2, 2, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 0],
    [-2, -2, -2, -2, -2, 2, -2, -2, -2, -2, -2, 0, -2, -2, 2, 0],
    [-2, -2, -2, -2, -2, 2, -2, -2, -2, -2, -2, 2, 0, 2, 2, 0],
    [-2, 0, -2, -2, -2, -2, 2, -2, 2, -2, -2, 2, -2, 0, 2, 0],
    [-2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
