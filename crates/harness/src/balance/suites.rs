//! Balance suites: lists of matchups to run. Three are built in (`matrix`,
//! `techs`, `mixes`); any other is read from a JSON file.

use serde_json::Value;
use sim::data::{pack, techs_for};
use sim::{Rng, Tech, UnitKind};

use super::army::{Packs, Side, SideCard, kind_named, tech_named, tech_price};

/// What a matchup is expected to give, from side A's point of view; every
/// bound is optional.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Expect {
    /// Side A's win percentage (draws and timeouts count half) is at least
    /// this.
    pub a_win_min: Option<u32>,
    /// ... and at most this.
    pub a_win_max: Option<u32>,
    /// On average, A loses at least this percentage of its pack value: the
    /// counter is not a shutdown.
    pub a_lost_min: Option<u32>,
    /// ... and at most this.
    pub a_lost_max: Option<u32>,
}

impl Expect {
    /// Whether any bound is set.
    pub fn is_set(&self) -> bool {
        self.a_win_min.is_some()
            || self.a_win_max.is_some()
            || self.a_lost_min.is_some()
            || self.a_lost_max.is_some()
    }

    /// The bounds as a short code: `W60-90 L20-`.
    pub fn code(&self) -> String {
        let range = |letter: char, min: Option<u32>, max: Option<u32>| match (min, max) {
            (None, None) => None,
            (min, max) => Some(format!(
                "{letter}{}-{}",
                min.map_or(String::new(), |v| v.to_string()),
                max.map_or(String::new(), |v| v.to_string())
            )),
        };
        [
            range('W', self.a_win_min, self.a_win_max),
            range('L', self.a_lost_min, self.a_lost_max),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
    }
}

/// One matchup of a suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matchup {
    /// A short identifier, unique in the suite.
    pub id: String,
    /// Side A.
    pub a: Side,
    /// Side B.
    pub b: Side,
    /// The bands it must fall in.
    pub expect: Expect,
    /// For the `techs` suite: what side A is.
    pub tech: Option<TechCase>,
}

impl Matchup {
    /// A matchup with no bands, outside the `techs` suite.
    fn plain(id: String, a: Side, b: Side) -> Matchup {
        Matchup {
            id,
            a,
            b,
            expect: Expect::default(),
            tech: None,
        }
    }
}

/// A matchup of the `techs` suite: the kind's base army, with one tech or
/// with the tech's gold in packs or as it is, against a reference army.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TechCase {
    /// The kind.
    pub kind: UnitKind,
    /// The tech side A owns, if any.
    pub tech: Option<Tech>,
    /// Whether side A has extra packs worth about a tech instead.
    pub extra: bool,
    /// The reference army side B is (an index of [`REFERENCES`]).
    pub reference: usize,
}

/// The reference armies of the `techs` suite, 1,000 gold each: a line of
/// tanks and shooters, a swarm with melee, a siege line with rockets (so
/// that techs against rockets have something to answer), and a slow melee
/// army that must cross the ground to fight (so that the Seeder's techs
/// have someone standing on it).
pub const REFERENCES: [(&str, &[(UnitKind, u32)]); 4] = [
    (
        "line",
        &[
            (UnitKind::Sentinel, 2),
            (UnitKind::Striker, 2),
            (UnitKind::Ranger, 1),
        ],
    ),
    (
        "swarm",
        &[
            (UnitKind::Chaff, 4),
            (UnitKind::Scout, 2),
            (UnitKind::Bruiser, 2),
        ],
    ),
    ("siege", &[(UnitKind::Dragoon, 2), (UnitKind::Artillery, 2)]),
    ("melee", &[(UnitKind::Sentinel, 2), (UnitKind::Bruiser, 3)]),
];

