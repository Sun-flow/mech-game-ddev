//! Tests that need whole battles (SPECS.md section 15.6, package 19): worked
//! examples of section 8.13 played out by the whole tick rather than one
//! step, and the behaviour techs of the golden scenarios seen in action.

mod common;

use common::{Placed, duel, placed, run};
use sim::rules::{RoundOutcome, apply_round_result, new_match, round_result};
use sim::scenario;
use sim::{BattleEvent, LayoutId, Slot, TeamId, Tech, UnitId, UnitKind, WallLayoutId};

const SLOT_1: u32 = 0x0100_0000;

/// The ticks in which `attacker` made an attack, up to tick `last`.
fn attack_ticks(events: &[(u32, BattleEvent)], attacker: UnitId, last: u32) -> Vec<u32> {
    events
        .iter()
        .filter_map(|(tick, event)| match event {
            BattleEvent::Attacked { attacker: a, .. } if *a == attacker && *tick <= last => {
                Some(*tick)
            }
            _ => None,
        })
        .collect()
}

/// Worked example 2: with a target in range from tick 0, a Sentinel attacks
/// on ticks 0, 76, 151, 226, 301 and 376, and a Dragoon on 0, 110, 219, 328,
/// 437 and 546. Here the target is an enemy Sentinel that cannot die that
/// soon, and the attacker finds it by itself (R8.3).
#[test]
fn example_2_a_sentinel_and_a_dragoon_attack_on_the_ticks_of_their_interval() {
    // Sentinel range 80; the two stand 60 apart, closer than 9/10 of it.
    let sentinel = duel(
        &[],
        &[
            placed(0, UnitKind::Sentinel, 450, 840),
            placed(1, UnitKind::Sentinel, 510, 840),
        ],
        1,
    );
    let result = run(sentinel, 400);
    assert_eq!(
        attack_ticks(&result.events, UnitId(1), 400),
        [0, 76, 151, 226, 301, 376]
    );

    // Dragoon range 120; the Sentinel 100 away walks up to it, never out
    // of its range.
    let dragoon = duel(
        &[],
        &[
            placed(0, UnitKind::Dragoon, 430, 840),
            placed(1, UnitKind::Sentinel, 530, 840),
        ],
        1,
    );
    let result = run(dragoon, 560);
    assert_eq!(
        attack_ticks(&result.events, UnitId(1), 560),
        [0, 110, 219, 328, 437, 546]
    );
}

/// Worked example 12: with round seed 1, the first three shots that would
/// hit an evading Scout: hit, hit, dodged. An Interceptor (120 a shot, so
/// the Scout's 350 HP outlast two hits) shoots at a Scout with Evasion.
#[test]
fn example_12_with_round_seed_1_an_evading_scout_is_hit_hit_then_dodges() {
    let state = duel(
        &[&[], &[(UnitKind::Scout, Tech::Evasion)]],
        &[
            placed(0, UnitKind::Interceptor, 380, 840),
            placed(1, UnitKind::Scout, 580, 840),
        ],
        1,
    );
    let scout = UnitId(SLOT_1 | 1);
    let result = run(state, 600);
    let outcomes: Vec<&str> = result
        .events
        .iter()
        .filter_map(|(_, event)| match event {
            BattleEvent::Hit { victim, .. } if *victim == scout => Some("hit"),
            BattleEvent::Dodged { unit, .. } if *unit == scout => Some("dodged"),
            _ => None,
        })
        .take(3)
        .collect();
    assert_eq!(outcomes, ["hit", "hit", "dodged"]);
}

