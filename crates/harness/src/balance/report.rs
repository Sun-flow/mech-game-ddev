//! Turning battle results into tables: per matchup, per kind, the 13 x 13
//! grids and the tech table. Every value is a whole number or a code.

use std::fmt::Write as _;

use sim::UnitKind;
use sim::data::techs_for;

use super::army::{kind_name, tech_name};
use super::run::{BattleResult, Outcome};
use sim::Tech;

use super::suites::{Matchup, REFERENCES, Suite, TechCase};

/// The battles of one matchup, summed.
#[derive(Clone, Debug, Default)]
pub struct MatchupSummary {
    /// A's wins, draws (timeouts included) and losses.
    pub wins: u32,
    /// Draws and timeouts.
    pub draws: u32,
    /// A's losses.
    pub losses: u32,
    /// Timeouts alone.
    pub timeouts: u32,
    /// A's win percentage, draws counting half.
    pub a_win_pct: u32,
    /// Average percentage of A's pack value lost.
    pub a_lost_pct: u32,
    /// Average percentage of B's pack value lost.
    pub b_lost_pct: u32,
    /// Average battle length in seconds.
    pub seconds: u32,
}

impl MatchupSummary {
    /// B's loss less A's loss, in percentage points of pack value: from
    /// -100 (B lost nothing, A everything) to 100.
    pub fn margin(&self) -> i32 {
        i32::try_from(self.b_lost_pct).unwrap_or(0) - i32::try_from(self.a_lost_pct).unwrap_or(0)
    }
}

impl MatchupSummary {
    /// Sums the `results` of one matchup.
    pub fn of(results: &[&BattleResult]) -> MatchupSummary {
        let n = u32::try_from(results.len()).unwrap_or(u32::MAX).max(1);
        let mut s = MatchupSummary::default();
        let mut points = 0;
        let (mut a_lost, mut b_lost, mut ticks) = (0u64, 0u64, 0u64);
        for r in results {
            match r.outcome {
                Outcome::AWins => s.wins += 1,
                Outcome::BWins => s.losses += 1,
                Outcome::Draw => s.draws += 1,
                Outcome::Timeout => {
                    s.draws += 1;
                    s.timeouts += 1;
                }
            }
            points += r.outcome.a_points();
            a_lost += 100 - r.a.value_left_pct();
            b_lost += 100 - r.b.value_left_pct();
            ticks += u64::from(r.ticks);
        }
        s.a_win_pct = points * 50 / n;
        let n64 = u64::from(n);
        s.a_lost_pct = u32::try_from(a_lost / n64).unwrap_or(0);
        s.b_lost_pct = u32::try_from(b_lost / n64).unwrap_or(0);
        s.seconds = u32::try_from(ticks / n64 / 30).unwrap_or(0);
        s
    }

    /// The verdict from A's point of view.
    ///
    /// | Code | Meaning |
    /// | --- | --- |
    /// | `S+` | shutdown: A wins 90% or more and loses under 20% of its value |
    /// | `H+` | hard counter: A wins 90% or more |
    /// | `F+` | favoured: A wins 65% to 89% |
    /// | `E` | even: 36% to 64% |
    /// | `F-`, `H-`, `S-` | the same for B |
    pub fn code(&self) -> &'static str {
        match self.a_win_pct {
            90.. if self.a_lost_pct < 20 => "S+",
            90.. => "H+",
            65..=89 => "F+",
            36..=64 => "E",
            11..=35 => "F-",
            _ if self.b_lost_pct < 20 => "S-",
            _ => "H-",
        }
    }
}

/// Whether `summary` meets the bands of `matchup`; `None` when it has none.
pub fn passes(matchup: &Matchup, summary: &MatchupSummary) -> Option<bool> {
    let e = matchup.expect;
    if !e.is_set() {
        return None;
    }
    let within = |value: u32, min: Option<u32>, max: Option<u32>| {
        min.is_none_or(|m| value >= m) && max.is_none_or(|m| value <= m)
    };
    Some(
        within(summary.a_win_pct, e.a_win_min, e.a_win_max)
            && within(summary.a_lost_pct, e.a_lost_min, e.a_lost_max),
    )
}

