//! The Summoner in whole battles (SPECS.md sections 13.8 and 21.9; rules
//! R21.12 to R21.19): its golden scenarios run the same twice, Thralls are
//! summoned in them, the header's `spawns` is, after every tick, the number
//! of living spawns of each player, and in `summoners-1` Necromancy, Acidic
//! Retort and Healing Spawns are each seen at work.

mod common;

use common::{bytes, run};
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, BattleState, Slot, Tech, UnitKind};

/// The golden scenarios that field a Summoner (section 13.8).
const WITH_A_SUMMONER: [&str; 5] = [
    "kinds-summoner-vs-striker",
    "kinds-summoner-vs-sentinel",
    "kinds-summoner-vs-ranger",
    "techs-summoner",
    "summoners-1",
];

fn build(name: &str) -> Scenario {
    scenario::build(name).unwrap_or_else(|| panic!("no scenario {name}"))
}

/// The living spawns of each slot, counted from the units.
fn living_spawns(state: &BattleState) -> [u16; Slot::COUNT] {
    let mut counted = [0u16; Slot::COUNT];
    for unit in &state.units {
        if unit.alive && unit.is_spawn() {
            counted[usize::from(unit.owner.0)] += 1;
        }
    }
    counted
}

#[test]
fn the_summoner_scenarios_are_in_the_golden_set() {
    let names = scenario::names();
    for name in WITH_A_SUMMONER {
        assert!(names.contains(&name), "{name}");
        let start = build(name).state;
        let summoners = start.units.iter().filter(|u| u.kind == UnitKind::Summoner);
        assert!(summoners.count() >= 1, "{name}");
        // No Thrall is placed: every one is summoned.
        assert!(start.units.iter().all(|u| u.kind != UnitKind::Thrall));
        assert_eq!(start.spawns, [0; Slot::COUNT], "{name}");
    }
}

/// HR1: a battle with Summoners gives the same state, and so the same
/// digest, at every tick when it is run twice, and the same events.
#[test]
fn a_battle_with_summoners_run_twice_gives_the_same_state_at_every_tick() {
    for name in WITH_A_SUMMONER {
        let scenario = build(name);
        let first = run(scenario.state.clone(), scenario.ticks);
        let second = run(build(name).state, scenario.ticks);
        assert!(
            first.states.len() > 211,
            "{name} ended before a second group"
        );
        assert_eq!(first.states.len(), second.states.len(), "{name}: the ticks");
        for (tick, (a, b)) in first.states.iter().zip(&second.states).enumerate() {
            assert!(a == b, "{name}: the states differ after {tick} ticks");
        }
        assert_eq!(first.events, second.events, "{name}: the events");
        assert_eq!(first.last, second.last, "{name}");
        let summoned = first
            .events
            .iter()
            .filter(|(_, event)| matches!(event, BattleEvent::Spawned { .. }))
            .count();
        assert!(summoned >= 1, "{name}: no Thrall was summoned");
    }
}

/// R21.14: the first Thralls appear in the battle's first tick (T = 0), a
/// group of four for each Summoner, with the first spawn IDs of their
/// owners; no unit dies in that tick, so nothing else is spawned in it.
#[test]
fn the_first_thralls_appear_in_the_first_tick_four_a_summoner() {
    for name in WITH_A_SUMMONER {
        let scenario = build(name);
        let start = scenario.state.clone();
        let summoners = start.units.iter().filter(|u| u.kind == UnitKind::Summoner);
        let summoners = summoners.count();
        let result = run(scenario.state, scenario.ticks);
        let first: Vec<_> = result
            .events
            .iter()
            .filter_map(|(tick, event)| match event {
                BattleEvent::Spawned { unit, .. } if *tick == 0 => Some(*unit),
                _ => None,
            })
            .collect();
        assert_eq!(first.len(), 4 * summoners, "{name}");
        for id in first {
            let unit = result.last.unit(id).expect("the spawned unit");
            assert_eq!(
                (unit.kind, unit.copied),
                (UnitKind::Thrall, false),
                "{name}"
            );
            assert!(id.is_spawned());
        }
    }
}

