//! `mech-bench`: the simulation benchmark (SPECS.md sections 9.3 and 13.6).
//!
//! `mech-bench duel-2000` measures budgets 1, 2 and 4, `mech-bench ffa-5000`
//! budget 3, `mech-bench field` budget 10; `mech-bench ffa4-3000` budgets
//! 11 and 12 and `mech-bench rr8-4000` budget 13, the second milestone's
//! (section 16.9); with no argument it runs them all. It prints one line per budget (the name, the measured value, the
//! limit, and `ok` or `over`) and exits with status 1 if a first-milestone
//! limit is exceeded, 0 otherwise, and 2 after the usage text for arguments
//! it does not understand (section 13.1). It times itself with the standard
//! library's monotonic clock (R5.3).

#![forbid(unsafe_code)]

use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use protocol::hash::battle_digest;
use sim::field::rebuild_field;
use sim::num::TeamId;
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, step};

/// The usage text. Console output of the tools is outside the interface's
/// text table (section 13.5).
const USAGE: &str = "\
usage: mech-bench [duel-2000 | ffa-5000 | field | ffa4-3000 | rr8-4000]
  with no argument, every benchmark runs
";

/// Section 9.3: ticks run before timing starts; they do not count towards
/// the scenario's run.
const WARM_UP_TICKS: u32 = 30;

/// Section 9.3: budgets 4 and 10 are the median of this many runs.
const REPEATS: usize = 100;

/// One benchmark of the command line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Bench {
    /// Budgets 1, 2 and 4.
    Duel2000,
    /// Budget 3.
    Ffa5000,
    /// Budget 10.
    Field,
    /// Budgets 11 and 12 (section 16.9).
    Ffa4_3000,
    /// Budget 13 (section 16.9).
    Rr8_4000,
}

/// The benchmarks the arguments ask for, or `None` when they are not
/// understood.
fn parse(args: &[String]) -> Option<Vec<Bench>> {
    match args {
        // Section 16.9: "with no argument runs them after the others".
        [] => Some(vec![
            Bench::Duel2000,
            Bench::Ffa5000,
            Bench::Field,
            Bench::Ffa4_3000,
            Bench::Rr8_4000,
        ]),
        [one] => match one.as_str() {
            "duel-2000" => Some(vec![Bench::Duel2000]),
            "ffa-5000" => Some(vec![Bench::Ffa5000]),
            "field" => Some(vec![Bench::Field]),
            "ffa4-3000" => Some(vec![Bench::Ffa4_3000]),
            "rr8-4000" => Some(vec![Bench::Rr8_4000]),
            _ => None,
        },
        _ => None,
    }
}

/// One measured budget of section 9.3.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Measurement {
    /// The budget's number in the table of section 9.3.
    budget: u8,
    /// What was measured, and on what.
    name: String,
    /// The measured value.
    value: Duration,
    /// The limit.
    limit: Duration,
    /// Which milestone holds the budget to its limit.
    held: Held,
}

/// Section 9.3: `mech-bench` "exits with status 1 if a first-milestone
/// limit is exceeded".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Held {
    /// A first-milestone limit: going over it fails the run.
    First,
    /// Budget 3: "reported in the first milestone, enforced later".
    Later,
    /// Budgets 11 to 13 are "second-milestone budgets" (section 16.9):
    /// reported, and read against their limits on the reference machine
    /// (AC80).
    Second,
}

impl Measurement {
    /// Whether the value is above the limit.
    fn over(&self) -> bool {
        self.value > self.limit
    }

    /// Whether this measurement makes the run fail.
    fn fails(&self) -> bool {
        self.held == Held::First && self.over()
    }

    /// The printed line: budget, name, value, limit, `ok` or `over`.
    fn line(&self) -> String {
        let verdict = if self.over() { "over" } else { "ok" };
        let note = match self.held {
            Held::First => "",
            Held::Later => " (reported, not enforced in the first milestone)",
            Held::Second => " (second milestone)",
        };
        format!(
            "budget {:>2}  {:<52} {:>10}  limit {:>9}  {verdict}{note}",
            self.budget,
            self.name,
            milliseconds(self.value),
            milliseconds(self.limit),
        )
    }
}