/// The whole report, as Markdown tables.
pub fn report(suite: &Suite, results: &[BattleResult], per_matchup: usize) -> (String, bool) {
    let mut out = String::new();
    let summaries: Vec<MatchupSummary> = suite
        .matchups
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let own: Vec<&BattleResult> = results[i * per_matchup..(i + 1) * per_matchup]
                .iter()
                .collect();
            MatchupSummary::of(&own)
        })
        .collect();
    let walls: Vec<String> = suite.walls.iter().map(u8::to_string).collect();
    let _ = writeln!(
        out,
        "# Balance suite `{}`\n\n| Matchups | Battles each | Battles | Seeds | Wall layouts |\n| --- | --- | --- | --- | --- |\n| {} | {} | {} | {} | {} |\n",
        suite.name,
        suite.matchups.len(),
        per_matchup,
        results.len(),
        suite.seeds,
        walls.join(" ")
    );
    let mut all_pass = true;
    let any_expect = suite.matchups.iter().any(|m| m.expect.is_set());
    if suite.grid {
        grids(&mut out, suite, &summaries);
    } else if suite.matchups.iter().any(|m| m.tech.is_some()) {
        tech_table(&mut out, suite, &summaries);
    }
    let _ = writeln!(out, "## Matchups\n");
    let _ = write!(
        out,
        "| Id | A | B | A gold | B gold | W-D-L | Timeouts | A win % | A lost % | B lost % | Margin | Seconds | Code |"
    );
    if any_expect {
        let _ = write!(out, " Expect | Pass |");
    }
    let _ = writeln!(out);
    let _ = write!(
        out,
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    if any_expect {
        let _ = write!(out, " --- | --- |");
    }
    let _ = writeln!(out);
    for (m, s) in suite.matchups.iter().zip(&summaries) {
        let _ = write!(
            out,
            "| {} | {} | {} | {} | {} | {}-{}-{} | {} | {} | {} | {} | {} | {} | {} |",
            m.id,
            m.a.label(),
            m.b.label(),
            m.a.cost(),
            m.b.cost(),
            s.wins,
            s.draws,
            s.losses,
            s.timeouts,
            s.a_win_pct,
            s.a_lost_pct,
            s.b_lost_pct,
            s.margin(),
            s.seconds,
            s.code()
        );
        if any_expect {
            let pass = passes(m, s);
            if pass == Some(false) {
                all_pass = false;
            }
            let _ = write!(
                out,
                " {} | {} |",
                m.expect.code(),
                match pass {
                    Some(true) => "true",
                    Some(false) => "false",
                    None => "-",
                }
            );
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(out);
    kind_table(&mut out, results);
    if suite.fit {
        fit_table(&mut out, results);
    }
    (out, all_pass)
}

/// The 13 x 13 grids of the `matrix` suite: the row kind's win percentage
/// against the column kind, and the verdict codes.
fn grids(out: &mut String, suite: &Suite, summaries: &[MatchupSummary]) {
    let n = UnitKind::COUNT;
    let mut win = vec![vec![50u32; n]; n];
    let mut code = vec![vec!["E".to_string(); n]; n];
    for (m, s) in suite.matchups.iter().zip(summaries) {
        let (Some(&(a, _)), Some(&(b, _))) = (m.a.packs.first(), m.b.packs.first()) else {
            continue;
        };
        let (a, b) = (a as usize, b as usize);
        win[a][b] = s.a_win_pct;
        win[b][a] = 100 - s.a_win_pct;
        code[a][b] = s.code().to_string();
        code[b][a] = flip(s.code()).to_string();
    }
    let header: Vec<&str> = UnitKind::ALL.iter().map(|&k| short(k)).collect();
    for (title, cell) in [
        ("Row's win % against column", 0),
        ("Row's verdict against column", 1),
    ] {
        let _ = writeln!(out, "## {title}\n");
        let _ = writeln!(out, "| | {} | Mean |", header.join(" | "));
        let _ = writeln!(out, "| --- |{} --- |", " --- |".repeat(n));
        for (i, &kind) in UnitKind::ALL.iter().enumerate() {
            let cells: Vec<String> = (0..n)
                .map(|j| {
                    if cell == 0 {
                        win[i][j].to_string()
                    } else {
                        code[i][j].clone()
                    }
                })
                .collect();
            let others: Vec<u32> = (0..n).filter(|&j| j != i).map(|j| win[i][j]).collect();
            let mean = others.iter().sum::<u32>() / u32::try_from(others.len()).unwrap_or(1);
            let _ = writeln!(
                out,
                "| {} | {} | {} |",
                short(kind),
                cells.join(" | "),
                mean
            );
        }
        let _ = writeln!(out);
    }
}

/// The code from the other side's point of view.
fn flip(code: &str) -> &'static str {
    match code {
        "S+" => "S-",
        "H+" => "H-",
        "F+" => "F-",
        "F-" => "F+",
        "H-" => "H+",
        "S-" => "S+",
        _ => "E",
    }
}

/// A three-letter column name for a kind.
fn short(kind: UnitKind) -> &'static str {
    match kind {
        UnitKind::Striker => "Str",
        UnitKind::Sentinel => "Sen",
        UnitKind::Ranger => "Ran",
        UnitKind::Scout => "Sco",
        UnitKind::Bruiser => "Bru",
        UnitKind::Artillery => "Art",
        UnitKind::Chaff => "Cha",
        UnitKind::Sniper => "Sni",
        UnitKind::Skirmisher => "Ski",
        UnitKind::Dragoon => "Dra",
        UnitKind::Berserker => "Ber",
        UnitKind::Shield => "Shi",
        UnitKind::Interceptor => "Int",
        UnitKind::Echo => "Ech",
        UnitKind::Seeder => "See",
    }
}