/// R21.19: after every tick `spawns` holds each player's living spawns, the
/// unit list is in ID order, and every spawn has the pack and the team of a
/// Summoner of its owner, a summoned Thrall its level too.
#[test]
fn spawns_is_the_number_of_living_spawns_after_every_tick() {
    for name in WITH_A_SUMMONER {
        let scenario = build(name);
        let start = scenario.state.clone();
        let mut state = scenario.state;
        let mut frame = TickFrame::default();
        let mut most = 0;
        while state.tick < scenario.ticks {
            let status = step(&mut state, &mut frame);
            assert_eq!(
                state.spawns,
                living_spawns(&state),
                "{name} tick {}",
                state.tick
            );
            assert!(state.units.is_sorted_by_key(|unit| unit.id), "{name}");
            most = most.max(state.spawns.iter().copied().max().unwrap_or(0));
            if status == BattleStatus::Over {
                break;
            }
        }
        assert!(most >= 1, "{name}: no living spawn was ever counted");
        for spawn in state.units.iter().filter(|u| u.is_spawn()) {
            let summoner = start
                .units
                .iter()
                .find(|u| u.pack_id == spawn.pack_id)
                .expect("the pack of a Summoner");
            assert_eq!(summoner.kind, UnitKind::Summoner, "{name}");
            assert_eq!(summoner.owner, spawn.owner);
            assert_eq!(summoner.team, spawn.team);
            if !spawn.copied {
                assert_eq!(spawn.kind, UnitKind::Thrall);
                assert_eq!(spawn.level, summoner.level);
            }
        }
        // The bytes of the digest hold the count: a state that differs in
        // it alone has other bytes.
        let mut other = state.clone();
        other.spawns[7] += 1;
        assert!(bytes(&state) != bytes(&other));
    }
}

/// Section 13.8: in `techs-summoner` the Summoner's player owns every tech
/// the Summoner has, so its Thralls shoot bullets and are linked.
#[test]
fn techs_summoner_fields_ranged_and_linked_thralls() {
    let scenario = build("techs-summoner");
    let start = &scenario.state;
    let owner = start
        .units
        .iter()
        .find(|u| u.kind == UnitKind::Summoner)
        .expect("a Summoner")
        .owner;
    let player = start.player(owner).expect("its owner");
    let levels = &player.techs[UnitKind::Summoner as usize];
    for tech in sim::data::techs_for(UnitKind::Summoner) {
        assert!(levels.has(*tech), "{tech:?}");
    }
    let thrall = &player.stats[UnitKind::Thrall as usize];
    assert_eq!(thrall.attack_range, sim::Fx::from_int(140));

    let result = run(scenario.state.clone(), scenario.ticks);
    let thralls: Vec<_> = result
        .last
        .units
        .iter()
        .filter(|u| u.kind == UnitKind::Thrall && u.owner == owner)
        .collect();
    assert!(!thralls.is_empty());
    for thrall in thralls {
        assert_eq!(
            result.last.projectile_of(thrall),
            Some(sim::data::ProjectileKind::Bullet)
        );
        assert!(result.last.soul_link_of(thrall).is_some());
    }
}

/// What is seen over the whole of `summoners-1`, per player.
#[derive(Default)]
struct Seen {
    /// The kinds copied for each player, with the level of each copy.
    copies: [Vec<(UnitKind, u8)>; 2],
    /// Whether a unit of the player's was on acid.
    on_acid: [bool; 2],
    /// Whether a unit of the player's that is no spawn gained HP.
    healed: [bool; 2],
    /// The most essence a Summoner of the player's had.
    essence: [u8; 2],
}

