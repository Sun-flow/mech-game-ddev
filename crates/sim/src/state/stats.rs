//! Effective stats (SPECS.md rules R8.1, R17.7 and R20.19).

use super::{EffectiveStats, TechLevels};
use crate::data::{
    CardEffect, Stat, StatChange, Tech, UnitKind, UnitStats, card_effect, changes_at_level,
    rule_constants, unit_stats,
};
use crate::num::{Fx, Ratio};
use crate::rules::{OwnedTech, PlacedPack, PlayerState};

/// The techs of `kind` among a player's owned techs, in purchase order: the
/// order R8.1 applies them in. `owned` is the player's techs, or those with
/// a plan's after them.
pub fn techs_of_kind<'a>(
    owned: impl IntoIterator<Item = &'a OwnedTech>,
    kind: UnitKind,
) -> Vec<Tech> {
    owned
        .into_iter()
        .filter(|owned| owned.kind == kind)
        .map(|owned| owned.tech)
        .collect()
}

/// R8.1, before the division into per-tick speeds: the row of `kind` in
/// section 12.1 with `techs` applied in the order given, which is the order
/// the player bought them. For a Thrall `techs` are the player's techs for
/// the Summoner (R21.13, [`UnitKind::tech_kind`]). A tech named again is its next level: each
/// purchase makes the change of its level at its place in the order.
/// Behaviour techs change nothing here. This is what the interface shows
/// beside the base value.
pub fn stats_with_techs(kind: UnitKind, techs: &[Tech]) -> UnitStats {
    stats_at_level(kind, techs, 1)
}

/// R17.7 and R8.1, before the division into per-tick speeds: the row of
/// `kind` with HP, damage and armour each multiplied by `level` and every
/// other value as it is, and `techs` then applied as [`stats_with_techs`]
/// applies them. Level 0 reads as level 1. This is what the interface shows
/// for a levelled pack.
pub fn stats_at_level(kind: UnitKind, techs: &[Tech], level: u8) -> UnitStats {
    let mut stats = *unit_stats(kind);
    let times = i64::from(level.max(1));
    stats.hp = stats.hp.ratio(times, 1);
    stats.damage = stats.damage.ratio(times, 1);
    stats.armour = stats.armour.ratio(times, 1);
    let mut levels = TechLevels::NONE;
    for &tech in techs {
        let level = levels.raise(tech);
        for &change in changes_at_level(tech, kind, level) {
            apply_change(&mut stats, change);
        }
    }
    stats
}

/// R8.1, R17.7 and R20.19, before the division into per-tick speeds: the
/// stats of the units of `kind` that `player` has at `level`: the kind's row
/// at that level, the player's techs for it in purchase order, then the
/// cards the player holds, in the order taken. Its placed packs are those
/// Combined Arms and Spearhead count, so for a plan in the making pass the
/// player with the plan's packs, techs and card. A Thrall has the techs and
/// the cards of the Summoner (R21.13). The interface is to show
/// these for a player's own packs (package 71).
pub fn player_stats(player: &PlayerState, kind: UnitKind, level: u8) -> UnitStats {
    let source = kind.tech_kind();
    let mut stats = stats_at_level(kind, &techs_of_kind(&player.techs, source), level);
    for held in &player.cards {
        // A kind card acts on its kind, an army-wide card on every kind.
        if held.kind.is_none_or(|of| of == source) {
            apply_card(&mut stats, card_effect(held.card), source, &player.packs);
        }
    }
    stats
}

/// R20.19: makes the changes of one held card to `stats`, those of `kind`
/// (for a Thrall `kind` is the Summoner), for a player with the placed packs
/// `packs`.
fn apply_card(stats: &mut UnitStats, effect: CardEffect, kind: UnitKind, packs: &[PlacedPack]) {
    match effect {
        CardEffect::Always(changes) => {
            for &change in changes {
                apply_change(stats, change);
            }
        }
        CardEffect::ForEachKindPlaced {
            stats: changed,
            per_kind,
            most_kinds,
        } => {
            let kinds = packs_by_kind(packs).iter().filter(|&&n| n > 0).count();
            let counted = (kinds as i64).min(i64::from(most_kinds));
            let by = Ratio {
                n: per_kind.d + per_kind.n * counted,
                d: per_kind.d,
            };
            for &stat in changed {
                apply_change(stats, StatChange::Scale(stat, by));
            }
        }
        CardEffect::MostPlacedKind(changes) => {
            if most_placed_kind(packs) == Some(kind) {
                for &change in changes {
                    apply_change(stats, change);
                }
            }
        }
    }
}