/// The `techs` suite's table: what each tech adds to its kind's army
/// against the reference armies, beside what the same gold in packs adds.
///
/// | Code | Meaning |
/// | --- | --- |
/// | `yes` | the tech adds at least as much as its gold in packs |
/// | `part` | it adds something (more than 3 points), but less than its gold in packs |
/// | `none` | it adds 3 points or less |
fn tech_table(out: &mut String, suite: &Suite, summaries: &[MatchupSummary]) {
    let refs = REFERENCES.len();
    let names: Vec<&str> = REFERENCES.iter().map(|(name, _)| *name).collect();
    let _ = writeln!(
        out,
        "## Techs\n\nThe kind's base army (2 packs of Sentinels in front and 600 gold of the kind: tier 1 6 packs, tier 2 3, tier 3 2; for the Sentinel, 5 packs of Sentinels) against each reference army ({}). Margin: the reference's value lost less the base army's, in points. Each tech's column is what it adds to the base army's margin; Gold is what the tech's 200 gold adds as packs instead (tier 1: 2 packs, tier 2: 1, tier 3: 1 pack, 300 gold). Mean: over the references.\n",
        names.join(", ")
    );
    let _ = writeln!(
        out,
        "| Kind | Tech | {} | Mean | Gold mean | Worth its price |\n| --- | --- |{} --- | --- | --- |",
        names.join(" | "),
        " --- |".repeat(refs)
    );
    let margin_of = |kind: UnitKind, tech: Option<Tech>, extra: bool, reference: usize| {
        suite
            .matchups
            .iter()
            .zip(summaries)
            .find(|(m, _)| {
                m.tech
                    == Some(TechCase {
                        kind,
                        tech,
                        extra,
                        reference,
                    })
            })
            .map_or(0, |(_, s)| s.margin())
    };
    let mean =
        |values: &[i32]| values.iter().sum::<i32>() / i32::try_from(values.len()).unwrap_or(1);
    for kind in UnitKind::ALL {
        let base: Vec<i32> = (0..refs).map(|r| margin_of(kind, None, false, r)).collect();
        let gold: Vec<i32> = (0..refs)
            .map(|r| margin_of(kind, None, true, r) - base[r])
            .collect();
        let _ = writeln!(
            out,
            "| {} | (base margin) | {} | {} | - | - |",
            kind_name(kind),
            base.iter()
                .map(i32::to_string)
                .collect::<Vec<_>>()
                .join(" | "),
            mean(&base)
        );
        for &tech in techs_for(kind) {
            let adds: Vec<i32> = (0..refs)
                .map(|r| margin_of(kind, Some(tech), false, r) - base[r])
                .collect();
            let (m, g) = (mean(&adds), mean(&gold));
            let worth = if m <= 3 {
                "none"
            } else if m >= g {
                "yes"
            } else {
                "part"
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} |",
                kind_name(kind),
                tech_name(tech),
                adds.iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join(" | "),
                m,
                g,
                worth
            );
        }
    }
    let _ = writeln!(out);
}

