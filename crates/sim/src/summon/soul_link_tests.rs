//! AC143 (SPECS.md rule R21.19): Soul Link. A spawn whose owner has it for
//! the Summoner has its maximum HP, armour and damage x (20 + n) / 20, n
//! being the owner's other living spawns; the header's `spawns` follows
//! each spawn that is created and each that dies, and HP rises and falls
//! with n.

use super::spawns::{NewSpawn, Spawning, create_spawn};
use crate::attack::{Blow, count_down_timers, deal_damage, make_attacks};
use crate::data::{Tech, UnitKind};
use crate::field::build_fields;
use crate::movement::move_units;
use crate::num::{Fx, TeamId, UnitId};
use crate::projectile::process_kill_effects;
use crate::rules::{RoundOutcome, round_result};
use crate::state::{
    BattleState, BattleStatus, LevelledStats, Unit, effective_stats, effective_stats_at_level, step,
};
use crate::testing::{
    SLOT_1, at, battle, battle_of, count_spawns, frame_of, give_techs, of, point, unit,
    unit_on_team, whole,
};

/// The Summoner of player 0.
const SUMMONER: u32 = 1;
/// The first unit spawned for player 0 (R6.19): its first Thrall.
const THRALL: u32 = 0x0080_0001;
/// The copied Sentinel of player 0 in [`linked`].
const COPY: u32 = THRALL + 3;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;

/// 138, a Thrall's damage of 120 x 23/20 (raw 138 x 65,536).
const DAMAGE_23_20: Fx = Fx::from_raw(9_043_968);

/// A Thrall with the spawn ID `id`, at a place of its own.
fn thrall(id: u32) -> Unit {
    let n = (id & 0xFF).cast_signed();
    unit(id, UnitKind::Thrall, point(100 + 30 * n, 300))
}

/// A copy of a Sentinel (R21.16) with the spawn ID `id`.
fn copied_sentinel(id: u32) -> Unit {
    Unit {
        copied: true,
        ..unit(id, UnitKind::Sentinel, point(300, 400))
    }
}

/// AC143's scene: player 0 has Soul Link, a Summoner, three living Thralls
/// and a copied Sentinel; player 1 has a Striker far away. The header's
/// `spawns` is counted from the units.
fn linked() -> BattleState {
    let mut state = battle(
        Vec::new(),
        vec![
            unit(SUMMONER, UnitKind::Summoner, point(200, 200)),
            thrall(THRALL),
            thrall(THRALL + 1),
            thrall(THRALL + 2),
            copied_sentinel(COPY),
            unit(FOE, UnitKind::Striker, point(800, 1_500)),
        ],
    );
    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::SoulLink]);
    count_spawns(&mut state);
    // The four were the first four units spawned for player 0 (R6.19).
    state.spawn_count[0] = 4;
    state
}

/// Kills the unit `id` with a blow of player 1's Striker.
fn kill(state: &mut BattleState, id: u32) {
    let mut frame = frame_of(state);
    let blow = Blow::new(UnitId(id), UnitId(FOE), whole(100_000), true);
    deal_damage(state, &mut frame, blow);
    assert!(!of(state, id).alive);
}

/// A Thrall summoned for the Summoner 1 through the rules.
fn summon(state: &mut BattleState) -> UnitId {
    let summoner = of(state, SUMMONER);
    let new = NewSpawn {
        kind: UnitKind::Thrall,
        level: 1,
        near: summoner.pos + point(40, 0),
        copied: false,
    };
    let mut frame = frame_of(state);
    create_spawn(state, &mut frame, &summoner, new).expect("a Thrall")
}

// ---- AC143 ----

/// AC143: with Soul Link, three living Thralls and a copied Sentinel each
/// have 23/20 of their HP, armour and damage: n is 3 for each of the four.
/// A Thrall: 400 x 23/20 = 460 HP, 120 x 23/20 = 138 damage, armour 0. A
/// Sentinel (2,200 HP, armour 60, 85 damage): 2,530, 69 and 97.75.
#[test]
fn ac143_three_thralls_and_a_copied_sentinel_each_have_23_twentieths() {
    let state = linked();
    assert_eq!(state.spawns, [4, 0, 0, 0, 0, 0, 0, 0]);

    for id in [THRALL, THRALL + 1, THRALL + 2] {
        let unit = of(&state, id);
        assert_eq!(state.soul_link_of(&unit), Some(3));
        let stats = state.stats_of(&unit);
        assert_eq!(stats.max_hp, whole(460));
        assert_eq!(stats.damage, DAMAGE_23_20);
        assert_eq!(stats.armour, whole(0));
    }
    let copy = of(&state, COPY);
    assert_eq!(state.soul_link_of(&copy), Some(3));
    let stats = state.stats_of(&copy);
    assert_eq!(stats.max_hp, whole(2_530));
    assert_eq!(stats.armour, whole(69));
    // 85 x 23/20 = 97.75 = raw 6,406,144.
    assert_eq!(stats.damage, Fx::from_raw(6_406_144));

    // A barrier's HP and radius, speed, range and attack rate are not
    // changed.
    let row = effective_stats(UnitKind::Sentinel, &[]);
    assert_eq!(
        (
            stats.attack_range,
            stats.attacks_per_second,
            stats.move_speed_per_tick,
            stats.radius,
            stats.splash_radius,
            stats.barrier_hp,
            stats.barrier_radius,
        ),
        (
            row.attack_range,
            row.attacks_per_second,
            row.move_speed_per_tick,
            row.radius,
            row.splash_radius,
            row.barrier_hp,
            row.barrier_radius,
        )
    );
}

