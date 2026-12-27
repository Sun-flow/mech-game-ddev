//! The battle state (SPECS.md section 6.5).
//!
//! Every struct here lists its fields in digest order. A field added to one
//! of them must be added to the canonical bytes too; a test fails
//! otherwise (HR9).

use crate::data::{
    Card, ProjectileKind, Tech, UnitKind, Wall, rule_constants, shot_with, unit_stats,
};
use crate::field::FieldCells;
use crate::num::{Fx, PackId, ProjectileId, Ratio, Rng, Slot, TeamId, UnitId, Vec2};
use crate::rules::PlannedBeacon;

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
    /// The delayed blasts, in the order they were created. A delayed blast
    /// is removed when it goes off (R8.8).
    pub delayed_blasts: Vec<DelayedBlast>,
    /// The grounds, in the order they were created: a Seeder's canisters,
    /// in flight or lying. A ground is removed when its time is over
    /// (R17.18).
    pub grounds: Vec<Ground>,
    /// One distance field per team that has a player, in ascending team
    /// order (R8.2).
    pub fields: Vec<DistanceField>,
    /// Per slot, the number of living spawns its player owns (R21.19). In
    /// the digest it is the last field of the header, after `players`.
    pub spawns: [u16; Slot::COUNT],
    /// The match's longest battle in ticks (R8.15, section 4.4). Not one of
    /// the fields of section 6.5: it is in no canonical bytes and no digest
    /// (A142).
    pub longest_battle_ticks: u32,
}

/// One player of a battle: the header's `players` item of section 6.5.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BattlePlayer {
    /// The player's slot.
    pub slot: Slot,
    /// The player's team.
    pub team: TeamId,
    /// The effective stats of each of the 17 kinds, in table order (R8.1);
    /// the Thrall's are its row with the player's techs for the Summoner
    /// (R21.13).
    pub stats: [EffectiveStats; UnitKind::TOTAL],
    /// The tech levels of each of the 16 kinds that can be bought, in table
    /// order. The Thrall has none.
    pub techs: [TechLevels; UnitKind::COUNT],
    /// The stats of the player's units above level 1 (R17.7), one row per
    /// kind and level the player fields, and with Necromancy one per kind
    /// and level any player fields (R21.16), in ascending order of kind, then
    /// level. Not one of the fields of section 6.5, whose header keeps the
    /// stats at level 1: the rows follow from the match's inputs as `stats`
    /// does, and are in no canonical bytes and no digest.
    pub levelled: Vec<LevelledStats>,
    /// The cards the player holds, in the order taken (R20.7, R20.19).
    pub cards: Vec<BattleCard>,
    /// The player's beacon of the round (R20.25), or none.
    pub beacon: Option<PlannedBeacon>,
    /// R20.11, for Salvage Rights: the summed unit values of the enemy
    /// units the player's units have killed in this battle (R8.12); 0 at
    /// the start.
    pub salvage: u32,
}

/// One card a player holds, as the battle's header keeps it (section 6.5):
/// what the rules of a battle read of a held card. The round it was taken
/// in and whether it is used up are not the battle's to know.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BattleCard {
    /// The card.
    pub card: Card,
    /// The kind it is held with (R20.7); `None` is 255 in the bytes.
    pub kind: Option<UnitKind>,
    /// The tech chosen with it (R20.7); `None` is 255 in the bytes.
    pub tech: Option<Tech>,
}

/// R17.7: the effective stats of one kind at one level above 1, for one
/// player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LevelledStats {
    /// The kind.
    pub kind: UnitKind,
    /// The level, 2 or more.
    pub level: u8,
    /// The stats of R8.1 from the kind's row with HP, damage and armour
    /// multiplied by the level, and the owner's techs and cards then applied.
    pub stats: EffectiveStats,
}

/// The effective stats of one kind for one player: its row of section 12.1
/// with the owner's techs (R8.1) and held cards (R20.19) applied, speeds
/// divided into per-tick values. The field order is the digest order.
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

/// The techs a player owns for one kind (section 6.5): one level per tech
/// of section 12.3 in table order, stat techs and behaviour techs alike, so
/// entry (tech number - 1) is how many times the player owns that tech for
/// the kind, and 0 is a tech not owned.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TechLevels(pub [u8; Tech::COUNT]);

impl TechLevels {
    /// No tech owned.
    pub const NONE: TechLevels = TechLevels([0; Tech::COUNT]);

    /// The level of `tech`: 0 when it is not owned.
    pub fn level(&self, tech: Tech) -> u8 {
        self.0[tech as usize - 1]
    }

