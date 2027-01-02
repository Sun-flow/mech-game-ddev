//! The tech table (SPECS.md section 12.3).

use super::{ProjectileKind, UnitKind, ratio, whole};
use crate::num::{Fx, Ratio};

/// A tech. Its number, 1 to 53, is the "#" column of section 12.3; that
/// number is what plans and files carry, and its place in the tech levels of
/// the state. It is
/// the enum's value: `tech as u8`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum Tech {
    /// Tech 1, `range_boost`.
    RangeBoost = 1,
    /// Tech 2, `armour_boost`.
    ArmourBoost = 2,
    /// Tech 3, `splash_boost`.
    SplashBoost = 3,
    /// Tech 4, `hardened_frame`.
    HardenedFrame = 4,
    /// Tech 5, `overdrive`.
    Overdrive = 5,
    /// Tech 6, `high_caliber`.
    HighCaliber = 6,
    /// Tech 7, `rapid_fire`.
    RapidFire = 7,
    /// Tech 8, `frenzy`.
    Frenzy = 8,
    /// Tech 9, `stabilizer`.
    Stabilizer = 9,
    /// Tech 10, `barrier`.
    Barrier = 10,
    /// Tech 11, `expand_barrier`.
    ExpandBarrier = 11,
    /// Tech 12, `blast_radius`.
    BlastRadius = 12,
    /// Tech 13, `fortify`.
    Fortify = 13,
    /// Tech 14, `fortress_mode`.
    FortressMode = 14,
    /// Tech 15, `pierce`.
    Pierce = 15,
    /// Tech 16, `evasion`.
    Evasion = 16,
    /// Tech 17, `cleave`.
    Cleave = 17,
    /// Tech 18, `slow_shells`.
    SlowShells = 18,
    /// Tech 19, `overwhelm`.
    Overwhelm = 19,
    /// Tech 20, `armour_pierce`.
    ArmourPierce = 20,
    /// Tech 21, `lifesteal`.
    Lifesteal = 21,
    /// Tech 22, `dual_weapon`.
    DualWeapon = 22,
    /// Tech 23, `entrench`.
    Entrench = 23,
    /// Tech 24, `taunt_aura`.
    TauntAura = 24,
    /// Tech 25, `unstoppable`.
    Unstoppable = 25,
    /// Tech 26, `death_throes`.
    DeathThroes = 26,
    /// Tech 27, `charge`.
    Charge = 27,
    /// Tech 28, `expendable`.
    Expendable = 28,
    /// Tech 29, `scavenge`.
    Scavenge = 29,
    /// Tech 30, `reflective_barrier`.
    ReflectiveBarrier = 30,
    /// Tech 31, `flak_burst`.
    FlakBurst = 31,
    /// Tech 32, `aftershock` (A148).
    Aftershock = 32,
    /// Tech 33, `toxin` (A152).
    Toxin = 33,
    /// Tech 34, `incendiary_rounds` (A152).
    IncendiaryRounds = 34,
    /// Tech 35, `incendiary_canisters` (A159).
    IncendiaryCanisters = 35,
    /// Tech 36, `cryo_canisters` (A159).
    CryoCanisters = 36,
    /// Tech 37, `twin_launch` (A159).
    TwinLaunch = 37,
    /// Tech 38, `wide_canisters` (A159).
    WideCanisters = 38,
    /// Tech 39, `lingering_ground` (A159).
    LingeringGround = 39,
    /// Tech 40, `chaff_bay` (A194).
    ChaffBay = 40,
    /// Tech 41, `final_stand` (A216).
    FinalStand = 41,
    /// Tech 42, `undying` (A216).
    Undying = 42,
    /// Tech 43, `retribution` (A216).
    Retribution = 43,
    /// Tech 44, `elusive` (A216).
    Elusive = 44,
    /// Tech 45, `toxic_skin` (A216).
    ToxicSkin = 45,
    /// Tech 46, `bulk_up` (A216).
    BulkUp = 46,
    /// Tech 47, `regeneration` (A216).
    Regeneration = 47,
    /// Tech 48, `ranged_spawns` (A216).
    RangedSpawns = 48,
    /// Tech 49, `necromancy` (A216).
    Necromancy = 49,
    /// Tech 50, `acidic_retort` (A216, A229).
    AcidicRetort = 50,
    /// Tech 51, `healing_spawns` (A216).
    HealingSpawns = 51,
    /// Tech 52, `soul_link` (A216).
    SoulLink = 52,
    /// Tech 53, `swift_summoning` (A281).
    SwiftSummoning = 53,
}

impl Tech {
    /// The number of techs in section 12.3.
    pub const COUNT: usize = 53;

