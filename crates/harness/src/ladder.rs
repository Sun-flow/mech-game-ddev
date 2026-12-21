//! `mech-harness ladder [--seeds N]` (SPECS.md section 13.5): duels between
//! every two of the four builders, each match played as `play` plays one,
//! and one table of who won.
//!
//! The matches run on several threads, but each is a function of its seed
//! and its builders alone and they are counted in the order of pair, seed
//! and slot, so the table is the same on every run.

use protocol::match_file::MatchOutcome;

use crate::balance::table::Table;
use crate::play::{Asked, BUILDERS, NO_MATCH_FILE, play};
use crate::{fail, option_pairs, print_all, usage};

/// Section 13.5: "N is 100 unless `--seeds N` is given".
const SEEDS: u32 = 100;

/// Section 13.5: "a match is played until it is decided or 100 rounds were
/// played".
const ROUNDS: u32 = 100;

/// How a match ended for the pair that played it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ended {
    /// The builder in this slot won.
    Won(u8),
    /// A draw, or not decided after [`ROUNDS`] rounds.
    Draw,
}

/// One match to play: the pair's two builders as indices of [`BUILDERS`],
/// the first before the second in that order, the seed, and the slot the
/// first one sits in.
#[derive(Clone, Copy)]
struct Job {
    pair: [usize; 2],
    seed: u64,
    first_slot: u8,
}

/// What two builders did against each other: the matches each won, in the
/// pair's order, and the draws.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Tally {
    won: [u32; 2],
    draws: u32,
}

/// `mech-harness ladder ...`.
pub fn ladder_command(args: &[String]) -> u8 {
    let Some(seeds) = parse(args) else {
        return usage();
    };
    let jobs = jobs(seeds);
    let Some(ended) = play_all(&jobs) else {
        return fail(NO_MATCH_FILE);
    };
    print_all(&table(&tallies(&jobs, &ended), seeds))
}

/// Reads the options: `--seeds` at most once, a decimal number from 1.
/// Anything else is not understood.
fn parse(args: &[String]) -> Option<u32> {
    let mut seeds = None;
    for (option, value) in option_pairs(args)? {
        match option {
            "--seeds" if seeds.is_none() => {
                seeds = Some(value.parse::<u32>().ok().filter(|n| *n >= 1)?);
            }
            _ => return None,
        }
    }
    Some(seeds.unwrap_or(SEEDS))
}

/// Every match of the ladder, in the order they are counted: "each of the
/// six pairs plays the seeds 1 to N, each seed twice, once with either one
/// in slot 0".
fn jobs(seeds: u32) -> Vec<Job> {
    let mut jobs = Vec::new();
    for a in 0..BUILDERS.len() {
        for b in a + 1..BUILDERS.len() {
            for seed in 1..=u64::from(seeds) {
                for first_slot in 0..2 {
                    jobs.push(Job {
                        pair: [a, b],
                        seed,
                        first_slot,
                    });
                }
            }
        }
    }
    jobs
}

/// Plays one match with `play`'s own runner. `None` when it reached no
/// match file.
fn play_one(job: &Job) -> Option<Ended> {
    let [a, b] = job.pair.map(|index| BUILDERS[index].1);
    let builders = if job.first_slot == 0 { [a, b] } else { [b, a] };
    let file = play(&Asked::duel(job.seed, ROUNDS, builders))?;
    Some(match file.outcome {
        // A duel's teams are its slots (section 13.3).
        // A file may name no winner with a won outcome (section 13.3):
        // that is nobody's win.
        MatchOutcome::Won if file.winner_team <= 1 => Ended::Won(file.winner_team),
        _ => Ended::Draw,
    })
}

/// Plays every match, on as many threads as the machine offers; the
/// results are in the order of `jobs`. `None` when a match reached no match
/// file.
fn play_all(jobs: &[Job]) -> Option<Vec<Ended>> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut results: Vec<Option<Ended>> = vec![None; jobs.len()];
    let done = std::sync::Mutex::new(&mut results);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { break };
                    let result = play_one(job);
                    if let Ok(mut done) = done.lock() {
                        done[index] = result;
                    }
                }
            });
        }
    });
    results.into_iter().collect()
}

/// The tally of each pair, `[a][b]` for a before b in [`BUILDERS`]; the
/// other half of the square stays empty.
fn tallies(jobs: &[Job], ended: &[Ended]) -> [[Tally; 4]; 4] {
    let mut tallies = [[Tally::default(); 4]; 4];
    for (job, ended) in jobs.iter().zip(ended) {
        let [a, b] = job.pair;
        let tally = &mut tallies[a][b];
        match *ended {
            Ended::Won(slot) if slot == job.first_slot => tally.won[0] += 1,
            Ended::Won(_) => tally.won[1] += 1,
            Ended::Draw => tally.draws += 1,
        }
    }
    tallies
}

