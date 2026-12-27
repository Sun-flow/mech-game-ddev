//! `mech-harness`: the headless command-line harness (SPECS.md section 13.5).
//!
//! The first word of the command line names a command; each command has
//! one function here that reads the rest of the line and returns the exit
//! status: 0 on success, 1 when a check fails or a file cannot be read, and
//! 2, after the usage text, for arguments it does not understand (section
//! 13.1).

#![forbid(unsafe_code)]

mod balance;
mod cards;
mod compare;
mod feedback;
mod ladder;
mod play;
mod replay;
mod report_match;
mod run;
mod scenarios;
mod situation;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

pub(crate) use scenarios::outcome_and_winner;

/// The usage text, printed with status 2 for arguments that are not
/// understood. Console output of the tools is outside the interface's text
/// table (section 13.5).
const USAGE: &str = "\
usage:
  mech-harness run FILE                    replay a match file and print its digests and results
  mech-harness verify FILE                 replay a match file and check it against what it recorded
  mech-harness xp FILE                     replay a match file and print each pack's level and experience
  mech-harness compare REPORT_A REPORT_B   name where two mismatch reports first differ
  mech-harness report-match REPORT --out FILE
                                           write out the match file a mismatch report holds
  mech-harness feedback FILE DIR           print a feedback file's codes and write its files into DIR
  mech-harness scenario NAME               run a golden scenario and print its digests
  mech-harness scenario --list             print the names of the golden scenarios
  mech-harness play --seed N --rounds R --builder A --builder B --out FILE [--layout L]
      [--starting-gold G] [--situation JSON]
                                           play a match of AI players (A and B: random,
                                           easy, medium or hard; L: duel, ffa-4 or rr-8;
                                           G: 0, 100 or 200; JSON: a file with the
                                           situation to start from) and write its match file
  mech-harness cards --seed S --rounds N [--situation JSON]
                                           print the reinforcement cards offered in the match
                                           play plays with seed S and two medium builders
  mech-harness ladder [--seeds N]          play duels between every two of random, easy,
                                           medium and hard, N seeds each (100 unless
                                           given), and print the table of who won
  mech-harness balance SUITE [--seeds N] [--budget G] [--walls W] [--csv FILE]
      [--card NAME[:KIND]] [--card-b NAME[:KIND]]
                                           run a balance suite (matrix, techs, mixes or a
                                           JSON file) of headless battles and print its tables;
                                           --card gives side A a card (improved:Ranger,
                                           munitions), --card-b side B
";

/// The game's version: every crate of the workspace shares it (section 7.2).
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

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
            "xp" => run::xp_command(rest),
            "compare" => compare::compare_command(rest),
            "report-match" => report_match::report_match_command(rest),
            "feedback" => feedback::feedback_command(rest),
            "scenario" => scenario_command(rest),
            "play" => play::play_command(rest),
            "cards" => cards::cards_command(rest),
            "ladder" => ladder::ladder_command(rest),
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

/// Prints `message` to the error stream and gives status 1: how every
/// command ends when a check fails or a file cannot be read or written.
fn fail(message: &str) -> u8 {
    eprintln!("{message}");
    1
}

/// The options of a command line as (option, value) pairs, in order, for
/// the commands whose options each take one value (`play`, `cards`,
/// `ladder`, `balance`);
/// `None` when the last option has no value.
fn option_pairs(args: &[String]) -> Option<Vec<(&str, &str)>> {
    args.chunks(2)
        .map(|pair| match pair {
            [option, value] => Some((option.as_str(), value.as_str())),
            _ => None,
        })
        .collect()
}

/// Writes the bytes of a match file to `path` as match files are written
/// (section 13.3): to `NAME.tmp` beside it, which then replaces it. Status
/// 0, or 1 with a line on the error stream when it cannot be written. The
/// commands that write a match file end with it (`play`, `report-match`).
fn write_match_file(path: &Path, bytes: &[u8]) -> u8 {
    match gamelog::write_replacing(path, bytes) {
        Ok(()) => 0,
        Err(_) => fail("The match file could not be written."),
    }
}

/// `mech-harness scenario NAME` and `mech-harness scenario --list`.
fn scenario_command(args: &[String]) -> u8 {
    let lines = match args {
        [flag] if flag == "--list" => scenarios::names().join("\n") + "\n",
        [name] => match scenarios::lines(name) {
            Some(lines) => lines,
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