    /// Every tech in the order of section 12.3, so `ALL[n - 1]` has number
    /// `n`.
    pub const ALL: [Tech; Tech::COUNT] = [
        Tech::RangeBoost,
        Tech::ArmourBoost,
        Tech::SplashBoost,
        Tech::HardenedFrame,
        Tech::Overdrive,
        Tech::HighCaliber,
        Tech::RapidFire,
        Tech::Frenzy,
        Tech::Stabilizer,
        Tech::Barrier,
        Tech::ExpandBarrier,
        Tech::BlastRadius,
        Tech::Fortify,
        Tech::FortressMode,
        Tech::Pierce,
        Tech::Evasion,
        Tech::Cleave,
        Tech::SlowShells,
        Tech::Overwhelm,
        Tech::ArmourPierce,
        Tech::Lifesteal,
        Tech::DualWeapon,
        Tech::Entrench,
        Tech::TauntAura,
        Tech::Unstoppable,
        Tech::DeathThroes,
        Tech::Charge,
        Tech::Expendable,
        Tech::Scavenge,
        Tech::ReflectiveBarrier,
        Tech::FlakBurst,
        Tech::Aftershock,
        Tech::Toxin,
        Tech::IncendiaryRounds,
        Tech::IncendiaryCanisters,
        Tech::CryoCanisters,
        Tech::TwinLaunch,
        Tech::WideCanisters,
        Tech::LingeringGround,
        Tech::ChaffBay,
        Tech::FinalStand,
        Tech::Undying,
        Tech::Retribution,
        Tech::Elusive,
        Tech::ToxicSkin,
        Tech::BulkUp,
        Tech::Regeneration,
        Tech::RangedSpawns,
        Tech::Necromancy,
        Tech::AcidicRetort,
        Tech::HealingSpawns,
        Tech::SoulLink,
        Tech::SwiftSummoning,
    ];

    /// Every tech's identifier from section 12.3, as logs write it (section
    /// 13.2): the identifier of `tech` is `IDENTIFIERS[tech as usize - 1]`,
    /// because tech numbers start at 1. These are fixed identifiers, not
    /// player-facing text.
    pub const IDENTIFIERS: [&'static str; Tech::COUNT] = [
        "range_boost",
        "armour_boost",
        "splash_boost",
        "hardened_frame",
        "overdrive",
        "high_caliber",
        "rapid_fire",
        "frenzy",
        "stabilizer",
        "barrier",
        "expand_barrier",
        "blast_radius",
        "fortify",
        "fortress_mode",
        "pierce",
        "evasion",
        "cleave",
        "slow_shells",
        "overwhelm",
        "armour_pierce",
        "lifesteal",
        "dual_weapon",
        "entrench",
        "taunt_aura",
        "unstoppable",
        "death_throes",
        "charge",
        "expendable",
        "scavenge",
        "reflective_barrier",
        "flak_burst",
        "aftershock",
        "toxin",
        "incendiary_rounds",
        "incendiary_canisters",
        "cryo_canisters",
        "twin_launch",
        "wide_canisters",
        "lingering_ground",
        "chaff_bay",
        "final_stand",
        "undying",
        "retribution",
        "elusive",
        "toxic_skin",
        "bulk_up",
        "regeneration",
        "ranged_spawns",
        "necromancy",
        "acidic_retort",
        "healing_spawns",
        "soul_link",
        "swift_summoning",
    ];

    /// The tech with number `n`, or `None` when `n` is not 1 to 53.
    pub fn from_number(n: u8) -> Option<Tech> {
        let index = usize::from(n).checked_sub(1)?;
        Tech::ALL.get(index).copied()
    }

    /// Whether the tech can be bought for `kind`: the "Applies to" column.
    pub(crate) fn applies_to(self, kind: UnitKind) -> bool {
        tech_row(self).applies_to.contains(&kind)
    }

    /// The tech's identifier from section 12.3: its row of
    /// [`Tech::IDENTIFIERS`], which starts at tech 1. The event log, the
    /// balance tool and the sandbox panel write a tech with it.
    pub fn identifier(self) -> &'static str {
        Tech::IDENTIFIERS[self as usize - 1]
    }
}

/// The "Type" column of section 12.3.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum TechType {
    /// Changes the kind's stats when units are created (R8.1).
    Stat,
    /// Changes rules in battle.
    Behaviour,
}

/// A stat that a stat tech can change (R8.1). Speeds are per second here: the
/// division into per-tick values comes after the techs.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Stat {
    /// Maximum HP.
    MaxHp,
    /// Damage.
    Damage,
    /// Attack range.
    AttackRange,
    /// Minimum range.
    MinRange,
    /// Attacks per second.
    AttacksPerSecond,
    /// Move speed.
    MoveSpeed,
    /// Armour.
    Armour,
    /// Splash radius.
    SplashRadius,
    /// Barrier radius.
    BarrierRadius,
    /// Barrier HP.
    BarrierHp,
    /// Projectile speed.
    ProjectileSpeed,
}

/// One change a stat tech makes to a stat, as the table of R8.1 lists them. A
/// tech's changes are applied in the order its row gives them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum StatChange {
    /// The stat increases by the amount ("attack range + 40").
    Add(Stat, Fx),
    /// The stat is multiplied by the exact fraction, by R6.10 ("maximum HP x
    /// 6/5").
    Scale(Stat, Ratio),
    /// The stat becomes the value ("minimum range = 75").
    Set(Stat, Fx),
    /// The projectile becomes the kind ("projectile = bullet", R21.15).
    Shoots(ProjectileKind),
}