/// The table: "a cell holds the row's share of its 2N matches against the
/// column that the row won, as a percentage with one decimal, rounded half
/// up, then the pair's draws in brackets, as in `62.5% (3)`; a builder's
/// cell against itself is `-`".
fn table(tallies: &[[Tally; 4]; 4], seeds: u32) -> String {
    let matches = u64::from(seeds) * 2;
    let mut table = Table::with_row_names(BUILDERS.iter().map(|(name, _)| name));
    for (row, (name, _)) in BUILDERS.iter().enumerate() {
        let mut cells = vec![(*name).to_string()];
        for column in 0..BUILDERS.len() {
            cells.push(match row.cmp(&column) {
                std::cmp::Ordering::Equal => "-".to_string(),
                std::cmp::Ordering::Less => {
                    let tally = tallies[row][column];
                    cell(tally.won[0], tally.draws, matches)
                }
                std::cmp::Ordering::Greater => {
                    let tally = tallies[column][row];
                    cell(tally.won[1], tally.draws, matches)
                }
            });
        }
        table.row(cells);
    }
    table.into_text()
}

/// One cell: `won` of `matches` as a percentage with one decimal, rounded
/// half up, and the draws in brackets.
fn cell(won: u32, draws: u32, matches: u64) -> String {
    let tenths = (u64::from(won) * 2_000 + matches) / (matches * 2);
    format!("{}.{}% ({draws})", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_string()).collect()
    }

    #[test]
    fn section_13_5_the_seeds_are_100_unless_given() {
        assert_eq!(parse(&[]), Some(100));
        assert_eq!(parse(&args(&["--seeds", "7"])), Some(7));
        assert_eq!(parse(&args(&["--seeds", "0"])), None);
        assert_eq!(parse(&args(&["--seeds", "7", "--seeds", "7"])), None);
    }

    /// "Each of the six pairs plays the seeds 1 to N, each seed twice, once
    /// with either one in slot 0, so a pair plays 2N matches."
    #[test]
    fn section_13_5_a_pair_plays_each_seed_once_in_either_slot() {
        let jobs = jobs(3);
        assert_eq!(jobs.len(), 6 * 3 * 2);
        let first: Vec<(u64, u8)> = jobs[..6].iter().map(|j| (j.seed, j.first_slot)).collect();
        assert_eq!(first, [(1, 0), (1, 1), (2, 0), (2, 1), (3, 0), (3, 1)]);
        let pairs: Vec<[usize; 2]> = jobs.iter().step_by(6).map(|job| job.pair).collect();
        assert_eq!(pairs, [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]]);
    }

    /// A win is the pair's first builder's when the winning slot is the one
    /// it sat in.
    #[test]
    fn section_13_5_a_win_goes_to_the_builder_in_the_winning_slot() {
        let job = |first_slot| Job {
            pair: [1, 3],
            seed: 1,
            first_slot,
        };
        let jobs = [job(0), job(1), job(0), job(1), job(0)];
        let ended = [
            Ended::Won(0),
            Ended::Won(0),
            Ended::Won(1),
            Ended::Draw,
            Ended::Won(0),
        ];
        let tallies = tallies(&jobs, &ended);
        assert_eq!(
            tallies[1][3],
            Tally {
                won: [2, 2],
                draws: 1
            }
        );
        assert_eq!(tallies[3][1], Tally::default());
    }

    /// "As a percentage with one decimal, rounded half up, then the pair's
    /// draws in brackets, as in `62.5% (3)`."
    #[test]
    fn section_13_5_a_cell_is_the_share_won_and_the_draws() {
        assert_eq!(cell(5, 3, 8), "62.5% (3)");
        assert_eq!(cell(0, 0, 200), "0.0% (0)");
        assert_eq!(cell(200, 0, 200), "100.0% (0)");
        // 1 of 6 is 16.66...%, 1 of 16 is 6.25%, which rounds half up.
        assert_eq!(cell(1, 0, 6), "16.7% (0)");
        assert_eq!(cell(1, 0, 16), "6.3% (0)");
        assert_eq!(cell(1, 2, 3), "33.3% (2)");
    }

    /// The row's cell holds the row's wins, the column's cell the other's,
    /// and both the pair's draws.
    #[test]
    fn section_13_5_the_table_has_a_row_and_a_column_for_each_builder() {
        let mut tallies = [[Tally::default(); 4]; 4];
        for row in &mut tallies {
            for tally in row.iter_mut() {
                tally.draws = 2;
            }
        }
        tallies[0][3] = Tally {
            won: [1, 6],
            draws: 1,
        };
        assert_eq!(
            table(&tallies, 4),
            "| | random | easy | medium | hard |\n\
             | --- | --- | --- | --- | --- |\n\
             | random | - | 0.0% (2) | 0.0% (2) | 12.5% (1) |\n\
             | easy | 0.0% (2) | - | 0.0% (2) | 0.0% (2) |\n\
             | medium | 0.0% (2) | 0.0% (2) | - | 0.0% (2) |\n\
             | hard | 75.0% (1) | 0.0% (2) | 0.0% (2) | - |\n"
        );
    }
}