/// Worked example 15: the round's winner has 2 Strikers and 5 Chaff alive:
/// 2 x 66 + 5 x 5 = 157, and the loser goes from 3,000 to 2,843 LP. Here
/// the loser's one Chaff runs at the Strikers and is shot down before it
/// reaches anything.
#[test]
fn example_15_the_loser_pays_the_unit_values_of_the_winners_survivors() {
    let mut units: Vec<Placed> = vec![
        placed(0, UnitKind::Striker, 300, 820),
        placed(0, UnitKind::Striker, 300, 860),
    ];
    for i in 0..5 {
        units.push(placed(0, UnitKind::Chaff, 60, 800 + 20 * i));
    }
    units.push(placed(1, UnitKind::Chaff, 460, 840));
    let result = run(duel(&[], &units, 1), 5_400);

    assert!(result.over);
    assert!(
        result.last.tick < 300,
        "the battle took {} ticks",
        result.last.tick
    );
    let living = |kind| {
        result
            .last
            .units
            .iter()
            .filter(|u| u.alive && u.owner == Slot(0) && u.kind == kind)
            .count()
    };
    assert_eq!((living(UnitKind::Striker), living(UnitKind::Chaff)), (2, 5));

    let round = round_result(&result.last);
    assert_eq!(round.outcome, RoundOutcome::Win);
    assert_eq!(round.winner_team, Some(TeamId(0)));
    let mut match_state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    apply_round_result(&mut match_state, &round);
    assert_eq!(match_state.players[0].lp, 3_000);
    assert_eq!(match_state.players[1].lp, 2_843);
}

/// Worked example 16: at tick 5,400 player 0 has 4 living units and player 1
/// has 7: the round is a draw, player 0 loses 7 LP and player 1 loses 4.
/// Shields in Fortress Mode cannot move (speed 0), so two groups of them out
/// of each other's reach wait until the time runs out (R8.15).
#[test]
fn example_16_when_time_runs_out_each_player_pays_the_living_enemies() {
    let fortress: &[(UnitKind, Tech)] = &[(UnitKind::Shield, Tech::FortressMode)];
    let mut units: Vec<Placed> = (0..4)
        .map(|i| placed(0, UnitKind::Shield, 60, 600 + 60 * i))
        .collect();
    units.extend((0..7).map(|i| placed(1, UnitKind::Shield, 900, 600 + 60 * i)));
    let result = run(duel(&[fortress, fortress], &units, 1), 5_400);

    assert!(result.over);
    assert_eq!(result.last.tick, 5_400);
    assert!(result.last.units.iter().all(|unit| unit.alive));
    let round = round_result(&result.last);
    assert_eq!(round.outcome, RoundOutcome::Timeout);
    assert_eq!(round.winner_team, None);
    let losses: Vec<(Slot, i32)> = round.lp_losses.iter().map(|l| (l.slot, l.loss)).collect();
    assert_eq!(losses, [(Slot(0), 7), (Slot(1), 4)]);
}

/// Whether a run of the golden scenario `name` has an event that `wanted`
/// accepts.
fn scenario_shows(name: &str, wanted: impl Fn(&BattleEvent) -> bool) -> bool {
    let scenario = scenario::build(name).unwrap_or_else(|| panic!("no scenario {name}"));
    let result = run(scenario.state, scenario.ticks);
    result.events.iter().any(|(_, event)| wanted(event))
}

/// Whether a Scout dodges by Evasion alone in the golden scenario `name`,
/// whose Scouts' owner has Elusive too: the same battle is run with Elusive
/// taken away, so only an Evasion roll can dodge (R21.8).
fn evasion_alone_dodges_in(name: &str) -> bool {
    let scenario = scenario::build(name).unwrap_or_else(|| panic!("no scenario {name}"));
    let mut state = scenario.state;
    for player in &mut state.players {
        let techs = &mut player.techs[UnitKind::Scout as usize];
        techs.0[Tech::Elusive as usize - 1] = 0;
    }
    let result = run(state, scenario.ticks);
    let mut events = result.events.iter();
    events.any(|(_, event)| matches!(event, BattleEvent::Dodged { .. }))
}

/// Section 13.8, "every tech in use": the behaviour techs whose effect shows
/// as its own event do happen in the golden scenarios of their kind.
#[test]
fn the_tech_scenarios_set_the_behaviour_techs_off() {
    assert!(evasion_alone_dodges_in("techs-scout"), "Evasion");
    assert!(
        scenario_shows("techs-scout", |e| matches!(e, BattleEvent::Dodged { .. })),
        "Evasion and Elusive"
    );
    assert!(
        scenario_shows("techs-interceptor", |e| matches!(
            e,
            BattleEvent::RocketIntercepted { .. }
        )),
        "an Interceptor shooting down a rocket (Dual Weapon, Flak Burst)"
    );
    assert!(
        scenario_shows("techs-chaff", |e| matches!(e, BattleEvent::Spawned { .. })),
        "Scavenge"
    );
    assert!(
        scenario_shows("techs-sentinel", |e| matches!(
            e,
            BattleEvent::BarrierHit { .. }
        )),
        "the Sentinel's Barrier"
    );
    assert!(
        scenario_shows("techs-shield", |e| matches!(
            e,
            BattleEvent::BarrierHit { .. }
        )),
        "the Shield's barrier (Reflective Barrier)"
    );
}