/// AC143: when one dies the others have 22/20 and no HP above their
/// maximum: a Thrall at 460 comes down to 440, one at 100 stays, and the
/// Sentinel has 2,420 HP and armour 66.
#[test]
fn ac143_when_one_dies_the_others_have_22_twentieths_and_no_hp_above_it() {
    let mut state = linked();
    let set_hp = |state: &mut BattleState, id: u32, hp: i32| {
        let index = at(state, id);
        state.units[index].hp = whole(hp);
    };
    set_hp(&mut state, THRALL, 460);
    set_hp(&mut state, THRALL + 1, 100);
    set_hp(&mut state, COPY, 2_530);

    kill(&mut state, THRALL + 2);

    assert_eq!(state.spawns, [3, 0, 0, 0, 0, 0, 0, 0]);
    let first = of(&state, THRALL);
    assert_eq!(state.soul_link_of(&first), Some(2));
    assert_eq!(state.stats_of(&first).max_hp, whole(440));
    // 120 x 22/20.
    assert_eq!(state.stats_of(&first).damage, whole(132));
    assert_eq!(first.hp, whole(440));
    assert_eq!(of(&state, THRALL + 1).hp, whole(100));
    let copy = of(&state, COPY);
    assert_eq!(state.stats_of(&copy).max_hp, whole(2_420));
    assert_eq!(state.stats_of(&copy).armour, whole(66));
    assert_eq!(copy.hp, whole(2_420));
    // The Summoner is no spawn: nothing of it moved.
    assert_eq!(of(&state, SUMMONER).hp, whole(1_200));

    // And when the copy dies, the two Thralls have 21/20.
    kill(&mut state, COPY);
    assert_eq!(state.spawns, [2, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(of(&state, THRALL).hp, whole(420));
    assert_eq!(of(&state, THRALL + 1).hp, whole(100));
}

/// AC143: another player's spawns change nothing, an enemy's or an ally's,
/// and neither does another player's Soul Link.
#[test]
fn ac143_another_players_spawns_change_nothing() {
    // Slots 0 and 1 on team 0, slot 2 on team 1.
    let theirs = |slot: u32, n: u32| (slot << 24) | (THRALL + n);
    let mut units = vec![
        thrall(THRALL),
        thrall(THRALL + 1),
        unit_on_team(theirs(1, 0), 0, UnitKind::Thrall, point(500, 300)),
        unit_on_team(theirs(1, 1), 0, UnitKind::Thrall, point(530, 300)),
        unit_on_team(theirs(1, 2), 0, UnitKind::Thrall, point(560, 300)),
        unit_on_team(theirs(2, 0), 1, UnitKind::Thrall, point(500, 900)),
    ];
    units.sort_by_key(|unit| unit.id);
    let mut state = battle_of(&[0, 0, 1], Vec::new(), units);
    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::SoulLink]);
    give_techs(&mut state, 2, UnitKind::Summoner, &[Tech::SoulLink]);
    count_spawns(&mut state);
    assert_eq!(state.spawns, [2, 3, 1, 0, 0, 0, 0, 0]);

    // Player 0: one other spawn, its own.
    let mine = of(&state, THRALL);
    assert_eq!(state.soul_link_of(&mine), Some(1));
    assert_eq!(state.stats_of(&mine).max_hp, whole(420));
    // Player 1 has no Soul Link: its three have their row.
    let allys = of(&state, theirs(1, 0));
    assert_eq!(state.soul_link_of(&allys), None);
    assert_eq!(
        state.stats_of(&allys),
        effective_stats(UnitKind::Thrall, &[])
    );
    // Player 2 has it and one spawn: n is 0.
    let enemys = of(&state, theirs(2, 0));
    assert_eq!(state.soul_link_of(&enemys), Some(0));
    assert_eq!(state.stats_of(&enemys).max_hp, whole(400));

    // An ally's Thrall dies: player 0's keep their HP and their count.
    let index = at(&state, THRALL);
    state.units[index].hp = whole(420);
    let mut frame = frame_of(&state);
    let blow = Blow::new(
        UnitId(theirs(1, 1)),
        UnitId(theirs(2, 0)),
        whole(9_000),
        true,
    );
    deal_damage(&mut state, &mut frame, blow);
    assert_eq!(state.spawns, [2, 2, 1, 0, 0, 0, 0, 0]);
    assert_eq!(of(&state, THRALL).hp, whole(420));
    assert_eq!(state.stats_of(&of(&state, THRALL)).max_hp, whole(420));
}

// ---- The count ----

/// R21.19: a spawn is a Thrall or a copy of any kind; a Summoner that was
/// bought, and a unit spawned by Scavenge or by Chaff Bay, is not.
#[test]
fn r21_19_a_spawn_is_a_thrall_or_a_copy() {
    assert!(thrall(THRALL).is_spawn());
    assert!(copied_sentinel(COPY).is_spawn());
    let copied_summoner = Unit {
        copied: true,
        ..unit(COPY, UnitKind::Summoner, point(100, 100))
    };
    assert!(copied_summoner.is_spawn());
    assert!(!unit(SUMMONER, UnitKind::Summoner, point(100, 100)).is_spawn());
    // A Chaff with a spawn ID, as Scavenge and Chaff Bay make them.
    assert!(!unit(THRALL, UnitKind::Chaff, point(100, 100)).is_spawn());
    assert!(!unit(2, UnitKind::Sentinel, point(100, 100)).is_spawn());
}

