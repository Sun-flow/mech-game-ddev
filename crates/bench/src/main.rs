//! `mech-bench`: the simulation benchmark (SPECS.md sections 9.3 and 13.6).
//!
//! `mech-bench duel-2000` measures budgets 1, 2 and 4, `mech-bench ffa-5000`
//! budget 3, `mech-bench field` budget 10; `mech-bench ffa4-3000` budgets
//! 11 and 12 and `mech-bench rr8-4000` budget 13, the second milestone's
//! (section 16.9); `mech-bench summoners-200` holds the Summoner's scenario
//! to budgets 1, 2 and 4 (section 9.3, AC144); with no argument it runs them all. It prints one line per budget (the name, the measured value, the
//! limit, and `ok` or `over`) and exits with status 1 if a first- or
//! second-milestone limit is exceeded (Q317), 0 otherwise, and 2 after the usage text for arguments
//! it does not understand (section 13.1). It times itself with the standard
//! library's monotonic clock (R5.3).
//!
//! `mech-bench steps` judges no budget: for both scenarios it prints the
//! average time of each part of the tick and its share of the whole tick
//! (section 9.3; Q293). It reads the clock in the hook of `sim`'s tick
//! (section 6.6), since `sim` reads none.

#![forbid(unsafe_code)]

use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use protocol::hash::battle_digest;
use sim::BattleState;
use sim::field::{rebuild_field, work_out_field};
use sim::num::TeamId;
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, TickFrame, TickPart, step, step_with};

/// The usage text. Console output of the tools is outside the interface's
/// text table (section 13.5).
const USAGE: &str = "\
usage: mech-bench [duel-2000 | ffa-5000 | field | ffa4-3000 | rr8-4000 | summoners-200 | steps]
  with no argument, every budget's benchmark runs
  steps prints the time of each part of the tick and judges no budget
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
    /// Budgets 1, 2 and 4 on `summoners-200` (section 9.3, AC144).
    Summoners200,
}

/// What the command line asks for.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Run {
    /// These budgets' benchmarks, in this order.
    Budgets(Vec<Bench>),
    /// `steps`: the tick's parts, for both scenarios; no budget is judged.
    Steps,
}

