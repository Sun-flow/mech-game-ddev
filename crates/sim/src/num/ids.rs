//! Identifiers (SPECS.md section 6.3).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 3 fills them"
)]

/// R6.17: a player's slot, 0 to 7, given by the host and fixed for the match.
/// Every message and record refers to a player by slot; nothing in the rules
/// asks which player is the local one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Slot(pub u8);

impl Slot {
    /// The number of slots: a match seats at most 8 players (R7.1).
    pub const COUNT: usize = 8;
}

/// R6.18: a team, 0 to 7. Two units are enemies when their teams differ and
/// allies when their teams are equal.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct TeamId(pub u8);

/// R6.19: a unit ID: the owner's slot in the top 8 bits and a counter in the
/// low 24 bits. ID 0 means "no unit".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct UnitId(pub u32);

impl UnitId {
    /// ID 0: "no unit".
    pub const NONE: UnitId = UnitId(0);
    /// The number of counter bits below the owner's slot.
    pub const COUNTER_BITS: u32 = 24;
    /// The highest counter of a unit that comes from a bought pack
    /// (`0x7FFFFF`); such counters start at 1.
    pub const MAX_PACK_COUNTER: u32 = 0x7F_FFFF;
    /// The n-th unit spawned for an owner in a battle has the counter
    /// `SPAWN_BASE + n`, with n from 1.
    pub const SPAWN_BASE: u32 = 0x80_0000;

    /// The ID with `owner` in the top 8 bits and `counter` in the low 24.
    pub fn from_parts(owner: Slot, counter: u32) -> UnitId {
        todo!()
    }

    /// The ID of the `n`-th unit (from 1) spawned for `owner` in a battle:
    /// counter `0x800000 + n`.
    pub fn spawned(owner: Slot, n: u32) -> UnitId {
        todo!()
    }

    /// The owner's slot: the top 8 bits.
    pub fn owner(self) -> Slot {
        todo!()
    }

    /// The counter: the low 24 bits.
    pub fn counter(self) -> u32 {
        todo!()
    }

    /// Whether this is ID 0, "no unit".
    pub fn is_none(self) -> bool {
        todo!()
    }

    /// Whether the counter lies in the range of units created during a
    /// battle (`0x800001` and above).
    pub fn is_spawned(self) -> bool {
        todo!()
    }
}

/// R6.20: a placed pack's ID: the ID of its first unit.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct PackId(pub u32);

/// R6.21: a projectile ID: a counter that starts at 1 in every battle and
/// increases by 1 for each projectile created.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ProjectileId(pub u32);