    /// Whether `tech` is owned, at any level. A behaviour tech has one
    /// level, so it applies when this is true.
    pub fn has(&self, tech: Tech) -> bool {
        self.level(tech) > 0
    }

    /// Sets the level of `tech`.
    pub fn set(&mut self, tech: Tech, level: u8) {
        self.0[tech as usize - 1] = level;
    }

    /// One more purchase of `tech`: raises its level by one and returns the
    /// new level.
    pub(super) fn raise(&mut self, tech: Tech) -> u8 {
        let level = self.level(tech).saturating_add(1);
        self.set(tech, level);
        level
    }
}

impl Default for TechLevels {
    fn default() -> Self {
        TechLevels::NONE
    }
}

/// One unit (section 6.5).
#[derive(Clone, PartialEq, Eq, Debug)]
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
    /// Its pack's level when the battle was created; 1 for a spawned unit
    /// (R17.7).
    pub level: u8,
    /// The experience it has earned in this battle (R17.8).
    pub xp_earned: u32,
    /// The units that have damaged it, in ascending ID order (R17.8).
    pub damagers: Vec<UnitId>,
    /// Stacks of poison, 0 to 5 (R8.11).
    pub poison_stacks: u8,
    /// Remaining ticks of those stacks.
    pub poison_ticks: u16,
    /// The unit whose shot gave the newest stack, credited with the poison's
    /// damage, or [`UnitId::NONE`].
    pub poison_by: UnitId,
    /// Remaining ticks of its burn (R8.11).
    pub burn_ticks: u16,
    /// The unit whose shot set it burning last, credited with the burn's
    /// damage, or [`UnitId::NONE`].
    pub burn_by: UnitId,
    /// Ticks it has stood on burning ground since that ground last damaged
    /// it, 0 to 14 (R17.19).
    pub fire_ticks: u16,
    /// Ticks it has stood on freezing ground towards the next freeze, 0 to
    /// 44 (R17.19).
    pub frost_ticks: u16,
    /// Remaining ticks of being frozen (R17.20).
    pub frozen_ticks: u16,
    /// Rockets it has shot down in this battle (R8.7, A186); 0 for a kind
    /// that is not an Interceptor.
    pub intercepts: u16,
    /// Remaining ticks of being intangible (R21.1).
    pub intangible_ticks: u16,
    /// Whether Final Stand has fired for it (R21.4).
    pub final_stand_used: bool,
    /// Whether it has fallen under Undying (R21.6).
    pub undying_used: bool,
    /// Remaining ticks of reviving (R21.6).
    pub revive_ticks: u16,
    /// Remaining ticks of doubled move speed (R21.6).
    pub haste_ticks: u16,
    /// Whether Bulk Up has fired for it (R21.10).
    pub bulk_used: bool,
    /// Remaining ticks of being bulked up (R21.10).
    pub bulk_ticks: u16,
    /// Stacks of Elusive, 0 to 6 (R21.7); 0 for a unit that is not a Scout.
    pub elusive: u8,
    /// Whether the unit is shrouded: a Scout that dodges the next shot or
    /// melee blow for certain (R21.7, R21.8).
    pub shrouded: bool,
    /// Whether it has made an attack in step 6 (R20.21, Opening Volley).
    pub attacked: bool,
    /// What is left of its shield (R20.21, Deployment Shields).
    pub shield_hp: Fx,
    /// Ticks since damage last reached it (R20.21, Field Repairs).
    pub unhit_ticks: u16,
    /// Armour it has lost to Corrosive Darts and Rending Blades (R20.26).
    /// It never comes back.
    pub armour_lost: Fx,
    /// Remaining ticks of its mark (R20.27).
    pub mark_ticks: u16,
    /// How much more damage the mark makes it take, in points of 100
    /// (R20.27); it means nothing while `mark_ticks` is 0.
    pub mark_pct: u8,
    /// Its chill, 0 to 14 (R20.28).
    pub chill: u8,
    /// Ticks until its chill is gone (R20.28).
    pub chill_ticks: u16,
    /// Remaining ticks in which it gains no chill (R20.28).
    pub chill_immune: u16,
    /// Ticks it has stood on toxic ground since that ground last gave it a
    /// stack of poison, 0 to 29 (R20.29).
    pub toxic_stand: u16,
    /// Its melee attacks counted for Shock Hammer, 0 to 2 (R20.30); 0 for a
    /// unit whose owner has not the card.
    pub blows: u8,
    /// The points of its beacon's path it has still to reach: 2, 1 or 0
    /// (R20.25); 0 for a unit that follows no beacon.
    pub route_left: u8,
    /// Where it started less the centre of its beacon's circle (R20.25);
    /// 0 for a unit that follows no beacon.
    pub route_offset: Vec2,
    /// Ticks until a Summoner summons its next Thrall (R21.14); 0 for a
    /// kind that is not a Summoner.
    pub summon_ticks: u16,
    /// The place of a Summoner's next Thrall in the Chaff Bay table, 0 to 19:
    /// the Thralls it has summoned, 0 again after 19 (R21.14).
    pub summoned: u16,
    /// The soul essence of a Summoner whose owner has Necromancy, 0 to 15
    /// (R21.16); 0 for every other unit.
    pub essence: u8,
    /// Remaining ticks of being on acid (R21.17).
    pub acid_ticks: u16,
    /// Whether it is a copy made by Necromancy (R21.16, R21.19).
    pub copied: bool,
}

