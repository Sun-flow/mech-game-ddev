//! Tests of Chaff Bay, the fourth kill effect (SPECS.md rule R8.10, section
//! 12.7; AC108). The Echo's rows (AC107) are tested with the data tables, in
//! `data/units.rs`.

use super::super::flight::testing::{battle, dead, unit};
use super::*;
use crate::data::{LayoutId, WallLayoutId, chaff_bay_offset};
use crate::field::build_fields;
use crate::num::{PackId, Slot, TeamId};
use crate::rules::{
    PlacedPack, RoundOutcome, new_match, record_statistics, round_result, unit_value,
};
use crate::state::{
    BattleStatus, Ground, LevelledStats, effective_stats, effective_stats_at_level, step,
};
use crate::testing::{SLOT_1, at, frame_of, give_techs, of, point, raw_of, wall, whole};

/// The Sentinel of player 0 that falls, from the pack 7.
const SENTINEL: u32 = 9;
/// Its pack.
const PACK: u32 = 7;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;
/// The counter of the first unit spawned for a player (R6.19).
const SPAWN_1: u32 = 0x0080_0001;

/// The Sentinel's death: its maximum HP is 2,200.
fn death(victim: u32, killer: u32) -> Death {
    Death {
        victim: UnitId(victim),
        killer: UnitId(killer),
        by_death_throes: false,
        fall: false,
        max_hp: Fx::from_int(2200),
    }
}

/// Step 8 with `deaths` as the tick's death list.
fn run(state: &mut BattleState, deaths: Vec<Death>) -> TickFrame {
    let mut frame = frame_of(state);
    // Each death keeps the maximum HP its victim had (R8.10).
    let with_max_hp = |death: Death| Death {
        max_hp: state
            .unit(death.victim)
            .map_or(Fx::ZERO, |victim| state.stats_of(victim).max_hp),
        ..death
    };
    frame.deaths = deaths.into_iter().map(with_max_hp).collect();
    process_kill_effects(state, &mut frame);
    frame
}

/// A Sentinel of player 0 from the pack 7 at `pos`.
fn sentinel_at(pos: Vec2) -> Unit {
    Unit {
        pack_id: PackId(PACK),
        ..unit(SENTINEL, UnitKind::Sentinel, pos)
    }
}

/// A dead Sentinel of player 0, whose owner has Chaff Bay, at (500, 500),
/// and a Striker of player 1 far away, plus `more` units.
fn fallen_sentinel(more: Vec<Unit>) -> BattleState {
    let mut units = vec![
        Unit {
            alive: false,
            hp: Fx::ZERO,
            ..sentinel_at(point(500, 500))
        },
        unit(FOE, UnitKind::Striker, point(900, 1_500)),
    ];
    units.extend(more);
    let mut state = battle(Vec::new(), units);
    give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
    state
}

/// Puts player 0's Sentinel at `level`, with the owner's row for it, as
/// creating a battle with a pack of that level does (R17.7).
fn at_level(state: &mut BattleState, level: u8) {
    let index = at(state, SENTINEL);
    state.units[index].level = level;
    state.players[0].levelled = vec![LevelledStats {
        kind: UnitKind::Sentinel,
        level,
        stats: effective_stats_at_level(UnitKind::Sentinel, &[Tech::ChaffBay], level),
    }];
}

/// The units spawned in the battle, in ID order.
fn spawned_units(state: &BattleState) -> Vec<Unit> {
    let spawned = state.units.iter().filter(|unit| unit.id.is_spawned());
    spawned.cloned().collect()
}

/// Offset `number` of the Chaff Bay table of section 12.7, typed again for
/// the first five.
fn first_five_offsets() -> [Vec2; 5] {
    [
        (655_360, 0),
        (-655_360, 0),
        (0, 655_360),
        (0, -655_360),
        (463_410, 463_410),
    ]
    .map(|(x, y)| Vec2 {
        x: Fx::from_raw(x),
        y: Fx::from_raw(y),
    })
}

