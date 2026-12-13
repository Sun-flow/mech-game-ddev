//! Identifiers (SPECS.md section 6.3).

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

    /// The low 24 bits: the counter's part of an ID.
    const COUNTER_MASK: u32 = (1 << UnitId::COUNTER_BITS) - 1;

    /// The ID with `owner` in the top 8 bits and `counter` in the low 24.
    pub fn from_parts(owner: Slot, counter: u32) -> UnitId {
        UnitId((u32::from(owner.0) << UnitId::COUNTER_BITS) | (counter & UnitId::COUNTER_MASK))
    }

    /// The ID of the `n`-th unit (from 1) spawned for `owner` in a battle:
    /// counter `0x800000 + n`.
    pub fn spawned(owner: Slot, n: u32) -> UnitId {
        // R6.19 leaves `n` above `0x7FFFFF` undefined: the counter then wraps
        // inside its 24 bits, the same in debug and release builds.
        UnitId::from_parts(owner, UnitId::SPAWN_BASE.wrapping_add(n))
    }

    /// The owner's slot: the top 8 bits.
    pub fn owner(self) -> Slot {
        Slot((self.0 >> UnitId::COUNTER_BITS) as u8)
    }

    /// The counter: the low 24 bits.
    pub fn counter(self) -> u32 {
        self.0 & UnitId::COUNTER_MASK
    }

    /// Whether this is ID 0, "no unit".
    #[cfg(test)]
    pub(crate) fn is_none(self) -> bool {
        self == UnitId::NONE
    }

    /// Whether the counter lies in the range of units created during a
    /// battle (`0x800001` and above).
    pub fn is_spawned(self) -> bool {
        self.counter() > UnitId::SPAWN_BASE
    }
}

/// R6.20: a placed pack's ID: the ID of its first unit.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct PackId(pub u32);

/// R6.21: a projectile ID: a counter that starts at 1 in every battle and
/// increases by 1 for each projectile created.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ProjectileId(pub u32);

#[cfg(test)]
mod tests {
    use super::{Slot, UnitId};

    #[test]
    fn r6_19_a_unit_id_holds_the_slot_in_the_top_8_bits() {
        assert_eq!(UnitId::from_parts(Slot(0), 1), UnitId(0x0000_0001));
        assert_eq!(UnitId::from_parts(Slot(1), 1), UnitId(0x0100_0001));
        assert_eq!(UnitId::from_parts(Slot(7), 0x7F_FFFF), UnitId(0x077F_FFFF));
        assert_eq!(UnitId::from_parts(Slot(3), 0x12_3456), UnitId(0x0312_3456));
    }

    #[test]
    fn r6_19_owner_and_counter_read_the_parts_back() {
        let id = UnitId(0x0312_3456);
        assert_eq!(id.owner(), Slot(3));
        assert_eq!(id.counter(), 0x12_3456);
        let id = UnitId::from_parts(Slot(7), UnitId::MAX_PACK_COUNTER);
        assert_eq!(id.owner(), Slot(7));
        assert_eq!(id.counter(), 8_388_607);
        assert_eq!(UnitId(0xFFFF_FFFF).owner(), Slot(255));
        assert_eq!(UnitId(0xFFFF_FFFF).counter(), 0xFF_FFFF);
    }

    #[test]
    fn r6_19_ids_of_one_owner_sort_below_those_of_the_next() {
        assert!(UnitId::from_parts(Slot(0), 0xFF_FFFF) < UnitId::from_parts(Slot(1), 1));
        assert!(UnitId::from_parts(Slot(1), 1) < UnitId::from_parts(Slot(1), 2));
    }

    #[test]
    fn r6_19_id_zero_means_no_unit() {
        assert!(UnitId::NONE.is_none());
        assert!(UnitId(0).is_none());
        assert!(!UnitId(1).is_none());
        assert!(!UnitId::from_parts(Slot(1), 0).is_none());
        assert_eq!(UnitId::default(), UnitId::NONE);
    }

    #[test]
    fn r6_19_the_nth_spawned_unit_has_counter_0x800000_plus_n() {
        assert_eq!(UnitId::spawned(Slot(0), 1), UnitId(0x0080_0001));
        assert_eq!(UnitId::spawned(Slot(7), 1), UnitId(0x0780_0001));
        assert_eq!(UnitId::spawned(Slot(1), 300), UnitId(0x0180_012C));
        assert_eq!(UnitId::spawned(Slot(2), 2).counter(), 8_388_610);
        assert_eq!(UnitId::spawned(Slot(2), 2).owner(), Slot(2));
    }

    #[test]
    fn r6_19_a_counter_never_reaches_the_slot_bits() {
        assert_eq!(
            UnitId::from_parts(Slot(2), 0x0100_0005),
            UnitId(0x0200_0005)
        );
        assert_eq!(UnitId::spawned(Slot(2), 0x7F_FFFF), UnitId(0x02FF_FFFF));
        assert_eq!(UnitId::spawned(Slot(2), 0x80_0001).owner(), Slot(2));
        assert_eq!(UnitId::spawned(Slot(2), u32::MAX).owner(), Slot(2));
    }

    #[test]
    fn r6_19_spawned_counters_start_at_0x800001() {
        assert!(UnitId::spawned(Slot(4), 1).is_spawned());
        assert!(UnitId(0x0080_0001).is_spawned());
        assert!(UnitId(0x07FF_FFFF).is_spawned());
        assert!(!UnitId(0x0080_0000).is_spawned());
        assert!(!UnitId::from_parts(Slot(7), UnitId::MAX_PACK_COUNTER).is_spawned());
        assert!(!UnitId::from_parts(Slot(7), 1).is_spawned());
        assert!(!UnitId::NONE.is_spawned());
    }
}
