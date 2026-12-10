//! The ground rules of `sim` that its own files can show (SPECS.md rules
//! R5.1 and R5.4 and section 6.1). These tests read the crate's manifest and
//! sources; they run no simulation code.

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

/// Every source file of the crate with its code: each line cut at its first
/// `//`, so that comments, which name the banned things, are not searched.
fn sources() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    rust_files(&crate_dir().join("src"), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no source files found");
    files
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable source file");
            let code = text
                .lines()
                .map(|line| line.split("//").next().unwrap_or(""))
                .collect::<Vec<_>>()
                .join("\n");
            (path, code)
        })
        .collect()
}

fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
}

fn assert_no_word(banned: &[&str], rule: &str) {
    for (path, code) in sources() {
        for word in words(&code) {
            assert!(
                !banned.contains(&word),
                "{rule}: `{word}` appears in {path:?}"
            );
        }
    }
}

fn assert_no_text(banned: &[&str], rule: &str) {
    for (path, code) in sources() {
        let squeezed: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        for text in banned {
            assert!(
                !squeezed.contains(text),
                "{rule}: `{text}` appears in {path:?}"
            );
        }
    }
}

#[test]
fn r5_1_sim_has_no_dependencies() {
    let manifest = fs::read_to_string(crate_dir().join("Cargo.toml")).expect("the manifest");
    for line in manifest.lines() {
        let line = line.trim();
        assert!(
            !(line.starts_with('[') && line.contains("dependencies")),
            "R5.1: the manifest of sim has a dependency table: {line}"
        );
        assert!(
            !line.starts_with("[target"),
            "R5.1: the manifest of sim has a target table: {line}"
        );
        assert!(
            !line.starts_with("build"),
            "R5.1: the manifest of sim names a build script: {line}"
        );
    }
    assert!(
        !crate_dir().join("build.rs").exists(),
        "R5.1: sim has a build script"
    );
}

#[test]
fn r5_4_and_r6_1_the_crate_root_sets_its_lints() {
    let root = fs::read_to_string(crate_dir().join("src/lib.rs")).expect("the crate root");
    for attribute in [
        "#![forbid(unsafe_code)]",
        "#![deny(clippy::float_arithmetic)]",
        "#![deny(clippy::disallowed_types)]",
    ] {
        assert!(
            root.lines().any(|line| line.trim() == attribute),
            "the crate root of sim lacks {attribute}"
        );
    }
}

#[test]
fn r6_1_sim_has_no_floats() {
    assert_no_word(&["f32", "f64"], "R6.1");
}

#[test]
fn r6_3_sim_has_no_unordered_containers() {
    assert_no_word(&["HashMap", "HashSet"], "R6.3");
}

#[test]
fn r6_2_sim_has_no_hidden_inputs() {
    // Clocks, threads, files, network, environment, process, output.
    assert_no_text(
        &[
            "std::time",
            "std::thread",
            "std::fs",
            "std::net",
            "std::env",
            "std::io",
            "std::process",
            "std::sync",
            "staticmut",
        ],
        "R6.2",
    );
    assert_no_word(
        &[
            "Instant",
            "SystemTime",
            "thread_local",
            "Cell",
            "RefCell",
            "UnsafeCell",
            "OnceCell",
            "OnceLock",
            "LazyCell",
            "LazyLock",
            "Mutex",
            "RwLock",
            "AtomicBool",
            "AtomicU32",
            "AtomicU64",
            "AtomicUsize",
            "println",
            "eprintln",
            "print",
            "eprint",
            "dbg",
        ],
        "R6.2",
    );
}
