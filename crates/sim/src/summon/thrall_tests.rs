//! AC140, the Thrall's part (SPECS.md rules R21.12, R21.13 and R21.15): its
//! stats from its owner's techs for the Summoner and from its level, worked
//! by hand; Ranged Spawns; what it counts where a rule reads a pack's
//! numbers; and the Summoner, which never attacks.

use super::spawns::{NewSpawn, create_spawn};
use crate::attack::{Blow, deal_damage, make_attacks};
use crate::data::{ProjectileKind, Tech, UnitKind};
use crate::num::{Fx, PackId, Slot, TeamId, UnitId, Vec2};
use crate::projectile::process_kill_effects;
use crate::rules::{
    LpLoss, OwnedTech, PlacedPack, RoundOutcome, kill_experience, new_match, record_statistics,
    round_result, unit_value,
};
use crate::state::{
    BattleState, Unit, create_battle, effective_stats, effective_stats_at_level, tech_levels,
};
use crate::testing::{
    RAW_1, SLOT_1, battle, count_spawns, frame_of, give_techs, of, point, raw_of, unit, whole,
};
use crate::{LayoutId, WallLayoutId};

/// The first unit spawned for player 0 (R6.19).
const THRALL: u32 = 0x0080_0001;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;

/// The three stat techs of the Summoner, each bought once.
const STAT_TECHS: [Tech; 3] = [Tech::ArmourBoost, Tech::HardenedFrame, Tech::HighCaliber];

/// A Thrall of player 0 at (500, 500) that aims at a Striker of player 1
/// standing `distance` to its right.
fn thrall_and_striker(distance: i32) -> BattleState {
    let thrall = Unit {
        target: UnitId(FOE),
        ..unit(THRALL, UnitKind::Thrall, point(500, 500))
    };
    let foe = unit(FOE, UnitKind::Striker, point(500 + distance, 500));
    let mut state = battle(Vec::new(), vec![thrall, foe]);
    count_spawns(&mut state);
    state
}

/// Step 6 alone.
fn attack(state: &mut BattleState) {
    let mut frame = frame_of(state);
    make_attacks(state, &mut frame);
}

// ---- The stats worked by hand ----

/// AC140. The Thrall's row: 600 HP, 150 damage, armour 0. Armour adds 30;
/// Hardened Frame gives 600 x 6/5 = 720; High-Caliber 150 x 23/20 = 172.5,
/// which is raw 172.5 x 65,536 = 11,304,960.
#[test]
fn ac140_a_thrall_with_armour_hardened_frame_and_high_caliber_has_the_stats_worked_by_hand() {
    let thrall = effective_stats(UnitKind::Thrall, &STAT_TECHS);
    assert_eq!(thrall.armour, whole(30));
    assert_eq!(thrall.max_hp, whole(720));
    assert_eq!(thrall.damage, Fx::from_raw(11_304_960));
    // The rest is its row: melee at 30, one attack a second, speed 130.
    let plain = effective_stats(UnitKind::Thrall, &[]);
    assert_eq!(plain.max_hp, whole(600));
    assert_eq!(plain.damage, whole(150));
    assert_eq!(plain.armour, whole(0));
    assert_eq!(thrall.attack_range, whole(30));
    assert_eq!(thrall.attacks_per_second, whole(1));
    assert_eq!(thrall.projectile_speed_per_tick, whole(0));
    assert_eq!(thrall.move_speed_per_tick, whole(130).div_int(30));
    assert_eq!(thrall.radius, whole(6));
    assert_eq!(
        (thrall.min_range, thrall.splash_radius, thrall.barrier_hp),
        (whole(0), whole(0), whole(0))
    );
}