impl Unit {
    /// Section 8.1: whether the unit has a barrier: it is alive and its
    /// `barrier_hp` is above 0. The code that draws barriers and the code
    /// that hits them both ask here.
    pub fn has_barrier(&self) -> bool {
        self.alive && self.barrier_hp > Fx::ZERO
    }

    /// R17.20: whether the unit is frozen: its `frozen_ticks` is above 0, or
    /// it is reviving, whatever its `frozen_ticks` (R21.6). A frozen unit
    /// neither moves by itself, attacks, launches nor intercepts.
    pub fn is_frozen(&self) -> bool {
        self.frozen_ticks > 0 || self.is_reviving()
    }

    /// R21.6: whether the unit is reviving: it has fallen under Undying and
    /// its `revive_ticks` is above 0. It is alive, frozen and intangible,
    /// and its HP rises from 0.
    pub fn is_reviving(&self) -> bool {
        self.revive_ticks > 0
    }

    /// R21.6: the HP of a unit that is reviving, or ends reviving now, at
    /// `max_hp`: it rises in a straight line from 0 to 3/10 of it.
    pub(crate) fn revived_hp(&self, max_hp: Fx) -> Fx {
        // Two R6.10 ratios in this order: x 3/10, then x the part of the
        // time that has passed.
        let constants = rule_constants();
        let whole = i64::from(constants.undying_revive_ticks);
        let passed = whole - i64::from(self.revive_ticks);
        max_hp.scaled(constants.undying_hp).ratio(passed, whole)
    }

    /// R21.1: whether the unit is intangible: its `intangible_ticks` is
    /// above 0, or it is reviving. It cannot be targeted, shots and areas
    /// pass it by, nothing damages it and no status reaches it. The rules
    /// and the code that draws it both ask here.
    pub fn is_intangible(&self) -> bool {
        self.intangible_ticks > 0 || self.is_reviving()
    }

    /// R21.1: whether a rule that looks for "a living enemy" finds the unit:
    /// it is alive and not intangible. Targeting, the list of attackers, a
    /// projectile's collection and every area ask here.
    pub fn can_be_reached(&self) -> bool {
        self.alive && !self.is_intangible()
    }

    /// R21.10: whether the unit is bulked up: its `bulk_ticks` is above 0.
    pub fn is_bulked_up(&self) -> bool {
        self.bulk_ticks > 0
    }

    /// R8.8, as Toxin gives one: a stack of poison, at most 5, whose time
    /// starts again, credited to the unit `by`. Toxin and Toxic Skin
    /// (R21.9) both come here.
    pub(crate) fn gain_poison_stack(&mut self, by: UnitId) {
        let constants = rule_constants();
        self.poison_stacks = self
            .poison_stacks
            .saturating_add(1)
            .min(constants.poison_max_stacks);
        self.poison_ticks = constants.poison_ticks;
        self.poison_by = by;
    }

    /// R8.8: the unit burns for the full time of a burn, credited to the
    /// unit `by`. Incendiary Rounds, Scorch Flak, Flame Lance and Incendiary
    /// Shells (R20.30) come here.
    pub(crate) fn start_burning(&mut self, by: UnitId) {
        self.burn_ticks = rule_constants().burn_ticks;
        self.burn_by = by;
    }

    /// R20.27: whether the unit is marked: its `mark_ticks` is above 0. A
    /// marked unit takes `mark_pct` points of 100 more damage.
    pub fn is_marked(&self) -> bool {
        self.mark_ticks > 0
    }

