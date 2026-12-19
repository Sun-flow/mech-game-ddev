//! `mech-harness balance SUITE [--seeds N] [--budget G] [--walls W] [--csv FILE]`
//! (SPECS.md section 13.5): runs a balance suite of headless battles and
//! prints its tables.
//!
//! SUITE is `matrix`, `techs`, `mixes` or the path of a JSON suite file.
//! The packs of each side are placed in a fixed formation ([`army`]), the
//! battle is created and run as a match runs it, and each matchup is run
//! once per seed and wall layout with each side in each slot. The report is
//! the same, byte for byte, on every run: battles run on several threads,
//! but their results are put back in matchup order.

mod army;
mod report;
mod run;
mod suites;
mod table;

use std::path::PathBuf;

use crate::{print_all, usage};
use run::{BattleResult, run_battle};
use suites::{Options, Suite};

/// What the command line asks for.
struct BalanceArgs {
    suite: String,
    options: Options,
    csv: Option<PathBuf>,
}

/// `mech-harness balance ...`: status 0, or 1 when a file cannot be read or
/// written or a matchup of a JSON suite misses its expected band.
pub fn balance_command(args: &[String]) -> u8 {
    let Some(asked) = parse(args) else {
        return usage();
    };
    let suite = match suites::built_in(&asked.suite, asked.options) {
        Some(suite) => suite,
        None => {
            let Ok(text) = std::fs::read_to_string(&asked.suite) else {
                eprintln!("The suite file could not be read.");
                return 1;
            };
            match suites::from_json(&text) {
                Ok(mut suite) => {
                    if let Some(seeds) = asked.options.seeds {
                        suite.seeds = seeds;
                    }
                    suite
                }
                Err(error) => {
                    eprintln!("The suite file is not valid: {error}");
                    return 1;
                }
            }
        }
    };
    let (results, per_matchup) = run_suite(&suite);
    let (text, all_pass) = report::report(&suite, &results, per_matchup);
    if let Some(path) = asked.csv
        && std::fs::write(path, report::csv(&suite, &results, per_matchup)).is_err()
    {
        eprintln!("The CSV file could not be written.");
        return 1;
    }
    let printed = print_all(&text);
    if printed != 0 || !all_pass {
        return 1;
    }
    0
}

/// Reads the options, in any order, each at most once.
fn parse(args: &[String]) -> Option<BalanceArgs> {
    let (suite, rest) = args.split_first()?;
    let mut options = Options {
        seeds: None,
        budget: None,
        walls: None,
    };
    let mut csv = None;
    let mut rest = rest.iter();
    while let Some(option) = rest.next() {
        let value = rest.next()?;
        match option.as_str() {
            "--seeds" if options.seeds.is_none() => {
                options.seeds = Some(value.parse().ok().filter(|&n: &u32| n >= 1)?);
            }
            "--budget" if options.budget.is_none() => {
                options.budget = Some(value.parse().ok().filter(|&g: &u32| g >= 100)?);
            }
            "--walls" if options.walls.is_none() => options.walls = Some(value.parse().ok()?),
            "--csv" if csv.is_none() => csv = Some(PathBuf::from(value)),
            _ => return None,
        }
    }
    Some(BalanceArgs {
        suite: suite.clone(),
        options,
        csv,
    })
}

/// One battle to run: its matchup, wall layout, seed and A's slot.
#[derive(Clone, Copy)]
struct Job {
    matchup: usize,
    walls: u8,
    seed: u64,
    a_slot: u8,
}

/// Runs every battle of `suite`; the results are in job order (matchup,
/// then wall layout, then seed, then A's slot), with the number of battles
/// per matchup.
fn run_suite(suite: &Suite) -> (Vec<BattleResult>, usize) {
    let mut jobs = Vec::new();
    for matchup in 0..suite.matchups.len() {
        for &walls in &suite.walls {
            for seed in 1..=u64::from(suite.seeds) {
                for a_slot in 0..2 {
                    jobs.push(Job {
                        matchup,
                        walls,
                        seed,
                        a_slot,
                    });
                }
            }
        }
    }
    let per_matchup = suite.walls.len() * suite.seeds as usize * 2;
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut results: Vec<Option<BattleResult>> = vec![None; jobs.len()];
    let done = std::sync::Mutex::new(&mut results);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { break };
                    let m = &suite.matchups[job.matchup];
                    let result = run_battle(&m.a, &m.b, job.a_slot, job.walls, job.seed);
                    if let Ok(mut done) = done.lock() {
                        done[index] = Some(result);
                    }
                }
            });
        }
    });
    (results.into_iter().flatten().collect(), per_matchup)
}