/// AC108: `chaff` are living Chaff of player 0 at level 1, with the
/// Sentinel's `pack_id` and full HP, numbered as that owner's spawns from
/// `first`, and the i-th stands at `centre` plus the i-th of the first five
/// offsets, starting again after five.
fn assert_chaff_of_the_bay(chaff: &[Unit], first: u32, centre: Vec2) {
    let offsets = first_five_offsets();
    for (i, unit) in chaff.iter().enumerate() {
        assert_eq!(unit.id, UnitId(first + i as u32), "Chaff {i}");
        assert_eq!(unit.kind, UnitKind::Chaff, "Chaff {i}");
        assert!(unit.alive, "Chaff {i}");
        assert_eq!(unit.owner, Slot(0), "Chaff {i}");
        assert_eq!(unit.team, TeamId(0), "Chaff {i}");
        assert_eq!(unit.pack_id, PackId(PACK), "Chaff {i}");
        assert_eq!(unit.level, 1, "Chaff {i}");
        assert_eq!(unit.hp, whole(110), "Chaff {i}");
        assert_eq!(unit.pos, centre + offsets[i % 5], "Chaff {i}");
        assert_eq!(unit.start_pos, unit.pos, "Chaff {i}");
        assert_eq!(unit.anchor, unit.pos, "Chaff {i}");
    }
}

// ---- AC108: whatever killed it ----

/// One whole tick of `state`, in which its Sentinel dies: the tick's
/// status, and the state after it.
fn tick_in_which_it_dies(mut state: BattleState) -> (BattleStatus, BattleState, TickFrame) {
    build_fields(&mut state);
    let mut frame = TickFrame::default();
    let status = step(&mut state, &mut frame);
    assert!(!of(&state, SENTINEL).alive, "the Sentinel died in the tick");
    (status, state, frame)
}

/// A Sentinel of player 0 with 1 HP left at (500, 500), the last unit of
/// its team, whose owner has Chaff Bay if `with_tech`; `foe` is player 1's
/// unit.
fn last_sentinel(with_tech: bool, sentinel: Unit, foe: Unit) -> BattleState {
    let sentinel = Unit {
        hp: whole(1),
        ..sentinel
    };
    let mut state = battle(Vec::new(), vec![sentinel, foe]);
    if with_tech {
        give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
    }
    state
}

/// Killed by an attack: a Bruiser 40 away strikes it in step 6.
fn killed_by_an_attack(with_tech: bool) -> BattleState {
    let mut bruiser = unit(FOE, UnitKind::Bruiser, point(540, 500));
    bruiser.target = UnitId(SENTINEL);
    last_sentinel(with_tech, sentinel_at(point(500, 500)), bruiser)
}

/// Killed by poison: one stack, whose damage is due in this tick's step 4,
/// of a Ranger far out of everybody's range.
fn killed_by_poison(with_tech: bool) -> BattleState {
    let sentinel = Unit {
        poison_stacks: 1,
        poison_ticks: 16,
        poison_by: UnitId(FOE),
        ..sentinel_at(point(500, 500))
    };
    let ranger = unit(FOE, UnitKind::Ranger, point(500, 1_600));
    last_sentinel(with_tech, sentinel, ranger)
}

/// Killed by ground fire: it has stood 14 ticks on the burning ground of a
/// Seeder far out of everybody's range.
fn killed_by_ground_fire(with_tech: bool) -> BattleState {
    let sentinel = Unit {
        fire_ticks: 14,
        ..sentinel_at(point(500, 500))
    };
    let seeder = unit(FOE, UnitKind::Seeder, point(500, 1_600));
    let mut state = last_sentinel(with_tech, sentinel, seeder);
    state.grounds = vec![Ground {
        team: TeamId(1),
        attacker: UnitId(FOE),
        pos: point(500, 500),
        radius: whole(40),
        delay: 0,
        ticks_left: 1_000,
        burns: true,
        freezes: false,
        toxic: false,
        slows: true,
        acid: false,
    }];
    state
}