    /// R20.28: whether the unit is chilled: its `chill` is above 0.
    /// Chill itself does not slow; Frost Bolts slows beside it.
    pub fn is_chilled(&self) -> bool {
        self.chill > 0
    }

    /// R21.17: whether the unit is on acid: its `acid_ticks` is above 0. Its
    /// armour is halved and every amount it takes is a fifth higher (R8.12).
    pub fn is_on_acid(&self) -> bool {
        self.acid_ticks > 0
    }

    /// R21.19: whether the unit is a spawn: a Thrall, or a copy of any
    /// kind. A unit spawned by Scavenge or by Chaff Bay is not one.
    pub fn is_spawn(&self) -> bool {
        self.kind == UnitKind::Thrall || self.copied
    }

    /// R8.7 (A186): an Interceptor's chance to shoot down the next rocket
    /// it shoots at, in points of 100: 100 less 20 for each rocket it has
    /// shot down in this battle, never under 20. The rule and the unit card
    /// both ask here.
    pub fn interception_chance(&self) -> u8 {
        let constants = rule_constants();
        let lost = u32::from(constants.interception_chance_step) * u32::from(self.intercepts);
        let left = 100_u32.saturating_sub(lost);
        // At most 100, so it fits.
        left.max(u32::from(constants.interception_chance_floor)) as u8
    }

    /// R8.14: a unit at full strength, as a battle creates it: alive, at
    /// `pos` with `start_pos` and `anchor` there too, with the full HP and
    /// the barrier HP of `stats`, at level 1, a Summoner's `summon_ticks` at
    /// 1 (R21.14), and zero in every other field.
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
            level: 1,
            xp_earned: 0,
            damagers: Vec::new(),
            poison_stacks: 0,
            poison_ticks: 0,
            poison_by: UnitId::NONE,
            burn_ticks: 0,
            burn_by: UnitId::NONE,
            fire_ticks: 0,
            frost_ticks: 0,
            frozen_ticks: 0,
            intercepts: 0,
            intangible_ticks: 0,
            final_stand_used: false,
            undying_used: false,
            revive_ticks: 0,
            haste_ticks: 0,
            bulk_used: false,
            bulk_ticks: 0,
            elusive: 0,
            shrouded: false,
            attacked: false,
            shield_hp: Fx::ZERO,
            unhit_ticks: 0,
            armour_lost: Fx::ZERO,
            mark_ticks: 0,
            mark_pct: 0,
            chill: 0,
            chill_ticks: 0,
            chill_immune: 0,
            toxic_stand: 0,
            blows: 0,
            route_left: 0,
            route_offset: Vec2::ZERO,
            summon_ticks: if kind.summons() {
                rule_constants().summon_first_ticks
            } else {
                0
            },
            summoned: 0,
            essence: 0,
            acid_ticks: 0,
            copied: false,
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
    /// Bullet, laser, rocket or pulse.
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
    /// Whether a hit may add a stack of poison (Toxin, R8.8).
    pub poisons: bool,
    /// Whether a hit may set the unit burning (Incendiary Rounds, R8.8).
    pub burns: bool,
    /// Whether an Interceptor has shot at it and missed: no Interceptor
    /// shoots at it again (R8.7, A186).
    pub missed: bool,
}

/// One delayed blast (section 6.5): the second blast of a pulse whose owner
/// has Aftershock, waiting to go off (R8.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DelayedBlast {
    /// The team of the unit whose pulse made it.
    pub team: TeamId,
    /// That unit, for statistics and kill credit, even if it has died.
    pub attacker: UnitId,
    /// The point the pulse's splash was centred on.
    pub pos: Vec2,
    /// Ticks until it goes off; 30 when created.
    pub ticks_left: u16,
    /// Its damage: half the pulse's.
    pub damage: Fx,
    /// Its splash radius: the pulse's.
    pub splash_radius: Fx,
    /// Whether it slows the units it damages (R8.5).
    pub slows: bool,
}