/// R21.19: `spawns` is raised when a spawn is created and lowered when one
/// dies, with or without Soul Link; the death of a unit that is no spawn
/// lowers nothing.
#[test]
fn r21_19_spawns_follows_each_spawn_created_and_each_that_dies() {
    let mut state = battle(
        Vec::new(),
        vec![
            unit(SUMMONER, UnitKind::Summoner, point(200, 200)),
            unit(2, UnitKind::Chaff, point(300, 200)),
            unit(FOE, UnitKind::Striker, point(800, 1_500)),
        ],
    );
    assert_eq!(state.spawns, [0; 8]);
    let first = summon(&mut state);
    let second = summon(&mut state);
    assert_eq!((first, second), (UnitId(THRALL), UnitId(THRALL + 1)));
    assert_eq!(state.spawns, [2, 0, 0, 0, 0, 0, 0, 0]);
    // No Soul Link: the rows, and full HP of 400.
    assert_eq!(state.soul_link_of(&of(&state, THRALL)), None);
    assert_eq!(of(&state, THRALL).hp, whole(400));
    assert_eq!(of(&state, THRALL + 1).hp, whole(400));

    kill(&mut state, 2);
    assert_eq!(state.spawns, [2, 0, 0, 0, 0, 0, 0, 0]);
    kill(&mut state, SUMMONER);
    assert_eq!(state.spawns, [2, 0, 0, 0, 0, 0, 0, 0]);
    kill(&mut state, THRALL);
    assert_eq!(state.spawns, [1, 0, 0, 0, 0, 0, 0, 0]);
    // A blow on the dead does nothing more.
    let mut frame = frame_of(&state);
    let again = Blow::new(UnitId(THRALL), UnitId(FOE), whole(500), true);
    deal_damage(&mut state, &mut frame, again);
    assert_eq!(state.spawns, [1, 0, 0, 0, 0, 0, 0, 0]);
    kill(&mut state, THRALL + 1);
    assert_eq!(state.spawns, [0; 8]);
}

// ---- HP rises and falls with n ----

/// R21.19: a new spawn is created with full HP at the count that includes
/// it, and when n rises by one each other spawn's HP rises by what its
/// maximum HP rose by: 20 for a Thrall.
#[test]
fn r21_19_hp_rises_with_each_spawn_that_is_created() {
    let mut state = battle(
        Vec::new(),
        vec![
            unit(SUMMONER, UnitKind::Summoner, point(200, 200)),
            unit(FOE, UnitKind::Striker, point(800, 1_500)),
        ],
    );
    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::SoulLink]);

    // The first has no other: n = 0.
    summon(&mut state);
    assert_eq!(of(&state, THRALL).hp, whole(400));

    // The second is created at 21/20, and the first rises by 20.
    summon(&mut state);
    assert_eq!(of(&state, THRALL + 1).hp, whole(420));
    assert_eq!(of(&state, THRALL).hp, whole(420));

    // A wounded one rises by the same 20, not to its maximum.
    let index = at(&state, THRALL);
    state.units[index].hp = whole(100);
    summon(&mut state);
    assert_eq!(of(&state, THRALL + 2).hp, whole(440));
    assert_eq!(of(&state, THRALL + 1).hp, whole(440));
    assert_eq!(of(&state, THRALL).hp, whole(120));
    assert_eq!(state.spawns, [3, 0, 0, 0, 0, 0, 0, 0]);

    // A copy counts and gains: a copied Sentinel is created at 23/20 of
    // 2,200, and the Thralls rise again.
    let summoner = of(&state, SUMMONER);
    let copy = NewSpawn {
        kind: UnitKind::Sentinel,
        level: 1,
        near: point(400, 400),
        copied: true,
    };
    let mut frame = frame_of(&state);
    let id = create_spawn(&mut state, &mut frame, &summoner, copy).expect("a copy");
    assert_eq!(id, UnitId(COPY));
    assert!(of(&state, COPY).copied);
    assert_eq!(of(&state, COPY).hp, whole(2_530));
    assert_eq!(of(&state, THRALL + 2).hp, whole(460));
    assert_eq!(of(&state, THRALL).hp, whole(140));
    // The Summoner, no spawn, gained nothing.
    assert_eq!(of(&state, SUMMONER).hp, whole(1_200));
}

/// R21.19: when n falls, HP is brought down to the new maximum only if it
/// is above it; a dead spawn's HP stays 0.
#[test]
fn r21_19_hp_falls_only_to_the_new_maximum() {
    let mut state = linked();
    for (id, hp) in [(THRALL, 460), (THRALL + 1, 441), (COPY, 2_000)] {
        let index = at(&state, id);
        state.units[index].hp = whole(hp);
    }
    kill(&mut state, THRALL + 2);
    assert_eq!(of(&state, THRALL).hp, whole(440));
    assert_eq!(of(&state, THRALL + 1).hp, whole(440));
    assert_eq!(of(&state, COPY).hp, whole(2_000));
    assert_eq!(of(&state, THRALL + 2).hp, whole(0));
}

