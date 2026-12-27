//! `mech-harness cards --seed S --rounds N [--situation FILE]` (SPECS.md section 13.5): the
//! offers (R20.4) of the match `play` plays with that seed between two
//! `medium` builders.
//!
//! An offer depends on the packs placed, the cards held and the nonces of
//! the rounds before it, so it exists only within a match: this plays one
//! and prints the offers its replay works out ([`crate::replay`]).

use std::path::Path;

use protocol::message::AiLevel;

use crate::play::{Asked, NO_MATCH_FILE, play};
use crate::replay::replay;
use crate::situation::{self, CANNOT_READ};
use crate::{fail, option_pairs, print_all, usage};

/// `mech-harness cards ...`.
pub fn cards_command(args: &[String]) -> u8 {
    let Some((seed, rounds, situation)) = parse(args) else {
        return usage();
    };
    let mut asked = Asked::duel(seed, rounds, [AiLevel::Medium; 2]);
    if let Some(path) = situation {
        match situation::read(Path::new(&path)) {
            Ok(file) => asked = asked.starting_from(file),
            Err(why) => return fail(&format!("{CANNOT_READ} {why}.")),
        }
    }
    let file = play(&asked);
    match file.map(|file| replay(&file)) {
        Some(Ok(replayed)) => print_all(&replayed.offers),
        Some(Err(_)) | None => fail(NO_MATCH_FILE),
    }
}

/// Reads the options, in any order, each once: `--seed` a decimal `u64`,
/// `--rounds` a decimal number from 1 and, if it is there, `--situation` a
/// path (section 13.11). Anything else is not understood.
fn parse(args: &[String]) -> Option<(u64, u32, Option<String>)> {
    let mut seed = None;
    let mut rounds = None;
    let mut situation = None;
    for (option, value) in option_pairs(args)? {
        match option {
            "--seed" if seed.is_none() => seed = Some(value.parse::<u64>().ok()?),
            "--rounds" if rounds.is_none() => {
                rounds = Some(value.parse::<u32>().ok().filter(|r| *r >= 1)?);
            }
            "--situation" if situation.is_none() => situation = Some(value.to_string()),
            _ => return None,
        }
    }
    Some((seed?, rounds?, situation))
}
