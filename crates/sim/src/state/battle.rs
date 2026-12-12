//! The battle state (SPECS.md section 6.5).
//!
//! Every struct here lists its fields in digest order. A field added to one
//! of them must be added to the canonical bytes too; a test of package 14
//! fails otherwise (HR9).

use crate::data::{ProjectileKind, Tech, UnitKind, Wall};
use crate::num::{Fx, PackId, ProjectileId, Rng, Slot, TeamId, UnitId, Vec2};

/// Everything that determines the outcome of a battle (section 6.5). It is
/// created by R8.14 ([`crate::state::create_battle`]) and then changed only by
/// the tick procedure ([`crate::state::step`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BattleState {
    /// Ticks completed so far; 0 before the first tick.
    pub tick: u32,
    /// The generator (R6.22).
    pub rng: Rng,
    /// The ID the next projectile gets; starts at 1 (R6.21).
    pub next_projectile_id: u32,
    /// Per slot, how many units were spawned in this battle (R6.19).
    pub spawn_count: [u32; Slot::COUNT],
    /// The arena's width, from the layout.
    pub arena_width: Fx,
    /// The arena's height, from the layout.
    pub arena_height: Fx,
    /// The walls, in layout order.
    pub walls: Vec<Wall>,
    /// The players of the match who are not out (R8.14), in slot order.
    pub players: Vec<BattlePlayer>,
    /// The units, in ascending ID order. Dead units stay in the list until
    /// the battle ends.
    pub units: Vec<Unit>,
    /// The projectiles, in ascending ID order. A projectile is removed when
    /// it dies.
    pub projectiles: Vec<Projectile>,
    /// One distance field per team that has a player, in ascending team
    /// order (R8.2).
    pub fields: Vec<DistanceField>,
}

/// One player of a battle: the header's `players` item of section 6.5.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BattlePlayer {
    /// The player's slot.
    pub slot: Slot,
    /// The player's team.
    pub team: TeamId,
    /// The effective stats of each kind, in table order (R8.1).
    pub stats: [EffectiveStats; UnitKind::COUNT],
    /// The tech mask of each kind, in table order.
    pub techs: [TechMask; UnitKind::COUNT],
}

/// The effective stats of one kind for one player: its row of section 12.1
/// with the owner's techs applied (R8.1), speeds divided into per-tick
/// values. The field order is the digest order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EffectiveStats {
    /// Maximum HP.
    pub max_hp: Fx,
    /// Damage of one attack.
    pub damage: Fx,
    /// Attack range.
    pub attack_range: Fx,
    /// Minimum range; 0 for none.
    pub min_range: Fx,
    /// Attacks per second.
    pub attacks_per_second: Fx,
    /// Projectile speed per tick: the speed / 30.
    pub projectile_speed_per_tick: Fx,
    /// Move speed per tick: the speed / 30.
    pub move_speed_per_tick: Fx,
    /// The unit's radius.
    pub radius: Fx,
    /// Armour.
    pub armour: Fx,
    /// Splash radius; 0 for none.
    pub splash_radius: Fx,
    /// Barrier radius; 0 for none.
    pub barrier_radius: Fx,
    /// Barrier HP a unit starts the battle with; 0 for none.
    pub barrier_hp: Fx,
}

/// The techs a player owns for one kind: bit (tech number - 1) is set for
/// each owned tech of section 12.3, stat techs and behaviour techs alike.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct TechMask(pub u32);

/// The bit of `tech` in a tech mask: bit (tech number - 1) (section 6.5).
pub(super) fn tech_bit(tech: Tech) -> u32 {
    1 << (tech as u32 - 1)
}

impl TechMask {
    /// Whether the mask holds `tech`.
    pub fn has(self, tech: Tech) -> bool {
        self.0 & tech_bit(tech) != 0
    }
}

