//! The Summoner in whole battles (SPECS.md sections 13.8 and 21.9; rules
//! R21.12 to R21.15 and R21.19): its golden scenarios run the same twice,
//! Thralls are summoned in them, and the header's `spawns` is, after every
//! tick, the number of living spawns of each player.

mod common;

use common::{bytes, run};
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, BattleState, Slot, Tech, UnitKind};

/// The golden scenarios that field a Summoner (section 13.8).
const WITH_A_SUMMONER: [&str; 4] = [
    "kinds-summoner-vs-striker",
    "kinds-summoner-vs-sentinel",
    "kinds-summoner-vs-ranger",
    "techs-summoner",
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
        assert!(first.states.len() > 210, "{name} ended before a Thrall");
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

/// R21.14: the first Thralls appear in the 210th tick (T = 209), one for
/// each Summoner alive then, and none before.
#[test]
fn the_first_thralls_appear_in_the_210th_tick() {
    for name in WITH_A_SUMMONER {
        let scenario = build(name);
        let result = run(scenario.state, scenario.ticks);
        let first = result
            .events
            .iter()
            .find_map(|(tick, event)| match event {
                BattleEvent::Spawned { unit, .. } => Some((*tick, *unit)),
                _ => None,
            })
            .expect("a unit is spawned");
        let thrall = result.last.unit(first.1).expect("the spawned unit");
        // A Summoner's side has no Scavenge and no Chaff Bay in these: the
        // first unit spawned is a Thrall, in tick 209.
        assert_eq!(thrall.kind, UnitKind::Thrall, "{name}");
        assert_eq!(first.0, 209, "{name}");
        assert!(first.1.is_spawned());
    }
}

/// R21.19: after every tick `spawns` holds each player's living spawns, the
/// unit list is in ID order, and every Thrall has the pack and the team of
/// a Summoner of its owner.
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
        for thrall in state.units.iter().filter(|u| u.kind == UnitKind::Thrall) {
            let summoner = start
                .units
                .iter()
                .find(|u| u.pack_id == thrall.pack_id)
                .expect("the pack of a Summoner");
            assert_eq!(summoner.kind, UnitKind::Summoner, "{name}");
            assert_eq!(summoner.owner, thrall.owner);
            assert_eq!(summoner.team, thrall.team);
            assert_eq!(thrall.level, summoner.level);
            assert!(!thrall.copied);
        }
        // The bytes of the digest hold the count: a state that differs in
        // it alone has other bytes.
        let mut other = state.clone();
        other.spawns[7] += 1;
        assert!(bytes(&state) != bytes(&other));
    }
}

/// Section 13.8: in `techs-summoner` the Summoner's player owns every tech
/// the Summoner has that is built, Ranged Spawns and Soul Link among them,
/// so its Thralls shoot bullets and are linked.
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
    assert!(levels.has(Tech::RangedSpawns));
    assert!(levels.has(Tech::SoulLink));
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