/// A battle in whose first tick the last Sentinel dies, with the tech or
/// without it.
type Scene = fn(bool) -> BattleState;

/// Killed by a burn: its damage is due in this tick's step 4 (R8.11), set
/// by a Skirmisher far out of everybody's range.
fn killed_by_a_burn(with_tech: bool) -> BattleState {
    let sentinel = Unit {
        burn_ticks: 16,
        burn_by: UnitId(FOE),
        ..sentinel_at(point(500, 500))
    };
    let skirmisher = unit(FOE, UnitKind::Skirmisher, point(500, 1_600));
    last_sentinel(with_tech, sentinel, skirmisher)
}

/// AC108 for one cause of death: the last Sentinel of its team, killed in
/// the first tick of `scene` by player 1's unit, leaves 5 living Chaff and
/// its team has not lost; without the tech none appear and the battle is
/// over.
fn assert_the_last_sentinel_leaves_5_living_chaff(cause: &str, scene: Scene) {
    let (status, state, frame) = tick_in_which_it_dies(scene(true));

    // Five living Chaff of its owner at the first five offsets from
    // where it died, at level 1, with its `pack_id`.
    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 5, "{cause}");
    assert_chaff_of_the_bay(&chaff, SPAWN_1, of(&state, SENTINEL).pos);
    assert_eq!(state.spawn_count, [5, 0, 0, 0, 0, 0, 0, 0], "{cause}");
    let events = frame.events.iter();
    let spawns = events.filter(|event| matches!(event, BattleEvent::Spawned { .. }));
    assert_eq!(spawns.count(), 5, "{cause}");
    // The killer is credited as for any death, and it was player 1's.
    assert_eq!(
        frame.deaths,
        [death(SENTINEL, FOE)],
        "{cause}: the death list"
    );

    // R8.15: the team whose last unit was that Sentinel has not lost
    // while one of them lives.
    assert_eq!(status, BattleStatus::Running, "{cause}");

    // Without the tech none appear, and the battle is over.
    let (status, state, _) = tick_in_which_it_dies(scene(false));
    assert!(spawned_units(&state).is_empty(), "{cause}, no tech");
    assert_eq!(status, BattleStatus::Over, "{cause}, no tech");
}

#[test]
fn ac108_killed_by_an_attack_by_poison_or_by_ground_fire_it_leaves_5_living_chaff() {
    let causes: [(&str, Scene); 3] = [
        ("an attack", killed_by_an_attack),
        ("poison", killed_by_poison),
        ("ground fire", killed_by_ground_fire),
    ];
    for (cause, scene) in causes {
        assert_the_last_sentinel_leaves_5_living_chaff(cause, scene);
    }
}

#[test]
fn r8_10_killed_by_a_burn_it_leaves_5_living_chaff() {
    assert_the_last_sentinel_leaves_5_living_chaff("a burn", killed_by_a_burn);
}

#[test]
fn r8_10_killed_by_its_own_sides_burning_ground_it_leaves_5_living_chaff() {
    // R17.21: the ground is of player 0's own Seeder, far away; the
    // Sentinel has stood 14 ticks on it and has 1 HP left.
    const SEEDER: u32 = 3;
    let scene = |with_tech: bool| {
        let sentinel = Unit {
            hp: whole(1),
            fire_ticks: 14,
            ..sentinel_at(point(500, 500))
        };
        let seeder = unit(SEEDER, UnitKind::Seeder, point(100, 100));
        let striker = unit(FOE, UnitKind::Striker, point(900, 1_500));
        let mut state = battle(Vec::new(), vec![sentinel, seeder, striker]);
        if with_tech {
            give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
        }
        state.grounds = vec![Ground {
            team: TeamId(0),
            attacker: UnitId(SEEDER),
            pos: point(500, 500),
            radius: whole(40),
            delay: 0,
            ticks_left: 1_000,
            burns: true,
            freezes: false,
            toxic: false,
            slows: true,
            acid: false,
        }];
        state
    };

    let (_, state, frame) = tick_in_which_it_dies(scene(true));
    // The death joins the list with the Seeder as its killer, and is no
    // kill of the Seeder's.
    assert_eq!(frame.deaths, [death(SENTINEL, SEEDER)]);
    assert_eq!(of(&state, SEEDER).kills, 0);
    // It leaves its Chaff all the same.
    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 5);
    assert_chaff_of_the_bay(&chaff, SPAWN_1, of(&state, SENTINEL).pos);
    assert_eq!(state.spawn_count, [5, 0, 0, 0, 0, 0, 0, 0]);

    // Without the tech none appear.
    let (_, state, _) = tick_in_which_it_dies(scene(false));
    assert!(spawned_units(&state).is_empty());
}

