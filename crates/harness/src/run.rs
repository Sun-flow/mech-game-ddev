//! `mech-harness run FILE` and `mech-harness verify FILE` (SPECS.md section
//! 13.5).

use protocol::MatchFile;
use protocol::match_file::decode_match_file;

use crate::replay::{Replay, replay};
use crate::{GAME_VERSION, print_all, usage};

/// Section 13.3: what the harness prints for a match file that cannot be
/// read, or whose `game_version` is not this game's.
const CANNOT_READ: &str = "That match file could not be read.";

/// Section 13.3 (Q303): the longest `game_version` of another file that is
/// printed as it is.
const MOST_VERSION_BYTES: usize = 32;

/// Why a match file was not replayed to its end.
struct NotReplayed {
    /// The lines of the part that could be replayed.
    lines: String,
    /// The `xp` lines of that part.
    xp: String,
    /// The file's `game_version`, when that is why it was not read.
    other_version: Option<String>,
}

/// `mech-harness run FILE`: replays the file and prints its lines.
pub fn run_command(args: &[String]) -> u8 {
    let [path] = args else {
        return usage();
    };
    match replay_file(path) {
        Ok(replayed) => print_all(&replayed.lines),
        Err(not_replayed) => cannot_read(&not_replayed),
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
        Err(not_replayed) => return cannot_read(&not_replayed),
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

/// `mech-harness xp FILE`: replays the file and prints each placed pack's
/// level and experience after every round that counted (section 13.5). A
/// file that cannot be read or replayed to its end is answered as `run`
/// answers it, with the lines of the part that could be replayed.
pub fn xp_command(args: &[String]) -> u8 {
    let [path] = args else {
        return usage();
    };
    match replay_file(path) {
        Ok(replayed) => print_all(&replayed.xp),
        Err(mut not_replayed) => {
            not_replayed.lines = std::mem::take(&mut not_replayed.xp);
            cannot_read(&not_replayed)
        }
    }
}

/// Reads and replays the match file at `path`. When it cannot be read, is
/// of another game version, or cannot be replayed to its end, the error holds
/// the lines of the part that could be replayed: none for a file that is not
/// read at all (treemom's decision on package 24).
fn replay_file(path: &str) -> Result<Replay, NotReplayed> {
    let file = read_match_file(path).map_err(|other_version| NotReplayed {
        lines: String::new(),
        xp: String::new(),
        other_version,
    })?;
    replay(&file).map_err(|cannot| NotReplayed {
        lines: cannot.lines,
        xp: cannot.xp,
        other_version: None,
    })
}

/// Reads the match file at `path`. The error is `None` when it cannot be
/// read, and holds its `game_version` when that is not this game's (section
/// 13.3).
fn read_match_file(path: &str) -> Result<MatchFile, Option<String>> {
    let bytes = std::fs::read(path).map_err(|_| None)?;
    let file = decode_match_file(&bytes).map_err(|_| None)?;
    if file.game_version != GAME_VERSION {
        return Err(Some(file.game_version));
    }
    Ok(file)
}

/// Prints the lines replayed before the file could not be replayed further,
/// then the sentence of section 13.3 to the error stream, and for a file of
/// another version the line that names both versions (Q303): status 1.
fn cannot_read(not_replayed: &NotReplayed) -> u8 {
    // The status is 1 whether or not the lines could be written.
    let _ = print_all(&not_replayed.lines);
    eprintln!("{CANNOT_READ}");
    if let Some(version) = &not_replayed.other_version {
        eprintln!("{}", other_version_line(version));
    }
    1
}

/// Section 13.3 (Q303): "The file is from version X; this is version Y.",
/// or "another version" in place of "version X" when X is not 1 to 32
/// characters of printable ASCII: the file is outside input, and its text
/// reaches the console only in that form.
fn other_version_line(version: &str) -> String {
    let printable = (1..=MOST_VERSION_BYTES).contains(&version.len())
        && version.bytes().all(|byte| (b' '..=b'~').contains(&byte));
    let from = if printable {
        format!("version {version}")
    } else {
        "another version".to_string()
    };
    format!("The file is from {from}; this is version {GAME_VERSION}.")
}
