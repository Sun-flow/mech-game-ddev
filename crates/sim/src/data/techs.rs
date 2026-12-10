//! The tech table (SPECS.md section 12.3).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 4 fills them"
)]

use super::UnitKind;
use crate::num::{Fx, Ratio};

/// A tech. Its number, 1 to 31, is the "#" column of section 12.3; that
/// number is what plans, files and the tech masks of the state carry. It is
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
}

impl Tech {
    /// The number of techs.
    pub const COUNT: usize = 31;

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
    ];

    /// The tech with number `n`, or `None` when `n` is not 1 to 31.
    pub fn from_number(n: u8) -> Option<Tech> {
        todo!()
    }

    /// Whether the tech can be bought for `kind`: the "Applies to" column.
    pub fn applies_to(self, kind: UnitKind) -> bool {
        todo!()
    }
}

/// The "Type" column of section 12.3.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TechType {
    /// Changes the kind's stats when units are created (R8.1).
    Stat,
    /// Changes rules in battle.
    Behaviour,
}

/// A stat that a stat tech can change (R8.1). Speeds are per second here: the
/// division into per-tick values comes after the techs.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stat {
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
}

/// One change a stat tech makes to a stat, as the table of R8.1 lists them. A
/// tech's changes are applied in the order its row gives them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StatChange {
    /// The stat increases by the amount ("attack range + 40").
    Add(Stat, Fx),
    /// The stat is multiplied by the exact fraction, by R6.10 ("maximum HP x
    /// 6/5").
    Scale(Stat, Ratio),
    /// The stat becomes the value ("minimum range = 75").
    Set(Stat, Fx),
}

/// One row of the tech table of section 12.3. The name and the effect text
/// are player-facing and live in the interface's text table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TechRow {
    /// The tech.
    pub tech: Tech,
    /// Stat or behaviour.
    pub tech_type: TechType,
    /// The kinds it can be bought for, in the order of section 12.1.
    pub applies_to: &'static [UnitKind],
    /// What a stat tech does to the stats, from the table of R8.1; empty for
    /// a behaviour tech.
    pub stat_changes: &'static [StatChange],
}

/// The row of `tech` in the table of section 12.3.
pub fn tech_row(tech: Tech) -> &'static TechRow {
    todo!()
}

/// The techs available to `kind`, in the order of the table of section 12.3
/// (the second table of that section).
pub fn techs_for(kind: UnitKind) -> &'static [Tech] {
    todo!()
}