/// R21.19: without Soul Link nothing moves with the count.
#[test]
fn r21_19_without_the_tech_no_stat_and_no_hp_moves() {
    let mut state = linked();
    give_techs(&mut state, 0, UnitKind::Summoner, &[]);
    let thrall = of(&state, THRALL);
    assert_eq!(state.soul_link_of(&thrall), None);
    assert_eq!(
        state.stats_of(&thrall),
        effective_stats(UnitKind::Thrall, &[])
    );
    assert_eq!(
        state.stats_of(&of(&state, COPY)),
        effective_stats(UnitKind::Sentinel, &[])
    );
    summon(&mut state);
    kill(&mut state, THRALL + 1);
    assert_eq!(of(&state, THRALL).hp, whole(400));
    assert_eq!(of(&state, COPY).hp, whole(2_200));
}

/// R21.19: there is no upper limit: twelve living spawns have + 55% each,
/// and a copied Sentinel beside eleven Thralls has 3,410 HP and armour 93.
#[test]
fn r21_19_a_copied_sentinel_beside_eleven_thralls_has_3410_hp_and_armour_93() {
    let mut units = vec![unit(SUMMONER, UnitKind::Summoner, point(200, 200))];
    units.extend((0..11).map(|n| thrall(THRALL + n)));
    units.push(copied_sentinel(THRALL + 11));
    let mut state = battle(Vec::new(), units);
    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::SoulLink]);
    count_spawns(&mut state);
    assert_eq!(state.spawns[0], 12);

    let copy = of(&state, THRALL + 11);
    assert_eq!(state.soul_link_of(&copy), Some(11));
    assert_eq!(state.stats_of(&copy).max_hp, whole(3_410));
    assert_eq!(state.stats_of(&copy).armour, whole(93));
    // 400 x 31/20.
    assert_eq!(state.stats_of(&of(&state, THRALL)).max_hp, whole(620));
}

/// R21.19: the link is on the stats of R17.7, the owner's techs and the
/// unit's level included: with Armour and Hardened Frame a Thrall has 480
/// HP and armour 30, and with three others 552 and 34.5.
#[test]
fn r21_19_the_link_is_on_the_stats_with_techs_and_level() {
    let mut state = linked();
    give_techs(
        &mut state,
        0,
        UnitKind::Summoner,
        &[Tech::SoulLink, Tech::ArmourBoost, Tech::HardenedFrame],
    );
    let stats = state.stats_of(&of(&state, THRALL));
    assert_eq!(stats.max_hp, whole(552));
    assert_eq!(stats.armour, Fx::from_raw(34 * 65_536 + 32_768));
    // The Summoner's own stats have its techs and no link.
    let summoner = state.stats_of(&of(&state, SUMMONER));
    assert_eq!(summoner.max_hp, whole(1_440));
    assert_eq!(summoner.armour, whole(30));
}

// ---- Many spawns at once ----

/// A battle for [`a_batch_leaves_the_battle_as_one_spawn_at_a_time_does`]:
/// players 0 and 1 each with a Summoner, units of pack IDs and spawns among
/// them: a full Thrall, a wounded one, a level 2 one, a dead one, a copied
/// Sentinel, a copied Berserker that is reviving, and a Chaff with a spawn
/// ID, which is no spawn. Player 0 has Soul Link, and player 1 too if
/// `both`.
fn crowd(both: bool) -> BattleState {
    let techs = [Tech::SoulLink, Tech::HardenedFrame];
    let mut units = Vec::new();
    for slot in [0u32, 1] {
        let id = |n: u32| (slot << 24) | n;
        let spawn = |n: u32| (slot << 24) | (THRALL + n);
        let place = |n: u32| point(100 + 40 * n.cast_signed(), 300 + 600 * slot.cast_signed());
        let on = |id: u32, kind, n| unit_on_team(id, slot as u8, kind, place(n));
        units.push(on(id(1), UnitKind::Summoner, 0));
        units.push(on(id(2), UnitKind::Striker, 1));
        units.push(on(spawn(0), UnitKind::Thrall, 2));
        units.push(Unit {
            hp: whole(77),
            ..on(spawn(1), UnitKind::Thrall, 3)
        });
        units.push(Unit {
            level: 2,
            ..on(spawn(2), UnitKind::Thrall, 4)
        });
        units.push(Unit {
            alive: false,
            hp: whole(0),
            ..on(spawn(3), UnitKind::Thrall, 5)
        });
        units.push(Unit {
            copied: true,
            ..on(spawn(4), UnitKind::Sentinel, 6)
        });
        units.push(Unit {
            copied: true,
            hp: whole(5),
            revive_ticks: 30,
            ..on(spawn(5), UnitKind::Berserker, 7)
        });
        units.push(on(spawn(6), UnitKind::Chaff, 8));
    }
    units.sort_by_key(|unit| unit.id);
    let mut state = battle(Vec::new(), units);
    for slot in 0..=u8::from(both) {
        give_techs(&mut state, slot, UnitKind::Summoner, &techs);
    }
    for player in &mut state.players {
        player.levelled = vec![LevelledStats {
            kind: UnitKind::Thrall,
            level: 2,
            stats: effective_stats_at_level(UnitKind::Thrall, &techs, 2),
        }];
    }
    count_spawns(&mut state);
    state.spawn_count = [7, 7, 0, 0, 0, 0, 0, 0];
    // Full HP at the count for the units written at their row's.
    for index in 0..state.units.len() {
        let unit = &state.units[index];
        if unit.alive && unit.is_spawn() && unit.hp == effective_stats(unit.kind, &[]).max_hp {
            state.units[index].hp = state.stats_of(unit).max_hp;
        }
    }
    state
}

