//! AC140, the summoning (SPECS.md rule R21.14): when a Summoner summons
//! its groups of four Thralls, where each Thrall appears, what it is created
//! with, the spawn IDs, and the Summoners that do not summon.

use super::thralls::summon_thralls;
use crate::data::{Tech, UnitKind, chaff_bay_offset, rule_constants};
use crate::field::build_fields;
use crate::num::{PackId, Slot, TeamId, UnitId, Vec2};
use crate::state::{
    BattleEvent, BattleState, LevelledStats, Unit, confine_position, effective_stats_at_level, step,
};
use crate::testing::{
    SLOT_1, at, battle, battle_of, frame_of, give_techs, of, point, unit, wall, whole,
};

/// The Summoner of player 0, from the pack 7.
const SUMMONER: u32 = 9;
/// Its pack.
const PACK: u32 = 7;
/// The counter of the first unit spawned for a player (R6.19).
const SPAWN_1: u32 = 0x0080_0001;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;

/// A Summoner of player 0 from the pack 7 at `pos`.
fn summoner_at(pos: Vec2) -> Unit {
    Unit {
        pack_id: PackId(PACK),
        ..unit(SUMMONER, UnitKind::Summoner, pos)
    }
}

/// A battle of player 0 alone, with one Summoner at (480, 800): nothing to
/// walk to, so it stands.
fn lone_summoner() -> BattleState {
    let mut state = battle_of(&[0], Vec::new(), vec![summoner_at(point(480, 800))]);
    build_fields(&mut state);
    state
}

/// Runs `ticks` whole ticks, whatever the battle's status, and returns each
/// `Spawned` event with the tick T it was produced in.
fn spawned_in(state: &mut BattleState, ticks: u32) -> Vec<(u32, UnitId, Vec2)> {
    let mut frame = frame_of(state);
    let mut seen = Vec::new();
    for _ in 0..ticks {
        let tick = state.tick;
        step(state, &mut frame);
        for event in &frame.events {
            if let BattleEvent::Spawned { unit, pos } = event {
                seen.push((tick, *unit, *pos));
            }
        }
    }
    seen
}

/// The end of step 8 alone.
fn summon(state: &mut BattleState) -> Vec<BattleEvent> {
    let mut frame = frame_of(state);
    summon_thralls(state, &mut frame);
    frame.events
}

/// The Summoner 9 is one tick from its next group, having summoned
/// `summoned` Thralls so far.
fn about_to_summon(state: &mut BattleState, summoned: u16) {
    let index = at(state, SUMMONER);
    state.units[index].summon_ticks = 1;
    state.units[index].summoned = summoned;
}

// ---- When ----

/// AC140: a Summoner alone summons a group of four Thralls at the end of
/// the battle's first tick (T = 0), of its 301st and each 300 after, the
/// n-th Thrall at its position plus offset n of the Chaff Bay table. (A
/// Thrall that appears inside the Summoner's circle is pushed apart from it
/// by R8.4 in the ticks after, so the position is the Summoner's of that
/// tick.)
#[test]
fn ac140_a_lone_summoner_summons_four_in_the_first_tick_and_each_300_after() {
    let mut state = lone_summoner();
    let mut frame = frame_of(&state);
    let mut seen = Vec::new();
    for tick in 0..1_000 {
        assert_eq!(state.tick, tick);
        step(&mut state, &mut frame);
        for event in &frame.events {
            let BattleEvent::Spawned { unit, pos } = event else {
                panic!("a lone Summoner's battle has no other event: {event:?}");
            };
            let number = u32::try_from(seen.len()).unwrap() + 1;
            assert_eq!(
                *pos,
                of(&state, SUMMONER).pos + chaff_bay_offset(number),
                "Thrall {number}"
            );
            assert_eq!(of(&state, unit.0).pos, *pos);
            seen.push((tick, *unit));
        }
        if tick == 0 {
            // Before its first group the Summoner has stood still, and the
            // first offset of the table is 10 to the right.
            assert_eq!(of(&state, SUMMONER).pos, point(480, 800));
            assert_eq!(of(&state, SPAWN_1).pos, point(490, 800));
        }
    }

    // Four groups, in T = 0, 300, 600 and 900, with the spawn IDs 1 to 16.
    let expected: Vec<(u32, UnitId)> = (0..16)
        .map(|n| (n / 4 * 300, UnitId(SPAWN_1 + n)))
        .collect();
    assert_eq!(seen, expected);
    assert_eq!(of(&state, SUMMONER).summoned, 16);
    // It became 300 at the end of T = 900 and fell in the 99 ticks after.
    assert_eq!(of(&state, SUMMONER).summon_ticks, 201);
    assert_eq!(state.spawn_count[0], 16);
    assert_eq!(state.spawns, [16, 0, 0, 0, 0, 0, 0, 0]);
}

