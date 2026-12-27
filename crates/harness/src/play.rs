//! `mech-harness play --seed N --rounds R --builder A --builder B --out FILE
//! [--layout L] [--starting-gold G] [--situation FILE]` (SPECS.md section
//! 13.5): an offline match between two AI players, played by `session` and
//! written as its match file. With `--layout ffa-4` or
//! `--layout rr-8` every seat of that layout is an AI (section 16.9).

use std::path::PathBuf;

use protocol::MatchFile;
use protocol::match_file::{MatchOutcome, encode_match_file};
use protocol::message::{AiLevel, MatchSettings, STARTING_GOLD_CHOICES, WALLS_RANDOM};
use session::{RandomSource, Session, SessionConfig};
use sim::rules::situation::Situation;
use sim::{LayoutId, Rng};

use crate::situation::{self, CANNOT_READ, SituationFile};
use crate::{GAME_VERSION, fail, option_pairs, usage, write_match_file};

/// The fake clock's step between two updates, in milliseconds. A battle
/// runs at 1x and an update runs at most 8 ticks (section 5.4), so a second
/// per update runs 8 ticks in each.
const UPDATE_MS: u64 = 1_000;

/// How many updates may pass without a new match file before the run is
/// given up: far more than the longest battle (5,400 ticks at 8 per update)
/// needs, so it is reached only if the session stops moving.
const MOST_UPDATES_PER_ROUND: u32 = 10_000;

/// The builders by their names on the command line (section 13.5; R19.1),
/// in the order `ladder` lists them.
pub(crate) const BUILDERS: [(&str, AiLevel); 4] = [
    ("random", AiLevel::Random),
    ("easy", AiLevel::Easy),
    ("medium", AiLevel::Medium),
    ("hard", AiLevel::Hard),
];

/// One match of AI players: what `play` reads from the command line, and
/// what `ladder` asks for each of its matches.
pub(crate) struct Asked {
    pub seed: u64,
    pub rounds: u32,
    pub builders: [AiLevel; 2],
    /// Section 16.9: "without it the layout is `duel`".
    pub layout: LayoutId,
    /// Section 13.5: the match's settings: random walls and Starting gold
    /// at 100, without an option that says otherwise.
    pub settings: MatchSettings,
    /// Section 13.11: the situation the match starts from.
    pub situation: Option<Situation>,
}

impl Asked {
    /// A match as `play` plays it when given only its seed, its rounds and
    /// its builders: on `duel`, at the Starting gold a lobby starts at.
    pub(crate) fn duel(seed: u64, rounds: u32, builders: [AiLevel; 2]) -> Asked {
        Asked {
            seed,
            rounds,
            builders,
            layout: LayoutId::Duel,
            settings: MatchSettings {
                walls: WALLS_RANDOM,
                ..MatchSettings::against_ai_start()
            },
            situation: None,
        }
    }

    /// The match from the situation, on the layout and with the walls of
    /// `file`.
    pub(crate) fn starting_from(mut self, file: SituationFile) -> Asked {
        self.layout = file.layout;
        self.settings.walls = file.walls;
        self.situation = Some(file.situation);
        self
    }
}

/// The sentence for a session that refused to start or stopped moving.
pub(crate) const NO_MATCH_FILE: &str = "The match did not reach a match file.";

/// `mech-harness play ...`.
pub fn play_command(args: &[String]) -> u8 {
    let Some((mut asked, out, situation)) = parse(args) else {
        return usage();
    };
    if let Some(path) = situation {
        match situation::read(&path) {
            Ok(file) => asked = asked.starting_from(file),
            Err(why) => return fail(&format!("{CANNOT_READ} {why}.")),
        }
    }
    match play(&asked) {
        Some(file) => write_match_file(&out, &encode_match_file(&file)),
        None => fail(NO_MATCH_FILE),
    }
}