/// Per kind over every battle of the suite: what its units did for their
/// gold.
fn kind_table(out: &mut String, results: &[BattleResult]) {
    #[derive(Default, Clone, Copy)]
    struct Sum {
        sides: u64,
        gold: u64,
        units: u64,
        damage: i64,
        soaked: i64,
        kills: u64,
        alive_ticks: u64,
        value_left_milli: u64,
        side_points: u64,
        gold_share_permille: u64,
        damage_share_permille: u64,
        soak_share_permille: u64,
    }
    let mut sums = [Sum::default(); UnitKind::COUNT];
    for r in results {
        for (side, points) in [
            (&r.a, r.outcome.a_points()),
            (&r.b, 2 - r.outcome.a_points()),
        ] {
            let total_damage = side.damage().max(1);
            let total_soak: i64 = side.kinds.iter().map(|k| k.soaked).sum::<i64>().max(1);
            let pack_gold = u64::from(side.pack_gold.max(1));
            for (i, k) in side.kinds.iter().enumerate() {
                if k.gold == 0 {
                    continue;
                }
                let s = &mut sums[i];
                s.sides += 1;
                s.gold += u64::from(k.gold);
                s.units += u64::from(k.units);
                s.damage += k.damage;
                s.soaked += k.soaked;
                s.kills += u64::from(k.kills);
                s.alive_ticks += k.alive_ticks;
                s.value_left_milli += k.value_left_milli;
                s.side_points += u64::from(points);
                s.gold_share_permille += u64::from(k.gold) * 1_000 / pack_gold;
                s.damage_share_permille +=
                    u64::try_from(k.damage.max(0) * 1_000 / total_damage).unwrap_or(0);
                s.soak_share_permille +=
                    u64::try_from(k.soaked.max(0) * 1_000 / total_soak).unwrap_or(0);
            }
        }
    }
    let _ = writeln!(
        out,
        "## Kinds\n\nOver every battle of the suite. Per 100 gold: of the kind's packs. DPS: damage per second of one living unit. Value left: of the kind's gold, at the end. Win %: of the sides that fielded the kind. Damage and soak share: the kind's share of its side's damage dealt and taken, divided by its share of the side's pack gold, in hundredths (100 = its fair share).\n\n| Kind | Sides | Damage per 100 gold | DPS per unit | Soaked per 100 gold | Kills per 1,000 gold | Value left % | Win % | Damage share | Soak share |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    for kind in UnitKind::ALL {
        let s = sums[kind as usize];
        if s.sides == 0 {
            continue;
        }
        let per_100 = |v: i64| v * 100 / i64::try_from(s.gold.max(1)).unwrap_or(1);
        let dps = (u64::try_from(s.damage.max(0)).unwrap_or(0) * 30)
            .checked_div(s.alive_ticks)
            .unwrap_or(0);
        let share = |v: u64| v * 100 / s.gold_share_permille.max(1);
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            kind_name(kind),
            s.sides,
            per_100(s.damage),
            dps,
            per_100(s.soaked),
            s.kills * 1_000 / s.gold.max(1),
            s.value_left_milli / 10 / s.gold.max(1),
            s.side_points * 50 / s.sides,
            share(s.damage_share_permille),
            share(s.soak_share_permille),
        );
    }
    let _ = writeln!(out);
}

/// One CSV line per battle, with a header line first.
pub fn csv(suite: &Suite, results: &[BattleResult], per_matchup: usize) -> String {
    let mut out = String::from(
        "suite,matchup,seed,walls,a_slot,outcome,ticks,a_cost,b_cost,a_value_left_pct,b_value_left_pct,a_damage,b_damage,a_intercepts,b_intercepts,a_absorbed,b_absorbed\n",
    );
    for (i, r) in results.iter().enumerate() {
        let m = &suite.matchups[i / per_matchup];
        let walls = suite.walls[(i % per_matchup) / (2 * suite.seeds.max(1) as usize)];
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            suite.name,
            m.id,
            r.seed,
            walls,
            r.a_slot,
            r.outcome.code(),
            r.ticks,
            r.a.cost,
            r.b.cost,
            r.a.value_left_pct(),
            r.b.value_left_pct(),
            r.a.damage(),
            r.b.damage(),
            r.a.intercepts,
            r.b.intercepts,
            r.a.absorbed,
            r.b.absorbed
        );
    }
    out
}