/// R21.14: the timer is 1 when a Summoner is created, so the first tick it
/// counts summons; then it counts 300, one a tick.
#[test]
fn r21_14_the_timer_starts_at_1_and_becomes_300_at_each_group() {
    let mut state = lone_summoner();
    assert_eq!(of(&state, SUMMONER).summon_ticks, 1);
    assert_eq!(spawned_in(&mut state, 1).len(), 4);
    assert_eq!(of(&state, SUMMONER).summon_ticks, 300);
    assert_eq!(of(&state, SUMMONER).summoned, 4);
    assert!(spawned_in(&mut state, 1).is_empty());
    assert_eq!(of(&state, SUMMONER).summon_ticks, 299);
    assert!(spawned_in(&mut state, 298).is_empty());
    assert_eq!(of(&state, SUMMONER).summon_ticks, 1);
    assert_eq!(spawned_in(&mut state, 1).len(), 4);
    assert_eq!(of(&state, SUMMONER).summon_ticks, 300);
    assert_eq!(of(&state, SUMMONER).summoned, 8);
}

/// R21.14, A281: each level of Swift Summoning its owner has for the
/// Summoner takes 30 ticks off the time: 300, 270, 240 and 210. The level
/// is read when the timer starts again, so a level gained while it runs
/// counts from the next group on, and another player's tech does nothing.
#[test]
fn r21_14_swift_summoning_takes_30_ticks_off_the_time_for_each_level() {
    let swift = Tech::SwiftSummoning;
    for (bought, time) in [
        (&[][..], 300),
        (&[swift][..], 270),
        (&[swift, swift][..], 240),
        (&[swift, swift, swift][..], 210),
    ] {
        let mut state = lone_summoner();
        give_techs(&mut state, 0, UnitKind::Summoner, bought);
        assert_eq!(spawned_in(&mut state, 1).len(), 4, "{bought:?}");
        assert_eq!(of(&state, SUMMONER).summon_ticks, time, "{bought:?}");
        // The next group comes `time` ticks after the first, not before.
        let wait = u32::from(time) - 1;
        assert!(spawned_in(&mut state, wait).is_empty(), "{bought:?}");
        let second = spawned_in(&mut state, 1);
        assert_eq!(second.len(), 4, "{bought:?}");
        assert_eq!(second[0].0, u32::from(time), "{bought:?}");
    }

    // Read when the timer starts again: the running 300 stay 300.
    let mut state = lone_summoner();
    spawned_in(&mut state, 1);
    give_techs(&mut state, 0, UnitKind::Summoner, &[swift, swift, swift]);
    assert!(spawned_in(&mut state, 299).is_empty());
    assert_eq!(spawned_in(&mut state, 1).len(), 4);
    assert_eq!(of(&state, SUMMONER).summon_ticks, 210);

    // The tech of a kind other than the Summoner's owner's own is nothing
    // to it: the level is the owner's, for the Summoner.
    let mut state = lone_summoner();
    give_techs(&mut state, 0, UnitKind::Seeder, &[swift]);
    spawned_in(&mut state, 1);
    assert_eq!(of(&state, SUMMONER).summon_ticks, 300);
}

/// Section 12.4: the three numbers of Summoning, and a Summoner as R8.14
/// creates it has the first of them.
#[test]
fn r21_14_a_created_summoner_has_the_first_tick_of_section_12_4() {
    let constants = rule_constants();
    assert_eq!(
        (
            constants.summon_group,
            constants.summon_first_ticks,
            constants.summon_ticks
        ),
        (4, 1, 300)
    );
    for kind in UnitKind::EVERY {
        let stats = crate::state::effective_stats(kind, &[]);
        let created = Unit::at_full_strength(
            UnitId(1),
            Slot(0),
            TeamId(0),
            kind,
            PackId(1),
            point(1, 1),
            &stats,
        );
        let expected = if kind == UnitKind::Summoner { 1 } else { 0 };
        assert_eq!(created.summon_ticks, expected, "{kind:?}");
        assert_eq!(created.summoned, 0);
    }
}