/// How many of `packs` are of each kind, in the order of section 12.1.
fn packs_by_kind(packs: &[PlacedPack]) -> [usize; UnitKind::COUNT] {
    let mut counts = [0; UnitKind::COUNT];
    for placed in packs {
        counts[placed.kind as usize] += 1;
    }
    counts
}

/// R20.19, Spearhead: the kind with the most of `packs`, the first in the
/// order of section 12.1 on a tie; `None` without a pack.
fn most_placed_kind(packs: &[PlacedPack]) -> Option<UnitKind> {
    let counts = packs_by_kind(packs);
    let most = counts.into_iter().max().filter(|&n| n > 0)?;
    UnitKind::ALL
        .into_iter()
        .find(|&kind| counts[kind as usize] == most)
}

/// Makes one change of the table of R8.1 or of R20.19 to `stats`.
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
        StatChange::Shoots(projectile) => stats.projectile = Some(projectile),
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
        Stat::ProjectileSpeed => &mut stats.projectile_speed,
    }
}

/// R8.1: the effective stats of `kind` for a player who bought `techs` for it
/// in that order: [`stats_with_techs`], then move speed and projectile speed
/// divided by the whole number 30 (R6.11).
pub fn effective_stats(kind: UnitKind, techs: &[Tech]) -> EffectiveStats {
    effective_stats_at_level(kind, techs, 1)
}

/// R17.7: the effective stats of a unit of `kind` at `level` for a player
/// who bought `techs` for the kind in that order: [`stats_at_level`], then
/// the speeds divided as [`effective_stats`] divides them.
pub fn effective_stats_at_level(kind: UnitKind, techs: &[Tech], level: u8) -> EffectiveStats {
    per_tick(stats_at_level(kind, techs, level))
}

/// The effective stats a unit of `kind` at `level` fights with for `player`:
/// [`player_stats`], then the speeds divided as [`effective_stats`] divides
/// them.
pub fn player_effective_stats(player: &PlayerState, kind: UnitKind, level: u8) -> EffectiveStats {
    per_tick(player_stats(player, kind, level))
}