/// One row of the tech table of section 12.3. The name and the effect text
/// are player-facing and live in the interface's text table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct TechRow {
    /// The tech.
    pub tech: Tech,
    /// Stat or behaviour.
    pub tech_type: TechType,
    /// The kinds it can be bought for, in the order of section 12.1.
    pub applies_to: &'static [UnitKind],
    /// What a stat tech does to the stats of every kind it applies to, from
    /// the table of R8.1; empty for a behaviour tech, and for a stat tech
    /// whose changes differ by kind.
    pub stat_changes: &'static [StatChange],
    /// What a stat tech whose changes differ by kind does to each, in the
    /// order of section 12.1 (Splash, A145); empty for every other tech.
    pub kind_changes: &'static [(UnitKind, &'static [StatChange])],
}

impl TechRow {
    /// What the tech does to the stats of `kind`, in the order R8.1 applies
    /// the changes: its changes for that kind if it has some, else its
    /// changes for every kind.
    pub(crate) fn changes_for(&self, kind: UnitKind) -> &'static [StatChange] {
        changes_for_kind(self.stat_changes, self.kind_changes, kind)
    }
}

/// The changes of one cell of the table of R8.1 for `kind`: those `by_kind`
/// gives that kind if it names it, else `for_every_kind`. A tech's first
/// level and its later levels are both read with it.
pub(super) fn changes_for_kind(
    for_every_kind: &'static [StatChange],
    by_kind: &'static [(UnitKind, &'static [StatChange])],
    kind: UnitKind,
) -> &'static [StatChange] {
    by_kind
        .iter()
        .find(|(of, _)| *of == kind)
        .map_or(for_every_kind, |(_, changes)| changes)
}

/// The projectile `tech` gives a unit of `kind` in place of its row's, if
/// one of its changes for that kind is a projectile (Ranged Spawns for the
/// Thrall, R21.15).
pub(crate) fn shot_with(tech: Tech, kind: UnitKind) -> Option<ProjectileKind> {
    tech_row(tech)
        .changes_for(kind)
        .iter()
        .find_map(|change| match change {
            StatChange::Shoots(projectile) => Some(*projectile),
            _ => None,
        })
}

/// The row of `tech` in the table of section 12.3.
pub(crate) fn tech_row(tech: Tech) -> &'static TechRow {
    &TECH_ROWS[tech as usize - 1]
}