/// R21.14: without a limit; a battle of 180 seconds, 5,400 ticks, is 18
/// groups, 72 Thralls, a Summoner: in T = 0, 300 and on to 5,100 (the 19th
/// would come in T = 5,400).
#[test]
fn r21_14_a_battle_of_5400_ticks_is_eighteen_groups_a_summoner() {
    let mut state = lone_summoner();
    let seen = spawned_in(&mut state, 5_400);
    assert_eq!(seen.len(), 72);
    assert_eq!(seen[68].0, 17 * 300);
    assert_eq!(seen[71].0, 17 * 300);
    // 72 = 3 x 20 + 12: the count has gone round three times (A241).
    assert_eq!(of(&state, SUMMONER).summoned, 12);
    let thralls = state.units.iter().filter(|u| u.kind == UnitKind::Thrall);
    assert_eq!(thralls.count(), 72);
    assert!(state.units.is_sorted_by_key(|unit| unit.id));
}

/// R21.14, A281: with Swift Summoning at level 3 it is the 26 groups, 104
/// Thralls, of the 210 ticks: in T = 0, 210 and on to 5,250 (the 27th would
/// come in T = 5,460).
#[test]
fn r21_14_a_battle_of_5400_ticks_is_twenty_six_groups_with_swift_summoning_at_level_3() {
    let mut state = lone_summoner();
    give_techs(
        &mut state,
        0,
        UnitKind::Summoner,
        &[Tech::SwiftSummoning; 3],
    );
    let seen = spawned_in(&mut state, 5_400);
    assert_eq!(seen.len(), 104);
    assert_eq!(seen[100].0, 25 * 210);
    assert_eq!(seen[103].0, 25 * 210);
    // 104 = 5 x 20 + 4: the count has gone round five times (A241).
    assert_eq!(of(&state, SUMMONER).summoned, 4);
    let thralls = state.units.iter().filter(|u| u.kind == UnitKind::Thrall);
    assert_eq!(thralls.count(), 104);
    assert!(state.units.is_sorted_by_key(|unit| unit.id));
}

/// R21.14: the four of a group come one after another: each with the next
/// spawn ID and the next offset, and under Soul Link each at full HP at the
/// count that includes it, the earlier ones rising with it (R21.19): all
/// four end at 400 x 23/20 = 460.
#[test]
fn r21_14_the_four_of_a_group_come_one_after_another() {
    let mut state = lone_summoner();
    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::SoulLink]);
    about_to_summon(&mut state, 0);

    let events = summon(&mut state);

    let home = point(480, 800);
    let expected: Vec<BattleEvent> = (0..4)
        .map(|n| BattleEvent::Spawned {
            unit: UnitId(SPAWN_1 + n),
            pos: home + chaff_bay_offset(n + 1),
        })
        .collect();
    assert_eq!(events, expected);
    assert_eq!(state.spawns[0], 4);
    for n in 0..4 {
        assert_eq!(of(&state, SPAWN_1 + n).hp, whole(460), "Thrall {n}");
    }
    assert_eq!(of(&state, SUMMONER).summoned, 4);
    assert_eq!(of(&state, SUMMONER).summon_ticks, 300);
}

// ---- What a Thrall is created with ----

