//! Determinism tests (SPECS.md section 13.8, HR1, TC4): the same battle run
//! twice gives the same state, and so the same digest, at every tick; a
//! battle of eight teams on `test-8` runs to the end.
//!
//! `sim` cannot hash (R5.1), so these tests compare the canonical bytes of
//! R6.26, which are what the digest is taken of: equal bytes give equal
//! digests. That the bytes cover every state field is package 14's test
//! (`hr9_changing_any_field_changes_the_bytes` in `state/digest.rs`).

mod common;

use common::{bytes, run};
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, step};

/// Golden scenarios that between them have every kind, techs, walls and
/// eight teams, and that run to their end.
const SAMPLE: [&str; 5] = [
    "kinds-scout-vs-chaff",
    "techs-chaff",
    "techs-interceptor",
    "walls-4",
    "ffa-8",
];

fn build(name: &str) -> Scenario {
    scenario::build(name).unwrap_or_else(|| panic!("no scenario {name}"))
}

#[test]
fn the_same_battle_run_twice_gives_the_same_state_at_every_tick() {
    for name in SAMPLE {
        let scenario = build(name);
        let first = run(scenario.state.clone(), scenario.ticks);
        let second = run(build(name).state, scenario.ticks);
        assert!(first.states.len() > 30, "{name} ended at once");
        assert_eq!(first.states.len(), second.states.len(), "{name}: the ticks");
        for (tick, (a, b)) in first.states.iter().zip(&second.states).enumerate() {
            assert!(a == b, "{name}: the states differ after {tick} ticks");
        }
        assert_eq!(first.events, second.events, "{name}: the events");
        assert_eq!(first.last, second.last, "{name}");
    }
}

#[test]
fn duel_2000_runs_the_same_twice() {
    let scenario = build("duel-2000");
    let first = run(scenario.state.clone(), 30);
    let second = run(scenario.state, 30);
    assert_eq!(first.states.len(), 31);
    assert!(first.states == second.states, "the states differ");
    assert_eq!(first.events, second.events);
}

/// The tick keeps nothing between ticks outside the state (section 6.6):
/// a fresh working frame for every tick gives the same battle as one frame
/// reused throughout.
#[test]
fn a_fresh_tick_frame_for_every_tick_changes_nothing() {
    for name in ["techs-chaff", "walls-2"] {
        let scenario = build(name);
        let reused = run(scenario.state.clone(), scenario.ticks);
        let mut state = scenario.state;
        let mut states = vec![bytes(&state)];
        while state.tick < scenario.ticks {
            let mut frame = TickFrame::default();
            let status = step(&mut state, &mut frame);
            states.push(bytes(&state));
            if status == BattleStatus::Over {
                break;
            }
        }
        assert!(states == reused.states, "{name}");
    }
}

/// Everything that decides the rest of a battle is in its state: a copy
/// taken in the middle of a battle, run on with a new frame, ends exactly as
/// the original does.
#[test]
fn a_copy_of_a_battle_taken_in_the_middle_ends_the_same() {
    for name in ["techs-shield", "walls-5"] {
        let scenario = build(name);
        let whole = run(scenario.state.clone(), scenario.ticks);
        let halfway = run(scenario.state, 150);
        assert!(!halfway.over, "{name} is over before tick 150");
        let rest = run(halfway.last.clone(), scenario.ticks);
        assert_eq!(rest.states[0], halfway.states[150]);
        assert!(rest.states[..] == whole.states[150..], "{name}");
        assert_eq!(rest.last, whole.last, "{name}");
    }
}

/// TC4: a battle with 8 teams on `test-8` runs to the end (R8.15): at most
/// one team has a living unit and no projectile is left, or the time ran out.
#[test]
fn a_battle_of_eight_teams_on_test_8_runs_to_the_end() {
    let scenario = build("ffa-8");
    assert_eq!(scenario.state.players.len(), 8);
    let result = run(scenario.state, 2_700);
    assert!(result.over, "the battle is not over after 2,700 ticks");
    let last = &result.last;
    let mut living_teams: Vec<_> = last
        .units
        .iter()
        .filter(|unit| unit.alive)
        .map(|unit| unit.team)
        .collect();
    living_teams.sort_unstable();
    living_teams.dedup();
    assert!(
        last.tick == 2_700 || (living_teams.len() <= 1 && last.projectiles.is_empty()),
        "over at tick {} with teams {living_teams:?} alive",
        last.tick
    );
    // Units of every team fought: some unit of each team was hit.
    for slot in 0..8u8 {
        assert!(
            last.units
                .iter()
                .any(|unit| unit.owner.0 == slot && unit.damage_soaked > 0),
            "slot {slot} was never hit"
        );
    }
}