/// The second level of each: armour 30 + 15 = 45; HP 720 x 11/10 = 792;
/// damage 172.5 x 43/40 = 185.4375, raw 11,304,960 x 43/40 = 12,152,832.
#[test]
fn ac140_the_second_levels_of_the_three_stat_techs_are_worked_by_hand() {
    let twice = [STAT_TECHS, STAT_TECHS].concat();
    let thrall = effective_stats(UnitKind::Thrall, &twice);
    assert_eq!(thrall.armour, whole(45));
    assert_eq!(thrall.max_hp, whole(792));
    assert_eq!(thrall.damage, Fx::from_raw(12_152_832));
}

/// R21.12: Armour and Hardened Frame change the Summoner too; High-Caliber
/// changes the Thralls only, 15% more of 0 being 0.
#[test]
fn r21_12_the_same_techs_give_the_summoner_1440_hp_armour_30_and_no_damage() {
    let summoner = effective_stats(UnitKind::Summoner, &STAT_TECHS);
    assert_eq!(summoner.max_hp, whole(1_440));
    assert_eq!(summoner.armour, whole(30));
    assert_eq!(summoner.damage, whole(0));
    assert_eq!(summoner.attack_range, whole(200));
}

/// R21.13, R17.7: a level doubles the row's HP and damage before the techs:
/// 1,200 x 6/5 = 1,440 HP and 300 x 23/20 = 345 damage; armour 0 x 2 + 30.
#[test]
fn r21_13_a_level_2_thrall_has_twice_the_hp_and_damage() {
    let thrall = effective_stats_at_level(UnitKind::Thrall, &STAT_TECHS, 2);
    assert_eq!(thrall.max_hp, whole(1_440));
    assert_eq!(thrall.damage, whole(345));
    assert_eq!(thrall.armour, whole(30));
    let plain = effective_stats_at_level(UnitKind::Thrall, &[], 2);
    assert_eq!((plain.max_hp, plain.damage), (whole(1_200), whole(300)));
}

/// R21.13: the battle's header holds the Thrall's stats as those of kind 16,
/// from the techs the player bought for the Summoner, in purchase order,
/// with a row for each level its Summoners have; no tech level is held for
/// the Thrall.
#[test]
fn r21_13_a_battle_holds_the_thralls_stats_from_the_summoners_techs_and_levels() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    let pack = |slot: u8, level: u32, y: i32| PlacedPack {
        kind: UnitKind::Summoner,
        centre: point(400, y),
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), 1),
        round: 1,
        level,
        xp: 0,
        paid: 300,
    };
    state.players[0].packs = vec![pack(0, 2, 480)];
    state.players[0].techs = STAT_TECHS
        .iter()
        .map(|&tech| OwnedTech {
            kind: UnitKind::Summoner,
            tech,
        })
        .collect();
    state.players[1].packs = vec![pack(1, 1, 2_000)];

    let battle = create_battle(&state, 1);

    let thrall = UnitKind::Thrall as usize;
    let summoner = UnitKind::Summoner as usize;
    let owner = &battle.players[0];
    assert_eq!(owner.stats.len(), 17);
    assert_eq!(owner.techs.len(), 16);
    assert_eq!(
        owner.stats[thrall],
        effective_stats(UnitKind::Thrall, &STAT_TECHS)
    );
    assert_eq!(
        owner.stats[summoner],
        effective_stats(UnitKind::Summoner, &STAT_TECHS)
    );
    assert_eq!(owner.techs[summoner], tech_levels(&STAT_TECHS));
    assert_eq!(
        *owner.stats_at(UnitKind::Thrall, 2),
        effective_stats_at_level(UnitKind::Thrall, &STAT_TECHS, 2)
    );
    assert_eq!(owner.stats_at(UnitKind::Thrall, 2).max_hp, whole(1_440));
    assert_eq!(owner.stats_at(UnitKind::Summoner, 2).max_hp, whole(2_880));
    // The other player bought nothing: the rows.
    let other = &battle.players[1];
    assert_eq!(other.stats[thrall], effective_stats(UnitKind::Thrall, &[]));
    assert!(other.levelled.is_empty());

    // R21.14: a Summoner starts a battle one tick from its first group.
    assert_eq!(battle.units.len(), 2);
    for unit in &battle.units {
        assert_eq!(unit.kind, UnitKind::Summoner);
        assert_eq!(unit.summon_ticks, 1);
        assert_eq!((unit.summoned, unit.copied), (0, false));
    }
    assert_eq!(battle.units[0].hp, whole(2_880));
    assert_eq!(battle.spawns, [0; 8]);
}