impl Bench {
    /// Every benchmark with the word that asks for it, in the order a run
    /// without an argument takes them: section 16.9, "with no argument runs
    /// them after the others".
    const ALL: [(Bench, &'static str); 6] = [
        (Bench::Duel2000, "duel-2000"),
        (Bench::Ffa5000, "ffa-5000"),
        (Bench::Field, "field"),
        (Bench::Ffa4_3000, "ffa4-3000"),
        (Bench::Rr8_4000, "rr8-4000"),
        // Section 13.6: run last.
        (Bench::Summoners200, "summoners-200"),
    ];
}

/// What the arguments ask for, or `None` when they are not understood.
fn parse(args: &[String]) -> Option<Run> {
    match args {
        [] => Some(Run::Budgets(
            Bench::ALL.iter().map(|(bench, _)| *bench).collect(),
        )),
        [one] if one == "steps" => Some(Run::Steps),
        [one] => Bench::ALL
            .iter()
            .find(|(_, word)| word == one)
            .map(|(bench, _)| Run::Budgets(vec![*bench])),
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
/// limit, or one of the second-milestone limits of section 16.9, is
/// exceeded" (Q317).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Held {
    /// A first-milestone limit: going over it fails the run.
    First,
    /// Budget 3: "reported in the first milestone, enforced later".
    Later,
    /// Budgets 11 to 13 are "second-milestone budgets" (section 16.9):
    /// going over one fails the run, as a first-milestone limit does (Q317).
    Second,
}

/// One row of the budget table of section 9.3 or 16.9.
struct Budget {
    /// Its number in the table.
    number: u8,
    /// Its limit, in milliseconds.
    limit_ms: u64,
    /// Which milestone holds it to its limit.
    held: Held,
}

/// Budget 1: a tick of `duel-2000`, on average.
const DUEL_TICK_AVERAGE: Budget = Budget::new(1, 8, Held::First);
/// Budget 2: the slowest tick of `duel-2000`.
const DUEL_TICK_SLOWEST: Budget = Budget::new(2, 16, Held::First);
/// Budget 3: a tick of `ffa-5000`, on average.
const FFA_TICK_AVERAGE: Budget = Budget::new(3, 20, Held::Later);
/// Budget 4: the state digest of `duel-2000`.
const DUEL_DIGEST: Budget = Budget::new(4, 2, Held::First);
/// Budget 10: one team's field rebuild on `duel-2000`.
const DUEL_FIELD: Budget = Budget::new(10, 3, Held::First);
/// Budget 11: a tick of `ffa4-3000`, on average.
const FFA4_TICK_AVERAGE: Budget = Budget::new(11, 12, Held::Second);
/// Budget 12: the slowest tick of `ffa4-3000`.
const FFA4_TICK_SLOWEST: Budget = Budget::new(12, 24, Held::Second);
/// Budget 13: one step of every board of `rr8-4000`, on average.
const RR8_TICK_AVERAGE: Budget = Budget::new(13, 12, Held::Second);

impl Budget {
    const fn new(number: u8, limit_ms: u64, held: Held) -> Budget {
        Budget {
            number,
            limit_ms,
            held,
        }
    }

    /// This budget measured as `value`; `name` says what was measured, and
    /// on what.
    fn measured(&self, name: String, value: Duration) -> Measurement {
        Measurement {
            budget: self.number,
            name,
            value,
            limit: Duration::from_millis(self.limit_ms),
            held: self.held,
        }
    }
}

impl Measurement {
    /// Whether the value is above the limit.
    fn over(&self) -> bool {
        self.value > self.limit
    }

    /// Whether this measurement makes the run fail.
    fn fails(&self) -> bool {
        self.held != Held::Later && self.over()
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

impl TickTimes {
    /// `budget` measured as the average tick of the scenario `on`.
    fn average_for(&self, budget: &Budget, on: &str) -> Measurement {
        let name = format!("{on}: tick, average of {}", self.count);
        budget.measured(name, self.average)
    }

    /// `budget` measured as the slowest tick of the scenario `on`.
    fn slowest_for(&self, budget: &Budget, on: &str) -> Measurement {
        budget.measured(format!("{on}: tick, slowest"), self.slowest)
    }
}

/// The ticks timed so far in a run.
#[derive(Default)]
struct Timed {
    /// How many.
    count: u32,
    /// The time they took together.
    total: Duration,
    /// The slowest one.
    slowest: Duration,
}

impl Timed {
    /// Times `tick` as one more tick, and gives what it returned.
    fn time<T>(&mut self, tick: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let out = tick();
        let took = start.elapsed();
        self.count += 1;
        self.total += took;
        self.slowest = self.slowest.max(took);
        out
    }

    /// The count, the average and the slowest of the ticks timed.
    fn times(&self) -> TickTimes {
        TickTimes {
            count: self.count,
            average: self.total.checked_div(self.count).unwrap_or_default(),
            slowest: self.slowest,
        }
    }
}

/// A battle being run, with the working memory of its ticks.
struct Running {
    state: sim::BattleState,
    frame: TickFrame,
    /// Whether its last tick ended it.
    over: bool,
}

impl Running {
    /// The battle of `scenario` at tick 0.
    fn new(scenario: &Scenario) -> Running {
        Running {
            state: scenario.state.clone(),
            frame: TickFrame::default(),
            over: false,
        }
    }

    /// Section 9.3: the battle of `scenario` after [`WARM_UP_TICKS`] ticks,
    /// which are not timed and do not count towards the scenario's run.
    fn warmed_up(scenario: &Scenario) -> Running {
        let mut battle = Running::new(scenario);
        warm_up(std::slice::from_mut(&mut battle));
        battle
    }

    /// One tick.
    fn step(&mut self) -> BattleStatus {
        let status = step(&mut self.state, &mut self.frame);
        self.over = status == BattleStatus::Over;
        status
    }

    /// One tick, with `hook` called after each of its parts (section 6.6).
    fn step_with(&mut self, hook: impl FnMut(TickPart)) -> BattleStatus {
        let status = step_with(&mut self.state, &mut self.frame, hook);
        self.over = status == BattleStatus::Over;
        status
    }
}

/// One step of every battle that is not over, in order.
fn step_each(battles: &mut [Running]) {
    for battle in battles.iter_mut().filter(|battle| !battle.over) {
        battle.step();
    }
}

/// Section 9.3: the [`WARM_UP_TICKS`] ticks run before timing starts, for
/// every battle that is not over by then.
fn warm_up(battles: &mut [Running]) {
    for _ in 0..WARM_UP_TICKS {
        step_each(battles);
    }
}

/// Section 9.3: runs [`WARM_UP_TICKS`] untimed ticks of `scenario`, then
/// times every tick of its run (`scenario.ticks`, or until the battle ends).
fn time_ticks(scenario: &Scenario) -> TickTimes {
    time_ticks_to_the_last(scenario).0
}

/// [`time_ticks`], and the state its run ends with.
fn time_ticks_to_the_last(scenario: &Scenario) -> (TickTimes, BattleState) {
    let mut battle = Running::warmed_up(scenario);
    let mut timed = Timed::default();
    while timed.count < scenario.ticks {
        if timed.time(|| battle.step()) == BattleStatus::Over {
            break;
        }
    }
    (timed.times(), battle.state)
}

/// Section 16.9, budget 13: "a tick is one step of every board that is not
/// over, in board order, on one thread, timed as one; the 30 ticks that are
/// not timed come first". The run lasts the boards' ticks, or until every
/// board is over.
fn time_board_ticks(boards: &[Scenario]) -> TickTimes {
    let limit = boards.iter().map(|board| board.ticks).max().unwrap_or(0);
    let mut boards: Vec<Running> = boards.iter().map(Running::new).collect();
    warm_up(&mut boards);
    let mut timed = Timed::default();
    while timed.count < limit && boards.iter().any(|board| !board.over) {
        timed.time(|| step_each(&mut boards));
    }
    timed.times()
}

/// The scenarios of `mech-bench steps`, in the order it runs them.
const STEPS_SCENARIOS: [&str; 2] = ["duel-2000", "ffa-5000"];

/// The printed name of a part of the tick.
fn part_name(part: TickPart) -> &'static str {
    match part {
        TickPart::Fields => "step 1 fields",
        TickPart::GridBeforeTargets => "grid rebuild before step 2",
        TickPart::Targets => "step 2 targets",
        TickPart::Movement => "step 3 movement",
        TickPart::GridAfterMovement => "grid rebuild after step 3",
        TickPart::Timers => "step 4 timers",
        TickPart::Interception => "step 5 interception",
        TickPart::Attacks => "step 6 attacks",
        TickPart::Projectiles => "step 7 projectiles",
        TickPart::KillEffects => "step 8 kill effects",
        TickPart::End => "step 9 end",
    }
}

/// The place of a part in [`TickPart::ALL`].
fn part_index(part: TickPart) -> usize {
    TickPart::ALL
        .iter()
        .position(|other| *other == part)
        .unwrap_or_default()
}

/// What timing the parts of a scenario's ticks gave.
#[derive(Clone, PartialEq, Eq, Debug)]
struct StepTimes {
    /// The scenario's name.
    scenario: &'static str,
    /// How many ticks were timed.
    ticks: u32,
    /// The time spent in each part over all of them, in nanoseconds, in the
    /// order of [`TickPart::ALL`].
    totals_ns: [u64; TickPart::ALL.len()],
}

/// Section 9.3: runs [`WARM_UP_TICKS`] untimed ticks of `scenario`, then
/// times each part of every tick of its run through the tick's hook.
fn time_steps(scenario: &Scenario) -> StepTimes {
    let mut battle = Running::warmed_up(scenario);
    let mut ticks = 0u32;
    let mut totals_ns = [0u64; TickPart::ALL.len()];
    while ticks < scenario.ticks {
        let mut last = Instant::now();
        let status = battle.step_with(|part| {
            let now = Instant::now();
            let took = u64::try_from(now.duration_since(last).as_nanos()).unwrap_or(u64::MAX);
            let total = &mut totals_ns[part_index(part)];
            *total = total.saturating_add(took);
            last = now;
        });
        ticks += 1;
        if status == BattleStatus::Over {
            break;
        }
    }
    StepTimes {
        scenario: scenario.name,
        ticks,
        totals_ns,
    }
}

/// The shares of `parts` in their sum, in tenths of a percent, rounded so
/// that they add up to 1,000 (100.0%): each is rounded down, and the tenths
/// left over go to the parts that lost the largest fractions, the earlier
/// one first among equals. All zero when the sum is zero. The bench scene
/// of `game` rounds its phases the same way with a copy of this function:
/// the two crates share no crate this would belong in (section 5.1).
fn shares(parts: &[u64]) -> Vec<u32> {
    let sum: u128 = parts.iter().map(|part| u128::from(*part)).sum();
    if sum == 0 {
        return vec![0; parts.len()];
    }
    let mut shares = Vec::with_capacity(parts.len());
    let mut lost = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        let scaled = u128::from(*part) * 1_000;
        shares.push(u32::try_from(scaled / sum).unwrap_or(u32::MAX));
        lost.push((scaled % sum, index));
    }
    let given: u32 = shares.iter().sum();
    lost.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, index) in lost.iter().take(1_000usize.saturating_sub(given as usize)) {
        shares[*index] += 1;
    }
    shares
}

/// Tenths of a percent as a percentage with one decimal, e.g. `41.7%`.
fn percent(tenths: u32) -> String {
    format!("{}.{}%", tenths / 10, tenths % 10)
}

impl StepTimes {
    /// The printed lines: a heading, one line per part in the tick's order
    /// (name, average time per tick, share of the whole tick) and the total,
    /// the sum of the parts.
    fn lines(&self) -> Vec<String> {
        let ticks = u64::from(self.ticks.max(1));
        let average = |total_ns: u64| milliseconds(Duration::from_nanos(total_ns / ticks));
        let row = |name: &str, total_ns: u64, tenths: u32| {
            format!(
                "  {:<28} {:>10}  {:>6}",
                name,
                average(total_ns),
                percent(tenths)
            )
        };
        let mut lines = vec![format!(
            "steps  {}: the tick's parts, average of {}",
            self.scenario, self.ticks
        )];
        let shares = shares(&self.totals_ns);
        for ((part, total_ns), tenths) in TickPart::ALL.iter().zip(self.totals_ns).zip(&shares) {
            lines.push(row(part_name(*part), total_ns, *tenths));
        }
        let sum = self
            .totals_ns
            .iter()
            .fold(0u64, |sum, total| sum.saturating_add(*total));
        lines.push(row("total", sum, shares.iter().sum()));
        lines
    }
}

/// `mech-bench steps`: prints the parts of the tick for both scenarios.
/// False if a scenario cannot be built.
fn run_steps() -> bool {
    for name in STEPS_SCENARIOS {
        let Some(built) = scenario(name) else {
            return false;
        };
        for line in time_steps(&built).lines() {
            println!("{line}");
        }
    }
    true
}

/// Section 9.3: the median time of [`REPEATS`] runs of `once`.
fn median_of_repeats(mut once: impl FnMut()) -> Duration {
    let samples = (0..REPEATS)
        .map(|_| {
            let start = Instant::now();
            once();
            start.elapsed()
        })
        .collect();
    median(samples)
}

/// Budget 4: the median of [`REPEATS`] digests of `state`, each the
/// canonical bytes (R6.26) and their hash (R6.27).
fn time_digest(state: &BattleState) -> Duration {
    let mut bytes = Vec::new();
    median_of_repeats(|| {
        black_box(battle_digest(state, &mut bytes));
    })
}

/// Budget 10: the median of [`REPEATS`] rebuilds of team 0's field, its
/// cells worked out each time, on the
/// tick-0 state of `scenario`.
fn time_field(scenario: &Scenario) -> Duration {
    let mut state = scenario.state.clone();
    median_of_repeats(|| {
        rebuild_field(&mut state, TeamId(0));
        work_out_field(&mut state, TeamId(0));
        black_box(&state.fields);
    })
}

/// What `sim` built for the scenario `name`; says so when it built nothing.
fn built<T>(name: &str, built: Option<T>) -> Option<T> {
    if built.is_none() {
        eprintln!("mech-bench: sim has no scenario {name}");
    }
    built
}

/// Builds a scenario that `sim` lists.
fn scenario(name: &str) -> Option<Scenario> {
    built(name, scenario::build(name))
}

/// Runs one benchmark and returns its measurements, or `None` if its
/// scenario cannot be built.
fn run(bench: Bench) -> Option<Vec<Measurement>> {
    let measurements = match bench {
        Bench::Duel2000 => {
            let on = "duel-2000";
            let duel = scenario(on)?;
            // Of the tick-0 state.
            let digest = time_digest(&duel.state);
            let ticks = time_ticks(&duel);
            let digest_name = format!("{on}: state digest at tick 0, median of {REPEATS}");
            vec![
                ticks.average_for(&DUEL_TICK_AVERAGE, on),
                ticks.slowest_for(&DUEL_TICK_SLOWEST, on),
                DUEL_DIGEST.measured(digest_name, digest),
            ]
        }
        Bench::Ffa5000 => {
            let on = "ffa-5000";
            let ticks = time_ticks(&scenario(on)?);
            vec![ticks.average_for(&FFA_TICK_AVERAGE, on)]
        }
        Bench::Field => {
            let on = "duel-2000";
            let duel = scenario(on)?;
            let name = format!("{on}: team 0 field rebuild, median of {REPEATS}");
            vec![DUEL_FIELD.measured(name, time_field(&duel))]
        }
        Bench::Ffa4_3000 => {
            let on = "ffa4-3000";
            let ticks = time_ticks(&scenario(on)?);
            vec![
                ticks.average_for(&FFA4_TICK_AVERAGE, on),
                ticks.slowest_for(&FFA4_TICK_SLOWEST, on),
            ]
        }
        Bench::Rr8_4000 => {
            let on = "rr8-4000";
            let ticks = time_board_ticks(&built(on, scenario::build_boards(on))?);
            let name = format!("{on}: one step of every board, average of {}", ticks.count);
            vec![RR8_TICK_AVERAGE.measured(name, ticks.average)]
        }
        Bench::Summoners200 => {
            // Section 9.3: the limits of budgets 1, 2 and 4, the digest
            // that of the run's last state, where the unit list is longest
            // (P79.3).
            let on = "summoners-200";
            let (ticks, last) = time_ticks_to_the_last(&scenario(on)?);
            let digest_name = format!("{on}: state digest at the last tick, median of {REPEATS}");
            vec![
                ticks.average_for(&DUEL_TICK_AVERAGE, on),
                ticks.slowest_for(&DUEL_TICK_SLOWEST, on),
                DUEL_DIGEST.measured(digest_name, time_digest(&last)),
            ]
        }
    };
    Some(measurements)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let benches = match parse(&args) {
        Some(Run::Budgets(benches)) => benches,
        // Reported only: the times never fail the run (section 9.3).
        Some(Run::Steps) => return ExitCode::from(u8::from(!run_steps())),
        None => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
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
            name: "duel-2000: tick, average of 1800".to_string(),
            value: Duration::from_micros(value_us),
            limit: Duration::from_millis(limit_ms),
            held,
        }
    }

