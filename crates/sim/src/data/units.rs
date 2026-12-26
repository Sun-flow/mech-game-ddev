//! The unit table (SPECS.md section 12.1).

use super::{ProjectileKind, UnitKind, whole};
use crate::num::Fx;

/// One row of the unit table of section 12.1: a kind's stats before techs.
/// Distances are arena units and speeds are arena units per second.
///
/// The same type holds a kind's stats with techs applied but speeds still per
/// second ([`crate::state::stats_with_techs`]), which is what the interface
/// shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UnitStats {
    /// Maximum HP.
    pub hp: Fx,
    /// Damage of one attack.
    pub damage: Fx,
    /// Attack range.
    pub range: Fx,
    /// Minimum range; 0 for none.
    pub min_range: Fx,
    /// Attacks per second.
    pub attacks_per_second: Fx,
    /// The projectile it fires; `None` is the table's "none": the kind
    /// attacks in melee.
    pub projectile: Option<ProjectileKind>,
    /// Projectile speed per second; 0 for a melee kind.
    pub projectile_speed: Fx,
    /// Move speed per second.
    pub move_speed: Fx,
    /// The unit's radius.
    pub radius: Fx,
    /// Armour: subtracted from each hit (R8.12).
    pub armour: Fx,
    /// Splash radius; 0 for none.
    pub splash_radius: Fx,
    /// Barrier radius; 0 for none.
    pub barrier_radius: Fx,
    /// Barrier HP; 0 for none.
    pub barrier_hp: Fx,
}

/// The row of `kind` in the table of section 12.1.
pub fn unit_stats(kind: UnitKind) -> &'static UnitStats {
    &UNIT_STATS[kind as usize]
}