/// R21.14 and R21.19: spawns created together ([`Spawning`]) leave the
/// battle, the events and the unit order exactly as creating them one at a
/// time does: each new one at full HP at its count and raised by those
/// after it, each older one raised by all, a reviving one at its rise
/// (A240); with and without Soul Link, for one owner after another as the Summoners
/// summon, and for owners in turn, where the new IDs do not rise.
#[test]
fn a_batch_leaves_the_battle_as_one_spawn_at_a_time_does() {
    let thrall = |level: u8, x: i32| NewSpawn {
        kind: UnitKind::Thrall,
        level,
        near: point(x, 700),
        copied: false,
    };
    let sentinel = NewSpawn {
        kind: UnitKind::Sentinel,
        level: 1,
        near: point(5, 5),
        copied: true,
    };
    let summoner_0 = 1;
    let summoner_1 = SLOT_1 | 1;
    // Rising IDs: every spawn of player 0, then player 1's.
    let in_id_order = vec![
        (summoner_0, thrall(1, 100)),
        (summoner_0, thrall(1, 110)),
        (summoner_0, thrall(2, 120)),
        (summoner_0, sentinel),
        (summoner_0, thrall(1, 130)),
        (summoner_1, thrall(1, 500)),
        (summoner_1, thrall(2, 510)),
        (summoner_1, sentinel),
    ];
    // The owners in turn: the IDs do not rise.
    let in_turn = vec![
        (summoner_1, thrall(1, 500)),
        (summoner_0, thrall(1, 100)),
        (summoner_1, sentinel),
        (summoner_0, thrall(2, 120)),
    ];
    let one = vec![(summoner_0, thrall(1, 100))];
    for both in [false, true] {
        for new in [&in_id_order, &in_turn, &one, &Vec::new()] {
            let mut one_by_one = crowd(both);
            let mut frame_a = frame_of(&one_by_one);
            let mut ids_a = Vec::new();
            for &(parent, spawn) in new {
                let parent = of(&one_by_one, parent);
                ids_a.push(create_spawn(&mut one_by_one, &mut frame_a, &parent, spawn));
            }

            let mut together = crowd(both);
            let mut frame_b = frame_of(&together);
            let mut ids_b = Vec::new();
            let mut spawning = Spawning::begin(&together);
            for &(parent, spawn) in new {
                let parent = of(&together, parent);
                ids_b.push(spawning.add(&mut together, &mut frame_b, &parent, spawn));
            }
            // Until the end the list is as it was.
            assert_eq!(together.units.len(), 18);
            spawning.finish(&mut together);

            assert_eq!(ids_a, ids_b);
            assert!(ids_a.iter().all(Option::is_some));
            assert_eq!(frame_a.events, frame_b.events);
            assert_eq!(one_by_one.units, together.units, "both {both}, {new:?}");
            assert!(one_by_one == together);
            assert!(together.units.is_sorted_by_key(|unit| unit.id));
            assert_eq!(together.units.len(), 18 + new.len());
        }
    }

    // What the batch must not lose: with Soul Link the old spawns rose, and
    // the reviving one follows its rise at the new maximum HP (A240).
    let before = crowd(true);
    let mut after = crowd(true);
    let mut frame = frame_of(&after);
    let mut spawning = Spawning::begin(&after);
    for &(parent, spawn) in &in_id_order {
        let parent = of(&after, parent);
        spawning.add(&mut after, &mut frame, &parent, spawn);
    }
    spawning.finish(&mut after);
    // Player 0 had five living spawns, the reviving one among them, and
    // has ten: a Thrall with Hardened Frame, 480 HP, went from 24/20 to
    // 29/20, the wounded one by the same 120, and the new level 1 Thralls
    // have 480 x 29/20 = 696. The reviving Berserker, 1,000 HP, is 30 of
    // its 60 ticks into its rise: 1,000 x 29/20 = 1,450, x 3/10 = 435,
    // x 30/60 = 217.5.
    assert_eq!((before.spawns[0], after.spawns[0]), (5, 10));
    assert_eq!(of(&before, THRALL).hp, whole(576));
    assert_eq!(of(&after, THRALL).hp, whole(696));
    assert_eq!(of(&after, THRALL + 1).hp, whole(77 + 120));
    assert_eq!(of(&after, THRALL + 5).hp, whole(435).ratio(1, 2));
    assert_eq!(of(&after, THRALL + 7).hp, whole(696));
    assert_eq!(of(&after, THRALL + 11).hp, whole(696));
    // The Chaff with a spawn ID is no spawn, and a dead Thrall stays dead.
    assert_eq!(of(&after, THRALL + 6).hp, of(&before, THRALL + 6).hp);
    assert_eq!(of(&after, THRALL + 3).hp, whole(0));
}

// ---- Where the rules read them ----