/// R21.16: a player with Necromancy can be given a copy of any unit of the
/// battle at that unit's level, so its header has a row for every kind and
/// level above 1 that any player fields, and for the Thralls of every
/// player's Summoners, all with its own techs; a player without it has rows
/// for its own packs only.
#[test]
fn r21_16_with_necromancy_the_header_has_a_row_for_every_level_in_the_battle() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    let pack = |slot: u8, kind, level: u32, y: i32, counter: u32| PlacedPack {
        kind,
        centre: point(if slot == 0 { 400 } else { 1_040 }, y),
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
        round: 1,
        level,
        xp: 0,
        paid: 300,
    };
    state.players[0].packs = vec![
        pack(0, UnitKind::Summoner, 1, 480, 1),
        pack(0, UnitKind::Sentinel, 3, 900, 2),
    ];
    state.players[1].packs = vec![
        pack(1, UnitKind::Summoner, 2, 480, 1),
        pack(1, UnitKind::Striker, 2, 900, 2),
    ];
    let own = |kind, tech| OwnedTech { kind, tech };
    state.players[0].techs = vec![
        own(UnitKind::Summoner, Tech::Necromancy),
        own(UnitKind::Striker, Tech::HardenedFrame),
    ];
    state.players[1].techs = vec![own(UnitKind::Striker, Tech::HighCaliber)];
    let battle = create_battle(&state, 1);
    let rows = |slot: usize| {
        let levelled = &battle.players[slot].levelled;
        let rows = levelled.iter().map(|row| (row.kind, row.level));
        rows.collect::<Vec<_>>()
    };
    assert_eq!(
        rows(0),
        [
            (UnitKind::Striker, 2),
            (UnitKind::Sentinel, 3),
            (UnitKind::Summoner, 2),
            (UnitKind::Thrall, 2),
        ]
    );
    assert_eq!(
        rows(1),
        [
            (UnitKind::Striker, 2),
            (UnitKind::Summoner, 2),
            (UnitKind::Thrall, 2),
        ]
    );
    // 600 x 2 x 6/5 with its own Hardened Frame; 1,200 for the other.
    let hp = |slot: usize| battle.players[slot].stats_at(UnitKind::Striker, 2).max_hp;
    assert_eq!(
        hp(0),
        effective_stats_at_level(UnitKind::Striker, &[Tech::HardenedFrame], 2).max_hp
    );
    assert!(hp(0) > whole(1_439) && hp(0) <= whole(1_440));
    assert_eq!(hp(1), whole(1_200));
}

/// R21.13: a rule that asks whether a Thrall's owner has a tech for its
/// kind is answered no, whatever the owner bought for the Summoner.
#[test]
fn r21_13_no_tech_is_owned_for_the_thrall() {
    let mut state = thrall_and_striker(100);
    let every = crate::data::techs_for(UnitKind::Summoner);
    give_techs(&mut state, 0, UnitKind::Summoner, every);
    let thrall = of(&state, THRALL);
    for &tech in every {
        assert!(state.has_tech(Slot(0), UnitKind::Summoner, tech));
        assert!(!state.unit_has_tech(&thrall, tech), "{tech:?}");
        assert!(!state.has_tech(Slot(0), UnitKind::Thrall, tech), "{tech:?}");
    }
    assert!(crate::data::techs_for(UnitKind::Thrall).is_empty());
}

// ---- Ranged Spawns ----