/// Section 13.8, AC141 and AC142: in `summoners-1` both players own the four
/// techs and not Ranged Spawns; each side makes copies, one of them of a
/// level 2 unit; units of both sides are on acid; and a spawn's death heals
/// a unit that is no spawn, which nothing else in this battle can (the HP
/// that Soul Link raises is that of spawns alone).
#[test]
fn section_13_8_summoners_1_shows_the_copies_the_acid_and_the_healing() {
    let scenario = build("summoners-1");
    let mut state = scenario.state;
    for player in &state.players {
        let levels = &player.techs[UnitKind::Summoner as usize];
        let own = [
            Tech::Necromancy,
            Tech::AcidicRetort,
            Tech::HealingSpawns,
            Tech::SoulLink,
        ];
        assert!(own.iter().all(|&tech| levels.has(tech)));
        assert!(!levels.has(Tech::RangedSpawns));
        // No other kind has a tech: nothing else heals.
        for kind in UnitKind::ALL {
            if kind != UnitKind::Summoner {
                let levels = &player.techs[kind as usize];
                assert!(Tech::ALL.iter().all(|&tech| !levels.has(tech)));
            }
        }
    }

    let mut frame = TickFrame::default();
    let mut seen = Seen::default();
    while state.tick < scenario.ticks {
        let before = state.units.clone();
        let status = step(&mut state, &mut frame);
        for unit in &state.units {
            let owner = usize::from(unit.owner.0);
            seen.on_acid[owner] |= unit.alive && unit.is_on_acid();
            seen.essence[owner] = seen.essence[owner].max(unit.essence);
            assert!(unit.essence == 0 || unit.kind == UnitKind::Summoner);
            match before.iter().find(|was| was.id == unit.id) {
                Some(was) => seen.healed[owner] |= !unit.is_spawn() && unit.hp > was.hp,
                None if unit.copied => seen.copies[owner].push((unit.kind, unit.level)),
                None => {}
            }
        }
        if status == BattleStatus::Over {
            break;
        }
    }
    assert!(seen.copies.iter().all(|copies| copies.len() >= 2));
    let mut all = seen.copies.concat().into_iter();
    assert!(all.any(|(_, level)| level == 2));
    assert_eq!(seen.on_acid, [true, true]);
    assert!(seen.healed.contains(&true));
    assert_eq!(seen.essence, [15, 15]);
}

/// Section 9.3, `summoners-200` (AC144): the `duel` layout with wall layout
/// 2; each player has 100 Summoners and nothing else, in the first 100
/// places of `duel-2000` with its IDs, and owns every tech of every kind;
/// round seed 1; 1,800 ticks. It is no golden scenario of `sim`'s list: the
/// harness lists it last (section 13.8).
#[test]
fn section_9_3_summoners_200_is_built_as_written() {
    let scenario = build("summoners-200");
    let duel = build("duel-2000");
    assert_eq!(scenario.ticks, 1_800);
    assert!(!scenario::names().contains(&"summoners-200"));
    let state = &scenario.state;
    assert_eq!((state.tick, state.rng), (0, duel.state.rng));
    assert_eq!(state.walls, duel.state.walls);
    assert_eq!(state.units.len(), 200);
    for slot in [Slot(0), Slot(1)] {
        let own = |state: &BattleState| -> Vec<_> {
            let units = state.units.iter().filter(|unit| unit.owner == slot);
            units.take(100).map(|unit| (unit.id, unit.pos)).collect()
        };
        assert_eq!(own(state), own(&duel.state), "{slot:?}");
        let player = state.player(slot).expect("a player");
        for kind in UnitKind::ALL {
            let levels = &player.techs[kind as usize];
            let all = sim::data::techs_for(kind);
            assert!(all.iter().all(|&tech| levels.has(tech)), "{kind:?}");
        }
    }
    assert!(
        state
            .units
            .iter()
            .all(|unit| unit.kind == UnitKind::Summoner)
    );
    // The first groups come in the first tick: 4 for each Summoner.
    let mut state = scenario.state.clone();
    step(&mut state, &mut TickFrame::default());
    assert_eq!(state.units.len(), 200 + 800);
}