/// One unit (section 6.5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Unit {
    /// The unit's ID (R6.19).
    pub id: UnitId,
    /// The owner's slot.
    pub owner: Slot,
    /// The unit's team.
    pub team: TeamId,
    /// The unit's kind.
    pub kind: UnitKind,
    /// The placed pack it came from; for a spawned unit, the pack of the unit
    /// that spawned it.
    pub pack_id: PackId,
    /// Whether it is alive. A dead unit can no longer be damaged, targeted or
    /// healed (section 6.6).
    pub alive: bool,
    /// Its position.
    pub pos: Vec2,
    /// Where it was when the battle began or when it was spawned.
    pub start_pos: Vec2,
    /// Its HP, 0 to maximum HP.
    pub hp: Fx,
    /// Remaining barrier HP; 0 if it has no barrier.
    pub barrier_hp: Fx,
    /// Its target, or [`UnitId::NONE`].
    pub target: UnitId,
    /// Ticks until it may attack; it may attack when this is zero or below.
    pub cooldown: Fx,
    /// Remaining ticks of slow (R8.5).
    pub slow_ticks: u16,
    /// Consecutive ticks spent near `anchor`, capped at 120 (R8.6).
    pub still_ticks: u16,
    /// The spot the unit settled at (R8.6).
    pub anchor: Vec2,
    /// Expendable stacks, 0 to 3 (R8.10).
    pub expendable_stacks: u8,
    /// Remaining ticks of those stacks.
    pub expendable_ticks: u16,
    /// Whether Charge has been spent (R8.11).
    pub charge_used: bool,
    /// Total damage dealt, as a raw `Fx` sum in `i64` (R6.16).
    pub damage_dealt: i64,
    /// Total damage soaked, as a raw `Fx` sum in `i64`.
    pub damage_soaked: i64,
    /// Kills.
    pub kills: u32,
}

impl Unit {
    /// Section 8.1: whether the unit has a barrier: it is alive and its
    /// `barrier_hp` is above 0. Written by package 1, because the packages
    /// that draw and that hit barriers both need it and neither needs the
    /// other.
    pub fn has_barrier(&self) -> bool {
        self.alive && self.barrier_hp > Fx::ZERO
    }

    /// R8.14: a unit at full strength, as a battle creates it: alive, at
    /// `pos` with `start_pos` and `anchor` there too, with the full HP and
    /// the barrier HP of `stats`, and zero in every other field.
    pub fn at_full_strength(
        id: UnitId,
        owner: Slot,
        team: TeamId,
        kind: UnitKind,
        pack_id: PackId,
        pos: Vec2,
        stats: &EffectiveStats,
    ) -> Self {
        Self {
            id,
            owner,
            team,
            kind,
            pack_id,
            alive: true,
            pos,
            start_pos: pos,
            hp: stats.max_hp,
            barrier_hp: stats.barrier_hp,
            target: UnitId::NONE,
            cooldown: Fx::ZERO,
            slow_ticks: 0,
            still_ticks: 0,
            anchor: pos,
            expendable_stacks: 0,
            expendable_ticks: 0,
            charge_used: false,
            damage_dealt: 0,
            damage_soaked: 0,
            kills: 0,
        }
    }
}

/// One projectile (section 6.5).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Projectile {
    /// The projectile's ID (R6.21).
    pub id: ProjectileId,
    /// The team of the unit that fired it.
    pub team: TeamId,
    /// The unit that fired it, for statistics and kill credit, even if that
    /// unit has died. Its top 8 bits are the owner's slot.
    pub attacker: UnitId,
    /// Bullet, laser or rocket.
    pub kind: ProjectileKind,
    /// Its position. It may lie outside the arena (R8.8).
    pub pos: Vec2,
    /// Its movement per tick.
    pub step: Vec2,
    /// The distance it may still travel.
    pub travel_left: Fx,
    /// Its damage.
    pub damage: Fx,
    /// Its splash radius; 0 for none.
    pub splash_radius: Fx,
    /// Whether it ignores armour.
    pub armour_pierce: bool,
    /// Whether it slows the units it hits (R8.5).
    pub slows: bool,
    /// How many more units it can pass through after a hit.
    pub pierce_left: u8,
    /// The units it has already been tested against, in the order tested.
    pub tested: Vec<UnitId>,
}

/// The distance field of one team (R8.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DistanceField {
    /// The team whose units follow this field.
    pub team: TeamId,
    /// The cells in row order: row 0 first, each row from column 0; rows x
    /// columns of them ([`crate::field::field_size`]).
    pub cells: Vec<FieldCell>,
}