/// R21.15: attack range = 140, projectile = bullet, projectile speed = 350,
/// which is 350 / 30 a tick: raw 22,937,600 / 30 = 764,586. Damage, attacks
/// per second and HP stay, and nothing of the Summoner's changes.
#[test]
fn r21_15_ranged_spawns_changes_the_thralls_row_and_nothing_of_the_summoners() {
    let ranged = effective_stats(UnitKind::Thrall, &[Tech::RangedSpawns]);
    let melee = effective_stats(UnitKind::Thrall, &[]);
    assert_eq!(ranged.attack_range, whole(140));
    assert_eq!(ranged.projectile_speed_per_tick, Fx::from_raw(764_586));
    assert_eq!(
        (ranged.max_hp, ranged.damage, ranged.attacks_per_second),
        (whole(600), whole(150), whole(1))
    );
    assert_eq!(
        (ranged.armour, ranged.radius, ranged.move_speed_per_tick),
        (melee.armour, melee.radius, melee.move_speed_per_tick)
    );
    assert_eq!(
        effective_stats(UnitKind::Summoner, &[Tech::RangedSpawns]),
        effective_stats(UnitKind::Summoner, &[])
    );
    // At its place in the purchase order: High-Caliber before or after it.
    for order in [
        [Tech::RangedSpawns, Tech::HighCaliber],
        [Tech::HighCaliber, Tech::RangedSpawns],
    ] {
        let both = effective_stats(UnitKind::Thrall, &order);
        assert_eq!(both.damage, Fx::from_raw(11_304_960));
        assert_eq!(both.attack_range, whole(140));
    }
}

/// AC140: a melee Thrall strikes its blow from 30 and not from farther.
#[test]
fn ac140_a_melee_thrall_strikes_from_30_and_no_farther() {
    let mut state = thrall_and_striker(30);
    assert_eq!(state.projectile_of(&of(&state, THRALL)), None);
    attack(&mut state);
    // 150 damage on a Striker's 600 HP, which has no armour.
    assert_eq!(of(&state, FOE).hp, whole(450));
    assert!(state.projectiles.is_empty());
    assert_eq!(of(&state, THRALL).damage_dealt, raw_of(150));
    // One attack a second: 30 ticks.
    assert_eq!(of(&state, THRALL).cooldown, whole(30));

    let mut beyond = thrall_and_striker(30);
    beyond.units[1].pos.x += RAW_1;
    attack(&mut beyond);
    assert_eq!(of(&beyond, FOE).hp, whole(600));
    assert_eq!(of(&beyond, THRALL).cooldown, whole(0));
}

/// AC140, R21.15: with Ranged Spawns a Thrall shoots a bullet from 140, and
/// not from raw 1 farther: no pass-through, no splash, none of the techs a
/// kind's own shots can have.
#[test]
fn ac140_with_ranged_spawns_a_thrall_shoots_a_bullet_from_140() {
    let mut state = thrall_and_striker(140);
    // Without the tech it is out of reach.
    let mut melee = state.clone();
    attack(&mut melee);
    assert!(melee.projectiles.is_empty());
    assert_eq!(of(&melee, FOE).hp, whole(600));

    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::RangedSpawns]);
    assert_eq!(
        state.projectile_of(&of(&state, THRALL)),
        Some(ProjectileKind::Bullet)
    );
    let mut beyond = state.clone();
    beyond.units[1].pos.x += RAW_1;
    attack(&mut beyond);
    assert!(beyond.projectiles.is_empty());

    attack(&mut state);
    assert_eq!(of(&state, FOE).hp, whole(600));
    assert_eq!(state.projectiles.len(), 1);
    let bullet = &state.projectiles[0];
    assert_eq!(bullet.kind, ProjectileKind::Bullet);
    assert_eq!(bullet.attacker, UnitId(THRALL));
    assert_eq!(bullet.team, TeamId(0));
    assert_eq!(bullet.pos, point(500, 500));
    assert_eq!(bullet.damage, whole(150));
    assert_eq!(bullet.splash_radius, whole(0));
    assert_eq!(bullet.pierce_left, 0);
    assert!(!bullet.armour_pierce && !bullet.slows && !bullet.poisons && !bullet.burns);
    // 350 a second along x.
    assert_eq!(
        bullet.step,
        Vec2 {
            x: Fx::from_raw(764_586),
            y: whole(0)
        }
    );
    assert_eq!(of(&state, THRALL).cooldown, whole(30));
}

