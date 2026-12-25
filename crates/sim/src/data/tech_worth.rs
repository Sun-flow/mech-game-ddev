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
            (RangeBoost, 7),
            (ArmourBoost, 8),
            (HardenedFrame, 2),
            (HighCaliber, 5),
            (RapidFire, 10),
            (ArmourPierce, 6),
        ],
        Sentinel => &[
            (ArmourBoost, 15),
            (SplashBoost, 2),
            (Overdrive, 0),
            (Barrier, 19),
            (TauntAura, 0),
            (ChaffBay, 4),
            (Regeneration, 36),
        ],
        Ranger => &[
            (RangeBoost, 13),
            (ArmourBoost, 12),
            (HardenedFrame, 5),
            (HighCaliber, 14),
            (Pierce, 8),
            (Entrench, 34),
            (Toxin, 16),
        ],
        Scout => &[
            (RangeBoost, 17),
            (ArmourBoost, 15),
            (HardenedFrame, 8),
            (Evasion, 8),
            (Elusive, 6),
        ],
        Bruiser => &[
            (ArmourBoost, 23),
            (SplashBoost, 12),
            (Overdrive, 0),
            (HighCaliber, 10),
            (Cleave, 0),
            (Charge, 1),
            (ToxicSkin, 27),
            (BulkUp, 20),
            (Regeneration, 35),
        ],
        Artillery => &[
            (ArmourBoost, 0),
            (SplashBoost, 20),
            (HardenedFrame, 0),
            (Overdrive, 1),
            (BlastRadius, 34),
            (SlowShells, 1),
        ],
        Chaff => &[
            (HardenedFrame, 8),
            (Overdrive, 5),
            (Frenzy, 4),
            (Overwhelm, 39),
            (Expendable, 4),
            (Scavenge, 13),
        ],
        Sniper => &[
            (ArmourBoost, 0),
            (HardenedFrame, 0),
            (Stabilizer, 2),
            (ArmourPierce, 7),
        ],
        Skirmisher => &[
            (RangeBoost, 7),
            (ArmourBoost, 5),
            (Entrench, 5),
            (IncendiaryRounds, 10),
        ],
        Dragoon => &[
            (RangeBoost, 3),
            (ArmourBoost, 17),
            (Overdrive, 0),
            (HighCaliber, 11),
            (Fortify, 20),
            (Regeneration, 25),
        ],
        Berserker => &[
            (ArmourBoost, 14),
            (SplashBoost, 5),
            (HighCaliber, 3),
            (Lifesteal, 13),
            (Unstoppable, 0),
            (DeathThroes, 12),
            (FinalStand, 11),
            (Undying, 20),
            (Retribution, 5),
        ],
        Shield => &[
            (ArmourBoost, 1),
            (Overdrive, 0),
            (ExpandBarrier, 0),
            (FortressMode, 0),
            (ReflectiveBarrier, 13),
        ],
        Interceptor => &[
            (RangeBoost, 0),
            (ArmourBoost, 5),
            (HardenedFrame, 1),
            (HighCaliber, 5),
            (DualWeapon, 0),
            (FlakBurst, 2),
        ],
        Echo => &[
            (RangeBoost, 4),
            (ArmourBoost, 5),
            (HardenedFrame, 5),
            (HighCaliber, 10),
            (SlowShells, 1),
            (Aftershock, 16),
        ],
        Seeder => &[
            (RangeBoost, 0),
            (ArmourBoost, 0),
            (HardenedFrame, 0),
            (IncendiaryCanisters, 9),
            (CryoCanisters, 0),
            (TwinLaunch, 0),
            (WideCanisters, 0),
            (LingeringGround, 0),
            (Regeneration, 0),
        ],
        Summoner => &[
            (ArmourBoost, 52),
            (HardenedFrame, 23),
            (HighCaliber, 6),
            (RangedSpawns, 16),
            (Necromancy, 18),
            (AcidicRetort, 55),
            (HealingSpawns, 55),
            (SoulLink, 25),
        ],
        Thrall => &[],
    }
}
