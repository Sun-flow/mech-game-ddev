//! What a tech is worth for a kind to the AI when it chooses levels and
//! techs (SPECS.md section 12.19, rule R19.21, A252). No battle reads any of
//! it. `tests/tech_worth.rs` compares it with the spec's table.

use super::{Tech, UnitKind};

/// Section 12.19: "A point is taken as 8 gold, which is where the 75 of
/// R19.21 comes from (600 / 8)": a tech is worth W x G / 75 gold.
pub const TECH_WORTH_DIVISOR: u32 = 75;

/// Section 12.19: what `tech` is worth for `kind`, in points of the margin
/// its first level added to an army with 600 gold of the kind. "A tech for a
/// kind that has no number here, as one Cross-Training opened, is worth 0."
pub fn tech_worth(kind: UnitKind, tech: Tech) -> u32 {
    worths(kind)
        .iter()
        .find(|(of, _)| *of == tech)
        .map_or(0, |&(_, worth)| worth)
}

/// The row of `kind` in the table of section 12.19, in the order of section
/// 12.3; the Thrall, which cannot be bought, has none.
fn worths(kind: UnitKind) -> &'static [(Tech, u32)] {
    use Tech::*;
    use UnitKind::*;
    match kind {
        Striker => &[
            (RangeBoost, 4),
            (ArmourBoost, 5),
            (HardenedFrame, 2),
            (HighCaliber, 5),
            (RapidFire, 9),
            (ArmourPierce, 6),
        ],
        Sentinel => &[
            (ArmourBoost, 14),
            (SplashBoost, 3),
            (Overdrive, 0),
            (Barrier, 18),
            (TauntAura, 0),
            (ChaffBay, 3),
            (Regeneration, 14),
        ],
        Ranger => &[
            (RangeBoost, 13),
            (ArmourBoost, 13),
            (HardenedFrame, 7),
            (HighCaliber, 13),
            (Pierce, 11),
            (Entrench, 28),
            (Toxin, 11),
        ],
        Scout => &[
            (RangeBoost, 13),
            (ArmourBoost, 11),
            (HardenedFrame, 5),
            (Evasion, 3),
            (Elusive, 5),
        ],
        Bruiser => &[
            (ArmourBoost, 20),
            (SplashBoost, 12),
            (Overdrive, 0),
            (HighCaliber, 13),
            (Cleave, 0),
            (Charge, 0),
            (ToxicSkin, 28),
            (BulkUp, 23),
            (Regeneration, 17),
        ],
        Artillery => &[
            (ArmourBoost, 0),
            (SplashBoost, 26),
            (HardenedFrame, 0),
            (Overdrive, 0),
            (BlastRadius, 33),
            (SlowShells, 2),
        ],
        Chaff => &[
            (HardenedFrame, 3),
            (Overdrive, 0),
            (Frenzy, 1),
            (Overwhelm, 27),
            (Expendable, 3),
            (Scavenge, 11),
        ],
        Sniper => &[
            (ArmourBoost, 0),
            (HardenedFrame, 0),
            (Stabilizer, 0),
            (ArmourPierce, 5),
        ],
        Skirmisher => &[
            (RangeBoost, 5),
            (ArmourBoost, 5),
            (Entrench, 4),
            (IncendiaryRounds, 12),
        ],
        Dragoon => &[
            (RangeBoost, 10),
            (ArmourBoost, 22),
            (Overdrive, 4),
            (HighCaliber, 14),
            (Fortify, 28),
            (Regeneration, 16),
        ],
        Berserker => &[
            (ArmourBoost, 18),
            (SplashBoost, 5),
            (HighCaliber, 7),
            (Lifesteal, 16),
            (Unstoppable, 0),
            (DeathThroes, 11),
            (FinalStand, 25),
            (Undying, 19),
            (Retribution, 10),
        ],
        Shield => &[
            (ArmourBoost, 1),
            (Overdrive, 0),
            (ExpandBarrier, 0),
            (FortressMode, 0),
            (ReflectiveBarrier, 14),
        ],
        Interceptor => &[
            (RangeBoost, 1),
            (ArmourBoost, 5),
            (HardenedFrame, 1),
            (HighCaliber, 5),
            (DualWeapon, 0),
            (FlakBurst, 0),
        ],
        Echo => &[
            (RangeBoost, 3),
            (ArmourBoost, 2),
            (HardenedFrame, 2),
            (HighCaliber, 3),
            (SlowShells, 1),
            (Aftershock, 10),
        ],
        Seeder => &[
            (RangeBoost, 0),
            (ArmourBoost, 0),
            (HardenedFrame, 0),
            (IncendiaryCanisters, 8),
            (CryoCanisters, 0),
            (TwinLaunch, 0),
            (WideCanisters, 0),
            (LingeringGround, 0),
            (Regeneration, 0),
        ],
        Summoner => &[
            (ArmourBoost, 31),
            (HardenedFrame, 23),
            (HighCaliber, 12),
            (RangedSpawns, 49),
            (Necromancy, 16),
            (AcidicRetort, 50),
            (HealingSpawns, 38),
            (SoulLink, 41),
        ],
        Thrall => &[],
    }
}