/// AC140, R21.14: created as Scavenge creates a unit: the Summoner's owner,
/// team and `pack_id`, the kind Thrall, its level, alive at full HP, start
/// position and anchor where it appears, and zero in every other field.
#[test]
fn ac140_a_thrall_has_its_summoners_pack_and_level_and_zero_elsewhere() {
    for level in [1u8, 2] {
        let mut state = lone_summoner();
        let index = at(&state, SUMMONER);
        state.units[index].level = level;
        state.players[0].levelled = vec![LevelledStats {
            kind: UnitKind::Thrall,
            level: 2,
            stats: effective_stats_at_level(UnitKind::Thrall, &[], 2),
        }];
        about_to_summon(&mut state, 0);

        let events = summon(&mut state);

        assert_eq!(events.len(), 4);
        for n in 0..4u32 {
            let id = SPAWN_1 + n;
            let pos = point(480, 800) + chaff_bay_offset(n + 1);
            assert_eq!(
                events[n as usize],
                BattleEvent::Spawned {
                    unit: UnitId(id),
                    pos
                }
            );
            let expected = Unit {
                owner: Slot(0),
                team: TeamId(0),
                pack_id: PackId(PACK),
                level,
                hp: whole(400 * i32::from(level)),
                ..unit(id, UnitKind::Thrall, pos)
            };
            assert_eq!(of(&state, id), expected);
            assert_eq!(expected.start_pos, pos);
            assert_eq!(expected.anchor, pos);
            assert_eq!((expected.summon_ticks, expected.copied), (0, false));
            assert!(expected.alive && expected.is_spawn());
            // After the Summoner in the list: the list stays in ID order.
            assert_eq!(at(&state, id), n as usize + 1);
        }
        // The first offset of the table is 10 to the right.
        assert_eq!(of(&state, SPAWN_1).pos, point(490, 800));
    }
}

/// R21.13: a new Thrall's HP and armour are those of its row with its
/// owner's techs for the Summoner.
#[test]
fn r21_13_a_thrall_has_full_hp_with_its_owners_techs_for_the_summoner() {
    let mut state = lone_summoner();
    give_techs(
        &mut state,
        0,
        UnitKind::Summoner,
        &[Tech::HardenedFrame, Tech::ArmourBoost],
    );
    about_to_summon(&mut state, 0);
    summon(&mut state);
    let thrall = of(&state, SPAWN_1);
    // 400 x 6/5, and the Armour tech's 30.
    assert_eq!(thrall.hp, whole(480));
    assert_eq!(state.armour_stat_of(&thrall), whole(30));
}

// ---- Where ----

/// R21.14: offset number `summoned` + 1 for each Thrall of a group,
/// `summoned` rising between them, and after 19 the count is 0 again, so
/// the 21st Thrall appears where the first did (A241).
#[test]
fn r21_14_the_offset_is_summoned_plus_1_and_the_count_goes_round() {
    let home = point(480, 800);
    for (summoned, offsets, after) in [
        (0u16, [1u32, 2, 3, 4], 4u16),
        (7, [8, 9, 10, 11], 11),
        // A241: after 19 it starts over, so it cannot overflow.
        (16, [17, 18, 19, 20], 0),
        (18, [19, 20, 1, 2], 2),
        (19, [20, 1, 2, 3], 3),
    ] {
        let mut state = lone_summoner();
        about_to_summon(&mut state, summoned);

        summon(&mut state);

        for (n, offset) in (0u32..).zip(offsets) {
            assert_eq!(
                of(&state, SPAWN_1 + n).pos,
                home + chaff_bay_offset(offset),
                "after {summoned}, Thrall {n}"
            );
        }
        assert_eq!(of(&state, SUMMONER).summoned, after);
    }
    // The table's two rings: 10 and 20 from the Summoner.
    assert_eq!(chaff_bay_offset(1), point(10, 0));
    assert_eq!(chaff_bay_offset(21), chaff_bay_offset(1));
}

/// R21.14: the position is then moved as Scavenge moves a new position, by
/// a Thrall's radius of 6: into the arena's bounds.
#[test]
fn r21_14_a_thrall_is_kept_inside_the_arena_by_its_radius() {
    for number in 1u32..=20 {
        let corner = point(8, 8);
        let mut state = battle_of(&[0], Vec::new(), vec![summoner_at(corner)]);
        about_to_summon(&mut state, u16::try_from(number - 1).unwrap());

        summon(&mut state);

        // The four of the group take this offset and the three after it.
        for n in 0u32..4 {
            let wanted = corner + chaff_bay_offset((number - 1 + n) % 20 + 1);
            let expected = Vec2 {
                x: wanted.x.max(whole(6)),
                y: wanted.y.max(whole(6)),
            };
            assert_eq!(
                of(&state, SPAWN_1 + n).pos,
                expected,
                "offset {number}, Thrall {n}"
            );
        }
    }
}

