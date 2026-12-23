//! `mech-harness cards --seed S --rounds N` (SPECS.md section 13.5): the
//! offers (R20.4) of the match `play` plays with that seed between two
//! `medium` builders.
//!
//! An offer depends on the packs placed, the cards held and the nonces of
//! the rounds before it, so it exists only within a match: this plays one
//! and prints the offers its replay works out ([`crate::replay`]).

use protocol::message::AiLevel;

use crate::play::{Asked, NO_MATCH_FILE, play};
use crate::replay::replay;
use crate::{fail, option_pairs, print_all, usage};

/// `mech-harness cards ...`.
pub fn cards_command(args: &[String]) -> u8 {
    let Some((seed, rounds)) = parse(args) else {
        return usage();
    };
    let file = play(&Asked::duel(seed, rounds, [AiLevel::Medium; 2]));
    match file.map(|file| replay(&file)) {
        Some(Ok(replayed)) => print_all(&replayed.offers),
        Some(Err(_)) | None => fail(NO_MATCH_FILE),
    }
}

/// Reads the options, in either order, each once: `--seed` a decimal `u64`
/// and `--rounds` a decimal number from 1. Anything else is not understood.
fn parse(args: &[String]) -> Option<(u64, u32)> {
    let mut seed = None;
    let mut rounds = None;
    for (option, value) in option_pairs(args)? {
        match option {
            "--seed" if seed.is_none() => seed = Some(value.parse::<u64>().ok()?),
            "--rounds" if rounds.is_none() => {
                rounds = Some(value.parse::<u32>().ok().filter(|r| *r >= 1)?);
            }
            _ => return None,
        }
    }
    Some((seed?, rounds?))
}
