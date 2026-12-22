//! `mech-harness feedback FILE DIR` (SPECS.md section 13.10, "Reading one
//! back"): prints a feedback file's codes, ratings and kinds and the list
//! of its files, and writes each file back into DIR with the texts and the
//! settings beside them. It reads a file of format 2 and one of format 1,
//! from a build before 0.7.0 (P60.6). It never runs or replays what it
//! writes out.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use gamelog::feedback::{feedback_from_json, is_attachable_name};
use protocol::FeedbackFile;
use protocol::feedback::{Encoding, FORMAT};
use protocol::hash::{from_hex, to_hex};

use crate::{fail, print_all, usage};

/// The names written beside the files.
const DETAILS: &str = "details.txt";
const WANTED: &str = "wanted.txt";
const ENJOYED: &str = "enjoyed.txt";
const FRUSTRATED: &str = "frustrated.txt";
const SETTINGS: &str = "settings.json";

/// `mech-harness feedback FILE DIR`: status 0 when everything was printed
/// and written; 1 when the feedback file cannot be read, a name in it is
/// not a file name of section 13.1, or a file already exists in DIR; 2,
/// after the usage text, for other arguments.
pub fn feedback_command(args: &[String]) -> u8 {
    let [path, dir] = args else {
        return usage();
    };
    let Some(file) = fs::read_to_string(path)
        .ok()
        .and_then(|text| feedback_from_json(&text))
    else {
        return fail("That feedback file could not be read.");
    };
    let outputs = match outputs_of(&file) {
        Ok(outputs) => outputs,
        Err(name) => {
            return fail(&format!(
                "The feedback file names a file that is not a file of the game: {name:?}"
            ));
        }
    };
    // Every check before anything is written: a stop leaves DIR as it was.
    let dir = Path::new(dir);
    if let Some((name, _)) = outputs.iter().find(|(name, _)| dir.join(name).exists()) {
        return fail(&format!("{name} already exists in that folder."));
    }
    let status = print_all(&feedback_lines(&file));
    if fs::create_dir_all(dir).is_err() {
        return fail("That folder could not be made.");
    }
    for (name, bytes) in &outputs {
        // `create_new`: a file that appeared since the check is not
        // overwritten.
        let written = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(name))
            .and_then(|mut out| std::io::Write::write_all(&mut out, bytes));
        if written.is_err() {
            return fail(&format!("{name} could not be written."));
        }
    }
    status
}

/// The files to write, by name, in order: each attached file (a match file
/// decoded from hexadecimal), the texts (`enjoyed.txt` and `frustrated.txt`
/// only for a file of format 2) and the settings when present. `Err` names the first attached file whose name is not a file name of
/// section 13.1 or that two files share.
fn outputs_of(file: &FeedbackFile) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut outputs: Vec<(String, Vec<u8>)> = Vec::new();
    for attached in &file.files {
        let name = &attached.name;
        let separator = name.contains(['/', '\\']);
        let repeated = outputs.iter().any(|(held, _)| held == name);
        if separator || repeated || !is_attachable_name(name) {
            return Err(name.clone());
        }
        let bytes = match attached.encoding {
            // A sound file's hexadecimal is valid; checked again all the
            // same.
            Encoding::Hex => from_hex(&attached.content).ok_or_else(|| name.clone())?,
            Encoding::Text => attached.content.clone().into_bytes(),
        };
        outputs.push((name.clone(), bytes));
    }
    outputs.push((DETAILS.to_string(), file.details.clone().into_bytes()));
    outputs.push((WANTED.to_string(), file.wanted.clone().into_bytes()));
    if file.format == FORMAT {
        outputs.push((ENJOYED.to_string(), file.enjoyed.clone().into_bytes()));
        outputs.push((FRUSTRATED.to_string(), file.frustrated.clone().into_bytes()));
    }
    if let Some(settings) = &file.settings {
        let text = serde_json::to_string_pretty(settings).unwrap_or_default();
        outputs.push((SETTINGS.to_string(), (text + "\n").into_bytes()));
    }
    Ok(outputs)
}

/// The lines printed for a feedback file: `NAME VALUE` for each of
/// `game_version`, `form`, `os`, `graphics_backend`, `kind`, `severity`,
/// `screen`, `repeats`, `match`, `round` and `after_crash` (`-` for `null`,
/// and for the `form` of a file of format 1), then `rating NAME VALUE` for
/// each of the six ratings, then `too_strong NAMES` and `too_weak NAMES`
/// (the kind identifiers separated by commas, `-` for none), then
/// `file NAME TYPE BYTES TRUNCATED` per file.
pub fn feedback_lines(file: &FeedbackFile) -> String {
    let or_dash = |value: Option<String>| value.unwrap_or_else(|| "-".to_string());
    let fields = [
        ("game_version", file.game_version.clone()),
        (
            "form",
            or_dash(file.form.map(|form| form.code().to_string())),
        ),
        ("os", file.os.name().to_string()),
        ("graphics_backend", file.graphics_backend.code().to_string()),
        ("kind", file.kind.code().to_string()),
        (
            "severity",
            or_dash(file.severity.map(|code| code.code().to_string())),
        ),
        ("screen", file.screen.code().to_string()),
        (
            "repeats",
            or_dash(file.repeats.map(|code| code.code().to_string())),
        ),
        ("match", or_dash(file.match_id.map(|id| to_hex(&id.0)))),
        ("round", or_dash(file.round.map(|round| round.to_string()))),
        ("after_crash", file.after_crash.to_string()),
    ];
    let mut text = String::new();
    for (name, value) in fields {
        let _ = writeln!(text, "{name} {value}");
    }
    for (name, value) in protocol::feedback::Ratings::NAMES
        .iter()
        .zip(file.ratings.values())
    {
        let _ = writeln!(
            text,
            "rating {name} {}",
            or_dash(value.map(|value| value.to_string()))
        );
    }
    for (name, kinds) in [
        ("too_strong", &file.too_strong),
        ("too_weak", &file.too_weak),
    ] {
        let names: Vec<&str> = kinds.iter().map(|kind| kind.name()).collect();
        let _ = writeln!(
            text,
            "{name} {}",
            or_dash((!names.is_empty()).then(|| names.join(",")))
        );
    }
    for attached in &file.files {
        let _ = writeln!(
            text,
            "file {} {} {} {}",
            attached.name,
            attached.kind.code(),
            attached.bytes,
            attached.truncated
        );
    }
    text
}