    #[test]
    fn section_13_6_no_argument_runs_every_benchmark_and_one_names_one() {
        let budgets = |benches: &[Bench]| Some(Run::Budgets(benches.to_vec()));
        assert_eq!(
            parse(&args(&[])),
            budgets(&[
                Bench::Duel2000,
                Bench::Ffa5000,
                Bench::Field,
                Bench::Ffa4_3000,
                Bench::Rr8_4000,
                // Section 13.6: the Summoner's scenario is run last.
                Bench::Summoners200,
            ])
        );
        assert_eq!(
            parse(&args(&["summoners-200"])),
            budgets(&[Bench::Summoners200])
        );
        assert_eq!(parse(&args(&["ffa4-3000"])), budgets(&[Bench::Ffa4_3000]));
        assert_eq!(parse(&args(&["rr8-4000"])), budgets(&[Bench::Rr8_4000]));
        assert_eq!(parse(&args(&["duel-2000"])), budgets(&[Bench::Duel2000]));
        assert_eq!(parse(&args(&["ffa-5000"])), budgets(&[Bench::Ffa5000]));
        assert_eq!(parse(&args(&["field"])), budgets(&[Bench::Field]));
    }

    #[test]
    fn section_9_3_steps_is_asked_for_by_name_and_never_runs_with_the_budgets() {
        assert_eq!(parse(&args(&["steps"])), Some(Run::Steps));
        assert_ne!(parse(&args(&[])), Some(Run::Steps));
        for words in [&["steps", "duel-2000"][..], &["Steps"], &["--steps"]] {
            assert_eq!(parse(&args(words)), None, "{words:?}");
        }
        assert!(USAGE.contains("| steps]"), "{USAGE}");
        assert!(USAGE.starts_with("usage: mech-bench "));
    }