#[test]
fn r8_10_killed_in_step_8_by_a_berserkers_death_throes_it_leaves_5_living_chaff() {
    // A whole tick. Player 1's Berserker, 40 away, dies of poison in step
    // 4; in step 8 its Death Throes takes 250 less the armour of 60 from
    // the living Sentinel, which has 1 HP: that death is appended to the
    // list while the list is read, and Chaff Bay follows it.
    let scene = |with_tech: bool| {
        let berserker = Unit {
            hp: whole(1),
            poison_stacks: 1,
            poison_ticks: 16,
            poison_by: UnitId(SENTINEL),
            ..unit(FOE, UnitKind::Berserker, point(540, 500))
        };
        let mut state = last_sentinel(with_tech, sentinel_at(point(500, 500)), berserker);
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
        state
    };

    let (status, state, frame) = tick_in_which_it_dies(scene(true));
    assert_eq!(
        frame.deaths,
        [
            // A Berserker's 1,000.
            Death {
                max_hp: Fx::from_int(1_000),
                ..death(FOE, SENTINEL)
            },
            Death {
                by_death_throes: true,
                fall: false,
                ..death(SENTINEL, FOE)
            },
        ]
    );
    // The five appear after the blast, so it did not reach them.
    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 5);
    assert_chaff_of_the_bay(&chaff, SPAWN_1, of(&state, SENTINEL).pos);
    // Player 1 has no unit left and player 0 has its Chaff: the battle is
    // over, and player 0's team is the one alive (R8.15, R8.16).
    assert_eq!(status, BattleStatus::Over);
    let result = round_result(&state);
    assert_eq!(result.outcome, RoundOutcome::Win);
    assert_eq!(result.winner_team, Some(TeamId(0)));

    // Without the tech both are dead and nobody is left.
    let (status, state, _) = tick_in_which_it_dies(scene(false));
    assert!(spawned_units(&state).is_empty());
    assert_eq!(status, BattleStatus::Over);
    assert_eq!(round_result(&state).winner_team, None);
}

#[test]
fn ac108_the_team_has_lost_once_the_last_of_its_chaff_is_dead() {
    let (status, mut state, mut frame) = tick_in_which_it_dies(killed_by_poison(true));
    assert_eq!(status, BattleStatus::Running);

    // Four of the five Chaff die: one lives, and the battle goes on.
    let chaff: Vec<UnitId> = spawned_units(&state).iter().map(|unit| unit.id).collect();
    let kill = |state: &mut BattleState, id: UnitId| {
        let unit = state.unit_mut(id).unwrap();
        unit.alive = false;
        unit.hp = Fx::ZERO;
    };
    for &id in &chaff[..4] {
        kill(&mut state, id);
    }
    assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
    // The last one dies: only then has the team lost.
    assert!(of(&state, chaff[4].0).alive);
    kill(&mut state, chaff[4]);
    assert_eq!(step(&mut state, &mut frame), BattleStatus::Over);
}

// ---- R8.10: the count ----