/// In the order of section 12.3, so row `n - 1` is tech `n`.
static TECH_ROWS: [TechRow; Tech::COUNT] = [
    TechRow {
        tech: Tech::RangeBoost,
        tech_type: TechType::Stat,
        applies_to: &[
            UnitKind::Striker,
            UnitKind::Ranger,
            UnitKind::Scout,
            UnitKind::Skirmisher,
            UnitKind::Dragoon,
            UnitKind::Interceptor,
            UnitKind::Echo,
            UnitKind::Seeder,
        ],
        stat_changes: &[StatChange::Add(Stat::AttackRange, whole(40))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::ArmourBoost,
        tech_type: TechType::Stat,
        applies_to: &[
            UnitKind::Striker,
            UnitKind::Sentinel,
            UnitKind::Ranger,
            UnitKind::Scout,
            UnitKind::Bruiser,
            UnitKind::Artillery,
            UnitKind::Sniper,
            UnitKind::Skirmisher,
            UnitKind::Dragoon,
            UnitKind::Berserker,
            UnitKind::Shield,
            UnitKind::Interceptor,
            UnitKind::Echo,
            UnitKind::Seeder,
            UnitKind::Summoner,
        ],
        stat_changes: &[StatChange::Add(Stat::Armour, whole(30))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::SplashBoost,
        tech_type: TechType::Stat,
        applies_to: &[
            UnitKind::Sentinel,
            UnitKind::Bruiser,
            UnitKind::Artillery,
            UnitKind::Berserker,
        ],
        stat_changes: &[],
        kind_changes: &[
            (
                UnitKind::Sentinel,
                &[StatChange::Add(Stat::SplashRadius, whole(10))],
            ),
            (
                UnitKind::Bruiser,
                &[StatChange::Add(Stat::SplashRadius, whole(10))],
            ),
            (
                UnitKind::Artillery,
                &[StatChange::Add(Stat::SplashRadius, whole(15))],
            ),
            (
                UnitKind::Berserker,
                &[StatChange::Set(Stat::SplashRadius, whole(12))],
            ),
        ],
    },
    TechRow {
        tech: Tech::HardenedFrame,
        tech_type: TechType::Stat,
        applies_to: &[
            UnitKind::Striker,
            UnitKind::Ranger,
            UnitKind::Scout,
            UnitKind::Artillery,
            UnitKind::Chaff,
            UnitKind::Sniper,
            UnitKind::Interceptor,
            UnitKind::Echo,
            UnitKind::Seeder,
            UnitKind::Summoner,
        ],
        stat_changes: &[StatChange::Scale(Stat::MaxHp, ratio(6, 5))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Overdrive,
        tech_type: TechType::Stat,
        applies_to: &[
            UnitKind::Sentinel,
            UnitKind::Bruiser,
            UnitKind::Artillery,
            UnitKind::Chaff,
            UnitKind::Dragoon,
            UnitKind::Shield,
        ],
        stat_changes: &[StatChange::Scale(Stat::MoveSpeed, ratio(6, 5))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::HighCaliber,
        tech_type: TechType::Stat,
        applies_to: &[
            UnitKind::Striker,
            UnitKind::Ranger,
            UnitKind::Bruiser,
            UnitKind::Dragoon,
            UnitKind::Berserker,
            UnitKind::Interceptor,
            UnitKind::Echo,
            UnitKind::Summoner,
        ],
        stat_changes: &[StatChange::Scale(Stat::Damage, ratio(23, 20))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::RapidFire,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Striker],
        stat_changes: &[StatChange::Add(
            Stat::AttacksPerSecond,
            Fx::from_decimal(2, 10),
        )],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Frenzy,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Chaff],
        stat_changes: &[StatChange::Add(
            Stat::AttacksPerSecond,
            Fx::from_decimal(25, 100),
        )],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Stabilizer,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Sniper],
        stat_changes: &[StatChange::Set(Stat::MinRange, whole(75))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Barrier,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Sentinel],
        stat_changes: &[
            StatChange::Set(Stat::BarrierRadius, whole(40)),
            StatChange::Set(Stat::BarrierHp, whole(1500)),
        ],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::ExpandBarrier,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Shield],
        stat_changes: &[StatChange::Add(Stat::BarrierRadius, whole(30))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::BlastRadius,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Artillery],
        stat_changes: &[StatChange::Add(Stat::SplashRadius, whole(25))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Fortify,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Dragoon],
        stat_changes: &[
            StatChange::Add(Stat::MaxHp, whole(250)),
            StatChange::Add(Stat::Armour, whole(15)),
        ],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::FortressMode,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Shield],
        stat_changes: &[
            StatChange::Add(Stat::BarrierHp, whole(1500)),
            StatChange::Set(Stat::MoveSpeed, whole(0)),
        ],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Pierce,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Ranger],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Evasion,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Scout],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Cleave,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Bruiser],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::SlowShells,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Artillery, UnitKind::Echo],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Overwhelm,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Chaff],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::ArmourPierce,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Striker, UnitKind::Sniper],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Lifesteal,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Berserker],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::DualWeapon,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Interceptor],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Entrench,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Ranger, UnitKind::Skirmisher],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::TauntAura,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Sentinel],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Unstoppable,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Berserker],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::DeathThroes,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Berserker],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Charge,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Bruiser],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Expendable,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Chaff],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Scavenge,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Chaff],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::ReflectiveBarrier,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Shield],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::FlakBurst,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Interceptor],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Aftershock,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Echo],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Toxin,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Ranger],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::IncendiaryRounds,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Skirmisher],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::IncendiaryCanisters,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Seeder],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::CryoCanisters,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Seeder],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::TwinLaunch,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Seeder],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::WideCanisters,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Seeder],
        stat_changes: &[StatChange::Add(Stat::SplashRadius, whole(10))],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::LingeringGround,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Seeder],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::ChaffBay,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Sentinel],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::FinalStand,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Berserker],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Undying,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Berserker],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Retribution,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Berserker],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Elusive,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Scout],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::ToxicSkin,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Bruiser],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::BulkUp,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Bruiser],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::Regeneration,
        tech_type: TechType::Behaviour,
        applies_to: &[
            UnitKind::Sentinel,
            UnitKind::Bruiser,
            UnitKind::Dragoon,
            UnitKind::Seeder,
        ],
        stat_changes: &[],
        kind_changes: &[],
    },
    // R21.15: bought for the Summoner, it changes the Thrall's row and
    // nothing of the Summoner's.
    TechRow {
        tech: Tech::RangedSpawns,
        tech_type: TechType::Stat,
        applies_to: &[UnitKind::Summoner],
        stat_changes: &[],
        kind_changes: &[(
            UnitKind::Thrall,
            &[
                StatChange::Set(Stat::AttackRange, whole(140)),
                StatChange::Shoots(ProjectileKind::Bullet),
                StatChange::Set(Stat::ProjectileSpeed, whole(175)),
            ],
        )],
    },
    TechRow {
        tech: Tech::Necromancy,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Summoner],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::AcidicRetort,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Summoner],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::HealingSpawns,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Summoner],
        stat_changes: &[],
        kind_changes: &[],
    },
    TechRow {
        tech: Tech::SoulLink,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Summoner],
        stat_changes: &[],
        kind_changes: &[],
    },
    // A281: a behaviour tech with levels; R21.14 reads its level when a
    // Summoner's timer starts again.
    TechRow {
        tech: Tech::SwiftSummoning,
        tech_type: TechType::Behaviour,
        applies_to: &[UnitKind::Summoner],
        stat_changes: &[],
        kind_changes: &[],
    },
];