/// R21.15 is the owner's tech: another player's Ranged Spawns does nothing
/// for this Thrall.
#[test]
fn r21_15_ranged_spawns_is_the_owners_tech() {
    let mut state = thrall_and_striker(140);
    give_techs(&mut state, 1, UnitKind::Summoner, &[Tech::RangedSpawns]);
    assert_eq!(state.projectile_of(&of(&state, THRALL)), None);
    attack(&mut state);
    assert!(state.projectiles.is_empty());
}

// ---- The Summoner never attacks ----

/// R21.12: the Summoner is never in the list of attackers: with a living
/// target well inside its range of 200 and a cooldown of 0 it attacks
/// nothing, and its cooldown is not used.
#[test]
fn ac140_the_summoner_never_attacks() {
    for distance in [20, 100, 200] {
        let summoner = Unit {
            target: UnitId(FOE),
            ..unit(1, UnitKind::Summoner, point(500, 500))
        };
        let foe = unit(FOE, UnitKind::Striker, point(500 + distance, 500));
        let mut state = battle(Vec::new(), vec![summoner, foe]);
        give_techs(&mut state, 0, UnitKind::Summoner, &STAT_TECHS);

        let mut frame = frame_of(&state);
        make_attacks(&mut state, &mut frame);

        assert!(frame.events.is_empty(), "at {distance}");
        assert!(state.projectiles.is_empty());
        assert_eq!(of(&state, FOE).hp, whole(600));
        assert_eq!(of(&state, 1).cooldown, whole(0));
        assert_eq!(of(&state, 1).damage_dealt, 0);
    }
}

// ---- Where a rule reads a pack's numbers ----

/// AC140, R21.13: a surviving Thrall counts 15 life points; a copy counts as
/// its kind (R21.19), and a unit spawned by Scavenge or by Chaff Bay still
/// counts as Chaff.
#[test]
fn ac140_a_surviving_thrall_counts_15_life_points() {
    let thrall = unit(THRALL, UnitKind::Thrall, point(100, 100));
    assert_eq!(unit_value(&thrall), 15);
    let copy = Unit {
        copied: true,
        ..unit(THRALL + 1, UnitKind::Sentinel, point(200, 100))
    };
    assert_eq!(unit_value(&copy), 100);
    let chaff = unit(THRALL + 2, UnitKind::Chaff, point(300, 100));
    assert_eq!(unit_value(&chaff), 5);

    // The winner's Summoner (300) and two Thralls (15 each): 330.
    let loser = Unit {
        alive: false,
        hp: whole(0),
        ..unit(FOE, UnitKind::Striker, point(500, 900))
    };
    let state = battle(
        Vec::new(),
        vec![
            unit(1, UnitKind::Summoner, point(100, 100)),
            thrall,
            unit(THRALL + 1, UnitKind::Thrall, point(200, 100)),
            loser,
        ],
    );
    let result = round_result(&state);
    assert_eq!(result.outcome, RoundOutcome::Win);
    assert_eq!(result.winner_team, Some(TeamId(0)));
    assert_eq!(
        result.lp_losses,
        vec![
            LpLoss {
                slot: Slot(0),
                loss: 0
            },
            LpLoss {
                slot: Slot(1),
                loss: 330
            },
        ]
    );
}