#[test]
fn ac108_a_level_2_sentinel_leaves_10_and_a_level_5_one_25() {
    // Level 2: 4,400 HP, 10 Chaff, on the first ten offsets.
    let mut state = fallen_sentinel(Vec::new());
    at_level(&mut state, 2);
    assert_eq!(state.stats_of(&of(&state, SENTINEL)).max_hp, whole(4_400));
    let frame = run(&mut state, vec![death(SENTINEL, FOE)]);
    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 10);
    for (i, unit) in (1u32..).zip(&chaff) {
        assert_eq!(unit.pos, point(500, 500) + chaff_bay_offset(i), "Chaff {i}");
        assert_eq!((unit.level, unit.hp), (1, whole(110)), "Chaff {i}");
        assert_eq!(unit.pack_id, PackId(PACK), "Chaff {i}");
    }
    assert_eq!(frame.events.len(), 10);

    // Level 3: 6,600 HP, 15.
    let mut state = fallen_sentinel(Vec::new());
    at_level(&mut state, 3);
    run(&mut state, vec![death(SENTINEL, FOE)]);
    assert_eq!(spawned_units(&state).len(), 15);

    // Level 5: 11,000 HP, 25: twenty on the twenty offsets and the last
    // five on the first five offsets again.
    let mut state = fallen_sentinel(Vec::new());
    at_level(&mut state, 5);
    run(&mut state, vec![death(SENTINEL, FOE)]);
    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 25);
    for (i, unit) in (1u32..).zip(&chaff[..20]) {
        assert_eq!(unit.pos, point(500, 500) + chaff_bay_offset(i), "Chaff {i}");
    }
    assert_chaff_of_the_bay(&chaff[20..], SPAWN_1 + 20, point(500, 500));
    assert_eq!(state.spawn_count, [25, 0, 0, 0, 0, 0, 0, 0]);
    // The unit list stays in ID order.
    assert!(state.units.is_sorted_by_key(|unit| unit.id));
}

#[test]
fn r8_10_the_count_is_the_whole_part_of_5_times_the_maximum_hp_over_the_rows_hp() {
    // No tech raises a Sentinel's maximum HP today, so the owner's stats
    // are set by hand. 5 x HP / 2,200, the remainder dropped, in raw values.
    let count_at = |max_hp: Fx| {
        let mut state = fallen_sentinel(Vec::new());
        state.players[0].stats[UnitKind::Sentinel as usize].max_hp = max_hp;
        run(&mut state, vec![death(SENTINEL, FOE)]);
        spawned_units(&state).len()
    };
    assert_eq!(count_at(whole(2_200)), 5);
    assert_eq!(count_at(whole(2_639)), 5);
    assert_eq!(count_at(whole(2_640) - Fx::from_raw(1)), 5);
    assert_eq!(count_at(whole(2_640)), 6);
    assert_eq!(count_at(whole(2_200) - Fx::from_raw(1)), 4);
    assert_eq!(count_at(whole(439)), 0);
    assert_eq!(count_at(whole(440)), 1);
    // 2,200 is read from the Sentinel's row, and 5 from the constants.
    assert_eq!(unit_stats(UnitKind::Sentinel).hp, whole(2_200));
    assert_eq!(rule_constants().chaff_bay_count, 5);
}

#[test]
fn r8_10_the_count_follows_the_maximum_hp_not_the_hp_left_or_the_killer() {
    // Whatever killed it: Death Throes too, and a killer that is no unit
    // of the battle.
    for death in [
        death(SENTINEL, FOE),
        Death {
            by_death_throes: true,
            fall: false,
            ..death(SENTINEL, FOE)
        },
        death(SENTINEL, 77),
        death(SENTINEL, SENTINEL),
    ] {
        let mut state = fallen_sentinel(Vec::new());
        run(&mut state, vec![death]);
        assert_eq!(spawned_units(&state).len(), 5, "{death:?}");
    }
}

// ---- R8.10: who has a bay ----