/// The techs available to `kind`, in the order of the table of section 12.3
/// (the second table of that section): every tech whose row names the kind,
/// in number order. None for the Thrall, for which no tech is bought
/// (R21.13).
pub fn techs_for(kind: UnitKind) -> &'static [Tech] {
    let (techs, count) = &TECHS_FOR[kind as usize];
    &techs[..*count]
}

/// The second table of section 12.3, made from the first: for each kind, by
/// its number, the techs that apply to it in number order, and how many
/// they are. The items after those are filler.
static TECHS_FOR: [([Tech; Tech::COUNT], usize); UnitKind::TOTAL] = {
    let mut table = [([Tech::RangeBoost; Tech::COUNT], 0); UnitKind::TOTAL];
    let mut row = 0;
    while row < TECH_ROWS.len() {
        let applies_to = TECH_ROWS[row].applies_to;
        let mut item = 0;
        while item < applies_to.len() {
            let (techs, count) = &mut table[applies_to[item] as usize];
            techs[*count] = TECH_ROWS[row].tech;
            *count += 1;
            item += 1;
        }
        row += 1;
    }
    table
};

#[cfg(test)]
mod tests {
    use super::*;
    use UnitKind::{
        Artillery, Berserker, Bruiser, Chaff, Dragoon, Echo, Interceptor, Ranger, Scout, Seeder,
        Sentinel, Shield, Skirmisher, Sniper, Striker, Summoner,
    };

    fn add(stat: Stat, amount: i32) -> StatChange {
        StatChange::Add(stat, Fx::from_int(amount))
    }

    fn set(stat: Stat, value: i32) -> StatChange {
        StatChange::Set(stat, Fx::from_int(value))
    }

    fn scale(stat: Stat, n: i64, d: i64) -> StatChange {
        StatChange::Scale(stat, Ratio { n, d })
    }

    struct Expected {
        tech: Tech,
        tech_type: TechType,
        /// The "Applies to" cell in the order it is written there.
        applies_to: &'static [UnitKind],
        stat_changes: Vec<StatChange>,
        /// The changes of a tech whose changes differ by kind, by kind.
        kind_changes: Vec<(UnitKind, Vec<StatChange>)>,
    }

    fn expected_row(
        tech: Tech,
        tech_type: TechType,
        applies_to: &'static [UnitKind],
        stat_changes: Vec<StatChange>,
    ) -> Expected {
        Expected {
            tech,
            tech_type,
            applies_to,
            stat_changes,
            kind_changes: Vec::new(),
        }
    }

    impl Expected {
        /// The changes the table gives the tech for `kind`.
        fn changes_for(&self, kind: UnitKind) -> Vec<StatChange> {
            self.kind_changes
                .iter()
                .find(|(of, _)| *of == kind)
                .map_or_else(|| self.stat_changes.clone(), |(_, changes)| changes.clone())
        }
    }