/// R21.19: the damage of R8.11 is the linked one: a Thrall with three other
/// spawns strikes for 138, and shoots a bullet of 138 with Ranged
/// Spawns.
#[test]
fn r21_19_a_linked_thrall_strikes_and_shoots_with_its_linked_damage() {
    let scene = |distance: i32, techs: &[Tech]| {
        let mut state = linked();
        let index = at(&state, THRALL);
        state.units[index].pos = point(500, 500);
        state.units[index].target = UnitId(FOE);
        let index = at(&state, FOE);
        state.units[index].pos = point(500 + distance, 500);
        give_techs(&mut state, 0, UnitKind::Summoner, techs);
        state
    };

    let mut melee = scene(30, &[Tech::SoulLink]);
    let mut frame = frame_of(&melee);
    make_attacks(&mut melee, &mut frame);
    assert_eq!(of(&melee, FOE).hp, whole(600) - DAMAGE_23_20);

    let mut ranged = scene(140, &[Tech::SoulLink, Tech::RangedSpawns]);
    let mut frame = frame_of(&ranged);
    make_attacks(&mut ranged, &mut frame);
    assert_eq!(ranged.projectiles.len(), 1);
    assert_eq!(ranged.projectiles[0].damage, DAMAGE_23_20);
}

/// R21.19: the armour of R8.12 is the linked one: a blow of 100 on the
/// copied Sentinel, whose armour is 69 with three other spawns, removes 31.
#[test]
fn r21_19_a_linked_copy_takes_blows_on_its_linked_armour() {
    let mut state = linked();
    let mut frame = frame_of(&state);
    let blow = Blow::new(UnitId(COPY), UnitId(FOE), whole(100), false);
    assert_eq!(deal_damage(&mut state, &mut frame, blow), whole(31));

    // After a Thrall dies its armour is 66: the same blow removes 34.
    kill(&mut state, THRALL);
    let mut frame = frame_of(&state);
    assert_eq!(deal_damage(&mut state, &mut frame, blow), whole(34));
}

/// R21.19: Chaff Bay reads the linked maximum HP: a copied Sentinel that
/// falls beside eleven living Thralls had 3,410 HP, so 3,410 x 5 / 2,200 =
/// 7.75 gives seven Chaff; without Soul Link it gives five.
#[test]
fn r21_19_chaff_bay_counts_a_linked_copys_maximum_hp() {
    for (techs, chaff) in [(&[Tech::SoulLink][..], 7usize), (&[], 5)] {
        let mut units: Vec<Unit> = (0..11).map(|n| thrall(THRALL + n)).collect();
        units.push(copied_sentinel(THRALL + 11));
        units.push(unit(FOE, UnitKind::Striker, point(800, 1_500)));
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Summoner, techs);
        give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
        count_spawns(&mut state);
        state.spawn_count[0] = 12;

        let mut frame = frame_of(&state);
        let blow = Blow::new(UnitId(THRALL + 11), UnitId(FOE), whole(100_000), true);
        deal_damage(&mut state, &mut frame, blow);
        process_kill_effects(&mut state, &mut frame);

        let new = state.units.iter().filter(|u| u.kind == UnitKind::Chaff);
        assert_eq!(new.count(), chaff);
        // The Chaff are no spawns: eleven Thralls are left to count.
        assert_eq!(state.spawns[0], 11);
        assert_eq!(state.spawn_count[0], 12 + u32::try_from(chaff).unwrap());
        assert!(state.units.is_sorted_by_key(|unit| unit.id));
    }
}

// ---- Where the link meets the techs of package 73 ----

/// R21.19: "A Berserker copy that falls under Undying is still a living
/// spawn": the fall leaves the count and the others' HP as they are, its HP
/// rises to 3/10 of its linked maximum, and its death lowers the count.
#[test]
fn r21_19_a_copy_that_falls_under_undying_is_still_a_living_spawn() {
    let mut state = linked();
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Undying]);
    let berserker = THRALL + 4;
    state.units.insert(
        5,
        Unit {
            copied: true,
            ..unit(berserker, UnitKind::Berserker, point(600, 400))
        },
    );
    count_spawns(&mut state);
    state.spawn_count[0] = 5;
    assert_eq!(state.spawns[0], 5);
    let linked_hp = state.stats_of(&of(&state, THRALL)).max_hp;
    state.unit_mut(UnitId(THRALL)).unwrap().hp = linked_hp;
    let max_hp = state.stats_of(&of(&state, berserker)).max_hp;
    let base = effective_stats(UnitKind::Berserker, &[Tech::Undying]).max_hp;
    assert_eq!(max_hp, base.ratio(24, 20));

    let blow = Blow::new(UnitId(berserker), UnitId(FOE), whole(100_000), true);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, blow);
    assert!(of(&state, berserker).alive);
    assert!(of(&state, berserker).is_reviving());
    assert_eq!(state.spawns[0], 5);
    assert_eq!(of(&state, THRALL).hp, linked_hp);

    // A240: while it revives its HP is that of its rise at its maximum HP of
    // the moment. In the tick it fell that is 0 at any maximum.
    assert_eq!(of(&state, berserker).hp, whole(0));
    summon(&mut state);
    assert_eq!(state.spawns[0], 6);
    assert!(of(&state, THRALL).hp > linked_hp);
    assert_eq!(of(&state, berserker).hp, whole(0));
    kill(&mut state, THRALL + 5);
    assert_eq!(of(&state, THRALL).hp, linked_hp);

    // Halfway, with 24/20 of 1,000 HP: 1,200 x 3/10 x 1/2 = 180. A sixth
    // spawn makes it 1,250 and 187.5 at once, and its death 180 again.
    for _ in 0..30 {
        let mut frame = frame_of(&state);
        count_down_timers(&mut state, &mut frame);
    }
    assert_eq!(base, whole(1_000));
    assert_eq!(of(&state, berserker).hp, whole(180));
    summon(&mut state);
    assert_eq!(state.spawns[0], 6);
    assert_eq!(of(&state, berserker).hp, whole(375).ratio(1, 2));
    kill(&mut state, THRALL + 6);
    assert_eq!(state.spawns[0], 5);
    assert_eq!(of(&state, berserker).hp, whole(180));

    for _ in 0..30 {
        let mut frame = frame_of(&state);
        count_down_timers(&mut state, &mut frame);
    }
    assert!(!of(&state, berserker).is_reviving());
    assert_eq!(of(&state, berserker).hp, max_hp.ratio(3, 10));

    kill(&mut state, berserker);
    assert_eq!(state.spawns[0], 4);
    let now = state.stats_of(&of(&state, THRALL)).max_hp;
    assert!(now < linked_hp);
    assert_eq!(of(&state, THRALL).hp, now);
}