/// One cell of a distance field (R8.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FieldCell {
    /// The smallest path cost from a source; 65,535 for a blocked cell and
    /// for one no path reaches.
    pub dist: u16,
    /// The lowest ID among the enemies that give that cost; 0 where `dist`
    /// is 65,535.
    pub label: UnitId,
}

impl BattleState {
    /// The position in `units` of the unit with `id`, found by binary search
    /// (R6.3), or `None` when no such unit exists.
    pub fn unit_index(&self, id: UnitId) -> Option<usize> {
        self.units.binary_search_by_key(&id, |unit| unit.id).ok()
    }

    /// The unit with `id`, dead or alive.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.unit_index(id).and_then(|index| self.units.get(index))
    }

    /// The unit with `id`, dead or alive, for changing.
    pub fn unit_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        self.unit_index(id)
            .and_then(|index| self.units.get_mut(index))
    }

    /// The player in `slot`.
    pub fn player(&self, slot: Slot) -> Option<&BattlePlayer> {
        // With one player per seat the player of slot n is item n; any other
        // list is searched.
        self.players
            .get(usize::from(slot.0))
            .filter(|player| player.slot == slot)
            .or_else(|| self.players.iter().find(|player| player.slot == slot))
    }

    /// The effective stats of `unit`: those of its owner for its kind.
    pub fn stats_of(&self, unit: &Unit) -> &EffectiveStats {
        // Every unit's owner is a player of its battle: R8.14 creates units
        // only from the players' packs, and a spawned unit has the owner of
        // the unit that spawned it (R8.10).
        let owner = self
            .player(unit.owner)
            .expect("the owner of a unit is a player of the battle");
        &owner.stats[unit.kind as usize]
    }

    /// Whether the player in `slot` owns `tech` for `kind`.
    pub fn has_tech(&self, slot: Slot, kind: UnitKind, tech: Tech) -> bool {
        self.player(slot)
            .is_some_and(|player| player.techs[kind as usize].has(tech))
    }
}

/// Builders the tests of this folder share.
#[cfg(test)]
pub(super) mod testing {
    use super::{BattlePlayer, BattleState, Unit};
    use crate::data::{UnitKind, Wall};
    use crate::num::{Fx, PackId, Rng, Slot, TeamId, UnitId, Vec2};
    use crate::state::{effective_stats, tech_mask};