/// Ridge strength of the fit: keeps it stable although the two sides spend
/// about the same gold, so the features nearly add up to zero.
const RIDGE: f64 = 4.0;

/// Fits, by ridge least squares over every battle, A's score (1 win, 0
/// draw, -1 loss) to the difference in gold the two sides put into each
/// kind and into techs, per 100 gold; prints each kind's worth against the
/// average kind, in points of win percentage per 100 gold.
fn fit_table(out: &mut String, results: &[BattleResult]) {
    const N: usize = UnitKind::COUNT + 1;
    let mut xtx = [[0f64; N]; N];
    let mut xty = [0f64; N];
    for r in results {
        let mut x = [0f64; N];
        for (k, item) in x.iter_mut().enumerate().take(UnitKind::COUNT) {
            *item = (f64::from(r.a.kinds[k].gold) - f64::from(r.b.kinds[k].gold)) / 100.0;
        }
        let tech_gold = |side: &super::run::SideTally| f64::from(side.cost - side.pack_gold);
        x[UnitKind::COUNT] = (tech_gold(&r.a) - tech_gold(&r.b)) / 100.0;
        let y = f64::from(r.outcome.a_points()) - 1.0;
        for i in 0..N {
            xty[i] += x[i] * y;
            for j in 0..N {
                xtx[i][j] += x[i] * x[j];
            }
        }
    }
    for (i, row) in xtx.iter_mut().enumerate() {
        row[i] += RIDGE;
    }
    let beta = solve(xtx, xty);
    let mean = beta[..UnitKind::COUNT].iter().sum::<f64>() / UnitKind::COUNT as f64;
    let _ = writeln!(
        out,
        "## Worth per 100 gold (fit)\n\nA ridge least-squares fit of each battle's result (win 1, draw 0, loss -1) to the two sides' difference in gold per kind and in techs. Worth: how many points of win percentage 100 gold of the kind gives over 100 gold of the average kind. Tech gold: the same for 100 gold of techs, against the average kind. Rank 1 is the best value.\n\n| Kind | Worth | Rank |\n| --- | --- | --- |"
    );
    let mut ranked: Vec<(usize, f64)> = beta
        .iter()
        .take(UnitKind::COUNT)
        .map(|b| (b - mean) * 50.0)
        .enumerate()
        .collect();
    ranked.push((UnitKind::COUNT, (beta[UnitKind::COUNT] - mean) * 50.0));
    let mut order = ranked.clone();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (index, worth) in &ranked {
        let rank = order.iter().position(|(i, _)| i == index).unwrap_or(0) + 1;
        let name = if *index < UnitKind::COUNT {
            kind_name(UnitKind::ALL[*index])
        } else {
            "(tech gold)"
        };
        let _ = writeln!(out, "| {name} | {worth:.1} | {rank} |");
    }
    let _ = writeln!(out);
}

/// Solves `a x = b` by Gaussian elimination with partial pivoting.
fn solve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    for col in 0..N {
        let pivot = (col..N)
            .max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))
            .unwrap_or(col);
        a.swap(col, pivot);
        b.swap(col, pivot);
        let p = a[col][col];
        if p == 0.0 {
            continue;
        }
        for row in col + 1..N {
            let f = a[row][col] / p;
            for k in col..N {
                a[row][k] -= f * a[col][k];
            }
            b[row] -= f * b[col];
        }
    }
    let mut x = [0f64; N];
    for row in (0..N).rev() {
        let s: f64 = (row + 1..N).map(|k| a[row][k] * x[k]).sum();
        x[row] = if a[row][row] == 0.0 {
            0.0
        } else {
            (b[row] - s) / a[row][row]
        };
    }
    x
}