#[test]
fn r8_10_only_a_sentinel_whose_owner_has_chaff_bay_leaves_chaff() {
    let nothing_spawns = |mut state: BattleState| {
        let before = state.clone();
        let frame = run(&mut state, vec![death(SENTINEL, FOE)]);
        assert_eq!(state, before);
        assert!(frame.events.is_empty());
    };

    // The owner does not have the tech.
    let mut plain = fallen_sentinel(Vec::new());
    give_techs(&mut plain, 0, UnitKind::Sentinel, &[]);
    nothing_spawns(plain);

    // The killer's owner has it, not the Sentinel's.
    let mut theirs = fallen_sentinel(Vec::new());
    give_techs(&mut theirs, 0, UnitKind::Sentinel, &[]);
    give_techs(&mut theirs, 1, UnitKind::Sentinel, &[Tech::ChaffBay]);
    nothing_spawns(theirs);

    // Another kind of the same owner leaves none.
    let mut other_kind = fallen_sentinel(Vec::new());
    let index = at(&other_kind, SENTINEL);
    other_kind.units[index].kind = UnitKind::Bruiser;
    nothing_spawns(other_kind);
}

#[test]
fn r8_10_the_new_chaff_have_the_owners_effective_chaff_stats_and_no_barrier() {
    // With Hardened Frame a Chaff has 132 HP; the Sentinel's Barrier is
    // not theirs.
    let mut state = fallen_sentinel(Vec::new());
    give_techs(
        &mut state,
        0,
        UnitKind::Sentinel,
        &[Tech::Barrier, Tech::ChaffBay],
    );
    give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::HardenedFrame]);

    run(&mut state, vec![death(SENTINEL, FOE)]);

    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 5);
    for unit in &chaff {
        assert_eq!(unit.hp, whole(132));
        assert_eq!(unit.barrier_hp, Fx::ZERO);
        assert_eq!(
            state.stats_of(unit),
            effective_stats(UnitKind::Chaff, &[Tech::HardenedFrame])
        );
    }
}

// ---- R8.10: where they appear ----

#[test]
fn r8_10_a_new_chaff_of_the_bay_is_moved_as_scavenge_moves_one() {
    // Out of a blocked cell: the wall is x 820 to 860, y 380 to 580; grown
    // by 15 it blocks the cells from x = 800. The Sentinel fell at (795,
    // 480), so its first Chaff would appear at (805, 480): it leaves by
    // the nearest side, to raw 1 left of x = 800.
    let mut state = fallen_sentinel(Vec::new());
    state.walls.push(wall(point(840, 480), 20, 100));
    let index = at(&state, SENTINEL);
    state.units[index].pos = point(795, 480);
    run(&mut state, vec![death(SENTINEL, FOE)]);
    let chaff = spawned_units(&state);
    let expected = Vec2 {
        x: whole(800) - Fx::from_raw(1),
        y: whole(480),
    };
    assert_eq!(chaff[0].pos, expected);
    assert_eq!(chaff[0].start_pos, expected);
    // The second, on the other side, stands where its offset puts it.
    assert_eq!(chaff[1].pos, point(785, 480));

    // Inside the arena by its radius: the arena is 960 along x, a Chaff's
    // radius is 5, and the Sentinel fell at x = 950.
    let mut state = fallen_sentinel(Vec::new());
    let index = at(&state, SENTINEL);
    state.units[index].pos = point(950, 480);
    run(&mut state, vec![death(SENTINEL, FOE)]);
    let chaff = spawned_units(&state);
    assert_eq!(chaff[0].pos, point(955, 480));
    assert_eq!(chaff[1].pos, point(940, 480));
}

// ---- R8.10: with the other kill effects ----

