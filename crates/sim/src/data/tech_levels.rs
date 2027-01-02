//! The levels of the stat techs, of Lingering Ground and of Swift Summoning
//! (SPECS.md rule R8.1, the column "Levels 2 and 3, each"; A150, A159, A281).

use super::techs::changes_for_kind;
use super::{Stat, StatChange, Tech, UnitKind, ratio, tech_row, whole};
use crate::num::Fx;

/// How many times a tech with levels can be owned for one kind (R8.1).
const LEVELS: u8 = 3;

/// What each level after the first of one tech does: a row of the table of
/// R8.1 that has a "Levels 2 and 3, each" entry.
struct LevelRow {
    /// The tech.
    tech: Tech,
    /// What each later level does to the stats of every kind the tech
    /// applies to; empty for a tech whose levels differ by kind.
    changes: &'static [StatChange],
    /// What each later level of a tech whose levels differ by kind does to
    /// each, in the order of section 12.1 (Splash); empty for every other
    /// tech.
    kind_changes: &'static [(UnitKind, &'static [StatChange])],
}

/// Splash radius + 5: a later level of Splash for the three melee kinds.
const SPLASH_STEP: &[StatChange] = &[StatChange::Add(Stat::SplashRadius, whole(5))];

/// The techs with levels, in the order of section 12.3.
static LEVEL_ROWS: [LevelRow; 14] = [
    LevelRow {
        tech: Tech::RangeBoost,
        changes: &[StatChange::Add(Stat::AttackRange, whole(20))],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::ArmourBoost,
        changes: &[StatChange::Add(Stat::Armour, whole(15))],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::SplashBoost,
        changes: &[],
        kind_changes: &[
            (UnitKind::Sentinel, SPLASH_STEP),
            (UnitKind::Bruiser, SPLASH_STEP),
            (
                UnitKind::Artillery,
                &[StatChange::Add(
                    Stat::SplashRadius,
                    Fx::from_decimal(75, 10),
                )],
            ),
            (UnitKind::Berserker, SPLASH_STEP),
        ],
    },
    LevelRow {
        tech: Tech::HardenedFrame,
        changes: &[StatChange::Scale(Stat::MaxHp, ratio(11, 10))],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::Overdrive,
        changes: &[StatChange::Scale(Stat::MoveSpeed, ratio(11, 10))],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::HighCaliber,
        changes: &[StatChange::Scale(Stat::Damage, ratio(43, 40))],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::RapidFire,
        changes: &[StatChange::Add(
            Stat::AttacksPerSecond,
            Fx::from_decimal(1, 10),
        )],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::Frenzy,
        changes: &[StatChange::Add(
            Stat::AttacksPerSecond,
            Fx::from_decimal(125, 1000),
        )],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::ExpandBarrier,
        changes: &[StatChange::Add(Stat::BarrierRadius, whole(15))],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::BlastRadius,
        changes: &[StatChange::Add(
            Stat::SplashRadius,
            Fx::from_decimal(125, 10),
        )],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::Fortify,
        changes: &[
            StatChange::Add(Stat::MaxHp, whole(125)),
            StatChange::Add(Stat::Armour, Fx::from_decimal(75, 10)),
        ],
        kind_changes: &[],
    },
    LevelRow {
        tech: Tech::WideCanisters,
        changes: &[StatChange::Add(Stat::SplashRadius, whole(5))],
        kind_changes: &[],
    },
    // A behaviour tech with levels, the one exception: no level of it
    // changes a stat, and R17.18 reads its level when a canister is created.
    LevelRow {
        tech: Tech::LingeringGround,
        changes: &[],
        kind_changes: &[],
    },
    // The second behaviour tech with levels (A281): R21.14 reads its level
    // when a Summoner's timer starts again.
    LevelRow {
        tech: Tech::SwiftSummoning,
        changes: &[],
        kind_changes: &[],
    },
];

/// The row of `tech` among the techs with levels, if it has levels.
fn level_row(tech: Tech) -> Option<&'static LevelRow> {
    LEVEL_ROWS.iter().find(|row| row.tech == tech)
}

impl Tech {
    /// R8.1: how many times a player can own the tech for one kind: 3 for
    /// the twelve stat techs with levels, for Lingering Ground and for
    /// Swift Summoning, 1 for every other tech (A150, A159, A281).
    pub fn levels(self) -> u8 {
        if level_row(self).is_some() { LEVELS } else { 1 }
    }
}

