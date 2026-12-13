//! `mech-harness`: the headless command-line harness (SPECS.md section 13.5).
//!
//! The first word of the command line names a command; each command has
//! one function here that reads the rest of the line and returns the exit
//! status: 0 on success, 1 when a check fails or a file cannot be read, and
//! 2, after the usage text, for arguments it does not understand (section
//! 13.1).

#![forbid(unsafe_code)]

mod balance;
mod compare;
mod feedback;
mod play;
mod replay;
mod report_match;
mod run;

use std::io::{self, Write};
use std::process::ExitCode;

use protocol::hash::{DIGEST_EVERY_TICKS, battle_digest, to_hex};
use sim::BattleState;
use sim::rules::{RoundOutcome, RoundResult, round_result};
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, step};

/// The usage text, printed with status 2 for arguments that are not
/// understood. Console output of the tools is outside the interface's text
/// table (section 13.5).
const USAGE: &str = "\
usage:
  mech-harness run FILE                    replay a match file and print its digests and results
  mech-harness verify FILE                 replay a match file and check it against what it recorded
  mech-harness compare REPORT_A REPORT_B   name where two mismatch reports first differ
  mech-harness report-match REPORT --out FILE
                                           write out the match file a mismatch report holds
  mech-harness feedback FILE DIR           print a feedback file's codes and write its files into DIR
  mech-harness scenario NAME               run a golden scenario and print its digests
  mech-harness scenario --list             print the names of the golden scenarios
  mech-harness play --seed N --rounds R --builder A --builder B --out FILE
                                           play a match of two AI players (A and B: random
                                           or counter) and write its match file
  mech-harness balance SUITE [--seeds N] [--budget G] [--walls W] [--csv FILE]
                                           run a balance suite (matrix, techs, mixes or a
                                           JSON file) of headless battles and print its tables
";

/// The game's version: every crate of the workspace shares it (section 7.2).
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Section 13.8: the benchmark scenarios of section 9.3 run 900 ticks, but
/// their golden digests cover only the first 300 ticks of each.
const BENCHMARK_GOLDEN_TICKS: u32 = 300;

/// The scenarios whose golden run is cut at [`BENCHMARK_GOLDEN_TICKS`].
const BENCHMARK_SCENARIOS: [&str; 2] = ["duel-2000", "ffa-5000"];

fn main() -> ExitCode {
    // Section 13.1: an argument that is not UTF-8 is not understood.
    let Ok(args) = std::env::args_os()
        .skip(1)
        .map(std::ffi::OsString::into_string)
        .collect::<Result<Vec<String>, _>>()
    else {
        return ExitCode::from(usage());
    };
    let status = match args.split_first() {
        Some((command, rest)) => match command.as_str() {
            "run" => run::run_command(rest),
            "verify" => run::verify_command(rest),
            "compare" => compare::compare_command(rest),
            "report-match" => report_match::report_match_command(rest),
            "feedback" => feedback::feedback_command(rest),
            "scenario" => scenario_command(rest),
            "play" => play::play_command(rest),
            "balance" => balance::balance_command(rest),
            _ => usage(),
        },
        None => usage(),
    };
    ExitCode::from(status)
}

/// Prints the usage text to the error stream and gives status 2.
fn usage() -> u8 {
    eprint!("{USAGE}");
    2
}

/// `mech-harness scenario NAME` and `mech-harness scenario --list`.
fn scenario_command(args: &[String]) -> u8 {
    let lines = match args {
        [flag] if flag == "--list" => scenario::names().join("\n") + "\n",
        [name] => match scenario::build(name) {
            Some(scenario) => golden_lines(scenario),
            None => return usage(),
        },
        _ => return usage(),
    };
    print_all(&lines)
}

/// Writes `text` to standard output: status 0, or 1 if it cannot be written.
fn print_all(text: &str) -> u8 {
    let mut out = io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

/// How many ticks the golden run of `scenario` lasts at most.
fn golden_ticks(scenario: &Scenario) -> u32 {
    if BENCHMARK_SCENARIOS.contains(&scenario.name) {
        scenario.ticks.min(BENCHMARK_GOLDEN_TICKS)
    } else {
        scenario.ticks
    }
}

/// Runs `scenario` and returns the lines `mech-harness scenario` prints:
///
/// - `digest NAME TICK HEX` for the state at tick 0, after every tick whose
///   new count is a multiple of 30, and for the final state, once for a tick
///   that is both (the ticks of R6.28);
/// - a last line `result NAME TICK OUTCOME WINNER_TEAM`: TICK is the final
///   tick; OUTCOME is `win`, `draw` or `timeout` (R8.16, the words of the
///   event log) when the battle is over, or `stopped` when the run reached
///   its tick limit first; WINNER_TEAM is the winning team's number, or `-`.
fn golden_lines(scenario: Scenario) -> String {
    let limit = golden_ticks(&scenario);
    let name = scenario.name;
    let mut state = scenario.state;
    let mut frame = TickFrame::default();
    let mut bytes = Vec::new();
    let mut lines = digest_line(name, &state, &mut bytes);
    let mut over = false;
    while state.tick < limit && !over {
        over = step(&mut state, &mut frame) == BattleStatus::Over;
        let last = over || state.tick >= limit;
        if last || state.tick.is_multiple_of(DIGEST_EVERY_TICKS) {
            lines.push_str(&digest_line(name, &state, &mut bytes));
        }
    }
    let (outcome, winner) = if over {
        outcome_and_winner(&round_result(&state))
    } else {
        ("stopped", "-".to_string())
    };
    lines.push_str(&format!(
        "result {name} {} {outcome} {winner}\n",
        state.tick
    ));
    lines
}

/// The OUTCOME and WINNER_TEAM of a `result` line: `win`, `draw` or
/// `timeout` (R8.16, the words of the event log), and the winning team's
/// number or `-`.
fn outcome_and_winner(result: &RoundResult) -> (&'static str, String) {
    let outcome = match result.outcome {
        RoundOutcome::Win => "win",
        RoundOutcome::Draw => "draw",
        RoundOutcome::Timeout => "timeout",
    };
    let winner = result
        .winner_team
        .map_or_else(|| "-".to_string(), |team| team.0.to_string());
    (outcome, winner)
}

/// The line `digest NAME TICK HEX` for `state`, its digest taken as R6.27
/// says. `bytes` is reused for the canonical bytes.
fn digest_line(name: &str, state: &BattleState, bytes: &mut Vec<u8>) -> String {
    let digest = battle_digest(state, bytes);
    format!("digest {name} {} {}\n", state.tick, to_hex(&digest.0))
}
