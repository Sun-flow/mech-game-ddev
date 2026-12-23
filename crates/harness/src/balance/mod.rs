//! `mech-harness balance SUITE [--seeds N] [--budget G] [--walls W] [--csv FILE]
//! [--card NAME[:KIND]] [--card-b NAME[:KIND]]`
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
pub(crate) mod table;

use std::path::PathBuf;

use crate::{fail, option_pairs, print_all, usage};
use army::{NoPlace, SideCard};
use run::{BattleResult, run_battle};
use suites::{Options, Suite};

/// What the command line asks for.
struct BalanceArgs {
    suite: String,
    options: Options,
    csv: Option<PathBuf>,
    /// The cards every side A holds (`--card`), and every side B
    /// (`--card-b`).
    cards: [Vec<SideCard>; 2],
}

/// `mech-harness balance ...`: status 0, or 1 when a file cannot be read or
/// written, a pack on a flank has no place in the arena, or a matchup of a
/// JSON suite misses its expected band.
pub fn balance_command(args: &[String]) -> u8 {
    let Some(asked) = parse(args) else {
        return usage();
    };
    let mut suite = match suites::built_in(&asked.suite, asked.options) {
        Some(suite) => suite,
        None => {
            let Ok(text) = std::fs::read_to_string(&asked.suite) else {
                return fail("The suite file could not be read.");
            };
            match suites::from_json(&text) {
                Ok(mut suite) => {
                    if let Some(seeds) = asked.options.seeds {
                        suite.seeds = seeds;
                    }
                    suite
                }
                Err(error) => return fail(&format!("The suite file is not valid: {error}")),
            }
        }
    };
    // Section 13.5: "the command line's come after" a suite file's own.
    let [for_a, for_b] = asked.cards;
    for matchup in &mut suite.matchups {
        for_a.iter().for_each(|&card| matchup.a.hold(card));
        for_b.iter().for_each(|&card| matchup.b.hold(card));
    }
    let (results, per_matchup) = match run_suite(&suite) {
        Ok(run) => run,
        Err(error) => return fail(&error),
    };
    let (text, all_pass) = report::report(&suite, &results, per_matchup);
    if let Some(path) = asked.csv
        && std::fs::write(path, report::csv(&suite, &results, per_matchup)).is_err()
    {
        return fail("The CSV file could not be written.");
    }
    let printed = print_all(&text);
    if printed != 0 || !all_pass {
        return 1;
    }
    0
}

/// Reads the options, in any order, each at most once but `--card` and
/// `--card-b`, which may come more than once.
fn parse(args: &[String]) -> Option<BalanceArgs> {
    let (suite, rest) = args.split_first()?;
    let mut options = Options {
        seeds: None,
        budget: None,
        walls: None,
    };
    let mut csv = None;
    let mut cards = [Vec::new(), Vec::new()];
    for (option, value) in option_pairs(rest)? {
        match option {
            "--seeds" if options.seeds.is_none() => {
                options.seeds = Some(value.parse().ok().filter(|&n: &u32| n >= 1)?);
            }
            "--budget" if options.budget.is_none() => {
                options.budget = Some(value.parse().ok().filter(|&g: &u32| g >= 100)?);
            }
            "--walls" if options.walls.is_none() => options.walls = Some(value.parse().ok()?),
            "--csv" if csv.is_none() => csv = Some(PathBuf::from(value)),
            "--card" => cards[0].push(SideCard::named(value).ok()?),
            "--card-b" => cards[1].push(SideCard::named(value).ok()?),
            _ => return None,
        }
    }
    Some(BalanceArgs {
        suite: suite.clone(),
        options,
        csv,
        cards,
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
/// per matchup. When a pack on a flank has no place in a battle (section
/// 13.5), no result is given: the error names the first such battle in job
/// order, so it is the same on every run.
fn run_suite(suite: &Suite) -> Result<(Vec<BattleResult>, usize), String> {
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
    let mut results: Vec<Option<Result<BattleResult, NoPlace>>> = vec![None; jobs.len()];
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
    let mut done = Vec::with_capacity(jobs.len());
    for (job, result) in jobs.iter().zip(results.into_iter().flatten()) {
        match result {
            Ok(result) => done.push(result),
            Err(NoPlace { kind }) => {
                return Err(format!(
                    "The suite cannot be run: in matchup {}, a pack of {} on the flank has no \
                     place in the arena (wall layout {}, seed {}).",
                    suite.matchups[job.matchup].id,
                    kind.name().to_lowercase(),
                    job.walls,
                    job.seed,
                ));
            }
        }
    }
    Ok((done, per_matchup))
}