/// R21.14: and out of a wall: offset 1 is 10 to the right of the Summoner,
/// inside a wall whose left side is at x = 485; the Thrall is put where
/// steps 4 to 6 of R8.4 put a unit of radius 6 that is there, outside the
/// wall.
#[test]
fn r21_14_a_thrall_is_moved_out_of_a_wall() {
    let block = wall(point(535, 800), 50, 50);
    let mut state = battle_of(&[0], vec![block], vec![summoner_at(point(480, 800))]);
    about_to_summon(&mut state, 0);
    let inside = point(490, 800);
    let moved = confine_position(&state, inside, whole(6));
    assert_ne!(moved, inside);

    summon(&mut state);

    let thrall = of(&state, SPAWN_1);
    assert_eq!(thrall.pos, moved);
    assert_eq!(thrall.pos.y, whole(800));
    // Its whole circle is left of the wall.
    assert!(thrall.pos.x <= whole(479), "{:?}", thrall.pos);
    assert_eq!(thrall.start_pos, thrall.pos);
    assert_eq!(thrall.anchor, thrall.pos);
}

// ---- Spawn IDs and order ----

/// R21.14, R6.19: Summoners summon in ID order, each Thrall with the next
/// spawn ID of its owner, which Scavenge and Chaff Bay share; the list
/// stays in ID order and `spawns` counts each owner's.
#[test]
fn r21_14_summoners_summon_in_id_order_with_their_owners_next_spawn_ids() {
    let other = SLOT_1 | 3;
    let mut state = battle(
        Vec::new(),
        vec![
            unit(2, UnitKind::Summoner, point(100, 200)),
            unit(5, UnitKind::Summoner, point(300, 200)),
            unit(other, UnitKind::Summoner, point(600, 1_400)),
        ],
    );
    // Five units were spawned for player 0 earlier in this battle.
    state.spawn_count[0] = 5;
    for unit in &mut state.units {
        unit.summon_ticks = 1;
    }

    let events = summon(&mut state);

    // Four for the Summoner 2, four for the Summoner 5, then the other
    // player's four.
    let groups = [
        (SPAWN_1 + 5, point(100, 200)),
        (SPAWN_1 + 9, point(300, 200)),
        (SLOT_1 | SPAWN_1, point(600, 1_400)),
    ];
    let expected: Vec<BattleEvent> = groups
        .iter()
        .flat_map(|&(first, home)| {
            (0..4).map(move |n| BattleEvent::Spawned {
                unit: UnitId(first + n),
                pos: home + chaff_bay_offset(n + 1),
            })
        })
        .collect();
    assert_eq!(events, expected);
    assert_eq!(expected.len(), 12);
    let ids: Vec<u32> = state.units.iter().map(|unit| unit.id.0).collect();
    let mut expected_ids = vec![2, 5];
    expected_ids.extend(SPAWN_1 + 5..SPAWN_1 + 13);
    expected_ids.push(other);
    expected_ids.extend((0..4).map(|n| (SLOT_1 | SPAWN_1) + n));
    assert_eq!(ids, expected_ids);
    assert_eq!(state.spawn_count, [13, 4, 0, 0, 0, 0, 0, 0]);
    assert_eq!(state.spawns, [8, 4, 0, 0, 0, 0, 0, 0]);
    let theirs = SLOT_1 | SPAWN_1;
    assert_eq!(of(&state, theirs).team, TeamId(1));
    assert_eq!(of(&state, theirs).owner, Slot(1));
    for n in 0..4 {
        assert_eq!(of(&state, SPAWN_1 + 5 + n).pack_id, PackId(2));
        assert_eq!(of(&state, SPAWN_1 + 9 + n).pack_id, PackId(5));
    }
}

/// R21.14: a Thrall acts from the next tick: in the tick it appears it has
/// no target and has not moved.
#[test]
fn r21_14_a_thrall_acts_from_the_next_tick() {
    let mut state = battle(
        Vec::new(),
        vec![
            summoner_at(point(480, 300)),
            unit(FOE, UnitKind::Sentinel, point(480, 1_500)),
        ],
    );
    build_fields(&mut state);
    about_to_summon(&mut state, 0);

    let seen = spawned_in(&mut state, 1);

    assert_eq!(seen.len(), 4);
    let thrall = of(&state, SPAWN_1);
    assert_eq!(thrall.pos, seen[0].2);
    assert_eq!(thrall.target, UnitId::NONE);
    // The Summoner walked in step 3; the Thrall appeared beside where it
    // stands after that.
    assert_eq!(thrall.pos, of(&state, SUMMONER).pos + chaff_bay_offset(1));

    spawned_in(&mut state, 1);
    let thrall = of(&state, SPAWN_1);
    assert_eq!(thrall.target, UnitId(FOE));
    assert_ne!(thrall.pos, thrall.start_pos);
}