/// Reads the options, in any order: `--seed` a decimal `u64`, `--rounds` a
/// decimal number from 1, `--builder` twice (slot 0's first), each `random`,
/// `easy`, `medium` or `hard`, `--out` once, and `--layout` at most once: `duel`, `ffa-4`
/// or `rr-8` (section 16.9), and `--starting-gold` at most once: 0, 100 or
/// 200 (section 13.5), or in place of those two `--situation` with a path
/// (section 13.11), which comes last here. Anything else is not understood.
fn parse(args: &[String]) -> Option<(Asked, PathBuf, Option<PathBuf>)> {
    let mut seed = None;
    let mut rounds = None;
    let mut builders = Vec::new();
    let mut out = None;
    let mut layout = None;
    let mut starting_gold = None;
    let mut situation = None;
    for (option, value) in option_pairs(args)? {
        match option {
            "--seed" if seed.is_none() => seed = Some(value.parse::<u64>().ok()?),
            "--rounds" if rounds.is_none() => {
                rounds = Some(value.parse::<u32>().ok().filter(|r| *r >= 1)?);
            }
            "--builder" if builders.len() < 2 => builders.push(builder(value)?),
            "--out" if out.is_none() => out = Some(PathBuf::from(value)),
            "--layout" if layout.is_none() => layout = Some(layout_named(value)?),
            "--starting-gold" if starting_gold.is_none() => {
                let gold = value.parse::<u16>().ok()?;
                starting_gold = Some(gold).filter(|gold| STARTING_GOLD_CHOICES.contains(gold));
                starting_gold?;
            }
            "--situation" if situation.is_none() => situation = Some(PathBuf::from(value)),
            _ => return None,
        }
    }
    if situation.is_some() && (layout.is_some() || starting_gold.is_some()) {
        return None;
    }
    let [a, b] = builders.as_slice() else {
        return None;
    };
    let mut asked = Asked::duel(seed?, rounds?, [*a, *b]);
    if let Some(layout) = layout {
        asked.layout = layout;
    }
    if let Some(gold) = starting_gold {
        asked.settings.starting_gold = gold;
    }
    Some((asked, out?, situation))
}

/// A level's name on the command line (section 13.5; R19.1).
fn builder(name: &str) -> Option<AiLevel> {
    BUILDERS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, level)| *level)
}

/// A layout's name on the command line (sections 12.5 and 16.1): one a
/// match is played on.
pub(crate) fn layout_named(name: &str) -> Option<LayoutId> {
    match name {
        "duel" => Some(LayoutId::Duel),
        "ffa-4" => Some(LayoutId::Ffa4),
        "rr-8" => Some(LayoutId::Rr8),
        _ => None,
    }
}

/// Plays the match until it is decided or `rounds` rounds were played, and
/// returns its last match file. `None` if the session refused to start or
/// stopped moving.
pub(crate) fn play(asked: &Asked) -> Option<MatchFile> {
    let config = SessionConfig {
        game_version: GAME_VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(SeededSource::new(asked.seed)));
    if let Some(situation) = &asked.situation {
        session.start_next_match_from(situation.clone()).ok()?;
    }
    session
        .start_ai_only_match_with(asked.layout, asked.builders, asked.settings)
        .ok()?;
    let mut now_ms = 0;
    let mut quiet_updates = 0;
    while quiet_updates < MOST_UPDATES_PER_ROUND {
        let output = session.update(now_ms, Vec::new());
        now_ms += UPDATE_MS;
        quiet_updates += 1;
        // A file arrives after every Result screen and at Game over.
        for file in output.match_files {
            quiet_updates = 0;
            let done = file.outcome != MatchOutcome::NotFinished
                || file.rounds.len() >= asked.rounds as usize;
            if done {
                return Some(file);
            }
        }
    }
    None
}

/// Section 13.5: "the random source handed to `session` is a generator of
/// section 6.4 seeded with N, giving each of its values as 8 bytes,
/// little-endian". The bytes are one stream: a value's bytes not used by
/// one draw are used by the next.
struct SeededSource {
    rng: Rng,
    value: [u8; 8],
    used: usize,
}

impl SeededSource {
    fn new(seed: u64) -> SeededSource {
        SeededSource {
            rng: Rng::from_seed(seed),
            value: [0; 8],
            used: 8,
        }
    }
}

impl RandomSource for SeededSource {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.used >= self.value.len() {
                self.value = self.rng.next_u64().to_le_bytes();
                self.used = 0;
            }
            *byte = self.value.get(self.used).copied().unwrap_or_default();
            self.used += 1;
        }
    }
}