/// Six Interceptors in front of six Artillery, with a Sentinel each side to
/// keep the battle going: rockets fly from the first second.
fn interceptors_under_fire(seed: u64) -> sim::BattleState {
    let mut units = vec![
        placed(0, UnitKind::Sentinel, 500, 700),
        placed(1, UnitKind::Sentinel, 500, 1_000),
    ];
    units.extend((0..6).map(|i| placed(0, UnitKind::Interceptor, 400 + 40 * i, 640)));
    units.extend((0..6).map(|i| placed(1, UnitKind::Artillery, 400 + 40 * i, 1_100)));
    duel(&[], &units, seed)
}

/// R8.7 (A186) in a whole battle: Interceptors shoot rockets down and, once
/// they have, miss some; a rocket that was missed is never shot at again,
/// by anybody; and no Interceptor's count is other than the rockets it shot
/// down.
#[test]
fn r8_7_in_a_battle_interceptors_miss_and_a_missed_rocket_is_left_alone() {
    let result = run(interceptors_under_fire(7), 900);

    let mut shot_down = std::collections::BTreeMap::new();
    let mut missed = Vec::new();
    for (_, event) in &result.events {
        match *event {
            BattleEvent::RocketIntercepted {
                interceptor,
                projectile,
                ..
            } => {
                assert!(
                    !missed.contains(&projectile),
                    "a missed rocket was shot down"
                );
                *shot_down.entry(interceptor).or_insert(0u16) += 1;
            }
            BattleEvent::InterceptionMissed { projectile, .. } => {
                assert!(
                    !missed.contains(&projectile),
                    "a missed rocket was shot at again"
                );
                missed.push(projectile);
            }
            _ => {}
        }
    }
    assert!(!shot_down.is_empty(), "no rocket was shot down");
    assert!(!missed.is_empty(), "no shot at a rocket missed");
    // The first shot of every Interceptor is made at 100: it cannot be the
    // one that missed.
    for (_, event) in &result.events {
        match *event {
            BattleEvent::RocketIntercepted { .. } => break,
            BattleEvent::InterceptionMissed { .. } => {
                panic!("a miss before any rocket was shot down")
            }
            _ => {}
        }
    }
    for unit in &result.last.units {
        let expected = shot_down.get(&unit.id).copied().unwrap_or(0);
        assert_eq!(unit.intercepts, expected, "unit {:?}", unit.id);
    }
}

/// R8.7 (A186): the count starts at 0 in every battle. The battle after one
/// in which Interceptors shot rockets down is created with every count at
/// 0, so every Interceptor's first shot is made at 100 again.
#[test]
fn r8_7_every_battle_starts_with_every_interceptors_count_at_0() {
    let first = run(interceptors_under_fire(7), 900);
    assert!(first.last.units.iter().any(|unit| unit.intercepts > 0));

    let next = interceptors_under_fire(8);
    assert!(next.units.iter().all(|unit| unit.intercepts == 0));
    assert!(
        next.units
            .iter()
            .all(|unit| unit.interception_chance() == 100)
    );
    assert!(next.projectiles.is_empty());
}

/// Section 6.1 with R8.7: the rolls of the fading interception come from
/// the battle's generator alone, so the same battle run twice gives the
/// same state after every tick, and another seed another battle.
#[test]
fn r8_7_the_same_battle_with_misses_run_twice_gives_the_same_states() {
    let first = run(interceptors_under_fire(7), 900);
    let second = run(interceptors_under_fire(7), 900);
    assert!(
        first
            .events
            .iter()
            .any(|(_, event)| matches!(event, BattleEvent::InterceptionMissed { .. }))
    );
    assert!(first.states == second.states, "the states differ");
    assert_eq!(first.events, second.events);
    assert_eq!(first.last, second.last);

    let other = run(interceptors_under_fire(8), 900);
    assert!(first.states != other.states);
}