// ---- Who does not summon ----

/// AC140: a frozen Summoner's timer stands still. Frozen for 10 ticks, it
/// is frozen at the end of step 8 in nine of them (step 4 of the tenth ends
/// it), so its first group comes nine ticks late, in T = 9, and its second
/// 300 ticks after that.
#[test]
fn ac140_a_frozen_summoners_timer_stands_still() {
    let mut state = lone_summoner();
    let index = at(&state, SUMMONER);
    state.units[index].frozen_ticks = 10;

    assert!(spawned_in(&mut state, 9).is_empty());
    assert_eq!(of(&state, SUMMONER).summon_ticks, 1);
    assert_eq!(of(&state, SUMMONER).frozen_ticks, 1);

    let seen = spawned_in(&mut state, 310);
    let ticks: Vec<u32> = seen.iter().map(|(tick, ..)| *tick).collect();
    assert_eq!(ticks, [9, 9, 9, 9, 309, 309, 309, 309]);

    // The end of step 8 alone: one tick from its group, and frozen.
    let mut frozen = lone_summoner();
    about_to_summon(&mut frozen, 0);
    let index = at(&frozen, SUMMONER);
    frozen.units[index].frozen_ticks = 1;
    assert!(summon(&mut frozen).is_empty());
    assert_eq!(of(&frozen, SUMMONER).summon_ticks, 1);
    assert_eq!(frozen.units.len(), 1);
}

/// R21.14: a dead Summoner does not summon, and its timer does not move.
#[test]
fn r21_14_a_dead_summoner_does_not_summon() {
    let mut state = lone_summoner();
    about_to_summon(&mut state, 0);
    let index = at(&state, SUMMONER);
    state.units[index].alive = false;
    state.units[index].hp = whole(0);

    assert!(summon(&mut state).is_empty());
    assert_eq!(state.units.len(), 1);
    assert_eq!(of(&state, SUMMONER).summon_ticks, 1);
    assert_eq!(state.spawns, [0; 8]);
}

/// R21.14: a Summoner that died in the tick, in any step, does not summon
/// in it: a Sentinel beside it strikes it dead in step 6 of the tick whose
/// step 8 would have summoned.
#[test]
fn r21_14_a_summoner_killed_in_the_tick_does_not_summon_in_it() {
    let scene = |hp: i32| {
        let summoner = Unit {
            hp: whole(hp),
            ..summoner_at(point(480, 800))
        };
        let foe = unit(FOE, UnitKind::Sentinel, point(480, 840));
        let mut state = battle(Vec::new(), vec![summoner, foe]);
        build_fields(&mut state);
        about_to_summon(&mut state, 0);
        state
    };

    // A Sentinel's blow is 85: 50 HP is not enough to live.
    let mut killed = scene(50);
    assert!(spawned_in(&mut killed, 1).is_empty());
    assert!(!of(&killed, SUMMONER).alive);
    assert_eq!(killed.units.len(), 2);
    assert_eq!(killed.spawn_count, [0; 8]);

    // With 1,200 HP it lives and summons in that tick.
    let mut lives = scene(1_200);
    assert_eq!(spawned_in(&mut lives, 1).len(), 4);
    assert!(of(&lives, SUMMONER).alive);
    assert_eq!(of(&lives, SUMMONER).hp, whole(1_115));
}

/// R21.14: only a Summoner summons, and no other unit has a timer.
#[test]
fn r21_14_no_other_kind_summons() {
    let kinds = UnitKind::EVERY
        .into_iter()
        .filter(|kind| *kind != UnitKind::Summoner);
    let units: Vec<Unit> = kinds
        .zip(1u32..)
        .map(|(kind, id)| unit(id, kind, point(40 * id.cast_signed(), 500)))
        .collect();
    let mut state = battle_of(&[0], Vec::new(), units);
    assert!(state.units.iter().all(|unit| unit.summon_ticks == 0));

    assert!(summon(&mut state).is_empty());
    assert_eq!(state.units.len(), 16);
    assert!(state.units.iter().all(|unit| unit.summon_ticks == 0));
}
