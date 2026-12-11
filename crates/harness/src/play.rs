//! `mech-harness play --seed N --rounds R --builder A --builder B --out FILE`
//! (SPECS.md section 13.5): an offline match between two AI players, played
//! by `session` and written as its match file.

use std::path::{Path, PathBuf};

use protocol::MatchFile;
use protocol::match_file::{MatchOutcome, encode_match_file};
use protocol::message::AiBuilder;
use session::{RandomSource, Session, SessionConfig};
use sim::Rng;

use crate::usage;

/// The game's version: every crate of the workspace shares it (section 7.2).
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The fake clock's step between two updates, in milliseconds. A battle
/// runs at 1x and an update runs at most 8 ticks (section 5.4), so a second
/// per update runs 8 ticks in each.
const UPDATE_MS: u64 = 1_000;

/// How many updates may pass without a new match file before the run is
/// given up: far more than the longest battle (2,700 ticks at 8 per update)
/// needs, so it is reached only if the session stops moving.
const MOST_UPDATES_PER_ROUND: u32 = 10_000;

/// What the command line asks for.
struct PlayArgs {
    seed: u64,
    rounds: u32,
    builders: [AiBuilder; 2],
    out: PathBuf,
}

/// `mech-harness play ...`.
pub fn play_command(args: &[String]) -> u8 {
    let Some(asked) = parse(args) else {
        return usage();
    };
    let Some(file) = play(&asked) else {
        eprintln!("The match did not reach a match file.");
        return 1;
    };
    match write_replacing(&asked.out, &encode_match_file(&file)) {
        Ok(()) => 0,
        Err(_) => {
            eprintln!("The match file could not be written.");
            1
        }
    }
}

/// Reads the options, in any order: `--seed` a decimal `u64`, `--rounds` a
/// decimal number from 1, `--builder` twice (slot 0's first), each `random`
/// or `counter`, and `--out` once. Anything else is not understood.
fn parse(args: &[String]) -> Option<PlayArgs> {
    let mut seed = None;
    let mut rounds = None;
    let mut builders = Vec::new();
    let mut out = None;
    let mut rest = args.iter();
    while let Some(option) = rest.next() {
        let value = rest.next()?;
        match option.as_str() {
            "--seed" if seed.is_none() => seed = Some(value.parse::<u64>().ok()?),
            "--rounds" if rounds.is_none() => {
                rounds = Some(value.parse::<u32>().ok().filter(|r| *r >= 1)?);
            }
            "--builder" if builders.len() < 2 => builders.push(builder(value)?),
            "--out" if out.is_none() => out = Some(PathBuf::from(value)),
            _ => return None,
        }
    }
    let [a, b] = builders.as_slice() else {
        return None;
    };
    Some(PlayArgs {
        seed: seed?,
        rounds: rounds?,
        builders: [*a, *b],
        out: out?,
    })
}

/// A builder's name on the command line.
fn builder(name: &str) -> Option<AiBuilder> {
    match name {
        "random" => Some(AiBuilder::Random),
        "counter" => Some(AiBuilder::CounterPicking),
        _ => None,
    }
}

/// Plays the match until it is decided or `rounds` rounds were played, and
/// returns its last match file. `None` if the session refused to start or
/// stopped moving.
fn play(asked: &PlayArgs) -> Option<MatchFile> {
    let config = SessionConfig {
        game_version: GAME_VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(SeededSource::new(asked.seed)));
    session.start_ai_only_match(asked.builders).ok()?;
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

/// Writes `bytes` to `NAME.tmp` beside `path` and renames it over `path`,
/// as match files are written (section 13.3).
fn write_replacing(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temporary);
    })
}