/// A suite: matchups, and how each is run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suite {
    /// Its name.
    pub name: String,
    /// Each matchup runs once per seed from 1 to `seeds`, for each wall
    /// layout, and each of those twice: A in slot 0, then A in slot 1.
    pub seeds: u32,
    /// The wall layouts; 0 is none.
    pub walls: Vec<u8>,
    /// The matchups.
    pub matchups: Vec<Matchup>,
    /// Whether the report shows the grids of kind against kind (the
    /// `matrix` suite).
    pub grid: bool,
    /// Whether the report fits each kind's worth per 100 gold to the
    /// results (the `mixes` suite).
    pub fit: bool,
}

impl Suite {
    /// A suite whose report has neither the grids nor the fit.
    fn plain(name: &str, seeds: u32, walls: Vec<u8>, matchups: Vec<Matchup>) -> Suite {
        Suite {
            name: name.to_string(),
            seeds,
            walls,
            matchups,
            grid: false,
            fit: false,
        }
    }
}

/// The options the command line may give a built-in suite.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Seeds; `None` for the suite's default.
    pub seeds: Option<u32>,
    /// Gold per side; `None` for the suite's default.
    pub budget: Option<u32>,
    /// Wall layout; `None` for none.
    pub walls: Option<u8>,
}

/// The built-in suite named `name`.
pub fn built_in(name: &str, options: Options) -> Option<Suite> {
    let walls = vec![options.walls.unwrap_or(0)];
    match name {
        "matrix" => Some(matrix(
            options.budget.unwrap_or(1_200),
            options.seeds.unwrap_or(4),
            walls,
        )),
        "techs" => Some(techs(options.seeds.unwrap_or(4), walls)),
        "mixes" => Some(mixes(
            options.budget.unwrap_or(2_000),
            options.seeds.unwrap_or(200),
            walls,
        )),
        _ => None,
    }
}

/// Every kind against every kind (itself included), each side `budget`
/// gold of packs of that one kind.
fn matrix(budget: u32, seeds: u32, walls: Vec<u8>) -> Suite {
    let mut matchups = Vec::new();
    for (i, &a) in UnitKind::ALL.iter().enumerate() {
        for &b in &UnitKind::ALL[i..] {
            matchups.push(Matchup::plain(
                format!("{}-v-{}", a.name(), b.name()),
                Side::mono(a, budget / pack(a).cost),
                Side::mono(b, budget / pack(b).cost),
            ));
        }
    }
    Suite {
        grid: true,
        ..Suite::plain("matrix", seeds, walls, matchups)
    }
}

/// Packs bought instead of a 200-gold tech: tier 1 two packs, tier 2 one,
/// tier 3 one (300 gold, so a tier-3 tech is measured against 100 more
/// gold than it costs).
fn extra_packs(kind: UnitKind) -> u32 {
    if pack(kind).tier == 1 { 2 } else { 1 }
}

/// Packs of the kind in the base army of the `techs` suite: 600 gold.
fn base_packs(kind: UnitKind) -> u32 {
    600 / pack(kind).cost
}

/// The core every base army of the `techs` suite stands behind: two packs
/// of Sentinels (400 gold), so that support kinds are tested in an army.
/// A Sentinel army is Sentinels alone, 1,000 gold of them.
fn base_army(kind: UnitKind, extra: u32) -> Vec<(UnitKind, u32)> {
    if kind == UnitKind::Sentinel {
        return vec![(kind, base_packs(kind) + 2 + extra)];
    }
    vec![(UnitKind::Sentinel, 2), (kind, base_packs(kind) + extra)]
}