/// In the order of section 12.1, so the index is the kind's number.
static UNIT_STATS: [UnitStats; UnitKind::TOTAL] = [
    UnitStats {
        hp: whole(600),
        damage: whole(210),
        range: whole(160),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(5, 8),
        projectile: Some(ProjectileKind::Bullet),
        projectile_speed: whole(200),
        move_speed: whole(70),
        radius: whole(10),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Striker
    UnitStats {
        hp: whole(2200),
        damage: whole(85),
        range: whole(80),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(2, 5),
        projectile: None,
        projectile_speed: whole(0),
        move_speed: Fx::from_decimal(65, 2),
        radius: whole(20),
        armour: whole(60),
        splash_radius: whole(12),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Sentinel
    UnitStats {
        hp: whole(850),
        damage: whole(185),
        range: whole(300),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(3, 8),
        projectile: Some(ProjectileKind::Laser),
        projectile_speed: whole(250),
        move_speed: whole(40),
        radius: whole(10),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Ranger
    UnitStats {
        hp: whole(340),
        damage: whole(80),
        range: whole(100),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(3, 4),
        projectile: Some(ProjectileKind::Bullet),
        projectile_speed: whole(150),
        move_speed: whole(95),
        radius: whole(8),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Scout
    UnitStats {
        hp: whole(1500),
        damage: whole(160),
        range: whole(100),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(1, 2),
        projectile: None,
        projectile_speed: whole(0),
        move_speed: whole(45),
        radius: whole(15),
        armour: whole(25),
        splash_radius: whole(15),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Bruiser
    UnitStats {
        hp: whole(850),
        damage: whole(450),
        range: whole(400),
        min_range: whole(150),
        attacks_per_second: Fx::from_decimal(1, 5),
        projectile: Some(ProjectileKind::Rocket),
        projectile_speed: whole(150),
        move_speed: whole(25),
        radius: whole(15),
        armour: whole(0),
        splash_radius: whole(45),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Artillery
    UnitStats {
        hp: whole(110),
        damage: whole(45),
        range: whole(30),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(3, 4),
        projectile: None,
        projectile_speed: whole(0),
        move_speed: whole(100),
        radius: whole(5),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Chaff
    UnitStats {
        hp: whole(650),
        damage: whole(800),
        range: whole(500),
        min_range: whole(150),
        attacks_per_second: Fx::from_decimal(3, 20),
        projectile: Some(ProjectileKind::InstantShot),
        projectile_speed: whole(0),
        move_speed: Fx::from_decimal(45, 2),
        radius: whole(10),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Sniper
    UnitStats {
        hp: whole(90),
        damage: whole(30),
        range: whole(160),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(1, 1),
        projectile: Some(ProjectileKind::Bullet),
        projectile_speed: whole(175),
        move_speed: whole(75),
        radius: whole(5),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Skirmisher
    UnitStats {
        hp: whole(900),
        damage: whole(180),
        range: whole(120),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(11, 40),
        projectile: Some(ProjectileKind::Bullet),
        projectile_speed: whole(175),
        move_speed: Fx::from_decimal(85, 2),
        radius: whole(15),
        armour: whole(35),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Dragoon
    UnitStats {
        hp: whole(1000),
        damage: whole(135),
        range: whole(60),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(3, 4),
        projectile: None,
        projectile_speed: whole(0),
        move_speed: whole(65),
        radius: whole(15),
        armour: whole(15),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Berserker
    UnitStats {
        hp: whole(1300),
        damage: whole(60),
        range: whole(100),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(1, 4),
        projectile: None,
        projectile_speed: whole(0),
        move_speed: Fx::from_decimal(55, 2),
        radius: whole(15),
        armour: whole(40),
        splash_radius: whole(0),
        barrier_radius: whole(80),
        barrier_hp: whole(3500),
    }, // Shield
    UnitStats {
        hp: whole(600),
        damage: whole(120),
        range: whole(250),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(3, 5),
        projectile: Some(ProjectileKind::Bullet),
        projectile_speed: whole(225),
        move_speed: whole(50),
        radius: whole(10),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Interceptor
    UnitStats {
        hp: whole(1_800),
        damage: whole(280),
        range: whole(200),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(1, 2),
        projectile: Some(ProjectileKind::Pulse),
        projectile_speed: whole(125),
        move_speed: Fx::from_decimal(75, 2),
        radius: whole(12),
        armour: whole(0),
        splash_radius: whole(25),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Echo
    UnitStats {
        hp: whole(900),
        damage: whole(0),
        range: whole(220),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(1, 8),
        projectile: Some(ProjectileKind::Canister),
        projectile_speed: whole(125),
        move_speed: whole(35),
        radius: whole(12),
        armour: whole(0),
        splash_radius: whole(40),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Seeder
    UnitStats {
        hp: whole(1_200),
        damage: whole(0),
        range: whole(200),
        min_range: whole(0),
        attacks_per_second: whole(0),
        projectile: Some(ProjectileKind::Summon),
        projectile_speed: whole(0),
        move_speed: whole(30),
        radius: whole(15),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Summoner
    UnitStats {
        hp: whole(400),
        damage: whole(120),
        range: whole(30),
        min_range: whole(0),
        attacks_per_second: Fx::from_decimal(1, 2),
        projectile: None,
        projectile_speed: whole(0),
        move_speed: whole(65),
        radius: whole(6),
        armour: whole(0),
        splash_radius: whole(0),
        barrier_radius: whole(0),
        barrier_hp: whole(0),
    }, // Thrall
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::pack;

    /// One row of section 12.1, typed again: whole numbers, and the rate and
    /// the move speed as the decimals of the table, a numerator over a
    /// denominator: 0.625 is (5, 8) and 32.5 is (65, 2).
    struct Expected {
        kind: UnitKind,
        hp: i32,
        damage: i32,
        range: i32,
        min_range: i32,
        rate: (i64, i64),
        projectile: Option<ProjectileKind>,
        projectile_speed: i32,
        move_speed: (i64, i64),
        radius: i32,
        armour: i32,
        splash_radius: i32,
        barrier_radius: i32,
        barrier_hp: i32,
    }

    #[rustfmt::skip]
    fn section_12_1() -> [Expected; 17] {
        use ProjectileKind::{Bullet, Canister, InstantShot, Laser, Pulse, Rocket, Summon};
        let row = |kind, hp, damage, range, min_range, rate, projectile, projectile_speed, move_speed, radius, armour, splash_radius, barrier_radius, barrier_hp| Expected {
            kind, hp, damage, range, min_range, rate, projectile, projectile_speed, move_speed, radius, armour, splash_radius, barrier_radius, barrier_hp,
        };
        [
            row(UnitKind::Striker, 600, 210, 160, 0, (5, 8), Some(Bullet), 200, (70, 1), 10, 0, 0, 0, 0),
            row(UnitKind::Sentinel, 2200, 85, 80, 0, (2, 5), None, 0, (65, 2), 20, 60, 12, 0, 0),
            row(UnitKind::Ranger, 850, 185, 300, 0, (3, 8), Some(Laser), 250, (40, 1), 10, 0, 0, 0, 0),
            row(UnitKind::Scout, 340, 80, 100, 0, (3, 4), Some(Bullet), 150, (95, 1), 8, 0, 0, 0, 0),
            row(UnitKind::Bruiser, 1500, 160, 100, 0, (1, 2), None, 0, (45, 1), 15, 25, 15, 0, 0),
            row(UnitKind::Artillery, 850, 450, 400, 150, (1, 5), Some(Rocket), 150, (25, 1), 15, 0, 45, 0, 0),
            row(UnitKind::Chaff, 110, 45, 30, 0, (3, 4), None, 0, (100, 1), 5, 0, 0, 0, 0),
            row(UnitKind::Sniper, 650, 800, 500, 150, (3, 20), Some(InstantShot), 0, (45, 2), 10, 0, 0, 0, 0),
            row(UnitKind::Skirmisher, 90, 30, 160, 0, (1, 1), Some(Bullet), 175, (75, 1), 5, 0, 0, 0, 0),
            row(UnitKind::Dragoon, 900, 180, 120, 0, (11, 40), Some(Bullet), 175, (85, 2), 15, 35, 0, 0, 0),
            row(UnitKind::Berserker, 1000, 135, 60, 0, (3, 4), None, 0, (65, 1), 15, 15, 0, 0, 0),
            row(UnitKind::Shield, 1300, 60, 100, 0, (1, 4), None, 0, (55, 2), 15, 40, 0, 80, 3500),
            row(UnitKind::Interceptor, 600, 120, 250, 0, (3, 5), Some(Bullet), 225, (50, 1), 10, 0, 0, 0, 0),
            row(UnitKind::Echo, 1800, 280, 200, 0, (1, 2), Some(Pulse), 125, (75, 2), 12, 0, 25, 0, 0),
            row(UnitKind::Seeder, 900, 0, 220, 0, (1, 8), Some(Canister), 125, (35, 1), 12, 0, 40, 0, 0),
            row(UnitKind::Summoner, 1200, 0, 200, 0, (0, 1), Some(Summon), 0, (30, 1), 15, 0, 0, 0, 0),
            row(UnitKind::Thrall, 400, 120, 30, 0, (1, 2), None, 0, (65, 1), 6, 0, 0, 0, 0),
        ]
    }

    #[test]
    fn every_row_matches_section_12_1() {
        for expected in section_12_1() {
            let stats = unit_stats(expected.kind);
            let kind = expected.kind;
            let whole = Fx::from_int;
            assert_eq!(stats.hp, whole(expected.hp), "{kind:?} hp");
            assert_eq!(stats.damage, whole(expected.damage), "{kind:?} damage");
            assert_eq!(stats.range, whole(expected.range), "{kind:?} range");
            assert_eq!(stats.min_range, whole(expected.min_range), "{kind:?} min");
            assert_eq!(
                stats.attacks_per_second,
                Fx::from_decimal(expected.rate.0, expected.rate.1),
                "{kind:?} attacks per second"
            );
            assert_eq!(stats.projectile, expected.projectile, "{kind:?} projectile");
            assert_eq!(
                stats.projectile_speed,
                whole(expected.projectile_speed),
                "{kind:?} projectile speed"
            );
            assert_eq!(
                stats.move_speed,
                Fx::from_decimal(expected.move_speed.0, expected.move_speed.1),
                "{kind:?} move"
            );
            assert_eq!(stats.radius, whole(expected.radius), "{kind:?} radius");
            assert_eq!(stats.armour, whole(expected.armour), "{kind:?} armour");
            assert_eq!(
                stats.splash_radius,
                whole(expected.splash_radius),
                "{kind:?} splash"
            );
            assert_eq!(
                stats.barrier_radius,
                whole(expected.barrier_radius),
                "{kind:?} barrier radius"
            );
            assert_eq!(
                stats.barrier_hp,
                whole(expected.barrier_hp),
                "{kind:?} barrier hp"
            );
        }
    }

    /// Domain rule 10 as section 12.14 checks it: a melee kind (projectile
    /// "none") has projectile speed 0, and so have an instant shot (the
    /// Sniper) and the Summoner's "summon", the only other kinds with speed
    /// 0.
    #[test]
    fn speed_is_zero_exactly_for_the_six_melee_rows_the_instant_shot_and_the_summoner() {
        let mut melee_kinds = 0;
        let mut instant_kinds = Vec::new();
        for kind in UnitKind::EVERY {
            let stats = unit_stats(kind);
            let has_no_flight = matches!(
                stats.projectile,
                None | Some(ProjectileKind::InstantShot | ProjectileKind::Summon)
            );
            assert_eq!(
                has_no_flight,
                stats.projectile_speed == Fx::ZERO,
                "{kind:?}"
            );
            if stats.projectile.is_none() {
                melee_kinds += 1;
            }
            if stats.projectile == Some(ProjectileKind::InstantShot) {
                instant_kinds.push(kind);
            }
            assert!(stats.min_range < stats.range, "{kind:?}");
        }
        assert_eq!(melee_kinds, 6);
        assert_eq!(instant_kinds, [UnitKind::Sniper]);
    }

    /// One row of section 12.13, typed again.
    struct Derived {
        kind: UnitKind,
        rate_raw: i32,
        interval_raw: i32,
        move_per_tick_raw: i32,
        projectile_per_tick_raw: Option<i32>,
        damage_per_second_thousandths: i64,
        rate_is_exact: bool,
        unit_value: u32,
        pack_hp: i32,
    }

    #[rustfmt::skip]
    fn section_12_13() -> [Derived; 16] {
        let row = |kind, rate_raw, interval_raw, move_per_tick_raw, projectile_per_tick_raw, damage_per_second_thousandths, rate_is_exact, unit_value, pack_hp| Derived {
            kind, rate_raw, interval_raw, move_per_tick_raw, projectile_per_tick_raw, damage_per_second_thousandths, rate_is_exact, unit_value, pack_hp,
        };
        [
            row(UnitKind::Striker, 40_960, 3_145_728, 152_917, Some(436_906), 131250, true, 66, 1800),
            row(UnitKind::Sentinel, 26_214, 4_915_275, 70_997, None, 34000, false, 100, 4400),
            row(UnitKind::Ranger, 24_576, 5_242_880, 87_381, Some(546_133), 69375, true, 66, 2550),
            row(UnitKind::Scout, 49_152, 2_621_440, 207_530, Some(327_680), 60000, true, 16, 2040),
            row(UnitKind::Bruiser, 32_768, 3_932_160, 98_304, None, 80000, true, 100, 3000),
            row(UnitKind::Artillery, 13_107, 9_830_550, 54_613, Some(327_680), 90000, false, 150, 1700),
            row(UnitKind::Chaff, 49_152, 2_621_440, 218_453, None, 33750, true, 5, 1980),
            row(UnitKind::Sniper, 9830, 13_107_733, 49_152, None, 120000, false, 100, 650),
            row(UnitKind::Skirmisher, 65_536, 1_966_080, 163_840, Some(382_293), 30000, true, 8, 1080),
            row(UnitKind::Dragoon, 18_022, 7_149_540, 92_842, Some(382_293), 49500, false, 50, 3600),
            row(UnitKind::Berserker, 49_152, 2_621_440, 141_994, None, 101250, true, 66, 3000),
            row(UnitKind::Shield, 16_384, 7_864_320, 60_074, None, 15000, true, 150, 2600),
            row(UnitKind::Interceptor, 39_322, 3_276_766, 109_226, Some(491_520), 72000, false, 66, 1800),
            row(UnitKind::Echo, 32_768, 3_932_160, 81_920, Some(273_066), 140000, true, 200, 1800),
            row(UnitKind::Seeder, 8192, 15_728_640, 76_458, Some(273_066), 0, true, 100, 1800),
            // The Summoner has no interval (R21.12): the 0 stands for the
            // table's "-". The Thrall, which has no pack, is in
            // `summon/data_tests.rs`.
            row(UnitKind::Summoner, 0, 0, 65_536, None, 0, true, 300, 1200),
        ]
    }

    #[test]
    fn derived_values_match_section_12_13_and_their_formulas() {
        for expected in section_12_13() {
            let kind = expected.kind;
            let stats = unit_stats(kind);

            assert_eq!(
                stats.attacks_per_second.raw(),
                expected.rate_raw,
                "{kind:?} rate"
            );
            if expected.rate_raw == 0 {
                // A rate of 0 is never divided by: there is no interval.
                assert_eq!(expected.interval_raw, 0, "{kind:?} interval");
            } else {
                assert_eq!(
                    (Fx::from_int(30) / stats.attacks_per_second).raw(),
                    expected.interval_raw,
                    "{kind:?} interval"
                );
            }
            assert_eq!(
                stats.move_speed.div_int(30).raw(),
                expected.move_per_tick_raw,
                "{kind:?} move per tick"
            );
            if let Some(projectile_per_tick_raw) = expected.projectile_per_tick_raw {
                assert_eq!(
                    stats.projectile_speed.div_int(30).raw(),
                    projectile_per_tick_raw,
                    "{kind:?} projectile per tick"
                );
            } else {
                // A melee kind's "-", the instant shot's or the Summoner's.
                assert!(
                    matches!(
                        stats.projectile,
                        None | Some(ProjectileKind::InstantShot | ProjectileKind::Summon)
                    ),
                    "{kind:?}"
                );
            }

            // Damage per second is damage x rate. The rate is rounded to a
            // raw integer, so for the four rates that are not exact in
            // binary the product is within one raw unit per point of damage
            // (half a raw unit of rate error, times the damage, doubled for
            // slack) of the table's value.
            let damage_per_second = stats.damage * stats.attacks_per_second;
            let literal = Fx::from_decimal(expected.damage_per_second_thousandths, 1000);
            let allowed_difference = if expected.rate_is_exact {
                0
            } else {
                stats.damage.raw() / 65_536
            };
            assert!(
                damage_per_second.raw().abs_diff(literal.raw())
                    <= allowed_difference.unsigned_abs(),
                "{kind:?} damage per second"
            );

            let pack_row = pack(kind);
            assert_eq!(pack_row.unit_value, expected.unit_value, "{kind:?} value");
            assert_eq!(
                stats.hp.raw() / 65_536 * i32::try_from(pack_row.size).unwrap(),
                expected.pack_hp,
                "{kind:?} pack hp"
            );
        }
    }

    /// How many hits of `damage` remove `hp`: the smallest whole number n
    /// with n x damage at least hp. Chaff has no armour, so every hit takes
    /// its whole damage (R8.12).
    fn hits_to_kill(damage: Fx, hp: Fx) -> i32 {
        assert!(damage.raw() > 0);
        (hp.raw() + damage.raw() - 1) / damage.raw()
    }

    /// AC107: the Echo as one unit (section 18.2, A193, with the numbers of
    /// A212): its row of section 12.1 and its pack's of section 12.2.
    #[test]
    fn ac107_the_data_tables_hold_the_echos_rows_and_a_pack_is_one_unit_worth_200() {
        use crate::data::packs;

        // Section 12.1.
        let stats = unit_stats(UnitKind::Echo);
        assert_eq!(stats.hp, whole(1_800));
        assert_eq!(stats.damage, whole(280));
        // 1.0 by A193, halved with every rate by A253.
        assert_eq!(stats.attacks_per_second, Fx::from_decimal(5, 10));
        assert_eq!(stats.splash_radius, whole(25));
        // Its range of section 12.1, 200 since A214.
        assert_eq!(stats.range, whole(200));
        // Unchanged by A193: its radius and armour, and its speeds, which
        // A253 halved with every kind's.
        assert_eq!(stats.projectile_speed, whole(125));
        assert_eq!(stats.move_speed, Fx::from_decimal(75, 2));
        assert_eq!(stats.radius, whole(12));
        assert_eq!(stats.armour, whole(0));

        // Section 12.2: one Echo, worth the pack's 200 (domain rule 6).
        let row = pack(UnitKind::Echo);
        assert_eq!((row.rows, row.columns, row.size), (1, 1, 1));
        assert_eq!((row.cost, row.tier, row.unit_value), (200, 2, 200));
        assert_eq!(row.spacing, whole(30));
        assert_eq!((row.width, row.height), (whole(24), whole(24)));
        // The Sniper's and the Summoner's (A216) are the only other packs of
        // one.
        let of_one = packs().iter().filter(|row| row.size == 1);
        let of_one: Vec<UnitKind> = of_one.map(|row| row.kind).collect();
        assert_eq!(
            of_one,
            [UnitKind::Sniper, UnitKind::Echo, UnitKind::Summoner]
        );
    }

    /// AC107: the Echo's rows of the breakpoint tables of section 17.1,
    /// worked from the data tables.
    #[test]
    fn ac107_the_echos_rows_of_the_breakpoint_tables_of_section_17_1_follow_from_the_data() {
        use crate::data::Tech;
        use crate::state::effective_stats;

        let plain = effective_stats(UnitKind::Chaff, &[]).max_hp;
        let hardened = effective_stats(UnitKind::Chaff, &[Tech::HardenedFrame]).max_hp;
        assert_eq!((plain, hardened), (whole(110), whole(132)));

        // 280, and 322 with High-Caliber: a pulse's burst deals its full
        // damage to every unit it reaches (R8.8), so the rows of the splash
        // table and of the aimed table are the same damage, and each kills a
        // Chaff of 110 and of 132 HP in one shot.
        let echo = effective_stats(UnitKind::Echo, &[]);
        let high_caliber = effective_stats(UnitKind::Echo, &[Tech::HighCaliber]);
        assert_eq!(echo.damage, whole(280));
        assert_eq!(high_caliber.damage, whole(322));
        assert!(echo.splash_radius > Fx::ZERO);
        for damage in [echo.damage, high_caliber.damage] {
            assert_eq!(hits_to_kill(damage, plain), 1);
            assert_eq!(hits_to_kill(damage, hardened), 1);
        }
    }

    /// AC85: the breakpoint tables of section 17.1, worked from the data
    /// tables. Each attacker kills a Chaff of 110 HP and one with Hardened
    /// Frame, 132 HP, in the stated number of hits, with splash at seven
    /// tenths where the attack is melee (R8.11).
    #[test]
    fn ac85_the_breakpoints_of_section_17_1_follow_from_the_tables() {
        use crate::data::{Tech, rule_constants};
        use crate::state::stats_with_techs;

        let chaff = unit_stats(UnitKind::Chaff);
        assert_eq!(chaff.armour, whole(0));
        let plain = chaff.hp;
        let hardened = stats_with_techs(UnitKind::Chaff, &[Tech::HardenedFrame]).hp;
        assert_eq!(plain, whole(110));
        assert_eq!(hardened, whole(132));

        // Hits to kill one Chaff standing in the splash: attacker, its techs,
        // the splash damage as a fraction, hits at 110 HP, hits at 132 HP.
        type SplashRow = (UnitKind, &'static [Tech], (i64, i64), i32, i32);
        let splash: [SplashRow; 8] = [
            (UnitKind::Sentinel, &[], (595, 10), 2, 3),
            (UnitKind::Berserker, &[Tech::SplashBoost], (945, 10), 2, 2),
            (
                UnitKind::Berserker,
                &[Tech::HighCaliber, Tech::SplashBoost],
                (108_675, 1000),
                2,
                2,
            ),
            (UnitKind::Bruiser, &[], (112, 1), 1, 2),
            (UnitKind::Bruiser, &[Tech::HighCaliber], (1288, 10), 1, 2),
            (UnitKind::Echo, &[], (280, 1), 1, 1),
            (UnitKind::Echo, &[Tech::HighCaliber], (322, 1), 1, 1),
            (UnitKind::Artillery, &[], (450, 1), 1, 1),
        ];
        for (kind, techs, (n, d), at_110, at_132) in splash {
            let stats = stats_with_techs(kind, techs);
            assert!(stats.splash_radius > whole(0), "{kind:?} {techs:?}");
            // A melee attack's splash deals seven tenths; a projectile's
            // burst deals its full damage (R8.8, R8.11).
            let damage = if stats.projectile.is_none() {
                stats.damage.scaled(rule_constants().melee_splash)
            } else {
                stats.damage
            };
            // The table's decimal, to within one raw unit: two fractions
            // applied one after the other each truncate (R6.10).
            let off = (damage.raw() - Fx::from_decimal(n, d).raw()).abs();
            assert!(off <= 1, "{kind:?} {techs:?}: {damage:?}");
            assert_eq!(hits_to_kill(damage, plain), at_110, "{kind:?} {techs:?}");
            assert_eq!(hits_to_kill(damage, hardened), at_132, "{kind:?} {techs:?}");
        }

        // Hits to kill the Chaff the attack is aimed at.
        let aimed = [
            (UnitKind::Scout, 80, 2, 2),
            (UnitKind::Sentinel, 85, 2, 2),
            (UnitKind::Berserker, 135, 1, 1),
            (UnitKind::Bruiser, 160, 1, 1),
            (UnitKind::Dragoon, 180, 1, 1),
            (UnitKind::Echo, 280, 1, 1),
            (UnitKind::Artillery, 450, 1, 1),
        ];
        for (kind, damage, at_110, at_132) in aimed {
            let stats = unit_stats(kind);
            assert_eq!(stats.damage, whole(damage), "{kind:?}");
            assert_eq!(hits_to_kill(stats.damage, plain), at_110, "{kind:?}");
            assert_eq!(hits_to_kill(stats.damage, hardened), at_132, "{kind:?}");
        }
    }
}