    #[test]
    fn section_9_3_shares_are_tenths_of_a_percent_that_add_up_to_100() {
        assert_eq!(shares(&[1, 1, 1]), [334, 333, 333]);
        assert_eq!(shares(&[1, 1, 1, 1, 1, 1]), [167, 167, 167, 167, 166, 166]);
        assert_eq!(shares(&[3, 1]), [750, 250]);
        assert_eq!(shares(&[0, 5, 0]), [0, 1_000, 0]);
        assert_eq!(shares(&[0, 0]), [0, 0]);
        assert_eq!(shares(&[]), Vec::<u32>::new());
        // The largest lost fraction gets the tenth that is left over.
        assert_eq!(shares(&[1_999, 8_001]), [200, 800]);
        for parts in [
            &[7u64, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43][..],
            &[u64::MAX, u64::MAX, 1],
            &[1, 999_999_999],
        ] {
            assert_eq!(shares(parts).iter().sum::<u32>(), 1_000, "{parts:?}");
        }
        assert_eq!(percent(417), "41.7%");
        assert_eq!(percent(1_000), "100.0%");
        assert_eq!(percent(3), "0.3%");
    }

    #[test]
    fn section_9_3_steps_prints_a_heading_a_line_per_part_in_order_and_the_total() {
        let mut totals_ns = [0u64; TickPart::ALL.len()];
        for (index, total) in totals_ns.iter_mut().enumerate() {
            // 100 ticks: part n takes n x 0.010 ms a tick on average.
            *total = (index as u64 + 1) * 1_000_000;
        }
        let times = StepTimes {
            scenario: "duel-2000",
            ticks: 100,
            totals_ns,
        };
        let lines = times.lines();
        assert_eq!(lines.len(), 13);
        assert_eq!(
            lines[0],
            "steps  duel-2000: the tick's parts, average of 100"
        );
        let names: Vec<&str> = TickPart::ALL.iter().map(|part| part_name(*part)).collect();
        assert_eq!(
            names,
            [
                "step 1 fields",
                "grid rebuild before step 2",
                "step 2 targets",
                "step 3 movement",
                "grid rebuild after step 3",
                "step 4 timers",
                "step 5 interception",
                "step 6 attacks",
                "step 7 projectiles",
                "step 8 kill effects",
                "step 9 end",
            ]
        );
        for (line, name) in lines[1..12].iter().zip(&names) {
            assert!(line.starts_with(&format!("  {name} ")), "{line}");
        }
        assert_eq!(
            lines[1],
            "  step 1 fields                  0.010 ms    1.5%"
        );
        assert_eq!(
            lines[11],
            "  step 9 end                     0.110 ms   16.7%"
        );
        assert_eq!(
            lines[12],
            "  total                          0.660 ms  100.0%"
        );
    }