/// For every kind, against each reference army: the kind's base army as
/// it is, with the gold of a tech in packs instead, and with each of its
/// techs. What a tech adds is its margin over the base army's; whether it
/// is worth its price, that against what the extra packs add.
fn techs(seeds: u32, walls: Vec<u8>) -> Suite {
    let mut matchups = Vec::new();
    for kind in UnitKind::ALL {
        let cases = [(None, false), (None, true)]
            .into_iter()
            .chain(techs_for(kind).iter().map(|&tech| (Some(tech), false)));
        for (tech, extra) in cases {
            for (reference, &(name, packs)) in REFERENCES.iter().enumerate() {
                let label = match (tech, extra) {
                    (Some(tech), _) => tech.identifier().to_string(),
                    (None, true) => "gold".to_string(),
                    (None, false) => "base".to_string(),
                };
                let a = Side {
                    techs: tech.map(|t| (kind, t)).into_iter().collect(),
                    ..Side::of_packs(base_army(kind, if extra { extra_packs(kind) } else { 0 }))
                };
                let case = TechCase {
                    kind,
                    tech,
                    extra,
                    reference,
                };
                matchups.push(Matchup {
                    tech: Some(case),
                    ..Matchup::plain(
                        format!("{}:{label}-v-{name}", kind.name()),
                        a,
                        Side::of_packs(packs.to_vec()),
                    )
                });
            }
        }
    }
    Suite::plain("techs", seeds, walls, matchups)
}

/// `count` pairs of random armies of `budget` gold each. Army n of a pair
/// is drawn from a generator seeded with the pair number and n: while at
/// least 100 gold is left, one time in four a tech for a kind already
/// bought, if one can be paid for, and otherwise a random pack that can.
fn mixes(budget: u32, count: u32, walls: Vec<u8>) -> Suite {
    let matchups = (1..=count)
        .map(|pair| {
            Matchup::plain(
                format!("mix-{pair}"),
                random_army(budget, u64::from(pair) * 2),
                random_army(budget, u64::from(pair) * 2 + 1),
            )
        })
        .collect();
    Suite {
        fit: true,
        ..Suite::plain("mixes", 1, walls, matchups)
    }
}

/// One random army of `budget` gold (see [`mixes`]).
pub fn random_army(budget: u32, seed: u64) -> Side {
    let mut rng = Rng::from_seed(seed ^ 0x6d69_7865_7321);
    let mut side = Side::default();
    let mut gold = budget;
    let mut tries = 0;
    while gold >= 100 && tries < 200 {
        tries += 1;
        if rng.next_u64().is_multiple_of(4) && !side.packs.is_empty() {
            let pick = usize::try_from(rng.next_u64() % side.packs.len() as u64).unwrap_or(0);
            let kind = side.packs[pick].kind;
            let owned: Vec<Tech> = side
                .techs
                .iter()
                .filter(|&&(k, _)| k == kind)
                .map(|&(_, t)| t)
                .collect();
            let price = tech_price(&side.techs, kind);
            let free: Vec<Tech> = techs_for(kind)
                .iter()
                .copied()
                .filter(|t| !owned.contains(t))
                .collect();
            if price <= gold && !free.is_empty() {
                let tech = free[usize::try_from(rng.next_u64() % free.len() as u64).unwrap_or(0)];
                side.techs.push((kind, tech));
                gold -= price;
            }
            continue;
        }
        let kinds = UnitKind::ALL.len() as u64;
        let kind = UnitKind::ALL[usize::try_from(rng.next_u64() % kinds).unwrap_or(0)];
        let cost = pack(kind).cost;
        if cost > gold {
            continue;
        }
        gold -= cost;
        match side.packs.iter_mut().find(|packs| packs.kind == kind) {
            Some(packs) => packs.count += 1,
            None => side.packs.push(Packs::plain(kind, 1)),
        }
    }
    side
}