/// One ground (section 6.5): a Seeder's canister from the moment it is
/// fired, a ground that a card leaves (R20.29), or the acid of a dead spawn
/// (R21.17). It flies while `delay` is above 0 and lies after that (R17.18).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ground {
    /// The team of the unit that made it: the Seeder that fired the
    /// canister, or the unit whose card left the ground.
    pub team: TeamId,
    /// That unit, for statistics and kill credit, even if it has died.
    pub attacker: UnitId,
    /// Where the canister lands: the position of the unit picked, as it was
    /// when the canister was created; for a card's ground, its centre.
    pub pos: Vec2,
    /// The ground's radius: the Seeder's splash radius, or the one the
    /// card's rule gives.
    pub radius: Fx,
    /// Ticks until the canister lands; the ground lies when this is 0.
    pub delay: u16,
    /// Ticks the ground lies, or has left to lie.
    pub ticks_left: u16,
    /// Whether it burns (Incendiary Canisters).
    pub burns: bool,
    /// Whether it freezes (Cryo Canisters).
    pub freezes: bool,
    /// Whether it poisons what stands on it: a toxic ground (R20.29).
    pub toxic: bool,
    /// Whether it slows the units on it: a Seeder's does, a card's does not
    /// (R20.29), nor does acid.
    pub slows: bool,
    /// Whether it is acid: the ground of Acidic Retort (R21.17).
    pub acid: bool,
}

impl Ground {
    /// R17.18: whether the ground lies: its canister has landed.
    pub fn lies(&self) -> bool {
        self.delay == 0
    }
}

/// The distance field of one team (R8.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DistanceField {
    /// The team whose units follow this field.
    pub team: TeamId,
    /// The cells, worked out when they are first needed.
    pub cells: FieldCells,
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

/// How many teams are left among those a rule looks at: the teams with a
/// living unit in a battle (R8.15, R8.16), or those with a player who is
/// not out in a match (R8.30).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum TeamsLeft {
    /// No team.
    None,
    /// Exactly this team.
    One(TeamId),
    /// Two or more teams.
    Several,
}

/// How many different teams `teams` names, which may name a team many
/// times. It stops reading at the first team that differs from the first.
/// The end of a battle, the round result and the end of the match ask it.
pub(crate) fn teams_left(mut teams: impl Iterator<Item = TeamId>) -> TeamsLeft {
    match teams.next() {
        None => TeamsLeft::None,
        Some(first) if teams.any(|team| team != first) => TeamsLeft::Several,
        Some(first) => TeamsLeft::One(first),
    }
}

/// R21.19: `value` x (20 + `others`) / 20, one R6.10 ratio, which cuts
/// towards zero: for a value that is not negative it never falls as
/// `others` rises.
fn with_link(value: Fx, others: u32) -> Fx {
    let Ratio { n, d } = rule_constants().soul_link_per_spawn;
    value.ratio(d + n * i64::from(others), d)
}

impl BattlePlayer {
    /// Whether the player holds `card`, with any kind.
    pub fn holds_card(&self, card: Card) -> bool {
        self.cards.iter().any(|held| held.card == card)
    }

    /// R17.7: the player's effective stats of `kind` at `level`: the
    /// header's at level 1, and the row of `levelled` above it. A level
    /// without a row reads as level 1.
    pub fn stats_at(&self, kind: UnitKind, level: u8) -> &EffectiveStats {
        let at_level_1 = &self.stats[kind as usize];
        if level <= 1 {
            return at_level_1;
        }
        self.levelled
            .binary_search_by_key(&(kind as u8, level), |row| (row.kind as u8, row.level))
            .ok()
            .and_then(|index| self.levelled.get(index))
            .map_or(at_level_1, |row| &row.stats)
    }
}

impl BattleState {
    /// The position in `units` of the unit with `id`, found by binary search
    /// (R6.3), or `None` when no such unit exists.
    pub(crate) fn unit_index(&self, id: UnitId) -> Option<usize> {
        self.units.binary_search_by_key(&id, |unit| unit.id).ok()
    }