/// A duration in milliseconds with three decimals, e.g. `3.042 ms`.
fn milliseconds(duration: Duration) -> String {
    let micros = duration.as_micros();
    format!("{}.{:03} ms", micros / 1_000, micros % 1_000)
}

/// The median of `samples`: the middle one, or the lower of the two middle
/// ones for an even count; zero for none.
fn median(mut samples: Vec<Duration>) -> Duration {
    samples.sort_unstable();
    let middle = samples.len().saturating_sub(1) / 2;
    samples.get(middle).copied().unwrap_or_default()
}

/// What timing a run of a scenario gave.
struct TickTimes {
    /// How many ticks were timed.
    count: u32,
    /// Their average.
    average: Duration,
    /// The slowest one.
    slowest: Duration,
}

/// Section 9.3: runs [`WARM_UP_TICKS`] untimed ticks of `scenario`, then
/// times every tick of its run (`scenario.ticks`, or until the battle ends).
fn time_ticks(scenario: &Scenario) -> TickTimes {
    let mut state = scenario.state.clone();
    let mut frame = TickFrame::default();
    for _ in 0..WARM_UP_TICKS {
        if step(&mut state, &mut frame) == BattleStatus::Over {
            break;
        }
    }
    let mut count = 0u32;
    let mut total = Duration::ZERO;
    let mut slowest = Duration::ZERO;
    while count < scenario.ticks {
        let start = Instant::now();
        let status = step(&mut state, &mut frame);
        let took = start.elapsed();
        count += 1;
        total += took;
        slowest = slowest.max(took);
        if status == BattleStatus::Over {
            break;
        }
    }
    TickTimes {
        count,
        average: total.checked_div(count).unwrap_or_default(),
        slowest,
    }
}

/// Section 16.9, budget 13: "a tick is one step of every board that is not
/// over, in board order, on one thread, timed as one; the 30 ticks that are
/// not timed come first". The run lasts the boards' ticks, or until every
/// board is over.
fn time_board_ticks(boards: &[Scenario]) -> TickTimes {
    let mut states: Vec<(BattleStateOf, bool)> = boards
        .iter()
        .map(|board| ((board.state.clone(), TickFrame::default()), false))
        .collect();
    let limit = boards.iter().map(|board| board.ticks).max().unwrap_or(0);
    let step_all = |states: &mut Vec<(BattleStateOf, bool)>| {
        for ((state, frame), over) in states.iter_mut() {
            if !*over {
                *over = step(state, frame) == BattleStatus::Over;
            }
        }
    };
    for _ in 0..WARM_UP_TICKS {
        step_all(&mut states);
    }
    let mut count = 0u32;
    let mut total = Duration::ZERO;
    let mut slowest = Duration::ZERO;
    while count < limit && states.iter().any(|(_, over)| !over) {
        let start = Instant::now();
        step_all(&mut states);
        let took = start.elapsed();
        count += 1;
        total += took;
        slowest = slowest.max(took);
    }
    TickTimes {
        count,
        average: total.checked_div(count).unwrap_or_default(),
        slowest,
    }
}

/// A board's battle with the working memory of its ticks.
type BattleStateOf = (sim::BattleState, TickFrame);

/// Budget 4: the median of [`REPEATS`] digests of the tick-0 state of
/// `scenario`, each the canonical bytes (R6.26) and their hash (R6.27).
fn time_digest(scenario: &Scenario) -> Duration {
    let mut bytes = Vec::new();
    let samples = (0..REPEATS)
        .map(|_| {
            let start = Instant::now();
            black_box(battle_digest(&scenario.state, &mut bytes));
            start.elapsed()
        })
        .collect();
    median(samples)
}

/// Budget 10: the median of [`REPEATS`] rebuilds of team 0's field on the
/// tick-0 state of `scenario`.
fn time_field(scenario: &Scenario) -> Duration {
    let mut state = scenario.state.clone();
    let samples = (0..REPEATS)
        .map(|_| {
            let start = Instant::now();
            rebuild_field(&mut state, TeamId(0));
            black_box(&state.fields);
            start.elapsed()
        })
        .collect();
    median(samples)
}

