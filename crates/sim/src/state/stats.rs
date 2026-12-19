//! Effective stats (SPECS.md rule R8.1).

use super::battle::tech_bit;
use super::{EffectiveStats, TechMask};
use crate::data::{
    Stat, StatChange, Tech, UnitKind, UnitStats, rule_constants, tech_row, unit_stats,
};
use crate::num::Fx;
use crate::rules::OwnedTech;

/// The techs of `kind` among a player's owned techs, in purchase order: the
/// order R8.1 applies them in.
pub(crate) fn techs_of_kind(owned: &[OwnedTech], kind: UnitKind) -> Vec<Tech> {
    owned
        .iter()
        .filter(|owned| owned.kind == kind)
        .map(|owned| owned.tech)
        .collect()
}

/// R8.1, before the division into per-tick speeds: the row of `kind` in
/// section 12.1 with `techs` applied in the order given, which is the order
/// the player bought them. Behaviour techs change nothing here. This is what
/// the interface shows beside the base value.
pub fn stats_with_techs(kind: UnitKind, techs: &[Tech]) -> UnitStats {
    let mut stats = *unit_stats(kind);
    for &tech in techs {
        for &change in tech_row(tech).changes_for(kind) {
            apply_change(&mut stats, change);
        }
    }
    stats
}

/// Makes one change of the table of R8.1 to `stats`.
fn apply_change(stats: &mut UnitStats, change: StatChange) {
    match change {
        StatChange::Add(stat, amount) => {
            let value = stat_of(stats, stat);
            *value += amount;
        }
        StatChange::Scale(stat, by) => {
            let value = stat_of(stats, stat);
            *value = value.scaled(by);
        }
        StatChange::Set(stat, to) => *stat_of(stats, stat) = to,
    }
}

/// The value of `stat` in `stats`, for changing.
fn stat_of(stats: &mut UnitStats, stat: Stat) -> &mut Fx {
    match stat {
        Stat::MaxHp => &mut stats.hp,
        Stat::Damage => &mut stats.damage,
        Stat::AttackRange => &mut stats.range,
        Stat::MinRange => &mut stats.min_range,
        Stat::AttacksPerSecond => &mut stats.attacks_per_second,
        Stat::MoveSpeed => &mut stats.move_speed,
        Stat::Armour => &mut stats.armour,
        Stat::SplashRadius => &mut stats.splash_radius,
        Stat::BarrierRadius => &mut stats.barrier_radius,
        Stat::BarrierHp => &mut stats.barrier_hp,
    }
}

/// R8.1: the effective stats of `kind` for a player who bought `techs` for it
/// in that order: [`stats_with_techs`], then move speed and projectile speed
/// divided by the whole number 30 (R6.11).
pub fn effective_stats(kind: UnitKind, techs: &[Tech]) -> EffectiveStats {
    let stats = stats_with_techs(kind, techs);
    // 30 ticks per second: never zero, and far inside `i32`.
    let ticks_per_second = rule_constants().ticks_per_second.cast_signed();
    EffectiveStats {
        max_hp: stats.hp,
        damage: stats.damage,
        attack_range: stats.range,
        min_range: stats.min_range,
        attacks_per_second: stats.attacks_per_second,
        projectile_speed_per_tick: stats.projectile_speed.div_int(ticks_per_second),
        move_speed_per_tick: stats.move_speed.div_int(ticks_per_second),
        radius: stats.radius,
        armour: stats.armour,
        splash_radius: stats.splash_radius,
        barrier_radius: stats.barrier_radius,
        barrier_hp: stats.barrier_hp,
    }
}