#[test]
fn r8_10_chaff_bay_comes_after_scavenge_and_each_owner_counts_its_own_spawns() {
    // A scavenging Chaff of player 1 killed the Sentinel (tier 2): two
    // Chaff for player 1 first, then five for player 0.
    let mut state = fallen_sentinel(vec![unit(FOE + 1, UnitKind::Chaff, point(520, 500))]);
    give_techs(&mut state, 1, UnitKind::Chaff, &[Tech::Scavenge]);

    let frame = run(&mut state, vec![death(SENTINEL, FOE + 1)]);

    let spawn = |slot: u32, n: u32| UnitId(slot | (SPAWN_1 - 1 + n));
    let order: Vec<UnitId> = frame
        .events
        .iter()
        .map(|event| match event {
            BattleEvent::Spawned { unit, .. } => *unit,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        order,
        [
            spawn(SLOT_1, 1),
            spawn(SLOT_1, 2),
            spawn(0, 1),
            spawn(0, 2),
            spawn(0, 3),
            spawn(0, 4),
            spawn(0, 5),
        ]
    );
    assert_eq!(state.spawn_count, [5, 2, 0, 0, 0, 0, 0, 0]);
    // Scavenge's are the killer's, Chaff Bay's the Sentinel's.
    assert_eq!(of(&state, SLOT_1 | SPAWN_1).pack_id, PackId(FOE + 1));
    assert_eq!(of(&state, SPAWN_1).pack_id, PackId(PACK));
    assert!(state.units.is_sorted_by_key(|unit| unit.id));
}

#[test]
fn r8_10_a_later_death_of_the_same_step_reaches_the_new_chaff() {
    // The Sentinel's death is processed first; then an enemy Berserker's
    // Death Throes, 30 away, kills the five Chaff that have just appeared.
    let mut state = fallen_sentinel(vec![dead(FOE + 1, UnitKind::Berserker, point(530, 500))]);
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);

    let frame = run(
        &mut state,
        vec![death(SENTINEL, FOE + 1), death(FOE + 1, SENTINEL)],
    );

    let chaff = spawned_units(&state);
    assert_eq!(chaff.len(), 5);
    assert!(chaff.iter().all(|unit| !unit.alive));
    assert_eq!(of(&state, FOE + 1).kills, 5);
    assert_eq!(frame.deaths.len(), 7);
}

#[test]
fn r8_10_a_chaff_of_the_bay_scavenges_only_if_its_owner_has_scavenge() {
    // A Chaff spawned by the bay, credited with a kill of a tier 1 unit.
    let scene = |scavenge: bool| {
        let mut state = fallen_sentinel(vec![dead(FOE + 1, UnitKind::Sniper, point(700, 500))]);
        if scavenge {
            give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Scavenge]);
        }
        run(
            &mut state,
            vec![death(SENTINEL, FOE), death(FOE + 1, SPAWN_1)],
        );
        state
    };
    assert_eq!(spawned_units(&scene(false)).len(), 5);
    let state = scene(true);
    assert_eq!(spawned_units(&state).len(), 6);
    // The sixth counts for the Sentinel's pack too: it has its maker's.
    assert_eq!(of(&state, SPAWN_1 + 5).pack_id, PackId(PACK));
    assert_eq!(of(&state, SPAWN_1 + 5).pos, point(710, 500));
}

// ---- R8.10: what its Chaff do counts for the Sentinel's pack ----