/// R8.1: what the purchase that brings `tech` to `level` does to the stats
/// of `kind`: at level 1 the tech's own changes, at a later level those of
/// the column "Levels 2 and 3, each". Nothing for a level the tech does not
/// have, which R8.22 step 4 refuses.
pub(crate) fn changes_at_level(tech: Tech, kind: UnitKind, level: u8) -> &'static [StatChange] {
    match level {
        0 => &[],
        1 => tech_row(tech).changes_for(kind),
        _ if level > tech.levels() => &[],
        _ => level_row(tech).map_or(&[], |row| {
            changes_for_kind(row.changes, row.kind_changes, kind)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::techs::TechType;

    fn add(stat: Stat, numerator: i64, denominator: i64) -> StatChange {
        StatChange::Add(stat, Fx::from_decimal(numerator, denominator))
    }

    fn scale(stat: Stat) -> StatChange {
        StatChange::Scale(stat, ratio(11, 10))
    }

    /// The column "Levels 2 and 3, each" of the table of R8.1, for the techs
    /// whose levels are the same for every kind.
    fn later_levels() -> Vec<(Tech, Vec<StatChange>)> {
        vec![
            (Tech::RangeBoost, vec![add(Stat::AttackRange, 20, 1)]),
            (Tech::ArmourBoost, vec![add(Stat::Armour, 15, 1)]),
            (Tech::HardenedFrame, vec![scale(Stat::MaxHp)]),
            (Tech::Overdrive, vec![scale(Stat::MoveSpeed)]),
            (
                Tech::HighCaliber,
                vec![StatChange::Scale(Stat::Damage, ratio(43, 40))],
            ),
            (Tech::RapidFire, vec![add(Stat::AttacksPerSecond, 1, 10)]),
            (Tech::Frenzy, vec![add(Stat::AttacksPerSecond, 125, 1000)]),
            (Tech::ExpandBarrier, vec![add(Stat::BarrierRadius, 15, 1)]),
            (Tech::BlastRadius, vec![add(Stat::SplashRadius, 125, 10)]),
            (
                Tech::Fortify,
                vec![add(Stat::MaxHp, 125, 1), add(Stat::Armour, 75, 10)],
            ),
            (Tech::WideCanisters, vec![add(Stat::SplashRadius, 5, 1)]),
            // Lingering Ground's levels change no stat (R17.18), and Swift
            // Summoning's none either (R21.14).
            (Tech::LingeringGround, vec![]),
            (Tech::SwiftSummoning, vec![]),
        ]
    }

    #[test]
    fn r8_1_twelve_stat_techs_and_two_behaviour_techs_have_three_levels_and_every_other_tech_one() {
        let with_levels: Vec<Tech> = Tech::ALL
            .into_iter()
            .filter(|tech| tech.levels() == 3)
            .collect();
        assert_eq!(
            with_levels,
            [
                Tech::RangeBoost,
                Tech::ArmourBoost,
                Tech::SplashBoost,
                Tech::HardenedFrame,
                Tech::Overdrive,
                Tech::HighCaliber,
                Tech::RapidFire,
                Tech::Frenzy,
                Tech::ExpandBarrier,
                Tech::BlastRadius,
                Tech::Fortify,
                Tech::WideCanisters,
                Tech::LingeringGround,
                Tech::SwiftSummoning,
            ]
        );
        for tech in Tech::ALL {
            if !with_levels.contains(&tech) {
                assert_eq!(tech.levels(), 1, "{tech:?}");
            }
            // Lingering Ground and Swift Summoning are the behaviour techs
            // with levels.
            if tech_row(tech).tech_type == TechType::Behaviour
                && !matches!(tech, Tech::LingeringGround | Tech::SwiftSummoning)
            {
                assert_eq!(tech.levels(), 1, "{tech:?}");
            }
        }
        // The three stat techs that set a value stay single.
        for tech in [Tech::Stabilizer, Tech::Barrier, Tech::FortressMode] {
            assert_eq!(tech.levels(), 1, "{tech:?}");
        }
    }

    #[test]
    fn r8_1_the_rows_are_in_the_order_of_section_12_3() {
        assert!(LEVEL_ROWS.is_sorted_by_key(|row| row.tech));
        for row in &LEVEL_ROWS {
            let expected = if matches!(row.tech, Tech::LingeringGround | Tech::SwiftSummoning) {
                TechType::Behaviour
            } else {
                TechType::Stat
            };
            assert_eq!(tech_row(row.tech).tech_type, expected);
        }
    }

    #[test]
    fn r8_1_levels_2_and_3_each_make_the_change_of_their_column() {
        let expected = later_levels();
        assert_eq!(expected.len() + 1, LEVEL_ROWS.len());
        for (tech, changes) in expected {
            for &kind in tech_row(tech).applies_to {
                for level in [2, 3] {
                    assert_eq!(
                        changes_at_level(tech, kind, level),
                        changes.as_slice(),
                        "{tech:?} level {level} for {kind:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn r8_1_a_later_level_of_splash_differs_by_kind() {
        let five = [add(Stat::SplashRadius, 5, 1)];
        for level in [2, 3] {
            for kind in [UnitKind::Sentinel, UnitKind::Bruiser, UnitKind::Berserker] {
                assert_eq!(changes_at_level(Tech::SplashBoost, kind, level), five);
            }
            assert_eq!(
                changes_at_level(Tech::SplashBoost, UnitKind::Artillery, level),
                [add(Stat::SplashRadius, 75, 10)]
            );
        }
        // Every kind Splash applies to has its own later level.
        let row = level_row(Tech::SplashBoost).unwrap();
        let kinds: Vec<UnitKind> = row.kind_changes.iter().map(|(kind, _)| *kind).collect();
        assert_eq!(kinds, tech_row(Tech::SplashBoost).applies_to);
        assert!(row.changes.is_empty());
    }

    #[test]
    fn r8_1_level_1_is_the_techs_own_change_and_no_other_level_exists() {
        for tech in Tech::ALL {
            for &kind in tech_row(tech).applies_to {
                assert_eq!(
                    changes_at_level(tech, kind, 1),
                    tech_row(tech).changes_for(kind)
                );
                assert!(changes_at_level(tech, kind, 0).is_empty());
                assert!(changes_at_level(tech, kind, tech.levels() + 1).is_empty());
                assert!(changes_at_level(tech, kind, u8::MAX).is_empty());
            }
        }
        // A tech with one level has no later one.
        assert!(changes_at_level(Tech::Stabilizer, UnitKind::Sniper, 2).is_empty());
        assert!(changes_at_level(Tech::Pierce, UnitKind::Ranger, 2).is_empty());
    }
}
