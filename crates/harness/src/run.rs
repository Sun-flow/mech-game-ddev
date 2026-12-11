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
        Ok(replayed) => print_all(&replayed.lines),
        Err(replayed_lines) => cannot_read(&replayed_lines),
    }
}

/// `mech-harness verify FILE`: the same, and status 1 on any difference
/// from what the file recorded, each written to the error stream.
pub fn verify_command(args: &[String]) -> u8 {
    let [path] = args else {
        return usage();
    };
    let replayed = match replay_file(path) {
        Ok(replayed) => replayed,
        Err(replayed_lines) => return cannot_read(&replayed_lines),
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

/// Reads and replays the match file at `path`. When it cannot be read, is
/// of another game version, or cannot be replayed to its end, the error holds
/// the lines of the part that could be replayed: none for a file that is not
/// read at all (treemom's decision on package 24).
fn replay_file(path: &str) -> Result<Replay, String> {
    let Some(file) = read_match_file(path) else {
        return Err(String::new());
    };
    replay(&file).map_err(|cannot| cannot.lines)
}

/// Reads the match file at `path`: `None` when it cannot be read or its
/// `game_version` is not this game's (section 13.3).
fn read_match_file(path: &str) -> Option<MatchFile> {
    let bytes = std::fs::read(path).ok()?;
    let file = decode_match_file(&bytes).ok()?;
    (file.game_version == GAME_VERSION).then_some(file)
}

/// Prints `replayed_lines`, the lines replayed before the file could not be
/// replayed further, then the sentence of section 13.3 to the error stream:
/// status 1.
fn cannot_read(replayed_lines: &str) -> u8 {
    // The status is 1 whether or not the lines could be written.
    let _ = print_all(replayed_lines);
    eprintln!("{CANNOT_READ}");
    1
}