/// R21.19 and R17.21: a Thrall that dies by a blow without credit, as the
/// fire of its own side's ground deals it, lowers the count too.
#[test]
fn r21_19_a_death_without_credit_lowers_the_count() {
    let mut state = linked();
    let mut frame = frame_of(&state);
    let fire = Blow {
        credited: false,
        ..Blow::new(UnitId(THRALL), UnitId(SUMMONER), whole(100_000), true)
    };
    deal_damage(&mut state, &mut frame, fire);
    assert!(!of(&state, THRALL).alive);
    assert_eq!(state.spawns[0], 3);
    assert_eq!(of(&state, SUMMONER).kills, 0);
}

// ---- Every reader of the maximum HP reads the linked one ----

/// [`linked`] with the copy a full-strength `kind` whose owner has `techs`
/// for it: with three other spawns its stats are x 23/20.
fn linked_copy(kind: UnitKind, techs: &[Tech]) -> BattleState {
    let mut state = linked();
    give_techs(&mut state, 0, kind, techs);
    let index = at(&state, COPY);
    let mut copy = Unit {
        copied: true,
        ..unit(COPY, kind, point(300, 400))
    };
    copy.hp = state.stats_of(&copy).max_hp;
    state.units[index] = copy;
    state
}

/// A blow of `amount` on the copy that ignores armour.
fn wound(state: &mut BattleState, amount: i32) {
    let mut frame = frame_of(state);
    let blow = Blow::new(UnitId(COPY), UnitId(FOE), whole(amount), true);
    deal_damage(state, &mut frame, blow);
}

/// R21.3 and R21.19: a linked Berserker copy has 1,150 HP and makes its
/// Final Stand at 345, not at the 300 of its row.
#[test]
fn r21_19_final_stand_is_at_a_share_of_the_linked_maximum_hp() {
    let mut state = linked_copy(UnitKind::Berserker, &[Tech::FinalStand]);
    wound(&mut state, 804);
    assert_eq!(of(&state, COPY).hp, whole(346));
    assert!(!of(&state, COPY).is_intangible());
    wound(&mut state, 1);
    assert!(of(&state, COPY).is_intangible());
}

/// R21.3 and R21.19: a linked Bruiser copy has 1,725 HP and bulks up at
/// 862.5, not at the 750 of its row.
#[test]
fn r21_19_bulk_up_is_at_a_share_of_the_linked_maximum_hp() {
    let mut state = linked_copy(UnitKind::Bruiser, &[Tech::BulkUp]);
    wound(&mut state, 862);
    assert_eq!(of(&state, COPY).hp, whole(863));
    assert!(!of(&state, COPY).is_bulked_up());
    wound(&mut state, 1);
    assert!(of(&state, COPY).is_bulked_up());
}

/// R8.11 and R21.19: a stack of poison takes 1/100 of the linked maximum
/// HP: 25.3 from a copied Sentinel of 2,530 HP, not 22.
#[test]
fn r21_19_poison_takes_a_share_of_the_linked_maximum_hp() {
    let mut state = linked_copy(UnitKind::Sentinel, &[]);
    let index = at(&state, COPY);
    assert_eq!(state.units[index].hp, whole(2_530));
    state.units[index].poison_stacks = 1;
    state.units[index].poison_ticks = 16;
    state.units[index].poison_by = UnitId(FOE);
    let mut frame = frame_of(&state);
    count_down_timers(&mut state, &mut frame);
    let taken = whole(2_530) - of(&state, COPY).hp;
    // 25.3 x 65,536 = 1,658,060.8.
    assert!((1_658_060..=1_658_061).contains(&taken.raw()), "{taken:?}");
}

/// R8.11 and R21.19: rage and Lifesteal read the linked maximum HP. A
/// linked Berserker copy at 500 of 1,150 HP strikes for 155.25 and heals
/// 155.25 x 3/10 x 650/1,150 = 26.3; with the 1,000 HP of its row it would
/// be 23.3. Its next blow comes after 30 / (3/4 x 4,250/2,300) = 21.7
/// ticks, not 22.9.
#[test]
fn r21_19_rage_and_lifesteal_read_the_linked_maximum_hp() {
    let mut state = linked_copy(UnitKind::Berserker, &[Tech::Lifesteal]);
    let index = at(&state, COPY);
    state.units[index].hp = whole(500);
    state.units[index].target = UnitId(FOE);
    state.units[index].pos = point(500, 500);
    let foe = at(&state, FOE);
    state.units[foe].pos = point(540, 500);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);

    assert_eq!(
        of(&state, FOE).hp,
        whole(600) - whole(135).ratio(23, 20),
        "the blow"
    );
    let healed = of(&state, COPY).hp - whole(500);
    assert!(healed > whole(26) && healed < whole(27), "{healed:?}");
    let wait = of(&state, COPY).cooldown;
    assert!(wait > whole(21) && wait < whole(22), "{wait:?}");
}