/// Reads a suite from JSON text; the error names what is wrong.
///
/// ```json
/// { "name": "counters", "seeds": 4, "walls": [0, 2],
///   "matchups": [ { "id": "art-v-chaff",
///     "a": { "packs": [["Artillery", 4]], "techs": [] },
///     "b": { "packs": [["Chaff", 12]] },
///     "expect": { "a_win_min": 80, "a_lost_min": 10 } } ] }
/// ```
pub fn from_json(text: &str) -> Result<Suite, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    let name = root
        .get("name")
        .and_then(Value::as_str)
        .ok_or("no \"name\"")?;
    let seeds = root.get("seeds").and_then(Value::as_u64).unwrap_or(4);
    let seeds = u32::try_from(seeds).map_err(|_| "\"seeds\" too large")?;
    let walls = match root.get("walls") {
        None => vec![0],
        Some(list) => list
            .as_array()
            .ok_or("\"walls\" is not a list")?
            .iter()
            .map(|w| {
                w.as_u64()
                    .and_then(|w| u8::try_from(w).ok())
                    .ok_or_else(|| "a wall layout is not a number".to_string())
            })
            .collect::<Result<Vec<u8>, String>>()?,
    };
    let mut matchups = Vec::new();
    for entry in root
        .get("matchups")
        .and_then(Value::as_array)
        .ok_or("no \"matchups\" list")?
    {
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .ok_or("a matchup has no \"id\"")?
            .to_string();
        let side = |key: &str| -> Result<Side, String> {
            entry
                .get(key)
                .ok_or_else(|| format!("{id}: no side \"{key}\""))
                .and_then(|v| side_from_json(v).map_err(|e| format!("{id}: {e}")))
        };
        let bound = |key: &str| {
            entry
                .get("expect")
                .and_then(|e| e.get(key))
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
        };
        let expect = Expect {
            a_win_min: bound("a_win_min"),
            a_win_max: bound("a_win_max"),
            a_lost_min: bound("a_lost_min"),
            a_lost_max: bound("a_lost_max"),
        };
        let (a, b) = (side("a")?, side("b")?);
        matchups.push(Matchup {
            expect,
            ..Matchup::plain(id, a, b)
        });
    }
    Ok(Suite::plain(name, seeds, walls, matchups))
}

/// A side: `{"packs": [...], "techs": [["Kind", "tech_id"], ...],
/// "lines": [["Kind", line], ...], "cards": ["improved:Ranger", ...]}`; a
/// line is 0 (front) to 2 (back).
///
/// An item of `packs` is `["Kind", count]`, or, for packs above level 1
/// or on the flank, `{"kind": "Kind", "count": count, "level": N,
/// "flank": true}`, where `count` (1 when left out), `level` (1) and
/// `flank` (false) are optional (section 13.5).
fn side_from_json(value: &Value) -> Result<Side, String> {
    let items = |key: &str| -> Result<Vec<Value>, String> {
        match value.get(key) {
            None => Ok(Vec::new()),
            Some(list) => list
                .as_array()
                .cloned()
                .ok_or_else(|| format!("\"{key}\" is not a list")),
        }
    };
    let pairs = |key: &str| -> Result<Vec<(String, Value)>, String> {
        items(key)?
            .iter()
            .map(|pair| match pair.as_array().map(Vec::as_slice) {
                Some([Value::String(first), second]) => Ok((first.clone(), second.clone())),
                _ => Err(format!("an item of \"{key}\" is not a pair")),
            })
            .collect()
    };
    let kind_of = |name: &str| kind_named(name).ok_or_else(|| format!("no kind \"{name}\""));
    let mut side = Side::default();
    for item in items("packs")? {
        side.packs.push(packs_from_json(&item)?);
    }
    for (name, line) in pairs("lines")? {
        let kind = kind_of(&name)?;
        let line = line
            .as_u64()
            .filter(|&l| l <= 2)
            .ok_or_else(|| format!("the line of {name} is not 0, 1 or 2"))?;
        side.lines.push((kind, usize::try_from(line).unwrap_or(0)));
    }
    for (name, tech) in pairs("techs")? {
        let kind = kind_of(&name)?;
        let tech_id = tech.as_str().unwrap_or_default();
        let tech = tech_named(tech_id).ok_or_else(|| format!("no tech \"{tech_id}\""))?;
        if !techs_for(kind).contains(&tech) {
            return Err(format!("{name} cannot have {tech_id}"));
        }
        side.techs.push((kind, tech));
    }
    for item in items("cards")? {
        let text = item.as_str().ok_or("an item of \"cards\" is not a text")?;
        side.hold(SideCard::named(text)?);
    }
    Ok(side)
}