    /// The unit with `id`, dead or alive.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.unit_index(id).and_then(|index| self.units.get(index))
    }

    /// The unit with `id`, if it is alive.
    pub(crate) fn living_unit(&self, id: UnitId) -> Option<&Unit> {
        self.unit(id).filter(|unit| unit.alive)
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

    /// Every effective stat of `unit` at once: those of its owner for its
    /// kind, at the unit's level (R17.7), and for a spawn whose owner has
    /// Soul Link its maximum HP, armour and damage with the link's share
    /// (R21.19). A level the owner has no row for reads as level 1; a battle
    /// made by R8.14 has a row for every level it fields.
    ///
    /// Only this crate's tests have it, to compare whole rows: a rule, a
    /// screen or a tool asks for the stat it needs with the getters below
    /// (`max_hp_of`, `attack_range_of` and the others), so that no place is
    /// handed every stat to use one (`context/notes.md`, Conventions).
    #[cfg(test)]
    pub(crate) fn stats_of(&self, unit: &Unit) -> EffectiveStats {
        EffectiveStats {
            max_hp: self.max_hp_of(unit),
            damage: self.damage_of(unit),
            attack_range: self.attack_range_of(unit),
            min_range: self.min_range_of(unit),
            attacks_per_second: self.attacks_per_second_of(unit),
            projectile_speed_per_tick: self.projectile_speed_per_tick_of(unit),
            move_speed_per_tick: self.move_speed_per_tick_of(unit),
            radius: self.radius_of(unit),
            armour: self.armour_stat_of(unit),
            splash_radius: self.splash_radius_of(unit),
            barrier_radius: self.barrier_radius_of(unit),
            barrier_hp: self.barrier_hp_of(unit),
        }
    }

    /// The stats of `unit` before Soul Link: those of its owner for its
    /// kind, at the unit's level (R17.7). The readers of one stat below
    /// start here, so that no rule copies every stat of a unit to read one
    /// (section 6.5, "Reading a unit's stats").
    fn stats_before_link(&self, unit: &Unit) -> &EffectiveStats {
        // Every unit's owner is a player of its battle: R8.14 creates units
        // only from the players' packs, and a spawned unit has the owner of
        // the unit that spawned it (R8.10).
        let owner = self
            .player(unit.owner)
            .expect("the owner of a unit is a player of the battle");
        owner.stats_at(unit.kind, unit.level)
    }

    /// One stat of `unit` that Soul Link changes (R21.19): `stat` of its
    /// stats, with the link's share for a spawn whose owner has it.
    fn linked(&self, unit: &Unit, stat: Fx) -> Fx {
        match self.soul_link_of(unit) {
            Some(others) => with_link(stat, others),
            None => stat,
        }
    }

    /// The maximum HP of `unit`: that of [`BattleState::stats_of`], with
    /// Soul Link's share (R21.19).
    pub fn max_hp_of(&self, unit: &Unit) -> Fx {
        self.linked(unit, self.stats_before_link(unit).max_hp)
    }

    /// The damage of one attack of `unit`: that of
    /// [`BattleState::stats_of`], with Soul Link's share (R21.19) and
    /// before what R8.11 changes at the attack.
    pub fn damage_of(&self, unit: &Unit) -> Fx {
        self.linked(unit, self.stats_before_link(unit).damage)
    }

    /// The armour stat of `unit`: that of [`BattleState::stats_of`], with
    /// Soul Link's share (R21.19). The armour that counts against a hit is
    /// [`BattleState::armour_of`].
    pub fn armour_stat_of(&self, unit: &Unit) -> Fx {
        self.linked(unit, self.stats_before_link(unit).armour)
    }

    /// The attack range, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn attack_range_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).attack_range
    }

    /// The minimum range, 0 for none, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn min_range_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).min_range
    }

    /// The attacks per second, before what R8.5 changes at the attack, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn attacks_per_second_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).attacks_per_second
    }

    /// The projectile speed per tick, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn projectile_speed_per_tick_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).projectile_speed_per_tick
    }

    /// The move speed per tick, before what R8.4 changes, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn move_speed_per_tick_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).move_speed_per_tick
    }

    /// The radius, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn radius_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).radius
    }

    /// The splash radius, 0 for none, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn splash_radius_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).splash_radius
    }

    /// The barrier radius, 0 for none, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn barrier_radius_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).barrier_radius
    }

    /// The barrier HP a unit starts the battle with, 0 for none, of `unit`: that of
    /// [`BattleState::stats_of`], which Soul Link (R21.19) leaves.
    pub fn barrier_hp_of(&self, unit: &Unit) -> Fx {
        self.stats_before_link(unit).barrier_hp
    }

    /// R21.19: the maximum HP that `unit`, a living spawn whose owner has
    /// Soul Link, has while the header's `spawns` of its owner is `spawns`:
    /// what [`BattleState::stats_of`] gives for it at that count. The
    /// places that create many spawns or end many at once ask it, so as not
    /// to work out every stat of every spawn for each of them.
    pub(crate) fn linked_max_hp(&self, unit: &Unit, spawns: u16) -> Fx {
        let owner = self
            .player(unit.owner)
            .expect("the owner of a unit is a player of the battle");
        let max_hp = owner.stats_at(unit.kind, unit.level).max_hp;
        // The count holds the unit itself.
        with_link(max_hp, u32::from(spawns.saturating_sub(1)))
    }

    /// R21.19: n for `unit`, the number of its owner's other living spawns,
    /// when the unit is a spawn whose owner has Soul Link; `None` for every
    /// other unit. The link adds n twentieths; the unit card shows it.
    pub fn soul_link_of(&self, unit: &Unit) -> Option<u32> {
        if !unit.is_spawn() || !self.has_tech(unit.owner, UnitKind::Summoner, Tech::SoulLink) {
            return None;
        }
        let living = self.spawns.get(usize::from(unit.owner.0)).copied();
        // The count holds the unit itself while it lives.
        let own = u16::from(unit.alive);
        Some(u32::from(living.unwrap_or(0).saturating_sub(own)))
    }

    /// Section 8.1: the projectile `unit` attacks with, `None` for a melee
    /// unit: its kind's of section 12.1, and a bullet for a Thrall whose
    /// owner has Ranged Spawns (R21.15).
    pub fn projectile_of(&self, unit: &Unit) -> Option<ProjectileKind> {
        let of_its_row = unit_stats(unit.kind).projectile;
        if unit.kind != UnitKind::Thrall {
            return of_its_row;
        }
        let tech = Tech::RangedSpawns;
        if self.has_tech(unit.owner, unit.kind.tech_kind(), tech) {
            shot_with(tech, unit.kind).or(of_its_row)
        } else {
            of_its_row
        }
    }

    /// R8.12: the armour that counts for `unit`: that of its effective stats
    /// less what it has lost (R20.26), never under 0, and half of that on
    /// acid (R21.17). The damage rule and the unit card both ask here.
    pub fn armour_of(&self, unit: &Unit) -> Fx {
        let armour = (self.armour_stat_of(unit) - unit.armour_lost).max(Fx::ZERO);
        if unit.is_on_acid() {
            armour.scaled(rule_constants().acid_armour)
        } else {
            armour
        }
    }

    /// The largest radius any unit of the battle can have: that of the
    /// widest kind in any player's effective stats, or 0 with no players.
    pub(crate) fn widest_radius(&self) -> Fx {
        self.players
            .iter()
            .flat_map(|player| player.stats.iter())
            .map(|stats| stats.radius)
            .max()
            .unwrap_or(Fx::ZERO)
    }

    /// How many teams have a living unit (R8.15, R8.16).
    pub(crate) fn living_teams(&self) -> TeamsLeft {
        teams_left(
            self.units
                .iter()
                .filter(|unit| unit.alive)
                .map(|unit| unit.team),
        )
    }

    /// Whether the player in `slot` owns `tech` for `kind`. Nobody owns a
    /// tech for the Thrall (R21.13).
    pub(crate) fn has_tech(&self, slot: Slot, kind: UnitKind, tech: Tech) -> bool {
        self.player(slot)
            .and_then(|player| player.techs.get(kind as usize))
            .is_some_and(|levels| levels.has(tech))
    }

    /// Whether the player in `slot` holds `card`: the question every rule
    /// that a card switches on asks.
    pub fn holds_card(&self, slot: Slot, card: Card) -> bool {
        self.player(slot)
            .is_some_and(|player| player.holds_card(card))
    }

    /// Whether `unit`'s owner has `tech` for the unit's own kind: the
    /// question every rule that a tech switches on asks about a unit.
    pub(crate) fn unit_has_tech(&self, unit: &Unit, tech: Tech) -> bool {
        self.has_tech(unit.owner, unit.kind, tech)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{effective_stats, tech_levels};
    use crate::testing::{SLOT_1, battle_of, give_cards, point, unit_on_team};

    #[test]
    fn section_6_5_the_tech_levels_hold_one_level_per_tech_in_table_order() {
        let mut levels = TechLevels::NONE;
        assert_eq!(levels, TechLevels::default());
        for tech in Tech::ALL {
            assert_eq!(levels.level(tech), 0);
            assert!(!levels.has(tech));
        }
        levels.set(Tech::RangeBoost, 1);
        levels.set(Tech::ArmourPierce, 1);
        levels.set(Tech::FlakBurst, 1);
        assert!(levels.has(Tech::RangeBoost));
        assert!(!levels.has(Tech::ArmourBoost));
        // Entry (tech number - 1).
        assert_eq!((levels.0[0], levels.0[1]), (1, 0));
        assert_eq!((levels.0[19], levels.0[30]), (1, 1));
        // A purchase raises the level by one; a tech with levels is owned
        // at each of them.
        assert_eq!(levels.raise(Tech::RangeBoost), 2);
        assert_eq!(levels.raise(Tech::RangeBoost), 3);
        assert_eq!(levels.raise(Tech::Overdrive), 1);
        assert_eq!(levels.level(Tech::RangeBoost), 3);
        assert!(levels.has(Tech::RangeBoost));
        assert_eq!(levels.0[0], 3);
        levels.set(Tech::RangeBoost, 0);
        assert!(!levels.has(Tech::RangeBoost));
        // The count never wraps.
        levels.set(Tech::Overdrive, u8::MAX);
        assert_eq!(levels.raise(Tech::Overdrive), u8::MAX);
    }

    #[test]
    fn r6_3_a_unit_is_found_by_its_id_dead_or_alive() {
        let mut state = battle_of(
            &[0, 1],
            Vec::new(),
            vec![
                unit_on_team(3, 0, UnitKind::Striker, point(100, 100)),
                unit_on_team(7, 0, UnitKind::Chaff, point(120, 100)),
                unit_on_team(SLOT_1 | 2, 1, UnitKind::Ranger, point(900, 100)),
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
        let mut state = battle_of(&[0, 1], Vec::new(), Vec::new());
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
    fn r20_19_a_player_holds_the_cards_of_the_header_and_no_other_player_does() {
        let mut state = battle_of(&[0, 1], Vec::new(), Vec::new());
        give_cards(&mut state, 1, &[Card::LastStand]);
        give_cards(&mut state, 1, &[Card::Munitions]);
        assert_eq!(
            state.players[1].cards,
            [Card::LastStand, Card::Munitions].map(|card| BattleCard {
                card,
                kind: None,
                tech: None,
            })
        );
        assert!(state.holds_card(Slot(1), Card::LastStand));
        assert!(state.holds_card(Slot(1), Card::Munitions));
        assert!(!state.holds_card(Slot(1), Card::Adrenaline));
        assert!(!state.holds_card(Slot(0), Card::LastStand));
        // No player sits there.
        assert!(!state.holds_card(Slot(4), Card::LastStand));
    }

    #[test]
    fn each_stat_of_a_unit_is_its_owners_at_its_level_and_three_have_the_link() {
        // Scenarios with every kind and tech, levels, and Summoners whose
        // spawns are linked, run until the spawns stand.
        let mut linked = 0;
        for name in ["duel-2000", "summoners-200"] {
            let mut state = crate::scenario::build(name).expect(name).state;
            let mut frame = crate::state::TickFrame::default();
            for _ in 0..300 {
                crate::state::step(&mut state, &mut frame);
            }
            assert!(!state.units.is_empty());
            for unit in &state.units {
                let owner = state.player(unit.owner).expect("its owner");
                let mut row = *owner.stats_at(unit.kind, unit.level);
                if let Some(others) = state.soul_link_of(unit) {
                    row.max_hp = with_link(row.max_hp, others);
                    row.armour = with_link(row.armour, others);
                    row.damage = with_link(row.damage, others);
                    linked += u32::from(others > 0);
                }
                assert_eq!(state.stats_of(unit), row, "{name}");
            }
        }
        assert!(linked > 0, "no linked spawn was checked");
    }

    #[test]
    fn a_units_stats_and_techs_are_those_of_its_owner_for_its_kind() {
        let striker = UnitKind::Striker as usize;
        let mut state = battle_of(
            &[0, 1],
            Vec::new(),
            vec![
                unit_on_team(1, 0, UnitKind::Striker, point(100, 100)),
                unit_on_team(SLOT_1 | 1, 1, UnitKind::Striker, point(900, 100)),
            ],
        );
        let bought = [Tech::HardenedFrame, Tech::ArmourPierce];
        state.players[1].stats[striker] = effective_stats(UnitKind::Striker, &bought);
        state.players[1].techs[striker] = tech_levels(&bought);

        assert_eq!(state.max_hp_of(&state.units[0]), Fx::from_int(600));
        assert_eq!(state.max_hp_of(&state.units[1]), Fx::from_int(720));

        assert!(state.has_tech(Slot(1), UnitKind::Striker, Tech::ArmourPierce));
        assert!(state.has_tech(Slot(1), UnitKind::Striker, Tech::HardenedFrame));
        assert!(!state.has_tech(Slot(1), UnitKind::Striker, Tech::RangeBoost));
        assert!(!state.has_tech(Slot(1), UnitKind::Ranger, Tech::HardenedFrame));
        assert!(!state.has_tech(Slot(0), UnitKind::Striker, Tech::ArmourPierce));
        assert!(!state.has_tech(Slot(4), UnitKind::Striker, Tech::ArmourPierce));
    }
}