/// The tech mask of section 6.5 for the techs a player owns for one kind.
pub fn tech_mask(techs: &[Tech]) -> TechMask {
    TechMask(techs.iter().fold(0, |mask, &tech| mask | tech_bit(tech)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::unit_stats;

    fn owned(kind: UnitKind, tech: Tech) -> OwnedTech {
        OwnedTech { kind, tech }
    }

    #[test]
    fn r8_1_a_kinds_techs_are_taken_in_purchase_order() {
        let bought = [
            owned(UnitKind::Striker, Tech::RapidFire),
            owned(UnitKind::Ranger, Tech::Pierce),
            owned(UnitKind::Striker, Tech::ArmourBoost),
            owned(UnitKind::Ranger, Tech::RangeBoost),
            owned(UnitKind::Striker, Tech::RangeBoost),
        ];
        assert_eq!(
            techs_of_kind(&bought, UnitKind::Striker),
            [Tech::RapidFire, Tech::ArmourBoost, Tech::RangeBoost]
        );
        assert_eq!(
            techs_of_kind(&bought, UnitKind::Ranger),
            [Tech::Pierce, Tech::RangeBoost]
        );
        assert!(techs_of_kind(&bought, UnitKind::Chaff).is_empty());
        assert!(techs_of_kind(&[], UnitKind::Striker).is_empty());
    }

    #[test]
    fn r8_1_without_techs_the_stats_are_the_row_of_section_12_1() {
        for kind in UnitKind::ALL {
            let row = unit_stats(kind);
            assert_eq!(stats_with_techs(kind, &[]), *row);
            let stats = effective_stats(kind, &[]);
            assert_eq!(stats.max_hp, row.hp);
            assert_eq!(stats.damage, row.damage);
            assert_eq!(stats.attack_range, row.range);
            assert_eq!(stats.min_range, row.min_range);
            assert_eq!(stats.attacks_per_second, row.attacks_per_second);
            assert_eq!(
                stats.projectile_speed_per_tick.raw(),
                row.projectile_speed.raw() / 30
            );
            assert_eq!(stats.move_speed_per_tick.raw(), row.move_speed.raw() / 30);
            assert_eq!(stats.radius, row.radius);
            assert_eq!(stats.armour, row.armour);
            assert_eq!(stats.splash_radius, row.splash_radius);
            assert_eq!(stats.barrier_radius, row.barrier_radius);
            assert_eq!(stats.barrier_hp, row.barrier_hp);
        }
    }

    #[test]
    fn worked_example_6_stat_techs() {
        let striker = |techs: &[Tech]| effective_stats(UnitKind::Striker, techs);
        assert_eq!(striker(&[Tech::HardenedFrame]).max_hp, Fx::from_int(720));
        // 210 x 23/20 = 241.5.
        assert_eq!(striker(&[Tech::HighCaliber]).damage.raw(), 15_826_944);
        assert_eq!(striker(&[]).attacks_per_second.raw(), 81_920);
        assert_eq!(
            striker(&[Tech::RapidFire]).attacks_per_second.raw(),
            108_134
        );

        let ranger = effective_stats(UnitKind::Ranger, &[Tech::HighCaliber]);
        // 185 x 23/20 = 212.75.
        assert_eq!(ranger.damage.raw(), 13_942_784);

        let sentinel = |techs: &[Tech]| effective_stats(UnitKind::Sentinel, techs);
        assert_eq!(
            sentinel(&[Tech::Overdrive]).move_speed_per_tick.raw(),
            170_393
        );
        assert_eq!(sentinel(&[]).move_speed_per_tick.raw(), 141_994);
        // The interface shows the speed per second: 65 x 6/5 = 78.
        assert_eq!(
            stats_with_techs(UnitKind::Sentinel, &[Tech::Overdrive]).move_speed,
            Fx::from_int(78)
        );
    }

    #[test]
    fn worked_example_9_projectile_speed_is_per_tick() {
        // 400 per second: 400 x 65,536 / 30 = 873,813 raw, rounded towards zero.
        let striker = effective_stats(UnitKind::Striker, &[]);
        assert_eq!(striker.projectile_speed_per_tick.raw(), 873_813);
    }

    #[test]
    fn r8_1_each_stat_tech_does_what_its_row_says() {
        let fx = Fx::from_int;
        let with = |kind, tech| stats_with_techs(kind, &[tech]);

        assert_eq!(with(UnitKind::Scout, Tech::RangeBoost).range, fx(140));
        assert_eq!(with(UnitKind::Sentinel, Tech::ArmourBoost).armour, fx(90));
        // Splash differs by kind (A145): + 10, + 10, + 15, and the
        // Berserker's becomes 12.
        assert_eq!(
            with(UnitKind::Bruiser, Tech::SplashBoost).splash_radius,
            fx(25)
        );
        assert_eq!(
            with(UnitKind::Sentinel, Tech::SplashBoost).splash_radius,
            fx(22)
        );
        assert_eq!(
            with(UnitKind::Artillery, Tech::SplashBoost).splash_radius,
            fx(60)
        );
        assert_eq!(
            with(UnitKind::Berserker, Tech::SplashBoost).splash_radius,
            fx(12)
        );
        assert_eq!(with(UnitKind::Chaff, Tech::HardenedFrame).hp, fx(132));
        assert_eq!(with(UnitKind::Chaff, Tech::Overdrive).move_speed, fx(180));
        assert_eq!(with(UnitKind::Dragoon, Tech::HighCaliber).damage, fx(207));
        // 1.5 + 0.5 is exact; 1.5 + 0.4 is 98,304 + 26,214 raw.
        assert_eq!(
            with(UnitKind::Chaff, Tech::Frenzy).attacks_per_second,
            fx(2)
        );
        assert_eq!(with(UnitKind::Sniper, Tech::Stabilizer).min_range, fx(75));
        let barrier = with(UnitKind::Sentinel, Tech::Barrier);
        assert_eq!(
            (barrier.barrier_radius, barrier.barrier_hp),
            (fx(40), fx(1_500))
        );
        assert_eq!(
            with(UnitKind::Shield, Tech::ExpandBarrier).barrier_radius,
            fx(110)
        );
        assert_eq!(
            with(UnitKind::Artillery, Tech::BlastRadius).splash_radius,
            fx(70)
        );
        let fortify = with(UnitKind::Dragoon, Tech::Fortify);
        assert_eq!((fortify.hp, fortify.armour), (fx(1_150), fx(50)));
        let fortress = with(UnitKind::Shield, Tech::FortressMode);
        assert_eq!(
            (fortress.barrier_hp, fortress.move_speed),
            (fx(5_000), fx(0))
        );
    }

    #[test]
    fn r8_1_a_tech_changes_only_the_stats_its_row_names() {
        let base = *unit_stats(UnitKind::Striker);
        let boosted = stats_with_techs(UnitKind::Striker, &[Tech::RangeBoost]);
        assert_eq!(
            boosted,
            UnitStats {
                range: Fx::from_int(200),
                ..base
            }
        );
    }

    #[test]
    fn r8_1_behaviour_techs_change_no_stat() {
        let base = effective_stats(UnitKind::Chaff, &[]);
        let techs = [Tech::Overwhelm, Tech::Expendable, Tech::Scavenge];
        assert_eq!(effective_stats(UnitKind::Chaff, &techs), base);
        assert_eq!(
            stats_with_techs(UnitKind::Chaff, &techs),
            *unit_stats(UnitKind::Chaff)
        );
    }

    #[test]
    fn r8_1_the_techs_of_a_kind_add_up() {
        let fx = Fx::from_int;
        // Artillery: splash 45 + 15 + 25 = 85, in either order.
        let a = stats_with_techs(UnitKind::Artillery, &[Tech::SplashBoost, Tech::BlastRadius]);
        let b = stats_with_techs(UnitKind::Artillery, &[Tech::BlastRadius, Tech::SplashBoost]);
        assert_eq!((a.splash_radius, b.splash_radius), (fx(85), fx(85)));

        // Shield: Fortress Mode sets the speed to 0; Overdrive bought before
        // or after it leaves 0.
        let before = effective_stats(UnitKind::Shield, &[Tech::Overdrive, Tech::FortressMode]);
        let after = effective_stats(UnitKind::Shield, &[Tech::FortressMode, Tech::Overdrive]);
        assert_eq!(before.move_speed_per_tick, fx(0));
        assert_eq!(after.move_speed_per_tick, fx(0));
        assert_eq!(before.barrier_hp, fx(5_000));

        // A full Striker: every stat tech at once.
        let striker = effective_stats(
            UnitKind::Striker,
            &[
                Tech::RangeBoost,
                Tech::ArmourBoost,
                Tech::HardenedFrame,
                Tech::HighCaliber,
                Tech::RapidFire,
                Tech::ArmourPierce,
            ],
        );
        assert_eq!(striker.attack_range, fx(200));
        assert_eq!(striker.armour, fx(30));
        assert_eq!(striker.max_hp, fx(720));
        assert_eq!(striker.damage.raw(), 15_826_944);
        assert_eq!(striker.attacks_per_second.raw(), 108_134);
    }

    #[test]
    fn section_6_5_the_tech_mask_sets_bit_number_minus_one() {
        assert_eq!(tech_mask(&[]), TechMask(0));
        assert_eq!(tech_mask(&[Tech::RangeBoost]), TechMask(1));
        assert_eq!(tech_mask(&[Tech::FlakBurst]), TechMask(1 << 30));
        assert_eq!(
            tech_mask(&[Tech::ArmourPierce, Tech::RangeBoost, Tech::RapidFire]),
            TechMask(1 << 19 | 1 | 1 << 6)
        );
        // Stat techs and behaviour techs alike, whatever the order.
        assert_eq!(
            tech_mask(&[Tech::Evasion, Tech::HardenedFrame]),
            tech_mask(&[Tech::HardenedFrame, Tech::Evasion])
        );
        assert_eq!(tech_mask(&[Tech::Aftershock]), TechMask(1 << 31));
        assert_eq!(tech_mask(&Tech::ALL), TechMask(0xFFFF_FFFF));
    }
}