/// The highest level a pack of a suite file may have: far above what a
/// match reaches, and low enough that no stat or cost overflows.
const HIGHEST_LEVEL: u64 = 9;

/// One item of a side's `packs` (see [`side_from_json`]).
fn packs_from_json(item: &Value) -> Result<Packs, String> {
    let kind_of = |name: &str| kind_named(name).ok_or_else(|| format!("no kind \"{name}\""));
    let count_of = |name: &str, count: &Value| {
        count
            .as_u64()
            .and_then(|c| u32::try_from(c).ok())
            .ok_or_else(|| format!("the count of {name} is not a number"))
    };
    if let Some([Value::String(name), count]) = item.as_array().map(Vec::as_slice) {
        return Ok(Packs::plain(kind_of(name)?, count_of(name, count)?));
    }
    let not_a_pack = || "an item of \"packs\" is not a pair or a pack".to_string();
    let fields = item.as_object().ok_or_else(not_a_pack)?;
    let name = fields
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(not_a_pack)?;
    if let Some(unknown) = fields
        .keys()
        .find(|key| !["kind", "count", "level", "flank"].contains(&key.as_str()))
    {
        return Err(format!(
            "a pack of {name} has an unknown field \"{unknown}\""
        ));
    }
    let count = match fields.get("count") {
        Some(count) => count_of(name, count)?,
        None => 1,
    };
    let level = match fields.get("level") {
        Some(level) => level
            .as_u64()
            .filter(|level| (1..=HIGHEST_LEVEL).contains(level))
            .and_then(|level| u32::try_from(level).ok())
            .ok_or_else(|| format!("the level of {name} is not 1 to {HIGHEST_LEVEL}"))?,
        None => 1,
    };
    let flank = match fields.get("flank") {
        Some(flank) => flank
            .as_bool()
            .ok_or_else(|| format!("the flank of {name} is not true or false"))?,
        None => false,
    };
    Ok(Packs {
        kind: kind_of(name)?,
        count,
        level,
        flank,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suite_is_read_from_json() {
        let suite = from_json(
            r#"{"name": "t", "seeds": 2, "walls": [0, 3], "matchups": [
                {"id": "x", "a": {"packs": [["Artillery", 2]], "techs": [["Artillery", "blast_radius"]]},
                 "b": {"packs": [["chaff", 6]]}, "expect": {"a_win_min": 80}}]}"#,
        )
        .expect("valid");
        assert_eq!(suite.seeds, 2);
        assert_eq!(suite.walls, vec![0, 3]);
        let m = &suite.matchups[0];
        assert_eq!(m.a.techs, vec![(UnitKind::Artillery, Tech::BlastRadius)]);
        assert_eq!(m.b.packs, vec![Packs::plain(UnitKind::Chaff, 6)]);
        assert_eq!(m.expect.a_win_min, Some(80));
        assert_eq!(m.expect.code(), "W80-");
    }

    #[test]
    fn a_tech_the_kind_cannot_have_is_refused() {
        let error = from_json(
            r#"{"name": "t", "matchups": [{"id": "x",
                "a": {"packs": [["Chaff", 1]], "techs": [["Chaff", "armour_boost"]]},
                "b": {"packs": [["Chaff", 1]]}}]}"#,
        )
        .expect_err("refused");
        assert!(error.contains("cannot have"), "{error}");
    }

    #[test]
    fn random_armies_spend_within_budget() {
        for seed in 0..50 {
            let side = random_army(2_000, seed);
            assert!(side.cost() <= 2_000, "{}", side.label());
            assert!(side.cost() >= 1_900, "{}", side.label());
        }
    }

    /// Section 13.5: "a pack in a suite file may carry `"level": N`" and
    /// "may stand on a flank".
    #[test]
    fn section_13_5_a_pack_of_a_suite_file_may_carry_a_level_and_stand_on_a_flank() {
        let suite = from_json(
            r#"{"name": "t", "matchups": [{"id": "x",
                "a": {"packs": [["Sentinel", 2],
                                {"kind": "Berserker", "count": 3, "flank": true},
                                {"kind": "echo", "level": 2}]},
                "b": {"packs": [{"kind": "Chaff", "count": 6, "level": 3, "flank": false}]}}]}"#,
        )
        .expect("valid");
        let m = &suite.matchups[0];
        assert_eq!(
            m.a.packs,
            vec![
                Packs::plain(UnitKind::Sentinel, 2),
                Packs {
                    flank: true,
                    ..Packs::plain(UnitKind::Berserker, 3)
                },
                Packs {
                    level: 2,
                    ..Packs::plain(UnitKind::Echo, 1)
                },
            ]
        );
        assert_eq!(
            m.b.packs,
            vec![Packs {
                level: 3,
                ..Packs::plain(UnitKind::Chaff, 6)
            }]
        );
        assert_eq!(m.a.cost(), 400 + 600 + 400);
        assert_eq!(m.b.cost(), 1_800);
    }

    #[test]
    fn a_pack_with_a_bad_level_flank_or_field_is_refused() {
        for (pack, word) in [
            (r#"{"kind": "Chaff", "level": 0}"#, "level"),
            (r#"{"kind": "Chaff", "level": 10}"#, "level"),
            (r#"{"kind": "Chaff", "level": "2"}"#, "level"),
            (r#"{"kind": "Chaff", "flank": 1}"#, "flank"),
            (r#"{"kind": "Chaff", "lvl": 2}"#, "unknown field"),
            (r#"{"count": 2}"#, "not a pair or a pack"),
            (r#"{"kind": "Nobody"}"#, "no kind"),
            (r#"["Chaff"]"#, "not a pair or a pack"),
        ] {
            let text = format!(
                r#"{{"name": "t", "matchups": [{{"id": "x",
                    "a": {{"packs": [{pack}]}}, "b": {{"packs": [["Chaff", 1]]}}}}]}}"#
            );
            let error = from_json(&text).expect_err("refused");
            assert!(error.contains(word), "{pack}: {error}");
        }
    }

    /// Section 13.5: the `techs` suite runs every kind, the Echo and the
    /// Seeder included, against four reference armies of 1,000 gold, the
    /// fourth a slow melee army for the Seeder's ground.
    #[test]
    fn section_13_5_techs_has_a_slow_melee_reference_and_every_kind() {
        assert_eq!(REFERENCES.len(), 4);
        for (name, packs) in REFERENCES {
            assert_eq!(Side::of_packs(packs.to_vec()).cost(), 1_000, "{name}");
        }
        let (name, melee) = REFERENCES[3];
        assert_eq!(name, "melee");
        assert_eq!(melee, [(UnitKind::Sentinel, 2), (UnitKind::Bruiser, 3)]);
        let suite = techs(1, vec![0]);
        for kind in UnitKind::ALL {
            for tech in techs_for(kind) {
                for (name, _) in REFERENCES {
                    let id = format!("{}:{}-v-{name}", kind.name(), tech.identifier());
                    assert!(suite.matchups.iter().any(|m| m.id == id), "{id}");
                }
            }
        }
    }

    /// Section 13.5: `matrix` is each kind against each kind, and the
    /// random armies of `mixes` draw from every kind.
    #[test]
    fn section_13_5_matrix_and_mixes_field_all_fifteen_kinds() {
        let n = UnitKind::ALL.len();
        assert_eq!(matrix(1_200, 1, vec![0]).matchups.len(), n * (n + 1) / 2);
        let mut seen = [false; UnitKind::COUNT];
        for seed in 0..200 {
            for packs in &random_army(2_000, seed).packs {
                seen[packs.kind as usize] = true;
            }
        }
        assert_eq!(seen, [true; UnitKind::COUNT]);
    }
}