/// R8.4 and R21.19: Unstoppable's half is that of the linked maximum HP: a
/// linked Berserker copy at 574 of 1,150 HP is under it and one at 575 is
/// not, though both are above the half of its row.
#[test]
fn r21_19_unstoppable_is_below_half_of_the_linked_maximum_hp() {
    let moved = |hp: i32| {
        let mut state = linked_copy(UnitKind::Berserker, &[Tech::Unstoppable]);
        let index = at(&state, COPY);
        state.units[index].hp = whole(hp);
        state.units[index].target = UnitId(FOE);
        state.units[index].pos = point(500, 900);
        let foe = at(&state, FOE);
        state.units[foe].pos = point(700, 900);
        build_fields(&mut state);
        let mut frame = frame_of(&state);
        move_units(&mut state, &mut frame);
        of(&state, COPY).pos.x - whole(500)
    };
    assert!(moved(574) > moved(575), "{:?} {:?}", moved(574), moved(575));
}

// ---- Levels, several deaths, and the end of a battle ----

/// R21.19: the link comes after level and techs: a level 2 Thrall with
/// Armour and Hardened Frame has 400 x 2 x 6/5 = 960 HP and armour 30,
/// and with three others 1,104 and 34.5.
#[test]
fn r21_19_the_link_comes_after_a_level_2_thralls_level_and_techs() {
    let techs = [Tech::SoulLink, Tech::ArmourBoost, Tech::HardenedFrame];
    let mut state = linked();
    give_techs(&mut state, 0, UnitKind::Summoner, &techs);
    state.players[0].levelled = vec![LevelledStats {
        kind: UnitKind::Thrall,
        level: 2,
        stats: effective_stats_at_level(UnitKind::Thrall, &techs, 2),
    }];
    let index = at(&state, THRALL);
    state.units[index].level = 2;
    let stats = state.stats_of(&of(&state, THRALL));
    assert_eq!(stats.max_hp, whole(1_104));
    assert_eq!(stats.armour, Fx::from_raw(34 * 65_536 + 32_768));
}

/// R21.19 in step 8: the Death Throes of an enemy Berserker kill two linked
/// Thralls in one tick; the count falls by two and the two spawns left are
/// brought down to 21/20.
#[test]
fn r21_19_two_spawns_that_die_in_step_8_of_one_tick_both_leave_the_count() {
    let mut state = linked();
    for id in [THRALL, THRALL + 1, THRALL + 2, COPY] {
        let index = at(&state, id);
        state.units[index].hp = state.stats_of(&state.units[index]).max_hp;
    }
    let foe = at(&state, FOE);
    state.units[foe] = unit(FOE, UnitKind::Berserker, point(500, 900));
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
    for (id, x) in [(THRALL, 480), (THRALL + 1, 520)] {
        let index = at(&state, id);
        state.units[index].pos = point(x, 900);
        state.units[index].hp = whole(100);
    }
    let mut frame = frame_of(&state);
    let blow = Blow::new(UnitId(FOE), UnitId(SUMMONER), whole(100_000), true);
    deal_damage(&mut state, &mut frame, blow);
    assert_eq!(state.spawns[0], 4);
    process_kill_effects(&mut state, &mut frame);

    assert!(!of(&state, THRALL).alive && !of(&state, THRALL + 1).alive);
    assert_eq!(state.spawns[0], 2);
    assert_eq!(of(&state, THRALL + 2).hp, whole(420));
    assert_eq!(of(&state, COPY).hp, whole(2_310));
}

/// R8.15, R8.16 and R21.12: a side whose only survivor is a Summoner, which
/// cannot attack, still wins when the last enemy dies, and takes 300. The
/// enemy dies in step 4 of the first tick: a Summoner whose group is not
/// due in that tick is alone, and one as it is created summons its first
/// group at the end of step 8, before the end is tested (section 6.6), so
/// its four Thralls take 15 each as well (R21.13).
#[test]
fn r21_12_a_lone_summoner_wins_when_the_last_enemy_dies() {
    for (summon_ticks, units, loss) in [(100, 2, 300), (1, 6, 360)] {
        let foe = Unit {
            hp: whole(1),
            poison_stacks: 1,
            poison_ticks: 16,
            poison_by: UnitId(SUMMONER),
            ..unit(FOE, UnitKind::Striker, point(800, 1_500))
        };
        let summoner = Unit {
            summon_ticks,
            ..unit(SUMMONER, UnitKind::Summoner, point(200, 200))
        };
        let mut state = battle(Vec::new(), vec![summoner, foe]);
        build_fields(&mut state);
        let mut frame = frame_of(&state);
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);
        assert_eq!(state.units.len(), units);
        let result = round_result(&state);
        assert_eq!(result.outcome, RoundOutcome::Win);
        assert_eq!(result.winner_team, Some(TeamId(0)));
        assert_eq!(result.lp_losses[1].loss, loss);
    }
}