/// R8.1, the last step: `stats` with move speed and projectile speed divided
/// by the whole number 30 (R6.11).
fn per_tick(stats: UnitStats) -> EffectiveStats {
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

/// The tech levels of section 6.5 for the techs a player owns for one kind:
/// each tech's level is how many times `techs` names it.
pub fn tech_levels(techs: &[Tech]) -> TechLevels {
    let mut levels = TechLevels::NONE;
    for &tech in techs {
        levels.raise(tech);
    }
    levels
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
        assert_eq!(striker(&[]).attacks_per_second.raw(), 40_960);
        assert_eq!(striker(&[Tech::RapidFire]).attacks_per_second.raw(), 54_067);

        let ranger = effective_stats(UnitKind::Ranger, &[Tech::HighCaliber]);
        // 185 x 23/20 = 212.75.
        assert_eq!(ranger.damage.raw(), 13_942_784);

        let sentinel = |techs: &[Tech]| effective_stats(UnitKind::Sentinel, techs);
        assert_eq!(
            sentinel(&[Tech::Overdrive]).move_speed_per_tick.raw(),
            85_196
        );
        assert_eq!(sentinel(&[]).move_speed_per_tick.raw(), 70_997);
        // The interface shows the speed per second: 32.5 x 6/5 = 39.
        assert_eq!(
            stats_with_techs(UnitKind::Sentinel, &[Tech::Overdrive]).move_speed,
            Fx::from_int(39)
        );
    }

    #[test]
    fn worked_example_9_projectile_speed_is_per_tick() {
        // 200 per second: 200 x 65,536 / 30 = 436,906 raw, rounded towards zero.
        let striker = effective_stats(UnitKind::Striker, &[]);
        assert_eq!(striker.projectile_speed_per_tick.raw(), 436_906);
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
        assert_eq!(with(UnitKind::Chaff, Tech::Overdrive).move_speed, fx(120));
        assert_eq!(with(UnitKind::Dragoon, Tech::HighCaliber).damage, fx(207));
        // 0.75 + 0.25 is exact; 0.625 + 0.2 is 40,960 + 13,107 raw.
        assert_eq!(
            with(UnitKind::Chaff, Tech::Frenzy).attacks_per_second,
            fx(1)
        );
        assert_eq!(
            with(UnitKind::Striker, Tech::RapidFire)
                .attacks_per_second
                .raw(),
            40_960 + 13_107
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
    fn r17_7_a_level_multiplies_hp_damage_and_armour_and_nothing_else() {
        let fx = Fx::from_int;
        // A level 2 Sentinel has 4,400 HP, 170 damage and armour 120
        // before techs; a level 3 one 6,600, 255 and 180.
        let base = *unit_stats(UnitKind::Sentinel);
        assert_eq!(
            (base.hp, base.damage, base.armour),
            (fx(2_200), fx(85), fx(60))
        );
        let level_2 = stats_at_level(UnitKind::Sentinel, &[], 2);
        assert_eq!(
            level_2,
            UnitStats {
                hp: fx(4_400),
                damage: fx(170),
                armour: fx(120),
                ..base
            }
        );
        let level_3 = stats_at_level(UnitKind::Sentinel, &[], 3);
        assert_eq!(
            level_3,
            UnitStats {
                hp: fx(6_600),
                damage: fx(255),
                armour: fx(180),
                ..base
            }
        );
        // Level 1 is the row itself, for every kind.
        for kind in UnitKind::ALL {
            assert_eq!(stats_at_level(kind, &[], 1), *unit_stats(kind));
            assert_eq!(
                effective_stats_at_level(kind, &[], 1),
                effective_stats(kind, &[])
            );
        }
    }

    #[test]
    fn r17_7_the_owners_techs_are_applied_after_the_level() {
        let fx = Fx::from_int;
        // With Armour a level 2 Sentinel has 150: the tech's flat + 30 does
        // not change with level.
        let sentinel = stats_at_level(UnitKind::Sentinel, &[Tech::ArmourBoost], 2);
        assert_eq!(sentinel.armour, fx(150));
        // Fortify's + 250 is flat too: a level 2 Dragoon has 2 x 900 + 250
        // HP and armour 2 x 35 + 15.
        let dragoon = stats_at_level(UnitKind::Dragoon, &[Tech::Fortify], 2);
        assert_eq!((dragoon.hp, dragoon.armour), (fx(2_050), fx(85)));
        // A tech that multiplies works on the levelled value: a level 2
        // Striker with Hardened Frame has 1,200 x 6/5, and in purchase
        // order with the later levels of the tech.
        let striker = stats_at_level(UnitKind::Striker, &[Tech::HardenedFrame], 2);
        assert_eq!(striker.hp, fx(1_440));
        // Barrier HP does not change with level: a level 3 Shield keeps
        // 3,500, and a level 3 Sentinel with Barrier gets 1,500.
        assert_eq!(
            stats_at_level(UnitKind::Shield, &[], 3).barrier_hp,
            fx(3_500)
        );
        assert_eq!(
            stats_at_level(UnitKind::Sentinel, &[Tech::Barrier], 3).barrier_hp,
            fx(1_500)
        );
        // The per-tick speeds are those of level 1.
        let levelled = effective_stats_at_level(UnitKind::Striker, &[Tech::Overdrive], 4);
        let plain = effective_stats(UnitKind::Striker, &[Tech::Overdrive]);
        assert_eq!(levelled.move_speed_per_tick, plain.move_speed_per_tick);
        assert_eq!(
            levelled.projectile_speed_per_tick,
            plain.projectile_speed_per_tick
        );
        assert_eq!(levelled.max_hp, fx(2_400));
        assert_eq!(levelled.damage, fx(840));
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
        assert_eq!(striker.attacks_per_second.raw(), 54_067);
    }

    #[test]
    fn section_6_5_the_tech_levels_count_each_techs_purchases() {
        assert_eq!(tech_levels(&[]), TechLevels::NONE);
        assert_eq!(tech_levels(&[]).0, [0; Tech::COUNT]);
        // One `u8` per tech in table order: tech n is entry n - 1.
        let mut expected = [0; Tech::COUNT];
        expected[0] = 1;
        assert_eq!(tech_levels(&[Tech::RangeBoost]).0, expected);
        let mut expected = [0; Tech::COUNT];
        expected[30] = 1;
        assert_eq!(tech_levels(&[Tech::FlakBurst]).0, expected);
        let mut expected = [0; Tech::COUNT];
        expected[19] = 1;
        expected[0] = 3;
        expected[6] = 2;
        assert_eq!(
            tech_levels(&[
                Tech::RangeBoost,
                Tech::ArmourPierce,
                Tech::RapidFire,
                Tech::RangeBoost,
                Tech::RapidFire,
                Tech::RangeBoost,
            ])
            .0,
            expected
        );
        // Stat techs and behaviour techs alike, whatever the order.
        assert_eq!(
            tech_levels(&[Tech::Evasion, Tech::HardenedFrame, Tech::HardenedFrame]),
            tech_levels(&[Tech::HardenedFrame, Tech::Evasion, Tech::HardenedFrame])
        );
        assert_eq!(tech_levels(&Tech::ALL).0, [1; Tech::COUNT]);
    }

    /// `tech` bought `times` times for `kind`, and nothing else.
    fn levelled(kind: UnitKind, tech: Tech, times: usize) -> UnitStats {
        stats_with_techs(kind, &vec![tech; times])
    }

    #[test]
    fn r8_1_each_level_of_a_stat_tech_does_what_its_row_says() {
        let fx = Fx::from_int;
        let half = |twice: i32| Fx::from_decimal(i64::from(twice), 2);
        let three = |kind, tech, read: fn(&UnitStats) -> Fx| {
            [1, 2, 3].map(|times| read(&levelled(kind, tech, times)))
        };

        // Range: + 40, then + 20 each. Scout 100.
        assert_eq!(
            three(UnitKind::Scout, Tech::RangeBoost, |s| s.range),
            [fx(140), fx(160), fx(180)]
        );
        // Armour: + 30, then + 15 each. Sentinel 60.
        assert_eq!(
            three(UnitKind::Sentinel, Tech::ArmourBoost, |s| s.armour),
            [fx(90), fx(105), fx(120)]
        );
        // Splash: Sentinel 12 and Bruiser 15 gain 10, then 5 each; the
        // Berserker's becomes 12, then gains 5 each; Artillery 45 gains 15,
        // then 7.5 each.
        let splash = |kind| three(kind, Tech::SplashBoost, |s| s.splash_radius);
        assert_eq!(splash(UnitKind::Sentinel), [fx(22), fx(27), fx(32)]);
        assert_eq!(splash(UnitKind::Bruiser), [fx(25), fx(30), fx(35)]);
        assert_eq!(splash(UnitKind::Berserker), [fx(12), fx(17), fx(22)]);
        assert_eq!(splash(UnitKind::Artillery), [fx(60), half(135), fx(75)]);
        // Hardened Frame: x 6/5, then x 11/10 each, on the result before.
        // Chaff 110: 132, 145.2, 159.72, the last two truncated by R6.10.
        let frame = three(UnitKind::Chaff, Tech::HardenedFrame, |s| s.hp);
        assert_eq!(frame[0], fx(132));
        assert_eq!([frame[1].raw(), frame[2].raw()], [9_515_827, 10_467_409]);
        // Overdrive: x 6/5, then x 11/10 each. Chaff 100: 120, 132, 145.2.
        let overdrive = three(UnitKind::Chaff, Tech::Overdrive, |s| s.move_speed);
        assert_eq!([overdrive[0], overdrive[1]], [fx(120), fx(132)]);
        // 132 x 65,536 x 11 / 10 = 9,515,827.2.
        assert_eq!(overdrive[2].raw(), 9_515_827);
        // High-Caliber: x 23/20, then x 43/40 each. Dragoon 180: 207,
        // 222.525, 239.214375.
        let caliber = three(UnitKind::Dragoon, Tech::HighCaliber, |s| s.damage);
        assert_eq!(caliber[0], fx(207));
        // 207 x 65,536 x 43 / 40 = 14,583,398.4; that x 43 / 40 =
        // 15,677,152.85.
        assert_eq!(
            [caliber[1].raw(), caliber[2].raw()],
            [14_583_398, 15_677_152]
        );
        // Rapid Fire: + 0.2 (raw 13,107), then + 0.1 (raw 6,554) each.
        let rapid = three(UnitKind::Striker, Tech::RapidFire, |s| s.attacks_per_second);
        assert_eq!(rapid.map(Fx::raw), [54_067, 60_621, 67_175]);
        // Frenzy: + 0.25, then + 0.125 each. Chaff 0.75: 1, 1.125, 1.25.
        assert_eq!(
            three(UnitKind::Chaff, Tech::Frenzy, |s| s.attacks_per_second),
            [fx(1), Fx::from_decimal(9, 8), Fx::from_decimal(5, 4)]
        );
        // Expand Barrier: + 30, then + 15 each. Shield 80.
        assert_eq!(
            three(UnitKind::Shield, Tech::ExpandBarrier, |s| s.barrier_radius),
            [fx(110), fx(125), fx(140)]
        );
        // Blast Radius: + 25, then + 12.5 each. Artillery 45.
        assert_eq!(
            three(UnitKind::Artillery, Tech::BlastRadius, |s| s.splash_radius),
            [fx(70), half(165), fx(95)]
        );
        // Fortify: + 250 and + 15, then + 125 and + 7.5 each. Dragoon 900
        // HP, armour 35.
        assert_eq!(
            three(UnitKind::Dragoon, Tech::Fortify, |s| s.hp),
            [fx(1_150), fx(1_275), fx(1_400)]
        );
        assert_eq!(
            three(UnitKind::Dragoon, Tech::Fortify, |s| s.armour),
            [fx(50), half(115), fx(65)]
        );
    }

    #[test]
    fn worked_example_6_levels() {
        let striker = |tech, times| levelled(UnitKind::Striker, tech, times);
        let frame = [1, 2, 3].map(|times| striker(Tech::HardenedFrame, times).hp);
        assert_eq!([frame[0], frame[1]], [Fx::from_int(720), Fx::from_int(792)]);
        assert_eq!(frame[2].raw(), 57_094_963);
        let caliber = [1, 2, 3].map(|times| striker(Tech::HighCaliber, times).damage.raw());
        assert_eq!(caliber, [15_826_944, 17_013_964, 18_290_011]);
        let rapid = [1, 2, 3].map(|times| striker(Tech::RapidFire, times).attacks_per_second.raw());
        assert_eq!(rapid, [54_067, 60_621, 67_175]);
    }

    #[test]
    fn r8_1_a_level_is_applied_at_its_place_in_the_purchase_order() {
        // Each purchase works on the result of those before it, whatever
        // stands between two levels of one tech.
        let together = stats_with_techs(
            UnitKind::Striker,
            &[
                Tech::HardenedFrame,
                Tech::HardenedFrame,
                Tech::RangeBoost,
                Tech::RangeBoost,
            ],
        );
        let apart = stats_with_techs(
            UnitKind::Striker,
            &[
                Tech::HardenedFrame,
                Tech::RangeBoost,
                Tech::ArmourPierce,
                Tech::HardenedFrame,
                Tech::RangeBoost,
            ],
        );
        assert_eq!(together, apart);
        assert_eq!(apart.hp, Fx::from_int(792));
        assert_eq!(apart.range, Fx::from_int(220));
        // The first purchase is level 1 and the next is level 2, never the
        // other way: a Berserker's Splash sets 12 and then adds 5.
        assert_eq!(
            stats_with_techs(
                UnitKind::Berserker,
                &[Tech::SplashBoost, Tech::ArmourBoost, Tech::SplashBoost]
            )
            .splash_radius,
            Fx::from_int(17)
        );
        // Levels of two techs on one stat add up: Artillery 45 + 15 + 7.5 +
        // 25 + 12.5 = 105.
        assert_eq!(
            stats_with_techs(
                UnitKind::Artillery,
                &[
                    Tech::SplashBoost,
                    Tech::BlastRadius,
                    Tech::SplashBoost,
                    Tech::BlastRadius
                ]
            )
            .splash_radius,
            Fx::from_int(105)
        );
        // The per-tick speed is divided after every level: Sentinel 32.5 x
        // 6/5 x 11/10 = 42.9 per second.
        let sentinel = effective_stats(UnitKind::Sentinel, &[Tech::Overdrive, Tech::Overdrive]);
        assert_eq!(
            sentinel.move_speed_per_tick.raw(),
            levelled(UnitKind::Sentinel, Tech::Overdrive, 2)
                .move_speed
                .raw()
                / 30
        );
    }

    #[test]
    fn r8_1_a_purchase_past_a_techs_levels_changes_nothing() {
        // R8.22 step 4 refuses such a plan; the stats do not read past the
        // table.
        for (kind, tech) in [
            (UnitKind::Striker, Tech::RangeBoost),
            (UnitKind::Sniper, Tech::Stabilizer),
            (UnitKind::Sentinel, Tech::Barrier),
            (UnitKind::Shield, Tech::FortressMode),
        ] {
            let levels = usize::from(tech.levels());
            assert_eq!(
                levelled(kind, tech, levels + 1),
                levelled(kind, tech, levels),
                "{tech:?}"
            );
        }
    }
}