    /// The point (`x`, `y`) in whole arena units.
    pub fn point(x: i32, y: i32) -> Vec2 {
        Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        }
    }

    /// A living unit with the given ID, owned by the slot in the ID's top
    /// bits, at full HP of its kind without techs.
    pub fn unit(id: u32, team: u8, kind: UnitKind, pos: Vec2) -> Unit {
        let id = UnitId(id);
        Unit {
            id,
            owner: id.owner(),
            team: TeamId(team),
            kind,
            pack_id: PackId(id.0),
            alive: true,
            pos,
            start_pos: pos,
            hp: effective_stats(kind, &[]).max_hp,
            barrier_hp: Fx::ZERO,
            target: UnitId::NONE,
            cooldown: Fx::ZERO,
            slow_ticks: 0,
            still_ticks: 0,
            anchor: pos,
            expendable_stacks: 0,
            expendable_ticks: 0,
            charge_used: false,
            damage_dealt: 0,
            damage_soaked: 0,
            kills: 0,
        }
    }

    /// A player with no techs.
    pub fn player(slot: u8, team: u8) -> BattlePlayer {
        BattlePlayer {
            slot: Slot(slot),
            team: TeamId(team),
            stats: UnitKind::ALL.map(|kind| effective_stats(kind, &[])),
            techs: UnitKind::ALL.map(|_| tech_mask(&[])),
        }
    }

    /// A battle in an arena of the duel's size (960 along x by 1,680 along
    /// y) with one player per entry of `teams` (slot 0 first), no projectiles
    /// and no fields.
    pub fn battle(teams: &[u8], walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
        assert!(units.is_sorted_by_key(|unit| unit.id));
        BattleState {
            tick: 0,
            rng: Rng::from_seed(1),
            next_projectile_id: 1,
            spawn_count: [0; Slot::COUNT],
            arena_width: Fx::from_int(960),
            arena_height: Fx::from_int(1_680),
            walls,
            players: teams
                .iter()
                .zip(0u8..)
                .map(|(&team, slot)| player(slot, team))
                .collect(),
            units,
            projectiles: Vec::new(),
            fields: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{battle, point, unit};
    use super::*;
    use crate::state::{effective_stats, tech_mask};

    const SLOT_1: u32 = 0x0100_0000;

    #[test]
    fn section_6_5_a_tech_mask_has_bit_number_minus_one_for_each_tech() {
        assert!(TechMask(1).has(Tech::RangeBoost));
        assert!(!TechMask(1).has(Tech::ArmourBoost));
        assert!(TechMask(1 << 30).has(Tech::FlakBurst));
        assert!(TechMask(1 << 19).has(Tech::ArmourPierce));
        for tech in Tech::ALL {
            assert!(!TechMask(0).has(tech));
            assert!(TechMask(0x7FFF_FFFF).has(tech));
        }
    }

    #[test]
    fn r6_3_a_unit_is_found_by_its_id_dead_or_alive() {
        let mut state = battle(
            &[0, 1],
            Vec::new(),
            vec![
                unit(3, 0, UnitKind::Striker, point(100, 100)),
                unit(7, 0, UnitKind::Chaff, point(120, 100)),
                unit(SLOT_1 | 2, 1, UnitKind::Ranger, point(900, 100)),
            ],
        );
        state.units[1].alive = false;

        assert_eq!(state.unit_index(UnitId(3)), Some(0));
        assert_eq!(state.unit_index(UnitId(7)), Some(1));
        assert_eq!(state.unit_index(UnitId(SLOT_1 | 2)), Some(2));
        assert_eq!(state.unit_index(UnitId(4)), None);
        assert_eq!(state.unit_index(UnitId::NONE), None);
        assert_eq!(state.unit(UnitId(7)).map(|u| u.kind), Some(UnitKind::Chaff));
        assert!(state.unit(UnitId(8)).is_none());

        state.unit_mut(UnitId(SLOT_1 | 2)).unwrap().kills = 5;
        assert_eq!(state.units[2].kills, 5);
        assert!(state.unit_mut(UnitId(1)).is_none());
    }

    #[test]
    fn a_player_is_found_by_slot() {
        let mut state = battle(&[0, 1], Vec::new(), Vec::new());
        assert_eq!(state.player(Slot(1)).map(|p| p.team), Some(TeamId(1)));
        assert!(state.player(Slot(2)).is_none());

        // Slots need not start at 0 or be consecutive.
        state.players[0].slot = Slot(2);
        state.players[1].slot = Slot(5);
        assert_eq!(state.player(Slot(5)).map(|p| p.team), Some(TeamId(1)));
        assert_eq!(state.player(Slot(2)).map(|p| p.team), Some(TeamId(0)));
        assert!(state.player(Slot(0)).is_none());
        assert!(state.player(Slot(1)).is_none());
    }

    #[test]
    fn a_units_stats_and_techs_are_those_of_its_owner_for_its_kind() {
        let striker = UnitKind::Striker as usize;
        let mut state = battle(
            &[0, 1],
            Vec::new(),
            vec![
                unit(1, 0, UnitKind::Striker, point(100, 100)),
                unit(SLOT_1 | 1, 1, UnitKind::Striker, point(900, 100)),
            ],
        );
        let bought = [Tech::HardenedFrame, Tech::ArmourPierce];
        state.players[1].stats[striker] = effective_stats(UnitKind::Striker, &bought);
        state.players[1].techs[striker] = tech_mask(&bought);

        assert_eq!(state.stats_of(&state.units[0]).max_hp, Fx::from_int(600));
        assert_eq!(state.stats_of(&state.units[1]).max_hp, Fx::from_int(720));

        assert!(state.has_tech(Slot(1), UnitKind::Striker, Tech::ArmourPierce));
        assert!(state.has_tech(Slot(1), UnitKind::Striker, Tech::HardenedFrame));
        assert!(!state.has_tech(Slot(1), UnitKind::Striker, Tech::RangeBoost));
        assert!(!state.has_tech(Slot(1), UnitKind::Ranger, Tech::HardenedFrame));
        assert!(!state.has_tech(Slot(0), UnitKind::Striker, Tech::ArmourPierce));
        assert!(!state.has_tech(Slot(4), UnitKind::Striker, Tech::ArmourPierce));
    }
}
