//! `mech-harness scenario` (SPECS.md sections 13.5 and 13.8): the names it
//! lists, the lines it prints, its exit statuses (section 13.1), and the
//! golden digests committed in the `sim` crate.
//!
//! These tests run the program itself. The golden file is written by
//! running every listed scenario in turn (the CI step does the same):
//!
//! ```text
//! for name in $(mech-harness scenario --list); do
//!     mech-harness scenario "$name"
//! done > crates/sim/golden-digests.txt
//! ```

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Mutex;
use std::thread;

use protocol::hash::{state_digest, to_hex};
use sim::scenario;
use sim::state::{BattleStatus, TickFrame, step, write_state_bytes};

fn harness(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mech-harness"))
        .args(args)
        .output()
        .expect("mech-harness runs")
}

fn stdout_of(args: &[&str]) -> String {
    let output = harness(args);
    assert_eq!(output.status.code(), Some(0), "mech-harness {args:?}");
    assert!(
        output.stderr.is_empty(),
        "mech-harness {args:?} wrote errors"
    );
    String::from_utf8(output.stdout).expect("the output is text")
}

fn golden_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sim/golden-digests.txt")
}

/// The lines of the golden file, each without its line ending (a checkout
/// on Windows may turn `\n` into `\r\n`).
fn golden_lines() -> Vec<String> {
    let text = std::fs::read_to_string(golden_file()).expect("the golden digests are committed");
    text.lines().map(str::to_string).collect()
}

/// The second word of a line: the scenario's name.
fn name_of(line: &str) -> &str {
    line.split(' ').nth(1).unwrap_or("")
}

#[test]
fn list_prints_every_scenario_name_in_order() {
    let expected: String = scenario::names()
        .iter()
        .map(|name| format!("{name}\n"))
        .collect();
    assert_eq!(stdout_of(&["scenario", "--list"]), expected);
}

#[test]
fn arguments_it_does_not_understand_print_the_usage_and_give_status_2() {
    let cases: [&[&str]; 7] = [
        &[],
        &["nonsense"],
        &["scenario"],
        &["scenario", "no-such-scenario"],
        &["scenario", "--list", "extra"],
        &["scenario", "duel-2000", "extra"],
        &["scenario", "--lists"],
    ];
    for args in cases {
        let output = harness(args);
        assert_eq!(output.status.code(), Some(2), "mech-harness {args:?}");
        assert!(output.stdout.is_empty(), "mech-harness {args:?}");
        let usage = String::from_utf8_lossy(&output.stderr);
        assert!(usage.contains("usage"), "mech-harness {args:?}: {usage}");
        assert!(usage.contains("mech-harness scenario NAME"));
    }
}

/// The ticks R6.28 takes a digest at, for a battle that ends after `last`
/// ticks: 0, every multiple of 30 up to `last`, and `last` itself, once.
fn digest_ticks(last: u32) -> Vec<u32> {
    let mut ticks: Vec<u32> = (0..=last).step_by(30).collect();
    if !last.is_multiple_of(30) {
        ticks.push(last);
    }
    ticks
}

/// A scenario's lines are `digest NAME TICK HEX` at the ticks of R6.28 and
/// a last line `result NAME TICK OUTCOME WINNER_TEAM`. The tick-0 digest is
/// R6.27's digest of the scenario's state, and the battle ends on the tick
/// the simulation says.
#[test]
fn a_scenario_prints_its_digests_at_the_ticks_of_r6_28_then_its_result() {
    let name = "kinds-striker-vs-sentinel";
    let text = stdout_of(&["scenario", name]);
    let lines: Vec<&str> = text.lines().collect();
    assert!(text.ends_with('\n'));

    // The battle, run here.
    let mut state = scenario::build(name).expect("the scenario").state;
    let mut start = Vec::new();
    write_state_bytes(&state, &mut start);
    let mut frame = TickFrame::default();
    while step(&mut state, &mut frame) == BattleStatus::Running {}
    let last = state.tick;
    assert!(
        last > 30 && !last.is_multiple_of(30),
        "pick a scenario that ends between digests"
    );

    let (result, digests) = lines.split_last().expect("some lines");
    let ticks: Vec<u32> = digests
        .iter()
        .map(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            assert_eq!(words.len(), 4, "{line}");
            assert_eq!(words[0], "digest");
            assert_eq!(words[1], name);
            assert_eq!(words[3].len(), 32, "{line}");
            assert!(
                words[3]
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "{line}"
            );
            words[2].parse().expect("a tick")
        })
        .collect();
    assert_eq!(ticks, digest_ticks(last));
    assert_eq!(
        digests[0],
        format!("digest {name} 0 {}", to_hex(&state_digest(&start).0))
    );

    let words: Vec<&str> = result.split(' ').collect();
    assert_eq!(words.len(), 5, "{result}");
    assert_eq!(&words[..3], ["result", name, &last.to_string()]);
    assert_eq!(words[3], "win", "{result}");
    assert!(words[4] == "0" || words[4] == "1", "{result}");
}

/// Section 13.8: `duel-2000` is pinned over its first 300 ticks.
#[test]
fn duel_2000_is_run_for_300_ticks() {
    let text = stdout_of(&["scenario", "duel-2000"]);
    let ticks: Vec<u32> = text
        .lines()
        .filter(|line| line.starts_with("digest "))
        .map(|line| {
            line.split(' ')
                .nth(2)
                .and_then(|t| t.parse().ok())
                .expect("a tick")
        })
        .collect();
    assert_eq!(ticks, digest_ticks(300));
    assert_eq!(text.lines().last(), Some("result duel-2000 300 stopped -"));
}

/// Section 13.5: run twice, the output is byte-for-byte identical.
#[test]
fn running_a_scenario_twice_prints_the_same_bytes() {
    for name in ["techs-berserker", "walls-2"] {
        let first = harness(&["scenario", name]);
        let second = harness(&["scenario", name]);
        assert_eq!(first.status.code(), Some(0));
        assert_eq!(first.stdout, second.stdout, "{name}");
    }
}

/// Section 13.8: every golden scenario still prints the lines committed in
/// `crates/sim/golden-digests.txt`, which hold every listed scenario in the
/// order of the list. A difference means the simulation's behaviour has
/// changed: a deliberate rule change updates the file in the same pull
/// request as the spec change (the command is at the top of this file).
#[test]
fn every_golden_scenario_prints_its_committed_digests() {
    let golden = golden_lines();
    let names = scenario::names();

    // The file holds the scenarios in the order of the list, each once.
    let mut in_file: Vec<&str> = golden.iter().map(|line| name_of(line)).collect();
    in_file.dedup();
    assert_eq!(in_file, names, "the scenarios of the golden file");

    // The scenarios run side by side, as the debug build is slow; the
    // list is taken from its end, so the two long benchmarks start first.
    let queue = Mutex::new(names.iter().rev().copied().collect::<Vec<_>>());
    let failures = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().map_or(2, |n| n.get());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    // The lock is let go before the scenario runs.
                    let next = queue.lock().expect("the queue").pop();
                    let Some(name) = next else { break };
                    let printed = stdout_of(&["scenario", name]);
                    let committed: Vec<&str> = golden
                        .iter()
                        .filter(|line| name_of(line) == name)
                        .map(String::as_str)
                        .collect();
                    if printed.lines().collect::<Vec<_>>() != committed {
                        failures.lock().expect("the failures").push(name);
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().expect("the failures");
    failures.sort_unstable();
    assert!(
        failures.is_empty(),
        "these scenarios no longer print their golden digests: {failures:?}"
    );
}
