//! The ground rules the crate's own files can show (SPECS.md section 2.4,
//! rules R5.3 and R5.4, and the row of `ai` in section 5.1): no `unsafe`, no
//! floats, no unordered containers, no clock and no random source of its
//! own, and no dependency beyond `sim`, `protocol` and `tracing`.

use std::fs;
use std::path::{Path, PathBuf};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot list {dir:?}: {e}"));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// The code of every source file: each line cut at its first `//`.
fn sources() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    rust_files(&crate_dir().join("src"), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no source files found");
    files
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable source file");
            let code: Vec<&str> = text
                .lines()
                .map(|line| line.split("//").next().unwrap_or_default())
                .collect();
            (path, code.join("\n"))
        })
        .collect()
}

#[test]
fn r5_4_the_crate_forbids_unsafe_code() {
    let lib = fs::read_to_string(crate_dir().join("src/lib.rs")).expect("lib.rs");
    assert!(lib.contains("#![forbid(unsafe_code)]"));
}

#[test]
fn r5_3_and_section_2_4_no_float_clock_random_source_or_unordered_container() {
    let banned = [
        "f32",
        "f64",
        "HashMap",
        "HashSet",
        "Instant",
        "SystemTime",
        "getrandom",
        "thread_rng",
        "unsafe",
    ];
    for (path, code) in sources() {
        for word in banned {
            let found = code
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|token| token == word);
            assert!(!found, "{path:?} uses {word}");
        }
    }
}

#[test]
fn section_5_1_the_crate_depends_on_at_most_sim_protocol_and_tracing() {
    let manifest = fs::read_to_string(crate_dir().join("Cargo.toml")).expect("the manifest");
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .expect("a dependencies table");
    let names: Vec<&str> = dependencies
        .lines()
        .filter_map(|line| line.trim().split(['.', '=', ' ']).next())
        .filter(|name| !name.is_empty() && !name.starts_with('#'))
        .collect();
    // A row of section 5.1 is a ceiling (Q291): the crate declares only what
    // it uses, all of it from this list.
    for name in &names {
        assert!(
            ["sim", "protocol", "tracing"].contains(name),
            "the ai crate depends on `{name}`"
        );
    }
}
