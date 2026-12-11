//! `mech-harness run FILE` and `mech-harness verify FILE` (SPECS.md section
//! 13.5).

use protocol::MatchFile;
use protocol::match_file::decode_match_file;

use crate::replay::{Replay, replay};
use crate::{print_all, usage};

/// Section 13.3: what the harness prints for a match file that cannot be
/// read, or whose `game_version` is not this game's.
const CANNOT_READ: &str = "That match file could not be read.";

/// The game's version: every crate of the workspace shares it (section 7.2).
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `mech-harness run FILE`: replays the file and prints its lines.
pub fn run_command(args: &[String]) -> u8 {
    let [path] = args else {
        return usage();
    };
    match replay_file(path) {
        Some(replayed) => print_all(&replayed.lines),
        None => cannot_read(),
    }
}

/// `mech-harness verify FILE`: the same, and status 1 on any difference
/// from what the file recorded, each written to the error stream.
pub fn verify_command(args: &[String]) -> u8 {
    let [path] = args else {
        return usage();
    };
    let Some(replayed) = replay_file(path) else {
        return cannot_read();
    };
    let printed = print_all(&replayed.lines);
    for difference in &replayed.differences {
        eprintln!("difference: {difference}");
    }
    if replayed.differences.is_empty() {
        printed
    } else {
        1
    }
}

/// Reads and replays the match file at `path`; `None` when it cannot be
/// read, is of another game version, or cannot be replayed.
fn replay_file(path: &str) -> Option<Replay> {
    let file = read_match_file(path)?;
    replay(&file).ok()
}

/// Reads the match file at `path`: `None` when it cannot be read or its
/// `game_version` is not this game's (section 13.3).
fn read_match_file(path: &str) -> Option<MatchFile> {
    let bytes = std::fs::read(path).ok()?;
    let file = decode_match_file(&bytes).ok()?;
    (file.game_version == GAME_VERSION).then_some(file)
}

/// Prints the sentence of section 13.3 to the error stream: status 1.
fn cannot_read() -> u8 {
    eprintln!("{CANNOT_READ}");
    1
}