/// AC140, R21.13: a killed Thrall gives 30 experience x its level, and,
/// being of tier 1, leaves one Chaff to a Chaff with Scavenge.
#[test]
fn ac140_a_killed_thrall_gives_30_experience_a_level_and_one_chaff_to_scavenge() {
    assert_eq!(kill_experience(UnitKind::Thrall, 1), 30);
    assert_eq!(kill_experience(UnitKind::Thrall, 2), 60);
    assert_eq!(kill_experience(UnitKind::Thrall, 3), 90);

    for level in [1u8, 2] {
        let chaff = unit(1, UnitKind::Chaff, point(500, 500));
        let thrall = Unit {
            level,
            ..unit(SLOT_1 | THRALL, UnitKind::Thrall, point(510, 500))
        };
        let mut state = battle(Vec::new(), vec![chaff, thrall]);
        give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Scavenge]);
        count_spawns(&mut state);
        assert_eq!(state.spawns, [0, 1, 0, 0, 0, 0, 0, 0]);

        let mut frame = frame_of(&state);
        let blow = Blow::new(UnitId(SLOT_1 | THRALL), UnitId(1), whole(1_000), false);
        deal_damage(&mut state, &mut frame, blow);
        process_kill_effects(&mut state, &mut frame);

        assert!(!of(&state, SLOT_1 | THRALL).alive);
        assert_eq!(of(&state, 1).kills, 1);
        assert_eq!(of(&state, 1).xp_earned, 30 * u32::from(level));
        // One Chaff for player 0, the first unit spawned for it.
        assert_eq!(state.spawn_count, [1, 0, 0, 0, 0, 0, 0, 0]);
        let new = of(&state, THRALL);
        assert_eq!((new.kind, new.owner), (UnitKind::Chaff, Slot(0)));
        assert!(!new.is_spawn());
        assert_eq!(state.units.len(), 3);
        // The dead Thrall is no living spawn (R21.19).
        assert_eq!(state.spawns, [0; 8]);
    }
}

/// AC140, R21.13: a Thrall's damage, kills and experience count for the
/// pack of its Summoner.
#[test]
fn ac140_a_thralls_kills_and_experience_count_for_its_summoners_pack() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    let pack = |kind: UnitKind, slot: u8, y: i32| PlacedPack {
        kind,
        centre: point(400, y),
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), 1),
        round: 1,
        level: 1,
        xp: 0,
        paid: crate::data::pack(kind).cost,
    };
    state.players[0].packs = vec![pack(UnitKind::Summoner, 0, 480)];
    state.players[1].packs = vec![pack(UnitKind::Sniper, 1, 2_000)];
    let mut battle = create_battle(&state, 1);
    let summoner = of(&battle, 1);
    assert_eq!(summoner.pack_id, PackId(1));

    let mut frame = frame_of(&battle);
    let new = NewSpawn {
        kind: UnitKind::Thrall,
        level: summoner.level,
        near: summoner.pos + point(10, 0),
        copied: false,
    };
    let thrall = create_spawn(&mut battle, &mut frame, &summoner, new).expect("a Thrall");
    assert_eq!(thrall, UnitId(THRALL));
    assert_eq!(of(&battle, THRALL).pack_id, PackId(1));

    // The Thrall kills the Sniper (900 HP at most: 5,000 is enough).
    let blow = Blow::new(UnitId(FOE), thrall, whole(5_000), false);
    let removed = deal_damage(&mut battle, &mut frame, blow);
    let sniper_xp = kill_experience(UnitKind::Sniper, 1);
    assert!(sniper_xp > 0);
    assert_eq!(of(&battle, THRALL).kills, 1);
    assert_eq!(of(&battle, THRALL).xp_earned, sniper_xp);
    assert_eq!(of(&battle, 1).kills, 0);

    record_statistics(&mut state, &battle);

    let totals = state
        .pack_totals
        .iter()
        .find(|totals| totals.pack == PackId(1))
        .expect("the Summoner's pack has totals");
    assert_eq!(totals.last_round.kills, 1);
    assert_eq!(totals.last_round.damage_dealt, i64::from(removed.raw()));
    assert_eq!(state.players[0].packs[0].xp, sniper_xp);
}
