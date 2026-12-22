//! Chaff Bay in the fixed scenarios (SPECS.md sections 9.3 and 13.8, A194):
//! the golden scenario in which its spawn is seen to fire, and the two
//! benchmark scenarios, whose players own it with every other tech.

mod common;

use common::run;
use sim::scenario;
use sim::{BattleEvent, BattleState, Slot, Tech, UnitId, UnitKind};

/// The golden scenario whose Sentinel player owns Chaff Bay (section 13.8).
const CHAFF_BAY_DUEL: &str = "kinds-striker-vs-sentinel";

fn build(name: &str) -> BattleState {
    scenario::build(name)
        .unwrap_or_else(|| panic!("no scenario {name}"))
        .state
}

fn owns_chaff_bay(state: &BattleState, slot: u8) -> bool {
    let player = state.player(Slot(slot)).expect("a player of the battle");
    player.techs[UnitKind::Sentinel as usize].has(Tech::ChaffBay)
}

/// Section 13.8: in `kinds-striker-vs-sentinel` the player who fields the
/// Sentinels owns Chaff Bay and no other tech, the other player none; a
/// Sentinel dies in the run, and in the tick of its death five Chaff of its
/// owner appear, each a living unit of the Sentinel's pack.
#[test]
fn section_13_8_chaff_bay_is_seen_to_fire_in_its_golden_scenario() {
    let scenario = scenario::build(CHAFF_BAY_DUEL).expect("the scenario");
    let start = scenario.state.clone();
    assert!(owns_chaff_bay(&start, 1));
    assert!(!owns_chaff_bay(&start, 0));
    for player in &start.players {
        for kind in UnitKind::ALL {
            for tech in Tech::ALL {
                let expected =
                    player.slot == Slot(1) && kind == UnitKind::Sentinel && tech == Tech::ChaffBay;
                let owned = player.techs[kind as usize].has(tech);
                assert_eq!(owned, expected, "{:?} {kind:?} {tech:?}", player.slot);
            }
        }
    }
    let is_sentinel = |id: UnitId| {
        let unit = start.unit(id);
        unit.is_some_and(|unit| unit.kind == UnitKind::Sentinel && unit.owner == Slot(1))
    };

    let result = run(scenario.state, scenario.ticks);

    // The first Sentinel to die, and the spawns of that tick.
    let (tick, victim) = result
        .events
        .iter()
        .find_map(|(tick, event)| match event {
            BattleEvent::Died { victim, .. } if is_sentinel(*victim) => Some((*tick, *victim)),
            _ => None,
        })
        .expect("a Sentinel dies in the run");
    let died_then = |event: &BattleEvent| matches!(event, BattleEvent::Died { victim, .. } if is_sentinel(*victim));
    let spawned_then = |event: &BattleEvent| matches!(event, BattleEvent::Spawned { unit, .. } if unit.owner() == Slot(1));
    let in_that_tick = || result.events.iter().filter(|(t, _)| *t == tick);
    let deaths = in_that_tick().filter(|(_, event)| died_then(event)).count();
    let spawns = in_that_tick()
        .filter(|(_, event)| spawned_then(event))
        .count();
    assert_eq!(
        spawns,
        5 * deaths,
        "five Chaff for each Sentinel, tick {tick}"
    );
    // Nobody has Scavenge, so every spawn of the run is the bay's, and
    // player 0, without the tech and without Sentinels, spawns none.
    let all_spawns: Vec<UnitId> = result
        .events
        .iter()
        .filter_map(|(_, event)| match event {
            BattleEvent::Spawned { unit, .. } => Some(*unit),
            _ => None,
        })
        .collect();
    assert!(all_spawns.iter().all(|unit| unit.owner() == Slot(1)));
    let sentinels_dead = result
        .events
        .iter()
        .filter(|(_, event)| died_then(event))
        .count();
    assert_eq!(all_spawns.len(), 5 * sentinels_dead);
    // Each is a Chaff at level 1 that counts for a Sentinel pack.
    let packs: Vec<_> = start.units.iter().map(|unit| unit.pack_id).collect();
    for id in &all_spawns {
        let chaff = result.last.unit(*id).expect("a spawned unit of the battle");
        assert_eq!((chaff.kind, chaff.level), (UnitKind::Chaff, 1), "{id:?}");
        assert!(packs.contains(&chaff.pack_id), "{id:?}");
    }
    let first = start.unit(victim).expect("the Sentinel");
    let its_chaff = result.last.unit(all_spawns[0]).expect("the first Chaff");
    assert!(all_spawns[0].is_spawned());
    // The first death of the tick is the first to be processed (R8.10).
    let first_of_tick = in_that_tick()
        .find_map(|(_, event)| match event {
            BattleEvent::Died { victim, .. } if is_sentinel(*victim) => Some(*victim),
            _ => None,
        })
        .expect("a death in that tick");
    assert_eq!(first_of_tick, victim);
    assert_eq!(its_chaff.pack_id, first.pack_id);
}

/// Section 13.8: `techs-sentinel` owns Chaff Bay with the Sentinel's other
/// techs, but loses no Sentinel, so nothing spawns there.
#[test]
fn section_13_8_techs_sentinel_owns_chaff_bay_and_loses_no_sentinel() {
    let scenario = scenario::build("techs-sentinel").expect("the scenario");
    assert!(owns_chaff_bay(&scenario.state, 0));
    let result = run(scenario.state, scenario.ticks);
    let spawned = |event: &BattleEvent| matches!(event, BattleEvent::Spawned { .. });
    assert!(!result.events.iter().any(|(_, event)| spawned(event)));
}

/// Section 9.3: both players of `duel-2000` own every tech of every kind,
/// Chaff Bay among them; nobody in `ffa-5000` owns a tech.
#[test]
fn section_9_3_the_players_of_duel_2000_own_chaff_bay() {
    let duel = build("duel-2000");
    assert!(owns_chaff_bay(&duel, 0));
    assert!(owns_chaff_bay(&duel, 1));
    let ffa = build("ffa-5000");
    for player in &ffa.players {
        assert!(!owns_chaff_bay(&ffa, player.slot.0), "{:?}", player.slot);
    }
}
