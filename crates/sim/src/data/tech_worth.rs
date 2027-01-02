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
            (ArmourBoost, 2),
            (HardenedFrame, 2),
            (HighCaliber, 5),
            (RapidFire, 9),
            (ArmourPierce, 6),
        ],
        Sentinel => &[
            (ArmourBoost, 17),
            (SplashBoost, 4),
            (Overdrive, 0),
            (Barrier, 19),
            (TauntAura, 0),
            (ChaffBay, 10),
            (Regeneration, 36),
        ],
        Ranger => &[
            (RangeBoost, 6),
            (ArmourBoost, 8),
            (HardenedFrame, 1),
            (HighCaliber, 13),
            (Pierce, 6),
            (Entrench, 28),
            (Toxin, 13),
        ],
        Scout => &[
            (RangeBoost, 19),
            (ArmourBoost, 18),
            (HardenedFrame, 11),
            (Evasion, 8),
            (Elusive, 6),
        ],
        Bruiser => &[
            (ArmourBoost, 20),
            (SplashBoost, 11),
            (Overdrive, 0),
            (HighCaliber, 10),
            (Cleave, 0),
            (Charge, 1),
            (ToxicSkin, 26),
            (BulkUp, 17),
            (Regeneration, 35),
        ],
        Artillery => &[
            (ArmourBoost, 2),
            (SplashBoost, 18),
            (HardenedFrame, 0),
            (Overdrive, 0),
            (BlastRadius, 40),
            (SlowShells, 1),
        ],
        Chaff => &[
            (HardenedFrame, 11),
            (Overdrive, 0),
            (Frenzy, 6),
            (Overwhelm, 12),
            (Expendable, 7),
            (Scavenge, 22),
        ],
        Sniper => &[
            (ArmourBoost, 0),
            (HardenedFrame, 0),
            (Stabilizer, 2),
            (ArmourPierce, 7),
        ],
        Skirmisher => &[
            (RangeBoost, 8),
            (ArmourBoost, 8),
            (Entrench, 7),
            (IncendiaryRounds, 15),
        ],
        Dragoon => &[
            (RangeBoost, 6),
            (ArmourBoost, 21),
            (Overdrive, 0),
            (HighCaliber, 10),
            (Fortify, 24),
            (Regeneration, 26),
        ],
        Berserker => &[
            (ArmourBoost, 20),
            (SplashBoost, 6),
            (HighCaliber, 3),
            (Lifesteal, 12),
            (Unstoppable, 0),
            (DeathThroes, 14),
            (FinalStand, 14),
            (Undying, 24),
            (Retribution, 11),
        ],
        Shield => &[
            (ArmourBoost, 2),
            (Overdrive, 1),
            (ExpandBarrier, 0),
            (FortressMode, 0),
            (ReflectiveBarrier, 13),
        ],
        Interceptor => &[
            (RangeBoost, 0),
            (ArmourBoost, 1),
            (HardenedFrame, 0),
            (HighCaliber, 5),
            (DualWeapon, 0),
            (FlakBurst, 2),
        ],
        Echo => &[
            (RangeBoost, 9),
            (ArmourBoost, 6),
            (HardenedFrame, 6),
            (HighCaliber, 10),
            (SlowShells, 1),
            (Aftershock, 18),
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
            (ArmourBoost, 23),
            (HardenedFrame, 36),
            (HighCaliber, 13),
            (RangedSpawns, 22),
            (Necromancy, 18),
            (AcidicRetort, 72),
            (HealingSpawns, 69),
            (SoulLink, 54),
            (SwiftSummoning, 7),
        ],
        Thrall => &[],
    }
}
