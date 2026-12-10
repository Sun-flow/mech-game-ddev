//! The battle state (SPECS.md section 6.5).
//!
//! Every struct here lists its fields in digest order. A field added to one
//! of them must be added to the canonical bytes too; a test of package 14
//! fails otherwise (HR9).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 14 fills them"
)]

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
    /// The players of the match, in slot order.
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

impl TechMask {
    /// Whether the mask holds `tech`.
    pub fn has(self, tech: Tech) -> bool {
        todo!()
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
        todo!()
    }

    /// The unit with `id`, dead or alive.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        todo!()
    }

    /// The unit with `id`, dead or alive, for changing.
    pub fn unit_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        todo!()
    }

    /// The player in `slot`.
    pub fn player(&self, slot: Slot) -> Option<&BattlePlayer> {
        todo!()
    }

    /// The effective stats of `unit`: those of its owner for its kind.
    pub fn stats_of(&self, unit: &Unit) -> &EffectiveStats {
        todo!()
    }

    /// Whether the player in `slot` owns `tech` for `kind`.
    pub fn has_tech(&self, slot: Slot, kind: UnitKind, tech: Tech) -> bool {
        todo!()
    }
}