    #[test]
    fn section_9_3_steps_times_every_tick_of_the_run_and_every_part() {
        let scenario = scenario::build("duel-2000").unwrap();
        let short = Scenario {
            ticks: 5,
            ..scenario
        };
        let times = time_steps(&short);
        assert_eq!(times.ticks, 5);
        assert_eq!(times.scenario, "duel-2000");
        assert_eq!(part_index(TickPart::End), 10);
        // No budget is judged: the lines hold no verdict.
        for line in times.lines() {
            assert!(!line.contains("ok") && !line.contains("over"), "{line}");
        }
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
        assert!(line.starts_with("budget  1  duel-2000: tick, average of 1800"));
        assert!(line.contains(" 3.042 ms"), "{line}");
        assert!(line.contains("limit  8.000 ms"), "{line}");
        assert_eq!(milliseconds(Duration::from_nanos(16_700_400)), "16.700 ms");
    }

    /// Section 16.9 (Q317): budgets 11 to 13 are "second-milestone
    /// budgets", and "going over one makes `mech-bench` exit with status 1
    /// as a first-milestone limit does".
    #[test]
    fn section_16_9_a_second_milestone_budget_over_its_limit_fails() {
        let over = Measurement {
            budget: 13,
            name: "rr8-4000: one step of every board, average of 1800".to_string(),
            value: Duration::from_micros(12_001),
            limit: Duration::from_millis(12),
            held: Held::Second,
        };
        assert!(over.over() && over.fails());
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