    /// Section 12.3 with the stat changes of the table of R8.1.
    fn section_12_3() -> Vec<Expected> {
        use Stat::{
            Armour, AttackRange, AttacksPerSecond, BarrierHp, BarrierRadius, Damage, MaxHp,
            MinRange, MoveSpeed, SplashRadius,
        };
        use TechType::{Behaviour, Stat as StatTech};
        let every_kind_except_chaff: &'static [UnitKind] = &[
            Striker,
            Sentinel,
            Ranger,
            Scout,
            Bruiser,
            Artillery,
            Sniper,
            Skirmisher,
            Dragoon,
            Berserker,
            Shield,
            Interceptor,
            Echo,
            Seeder,
            Summoner,
        ];
        vec![
            expected_row(
                Tech::RangeBoost,
                StatTech,
                &[
                    Striker,
                    Ranger,
                    Scout,
                    Skirmisher,
                    Dragoon,
                    Interceptor,
                    Echo,
                    Seeder,
                ],
                vec![add(AttackRange, 40)],
            ),
            expected_row(
                Tech::ArmourBoost,
                StatTech,
                every_kind_except_chaff,
                vec![add(Armour, 30)],
            ),
            Expected {
                kind_changes: vec![
                    (Sentinel, vec![add(SplashRadius, 10)]),
                    (Bruiser, vec![add(SplashRadius, 10)]),
                    (Artillery, vec![add(SplashRadius, 15)]),
                    (Berserker, vec![set(SplashRadius, 12)]),
                ],
                ..expected_row(
                    Tech::SplashBoost,
                    StatTech,
                    &[Sentinel, Bruiser, Artillery, Berserker],
                    vec![],
                )
            },
            expected_row(
                Tech::HardenedFrame,
                StatTech,
                &[
                    Chaff,
                    Scout,
                    Striker,
                    Ranger,
                    Interceptor,
                    Sniper,
                    Artillery,
                    Echo,
                    Seeder,
                    Summoner,
                ],
                vec![scale(MaxHp, 6, 5)],
            ),
            expected_row(
                Tech::Overdrive,
                StatTech,
                &[Chaff, Sentinel, Bruiser, Dragoon, Artillery, Shield],
                vec![scale(MoveSpeed, 6, 5)],
            ),
            expected_row(
                Tech::HighCaliber,
                StatTech,
                &[
                    Striker,
                    Ranger,
                    Dragoon,
                    Interceptor,
                    Berserker,
                    Bruiser,
                    Echo,
                    Summoner,
                ],
                vec![scale(Damage, 23, 20)],
            ),
            expected_row(
                Tech::RapidFire,
                StatTech,
                &[Striker],
                vec![StatChange::Add(AttacksPerSecond, Fx::from_decimal(2, 10))],
            ),
            expected_row(
                Tech::Frenzy,
                StatTech,
                &[Chaff],
                vec![StatChange::Add(AttacksPerSecond, Fx::from_decimal(25, 100))],
            ),
            expected_row(
                Tech::Stabilizer,
                StatTech,
                &[Sniper],
                vec![set(MinRange, 75)],
            ),
            expected_row(
                Tech::Barrier,
                StatTech,
                &[Sentinel],
                vec![set(BarrierRadius, 40), set(BarrierHp, 1500)],
            ),
            expected_row(
                Tech::ExpandBarrier,
                StatTech,
                &[Shield],
                vec![add(BarrierRadius, 30)],
            ),
            expected_row(
                Tech::BlastRadius,
                StatTech,
                &[Artillery],
                vec![add(SplashRadius, 25)],
            ),
            expected_row(
                Tech::Fortify,
                StatTech,
                &[Dragoon],
                vec![add(MaxHp, 250), add(Armour, 15)],
            ),
            expected_row(
                Tech::FortressMode,
                StatTech,
                &[Shield],
                vec![add(BarrierHp, 1500), set(MoveSpeed, 0)],
            ),
            expected_row(Tech::Pierce, Behaviour, &[Ranger], vec![]),
            expected_row(Tech::Evasion, Behaviour, &[Scout], vec![]),
            expected_row(Tech::Cleave, Behaviour, &[Bruiser], vec![]),
            expected_row(Tech::SlowShells, Behaviour, &[Artillery, Echo], vec![]),
            expected_row(Tech::Overwhelm, Behaviour, &[Chaff], vec![]),
            expected_row(Tech::ArmourPierce, Behaviour, &[Sniper, Striker], vec![]),
            expected_row(Tech::Lifesteal, Behaviour, &[Berserker], vec![]),
            expected_row(Tech::DualWeapon, Behaviour, &[Interceptor], vec![]),
            expected_row(Tech::Entrench, Behaviour, &[Skirmisher, Ranger], vec![]),
            expected_row(Tech::TauntAura, Behaviour, &[Sentinel], vec![]),
            expected_row(Tech::Unstoppable, Behaviour, &[Berserker], vec![]),
            expected_row(Tech::DeathThroes, Behaviour, &[Berserker], vec![]),
            expected_row(Tech::Charge, Behaviour, &[Bruiser], vec![]),
            expected_row(Tech::Expendable, Behaviour, &[Chaff], vec![]),
            expected_row(Tech::Scavenge, Behaviour, &[Chaff], vec![]),
            expected_row(Tech::ReflectiveBarrier, Behaviour, &[Shield], vec![]),
            expected_row(Tech::FlakBurst, Behaviour, &[Interceptor], vec![]),
            expected_row(Tech::Aftershock, Behaviour, &[Echo], vec![]),
            expected_row(Tech::Toxin, Behaviour, &[Ranger], vec![]),
            expected_row(Tech::IncendiaryRounds, Behaviour, &[Skirmisher], vec![]),
            expected_row(Tech::IncendiaryCanisters, Behaviour, &[Seeder], vec![]),
            expected_row(Tech::CryoCanisters, Behaviour, &[Seeder], vec![]),
            expected_row(Tech::TwinLaunch, Behaviour, &[Seeder], vec![]),
            expected_row(
                Tech::WideCanisters,
                StatTech,
                &[Seeder],
                vec![add(SplashRadius, 10)],
            ),
            expected_row(Tech::LingeringGround, Behaviour, &[Seeder], vec![]),
            expected_row(Tech::ChaffBay, Behaviour, &[Sentinel], vec![]),
            expected_row(Tech::FinalStand, Behaviour, &[Berserker], vec![]),
            expected_row(Tech::Undying, Behaviour, &[Berserker], vec![]),
            expected_row(Tech::Retribution, Behaviour, &[Berserker], vec![]),
            expected_row(Tech::Elusive, Behaviour, &[Scout], vec![]),
            expected_row(Tech::ToxicSkin, Behaviour, &[Bruiser], vec![]),
            expected_row(Tech::BulkUp, Behaviour, &[Bruiser], vec![]),
            expected_row(
                Tech::Regeneration,
                Behaviour,
                &[Bruiser, Sentinel, Dragoon, Seeder],
                vec![],
            ),
        ]
    }

    fn in_kind_number_order(kinds: &[UnitKind]) -> Vec<UnitKind> {
        let mut sorted = kinds.to_vec();
        sorted.sort();
        sorted
    }

    /// The rows of techs 1 to 47. Techs 48 and 52 and the numbers section
    /// 12.3 keeps are in `summon/data_tests.rs`.
    #[test]
    fn the_first_47_rows_are_numbered_one_to_forty_seven() {
        let rows = section_12_3();
        assert_eq!(rows.len(), 47);
        for (index, expected) in rows.iter().enumerate() {
            assert_eq!(usize::from(expected.tech as u8), index + 1);
            assert_eq!(tech_row(expected.tech).tech, expected.tech);
        }
    }

    #[test]
    fn every_row_has_the_type_kinds_and_stat_changes_of_section_12_3() {
        for expected in section_12_3() {
            let row = tech_row(expected.tech);
            let tech = expected.tech;
            assert_eq!(row.tech_type, expected.tech_type, "{tech:?} type");
            assert_eq!(
                row.applies_to,
                in_kind_number_order(expected.applies_to).as_slice(),
                "{tech:?} applies to"
            );
            assert_eq!(
                row.stat_changes,
                expected.stat_changes.as_slice(),
                "{tech:?} stat changes"
            );
            for &kind in expected.applies_to {
                assert_eq!(
                    row.changes_for(kind),
                    expected.changes_for(kind).as_slice(),
                    "{tech:?} stat changes for {kind:?}"
                );
            }
            let kinds_with_their_own: Vec<UnitKind> =
                row.kind_changes.iter().map(|(kind, _)| *kind).collect();
            let expected_kinds: Vec<UnitKind> = expected
                .kind_changes
                .iter()
                .map(|(kind, _)| *kind)
                .collect();
            assert_eq!(
                kinds_with_their_own,
                in_kind_number_order(&expected_kinds),
                "{tech:?} kinds with changes of their own"
            );
        }
    }

    #[test]
    fn the_splash_tech_differs_by_kind() {
        let row = tech_row(Tech::SplashBoost);
        let ten = [add(Stat::SplashRadius, 10)];
        assert_eq!(row.changes_for(Sentinel), ten);
        assert_eq!(row.changes_for(Bruiser), ten);
        assert_eq!(row.changes_for(Artillery), [add(Stat::SplashRadius, 15)]);
        assert_eq!(row.changes_for(Berserker), [set(Stat::SplashRadius, 12)]);
    }

    #[test]
    fn applies_to_agrees_with_the_row() {
        for expected in section_12_3() {
            for kind in UnitKind::ALL {
                assert_eq!(
                    expected.tech.applies_to(kind),
                    expected.applies_to.contains(&kind),
                    "{:?} for {kind:?}",
                    expected.tech
                );
            }
        }
    }

    #[test]
    fn only_stat_techs_have_stat_changes() {
        for tech in Tech::ALL {
            let row = tech_row(tech);
            if tech == Tech::RangedSpawns {
                // The one stat tech that changes another kind's row than
                // the one it is bought for (R21.15).
                assert!(row.changes_for(Summoner).is_empty());
                assert!(!row.changes_for(UnitKind::Thrall).is_empty());
                continue;
            }
            for &kind in row.applies_to {
                assert_eq!(
                    row.changes_for(kind).is_empty(),
                    row.tech_type == TechType::Behaviour,
                    "{tech:?} for {kind:?}"
                );
            }
            if row.tech_type == TechType::Behaviour {
                assert!(row.kind_changes.is_empty(), "{tech:?}");
            }
        }
    }

    #[test]
    fn armour_applies_to_fifteen_kinds_and_evasion_changes_no_stat() {
        assert_eq!(tech_row(Tech::ArmourBoost).applies_to.len(), 15);
        assert!(!Tech::ArmourBoost.applies_to(Chaff));
        assert!(tech_row(Tech::Evasion).stat_changes.is_empty());
    }

    #[test]
    fn techs_for_matches_the_second_table_of_section_12_3() {
        let expected: [(UnitKind, Vec<Tech>); 16] = [
            (
                Striker,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::HighCaliber,
                    Tech::RapidFire,
                    Tech::ArmourPierce,
                ],
            ),
            (
                Sentinel,
                vec![
                    Tech::ArmourBoost,
                    Tech::SplashBoost,
                    Tech::Overdrive,
                    Tech::Barrier,
                    Tech::TauntAura,
                    Tech::ChaffBay,
                    Tech::Regeneration,
                ],
            ),
            (
                Ranger,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::HighCaliber,
                    Tech::Pierce,
                    Tech::Entrench,
                    Tech::Toxin,
                ],
            ),
            (
                Scout,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::Evasion,
                    Tech::Elusive,
                ],
            ),
            (
                Bruiser,
                vec![
                    Tech::ArmourBoost,
                    Tech::SplashBoost,
                    Tech::Overdrive,
                    Tech::HighCaliber,
                    Tech::Cleave,
                    Tech::Charge,
                    Tech::ToxicSkin,
                    Tech::BulkUp,
                    Tech::Regeneration,
                ],
            ),
            (
                Artillery,
                vec![
                    Tech::ArmourBoost,
                    Tech::SplashBoost,
                    Tech::HardenedFrame,
                    Tech::Overdrive,
                    Tech::BlastRadius,
                    Tech::SlowShells,
                ],
            ),
            (
                Chaff,
                vec![
                    Tech::HardenedFrame,
                    Tech::Overdrive,
                    Tech::Frenzy,
                    Tech::Overwhelm,
                    Tech::Expendable,
                    Tech::Scavenge,
                ],
            ),
            (
                Sniper,
                vec![
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::Stabilizer,
                    Tech::ArmourPierce,
                ],
            ),
            (
                Skirmisher,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::Entrench,
                    Tech::IncendiaryRounds,
                ],
            ),
            (
                Dragoon,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::Overdrive,
                    Tech::HighCaliber,
                    Tech::Fortify,
                    Tech::Regeneration,
                ],
            ),
            (
                Berserker,
                vec![
                    Tech::ArmourBoost,
                    Tech::SplashBoost,
                    Tech::HighCaliber,
                    Tech::Lifesteal,
                    Tech::Unstoppable,
                    Tech::DeathThroes,
                    Tech::FinalStand,
                    Tech::Undying,
                    Tech::Retribution,
                ],
            ),
            (
                Shield,
                vec![
                    Tech::ArmourBoost,
                    Tech::Overdrive,
                    Tech::ExpandBarrier,
                    Tech::FortressMode,
                    Tech::ReflectiveBarrier,
                ],
            ),
            (
                Interceptor,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::HighCaliber,
                    Tech::DualWeapon,
                    Tech::FlakBurst,
                ],
            ),
            (
                Echo,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::HighCaliber,
                    Tech::SlowShells,
                    Tech::Aftershock,
                ],
            ),
            (
                Seeder,
                vec![
                    Tech::RangeBoost,
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::IncendiaryCanisters,
                    Tech::CryoCanisters,
                    Tech::TwinLaunch,
                    Tech::WideCanisters,
                    Tech::LingeringGround,
                    Tech::Regeneration,
                ],
            ),
            (
                Summoner,
                vec![
                    Tech::ArmourBoost,
                    Tech::HardenedFrame,
                    Tech::HighCaliber,
                    Tech::RangedSpawns,
                    Tech::Necromancy,
                    Tech::AcidicRetort,
                    Tech::HealingSpawns,
                    Tech::SoulLink,
                    Tech::SwiftSummoning,
                ],
            ),
        ];
        let counts = [6, 7, 7, 5, 9, 6, 6, 4, 4, 6, 9, 5, 6, 6, 9, 9];
        for ((kind, techs), count) in expected.into_iter().zip(counts) {
            assert_eq!(techs.len(), count, "{kind:?} literal count");
            assert_eq!(techs_for(kind), techs.as_slice(), "{kind:?}");
        }
    }

    #[test]
    fn techs_for_is_every_applicable_tech_in_number_order() {
        for kind in UnitKind::EVERY {
            let applicable: Vec<Tech> = Tech::ALL
                .into_iter()
                .filter(|tech| tech.applies_to(kind))
                .collect();
            assert_eq!(techs_for(kind), applicable.as_slice(), "{kind:?}");
        }
    }

    #[test]
    fn from_number_knows_one_to_fifty_three_only() {
        assert_eq!(Tech::from_number(0), None);
        assert_eq!(Tech::from_number(1), Some(Tech::RangeBoost));
        assert_eq!(Tech::from_number(14), Some(Tech::FortressMode));
        assert_eq!(Tech::from_number(31), Some(Tech::FlakBurst));
        assert_eq!(Tech::from_number(32), Some(Tech::Aftershock));
        assert_eq!(Tech::from_number(33), Some(Tech::Toxin));
        assert_eq!(Tech::from_number(34), Some(Tech::IncendiaryRounds));
        assert_eq!(Tech::from_number(35), Some(Tech::IncendiaryCanisters));
        assert_eq!(Tech::from_number(36), Some(Tech::CryoCanisters));
        assert_eq!(Tech::from_number(37), Some(Tech::TwinLaunch));
        assert_eq!(Tech::from_number(38), Some(Tech::WideCanisters));
        assert_eq!(Tech::from_number(39), Some(Tech::LingeringGround));
        assert_eq!(Tech::from_number(40), Some(Tech::ChaffBay));
        assert_eq!(Tech::from_number(41), Some(Tech::FinalStand));
        assert_eq!(Tech::from_number(42), Some(Tech::Undying));
        assert_eq!(Tech::from_number(43), Some(Tech::Retribution));
        assert_eq!(Tech::from_number(44), Some(Tech::Elusive));
        assert_eq!(Tech::from_number(45), Some(Tech::ToxicSkin));
        assert_eq!(Tech::from_number(46), Some(Tech::BulkUp));
        assert_eq!(Tech::from_number(47), Some(Tech::Regeneration));
        assert_eq!(Tech::from_number(48), Some(Tech::RangedSpawns));
        assert_eq!(Tech::from_number(52), Some(Tech::SoulLink));
        assert_eq!(Tech::from_number(53), Some(Tech::SwiftSummoning));
        assert_eq!(Tech::from_number(54), None);
        assert_eq!(Tech::from_number(255), None);
    }
}