/// Builds a scenario that `sim` lists.
fn scenario(name: &str) -> Option<Scenario> {
    let built = scenario::build(name);
    if built.is_none() {
        eprintln!("mech-bench: sim has no scenario {name}");
    }
    built
}

/// Runs one benchmark and returns its measurements, or `None` if its
/// scenario cannot be built.
fn run(bench: Bench) -> Option<Vec<Measurement>> {
    let ms = Duration::from_millis;
    let measurements = match bench {
        Bench::Duel2000 => {
            let duel = scenario("duel-2000")?;
            let digest = time_digest(&duel);
            let ticks = time_ticks(&duel);
            vec![
                Measurement {
                    budget: 1,
                    name: format!("duel-2000: tick, average of {}", ticks.count),
                    value: ticks.average,
                    limit: ms(8),
                    held: Held::First,
                },
                Measurement {
                    budget: 2,
                    name: "duel-2000: tick, slowest".to_string(),
                    value: ticks.slowest,
                    limit: ms(16),
                    held: Held::First,
                },
                Measurement {
                    budget: 4,
                    name: format!("duel-2000: state digest at tick 0, median of {REPEATS}"),
                    value: digest,
                    limit: ms(2),
                    held: Held::First,
                },
            ]
        }
        Bench::Ffa5000 => {
            let ffa = scenario("ffa-5000")?;
            let ticks = time_ticks(&ffa);
            vec![Measurement {
                budget: 3,
                name: format!("ffa-5000: tick, average of {}", ticks.count),
                value: ticks.average,
                limit: ms(20),
                held: Held::Later,
            }]
        }
        Bench::Field => {
            let duel = scenario("duel-2000")?;
            vec![Measurement {
                budget: 10,
                name: format!("duel-2000: team 0 field rebuild, median of {REPEATS}"),
                value: time_field(&duel),
                limit: ms(3),
                held: Held::First,
            }]
        }
        Bench::Ffa4_3000 => {
            let ffa = scenario("ffa4-3000")?;
            let ticks = time_ticks(&ffa);
            vec![
                Measurement {
                    budget: 11,
                    name: format!("ffa4-3000: tick, average of {}", ticks.count),
                    value: ticks.average,
                    limit: ms(12),
                    held: Held::Second,
                },
                Measurement {
                    budget: 12,
                    name: "ffa4-3000: tick, slowest".to_string(),
                    value: ticks.slowest,
                    limit: ms(24),
                    held: Held::Second,
                },
            ]
        }
        Bench::Rr8_4000 => {
            let Some(boards) = scenario::build_boards("rr8-4000") else {
                eprintln!("mech-bench: sim has no scenario rr8-4000");
                return None;
            };
            let ticks = time_board_ticks(&boards);
            vec![Measurement {
                budget: 13,
                name: format!(
                    "rr8-4000: one step of every board, average of {}",
                    ticks.count
                ),
                value: ticks.average,
                limit: ms(12),
                held: Held::Second,
            }]
        }
    };
    Some(measurements)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(benches) = parse(&args) else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let mut failed = false;
    for bench in benches {
        let Some(measurements) = run(bench) else {
            return ExitCode::from(1);
        };
        for measurement in measurements {
            println!("{}", measurement.line());
            failed |= measurement.fails();
        }
    }
    ExitCode::from(u8::from(failed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    fn measurement(value_us: u64, limit_ms: u64, enforced: bool) -> Measurement {
        let held = if enforced { Held::First } else { Held::Later };
        Measurement {
            budget: 1,
            name: "duel-2000: tick, average of 900".to_string(),
            value: Duration::from_micros(value_us),
            limit: Duration::from_millis(limit_ms),
            held,
        }
    }

    #[test]
    fn section_13_6_no_argument_runs_every_benchmark_and_one_names_one() {
        assert_eq!(
            parse(&args(&[])),
            Some(vec![
                Bench::Duel2000,
                Bench::Ffa5000,
                Bench::Field,
                Bench::Ffa4_3000,
                Bench::Rr8_4000,
            ])
        );
        assert_eq!(parse(&args(&["ffa4-3000"])), Some(vec![Bench::Ffa4_3000]));
        assert_eq!(parse(&args(&["rr8-4000"])), Some(vec![Bench::Rr8_4000]));
        assert_eq!(parse(&args(&["duel-2000"])), Some(vec![Bench::Duel2000]));
        assert_eq!(parse(&args(&["ffa-5000"])), Some(vec![Bench::Ffa5000]));
        assert_eq!(parse(&args(&["field"])), Some(vec![Bench::Field]));
    }

    #[test]
    fn section_13_1_other_arguments_are_not_understood() {
        for words in [
            &["duel"][..],
            &["--list"],
            &["field", "field"],
            &["FIELD"],
            &[""],
        ] {
            assert_eq!(parse(&args(words)), None, "{words:?}");
        }
    }

    #[test]
    fn section_9_3_the_median_of_100_is_the_middle_value() {
        let samples: Vec<Duration> = (1..=100).rev().map(Duration::from_micros).collect();
        assert_eq!(median(samples), Duration::from_micros(50));
        let three = vec![3, 1, 2]
            .into_iter()
            .map(Duration::from_micros)
            .collect();
        assert_eq!(median(three), Duration::from_micros(2));
        assert_eq!(median(Vec::new()), Duration::ZERO);
    }

    #[test]
    fn section_9_3_a_value_above_its_limit_is_over_and_only_an_enforced_one_fails() {
        let at_limit = measurement(8_000, 8, true);
        assert!(!at_limit.over() && !at_limit.fails());
        assert!(at_limit.line().ends_with(" ok"), "{}", at_limit.line());

        let over = measurement(8_001, 8, true);
        assert!(over.over() && over.fails());
        assert!(over.line().ends_with(" over"), "{}", over.line());

        let reported = measurement(25_000, 20, false);
        assert!(reported.over() && !reported.fails());
        assert!(reported.line().contains(" over (reported"));
    }

    #[test]
    fn section_9_3_a_line_names_the_budget_the_value_and_the_limit() {
        let line = measurement(3_042, 8, true).line();
        assert!(line.starts_with("budget  1  duel-2000: tick, average of 900"));
        assert!(line.contains(" 3.042 ms"), "{line}");
        assert!(line.contains("limit  8.000 ms"), "{line}");
        assert_eq!(milliseconds(Duration::from_nanos(16_700_400)), "16.700 ms");
    }

    /// Section 16.9: budgets 11 to 13 are "second-milestone budgets": one
    /// over its limit is printed as over, and the exit status stays that of
    /// the first-milestone limits (section 9.3).
    #[test]
    fn section_16_9_a_second_milestone_budget_is_reported() {
        let over = Measurement {
            budget: 13,
            name: "rr8-4000: one step of every board, average of 900".to_string(),
            value: Duration::from_micros(12_001),
            limit: Duration::from_millis(12),
            held: Held::Second,
        };
        assert!(over.over() && !over.fails());
        assert!(over.line().starts_with("budget 13  rr8-4000: one step"));
        assert!(over.line().ends_with(" over (second milestone)"));
    }

    /// Section 16.9: "a tick is one step of every board that is not over,
    /// in board order ... timed as one; the 30 ticks that are not timed
    /// come first": the count is that of the board that runs longest after
    /// them, and no more than the scenario's ticks.
    #[test]
    fn section_16_9_rr8_4000_times_one_step_of_every_board_as_one_tick() {
        let mut boards = scenario::build_boards("rr8-4000").expect("rr8-4000");
        assert_eq!(boards.len(), 4);
        // How long each board runs on its own, to at most 50 ticks.
        let longest = boards
            .iter()
            .map(|board| {
                let mut state = board.state.clone();
                let mut frame = TickFrame::default();
                let mut ticks = 0u32;
                while ticks < 50 && step(&mut state, &mut frame) != BattleStatus::Over {
                    ticks += 1;
                }
                ticks
            })
            .max()
            .expect("four boards");
        assert_eq!(longest, 50, "the boards run past the warm-up");
        for board in &mut boards {
            board.ticks = 5;
        }
        let times = time_board_ticks(&boards);
        assert_eq!(times.count, 5);
        assert!(times.slowest >= times.average);
        assert_eq!(time_board_ticks(&[]).count, 0);
    }
}