#[test]
fn r8_10_what_the_chaff_of_the_bay_do_counts_for_the_sentinels_pack_and_a_survivor_is_worth_5() {
    // The Sentinel of pack 7 has fallen, with a blow of 85 dealt, 2,200
    // soaked and 10 experience of its own. Player 1's last unit is a Sniper
    // with 50 HP left, 40 away: it cannot fire at anything closer than 150,
    // and the five Chaff reach it and kill it.
    const SNIPER_HP: i32 = 50;
    let sentinel = Unit {
        alive: false,
        hp: Fx::ZERO,
        damage_dealt: raw_of(85),
        damage_soaked: raw_of(2_200),
        xp_earned: 10,
        ..sentinel_at(point(500, 500))
    };
    let sniper = Unit {
        hp: whole(SNIPER_HP),
        ..unit(FOE, UnitKind::Sniper, point(540, 500))
    };
    let mut state = battle(Vec::new(), vec![sentinel, sniper]);
    give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
    run(&mut state, vec![death(SENTINEL, FOE)]);
    assert_eq!(spawned_units(&state).len(), 5);

    build_fields(&mut state);
    let mut frame = TickFrame::default();
    let mut status = BattleStatus::Running;
    for _ in 0..300 {
        status = step(&mut state, &mut frame);
        if status == BattleStatus::Over {
            break;
        }
    }
    assert_eq!(status, BattleStatus::Over);
    assert!(!of(&state, FOE).alive);

    // The Chaff dealt the Sniper's 50 HP between them, one made the kill,
    // and the kill's experience, a tier 1 pack of one's 360 (R17.8), went
    // to those that took part; none of them was hit.
    let chaff = spawned_units(&state);
    assert!(chaff.iter().all(|unit| unit.alive && unit.hp == whole(110)));
    let dealt: i64 = chaff.iter().map(|unit| unit.damage_dealt).sum();
    let kills: u32 = chaff.iter().map(|unit| unit.kills).sum();
    let earned: u32 = chaff.iter().map(|unit| unit.xp_earned).sum();
    assert_eq!((dealt, kills, earned), (raw_of(SNIPER_HP), 1, 360));

    // UN15 and R17.9: the Sentinel's pack holds its own and theirs.
    let mut the_match = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let owner = the_match.player_mut(Slot(0)).expect("player 0");
    owner.packs = vec![PlacedPack::new(
        UnitKind::Sentinel,
        point(500, 500),
        false,
        UnitId(PACK),
        1,
    )];
    record_statistics(&mut the_match, &state);
    let totals = the_match.pack_totals.iter();
    let of_the_pack: Vec<_> = totals.filter(|row| row.pack == PackId(PACK)).collect();
    assert_eq!(of_the_pack.len(), 1);
    for totals in [of_the_pack[0].last_round, of_the_pack[0].whole_match] {
        assert_eq!(totals.damage_dealt, raw_of(85) + raw_of(SNIPER_HP));
        assert_eq!(totals.damage_soaked, raw_of(2_200));
        assert_eq!(totals.kills, 1);
    }
    let owner = the_match.player_mut(Slot(0)).expect("player 0");
    assert_eq!(owner.packs[0].xp, 10 + 360);

    // R8.16: each survivor is worth a Chaff's 5, so the five cost the
    // loser 25 life points, and one alone 5.
    assert!(chaff.iter().all(|unit| unit_value(unit) == 5));
    let loss_of_player_1 = |state: &BattleState| {
        let result = round_result(state);
        assert_eq!(result.winner_team, Some(TeamId(0)));
        let losses = result.lp_losses.iter();
        let loss: Vec<i32> = losses
            .filter(|loss| loss.slot == Slot(1))
            .map(|loss| loss.loss)
            .collect();
        loss
    };
    assert_eq!(loss_of_player_1(&state), [25]);
    for fallen in &chaff[1..] {
        let unit = state.unit_mut(fallen.id).unwrap();
        unit.alive = false;
        unit.hp = Fx::ZERO;
    }
    assert_eq!(loss_of_player_1(&state), [5]);
}

// ---- With cards (R20.19) ----

#[test]
fn r8_10_the_count_follows_the_maximum_hp_after_the_cards() {
    // Improved: 2,640 x 5 / 2,200 = 6. Mass-Produced: 1,540, 3.5, so 3.
    for (max_hp, chaff) in [(2_640, 6), (1_540, 3), (2_420, 5)] {
        let mut state = fallen_sentinel(Vec::new());
        state.players[0].stats[UnitKind::Sentinel as usize].max_hp = whole(max_hp);
        run(&mut state, vec![death(SENTINEL, FOE)]);
        assert_eq!(spawned_units(&state).len(), chaff, "{max_hp} HP");
    }
}
