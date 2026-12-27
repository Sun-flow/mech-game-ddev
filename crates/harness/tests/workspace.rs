//! The rules of the workspace that its own files can show (SPECS.md sections
//! 2.1, 2.2, 2.4 and 5.1, and rules R5.1, R5.2 and R5.4).
//!
//! These tests read the manifests, the lock file and the crate roots. They
//! live in this crate because the workspace has no package of its own and
//! the harness is its test tool; they use nothing of the harness itself.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    let path = workspace_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {relative}: {e}"))
}

/// The `key = value` lines of one table of a manifest, comments and blank
/// lines left out. Every table in these manifests is written with one entry
/// per line, which a test below also relies on.
fn table(manifest: &str, name: &str) -> Vec<(String, String)> {
    let header = format!("[{name}]");
    let mut inside = false;
    let mut entries = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == header;
        } else if inside && !line.is_empty() && !line.starts_with('#') {
            let (key, value) = line
                .split_once('=')
                .unwrap_or_else(|| panic!("[{name}] has a line that is not `key = value`: {line}"));
            entries.push((key.trim().to_string(), value.trim().to_string()));
        }
    }
    entries
}

fn table_names(manifest: &str) -> Vec<String> {
    manifest
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('['))
        .map(|line| line.trim_matches(|c| c == '[' || c == ']').to_string())
        .collect()
}

/// Section 5.1: the crates, and for each what it may depend on in the
/// workspace, the outside crates it may use, the outside crates it may use
/// on Windows only, and its development-only dependencies.
struct Row {
    name: &'static str,
    workspace: &'static [&'static str],
    outside: &'static [&'static str],
    windows: &'static [&'static str],
    development: &'static [&'static str],
}

/// The one table a crate declares its Windows-only dependencies in.
const WINDOWS_TABLE: &str = "target.'cfg(windows)'.dependencies";

const CRATES: [Row; 13] = [
    Row {
        name: "sim",
        workspace: &[],
        outside: &[],
        windows: &[],
        development: &[],
    },
    Row {
        name: "protocol",
        workspace: &["sim"],
        outside: &["serde", "postcard", "blake3"],
        windows: &[],
        development: &["proptest"],
    },
    Row {
        name: "net",
        workspace: &["protocol"],
        outside: &["iroh", "tokio"],
        windows: &[],
        development: &[],
    },
    Row {
        name: "ai",
        workspace: &["sim", "protocol"],
        outside: &[],
        windows: &[],
        development: &[],
    },
    Row {
        name: "session",
        workspace: &["sim", "protocol", "net", "ai"],
        outside: &[],
        windows: &[],
        development: &["proptest"],
    },
    Row {
        name: "gamelog",
        workspace: &["sim", "protocol"],
        outside: &[
            "serde",
            "serde_json",
            "tracing-subscriber",
            "tracing-log",
            "directories",
            "chrono",
        ],
        windows: &[],
        development: &[],
    },
    Row {
        name: "settings",
        workspace: &[],
        outside: &["serde", "toml", "directories"],
        windows: &[],
        development: &[],
    },
    Row {
        name: "camera",
        workspace: &[],
        outside: &[],
        windows: &[],
        development: &[],
    },
    Row {
        name: "render",
        workspace: &["sim", "camera", "settings"],
        outside: &["wgpu"],
        windows: &[],
        development: &["toml"],
    },
    Row {
        name: "ui",
        workspace: &["sim", "protocol", "session", "settings", "camera", "render"],
        outside: &["egui"],
        windows: &[],
        development: &["egui_kittest", "toml"],
    },
    Row {
        name: "game",
        workspace: &[
            "sim", "protocol", "net", "ai", "session", "gamelog", "settings", "camera", "render",
            "ui",
        ],
        outside: &[
            "winit",
            "egui-winit",
            "egui-wgpu",
            "arboard",
            "pollster",
            "getrandom",
            "chrono",
            "reqwest",
            "rustls",
            "flate2",
            "webbrowser",
        ],
        windows: &["win-msgbox"],
        development: &[],
    },
    Row {
        name: "harness",
        workspace: &["sim", "protocol", "ai", "session", "net", "gamelog"],
        outside: &["serde", "serde_json"],
        windows: &[],
        development: &["net"],
    },
    Row {
        name: "bench",
        workspace: &["sim", "protocol"],
        outside: &[],
        windows: &[],
        development: &[],
    },
];

/// Section 2.2: the outside crates and their exact versions. `kira` is
/// marked [Later] and is not in the manifest until its milestone.
const VERSIONS: [(&str, &str); 27] = [
    ("wgpu", "30.0.2"),
    ("winit", "0.30.13"),
    ("egui", "0.38.0"),
    ("egui-wgpu", "0.38.0"),
    ("egui-winit", "0.38.0"),
    ("egui_kittest", "0.38.0"),
    ("iroh", "1.6.0"),
    ("tokio", "1.54.1"),
    ("serde", "1.0.230"),
    ("postcard", "1.2.0"),
    ("blake3", "1.8.9"),
    ("toml", "1.2.3"),
    ("directories", "6.0.0"),
    ("arboard", "3.7.0"),
    ("chrono", "0.4.45"),
    ("tracing", "0.1.44"),
    ("tracing-subscriber", "0.3.23"),
    ("tracing-log", "0.2.0"),
    ("serde_json", "1.0.157"),
    ("pollster", "1.0.3"),
    ("getrandom", "0.4.4"),
    ("win-msgbox", "0.2.2"),
    ("reqwest", "0.13.5"),
    ("rustls", "0.23.48"),
    ("flate2", "1.1.11"),
    ("webbrowser", "1.2.8"),
    ("proptest", "1.12.0"),
];

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn section_5_1_the_workspace_is_a_virtual_manifest_of_the_thirteen_crates() {
    let root = read("Cargo.toml");
    let names = table_names(&root);
    assert!(
        names.iter().any(|name| name == "workspace"),
        "no [workspace]"
    );
    assert!(
        !names.iter().any(|name| name == "package"),
        "the root manifest has a package of its own"
    );

    let members: BTreeSet<String> = root
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix("\"crates/"))
        .filter_map(|rest| rest.strip_suffix("\","))
        .map(str::to_string)
        .collect();
    let expected: BTreeSet<String> = CRATES.iter().map(|row| row.name.to_string()).collect();
    assert_eq!(members, expected, "the members of the workspace");

    let on_disk: BTreeSet<String> = fs::read_dir(workspace_root().join("crates"))
        .expect("the crates folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .collect();
    assert_eq!(on_disk, expected, "the folders under crates/");
}

#[test]
fn section_5_1_each_crate_depends_on_at_most_what_its_row_lists() {
    // A row is a ceiling, not a list to fill (Q291): a crate declares only
    // the dependencies its code uses, and never one its row leaves out.
    for row in &CRATES {
        let manifest = read(&format!("crates/{}/Cargo.toml", row.name));

        // Besides its row, every crate except `sim` may use `tracing`.
        let mut allowed = set(row.workspace);
        allowed.extend(set(row.outside));
        if row.name != "sim" {
            allowed.insert("tracing".to_string());
        }

        let declared = table(&manifest, "dependencies");
        let names: BTreeSet<String> = declared
            .iter()
            .map(|(key, _)| key.trim_end_matches(".workspace").to_string())
            .collect();
        let beyond: Vec<&String> = names.difference(&allowed).collect();
        assert!(
            beyond.is_empty(),
            "[dependencies] of {} names what its row does not: {beyond:?}",
            row.name
        );

        // A crate its row allows on Windows only is declared in the Windows
        // table alone, and that table names nothing else.
        let windows = table(&manifest, WINDOWS_TABLE);
        let windows_allowed = set(row.windows);
        let windows_names: BTreeSet<String> = windows
            .iter()
            .map(|(key, _)| key.trim_end_matches(".workspace").to_string())
            .collect();
        let beyond: Vec<&String> = windows_names.difference(&windows_allowed).collect();
        assert!(
            beyond.is_empty(),
            "[{WINDOWS_TABLE}] of {} names what its row does not allow on Windows: {beyond:?}",
            row.name
        );
        let everywhere: Vec<&String> = names.intersection(&windows_allowed).collect();
        assert!(
            everywhere.is_empty(),
            "[dependencies] of {} names what its row allows on Windows only: {everywhere:?}",
            row.name
        );

        let development = table(&manifest, "dev-dependencies");
        let names: BTreeSet<String> = development
            .iter()
            .map(|(key, _)| key.trim_end_matches(".workspace").to_string())
            .collect();
        let allowed = set(row.development);
        let beyond: Vec<&String> = names.difference(&allowed).collect();
        assert!(
            beyond.is_empty(),
            "[dev-dependencies] of {} names what its row does not: {beyond:?}",
            row.name
        );

        // Versions and features live in the root manifest only.
        for (key, value) in declared.iter().chain(&windows).chain(&development) {
            assert!(
                key.ends_with(".workspace") && value == "true",
                "{}: `{key} = {value}` is not `name.workspace = true`",
                row.name
            );
        }

        // No other way to depend on something.
        for name in table_names(&manifest) {
            let windows_table = name == WINDOWS_TABLE && !row.windows.is_empty();
            assert!(
                !name.contains("dependencies")
                    || name == "dependencies"
                    || name == "dev-dependencies"
                    || windows_table,
                "{}: unexpected table [{name}]",
                row.name
            );
            assert!(
                !name.starts_with("target") || windows_table,
                "{}: unexpected table [{name}]",
                row.name
            );
        }
    }
}

#[test]
fn section_2_2_every_outside_crate_is_pinned_to_its_exact_version() {
    let root = read("Cargo.toml");
    let entries = table(&root, "workspace.dependencies");
    let ours: BTreeSet<String> = CRATES.iter().map(|row| row.name.to_string()).collect();

    let mut outside = Vec::new();
    for (name, value) in &entries {
        if value.contains("path =") {
            assert!(
                ours.contains(name),
                "`{name}` is a path dependency but not a crate of section 5.1"
            );
            assert_eq!(
                value,
                &format!("{{ path = \"crates/{name}\" }}"),
                "the path of `{name}`"
            );
        } else {
            // Either `"=1.2.3"` or `{ version = "=1.2.3", ... }`.
            let version = value
                .split('"')
                .nth(1)
                .unwrap_or_else(|| panic!("`{name}` has no version"));
            let exact = version
                .strip_prefix('=')
                .unwrap_or_else(|| panic!("`{name}` is not pinned with `=`: {version}"));
            outside.push((name.as_str(), exact));
        }
    }
    outside.sort();
    let mut expected = VERSIONS.to_vec();
    expected.sort();
    assert_eq!(outside, expected, "the outside crates and their versions");
}

#[test]
fn section_2_1_the_toolchain_and_the_edition_are_pinned() {
    let toolchain = read("rust-toolchain.toml");
    let entries = table(&toolchain, "toolchain");
    assert!(
        entries.contains(&("channel".to_string(), "\"1.100.1\"".to_string())),
        "the toolchain channel"
    );
    assert!(
        entries.contains(&(
            "components".to_string(),
            "[\"rustfmt\", \"clippy\"]".to_string()
        )),
        "the toolchain components"
    );

    let root = read("Cargo.toml");
    let package = table(&root, "workspace.package");
    assert!(
        package.contains(&("edition".to_string(), "\"2024\"".to_string())),
        "the edition"
    );
    for row in &CRATES {
        let manifest = read(&format!("crates/{}/Cargo.toml", row.name));
        let package = table(&manifest, "package");
        assert!(
            package.contains(&("edition.workspace".to_string(), "true".to_string())),
            "{} does not take its edition from the workspace",
            row.name
        );
    }
}

#[test]
fn r5_4_every_crate_forbids_unsafe_code() {
    for row in &CRATES {
        let lib = workspace_root().join(format!("crates/{}/src/lib.rs", row.name));
        let main = workspace_root().join(format!("crates/{}/src/main.rs", row.name));
        let mut roots = 0;
        for root in [lib, main] {
            if let Ok(text) = fs::read_to_string(&root) {
                roots += 1;
                assert!(
                    text.lines()
                        .any(|line| line.trim() == "#![forbid(unsafe_code)]"),
                    "{root:?} does not set #![forbid(unsafe_code)]"
                );
            }
        }
        assert!(roots > 0, "{} has no crate root", row.name);
    }
}

#[test]
fn section_2_4_the_old_stack_is_not_in_the_dependency_tree() {
    let lock = read("Cargo.lock");
    let packages: Vec<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("name = \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .collect();
    assert!(packages.len() > 100, "Cargo.lock lists no packages");
    for banned in ["macroquad", "matchbox_socket", "bincode", "simplelog"] {
        assert!(
            !packages.contains(&banned),
            "section 2.4 bans `{banned}`, and Cargo.lock has it"
        );
    }
    // Section 2.2: `kira` is [Later].
    assert!(
        !packages.contains(&"kira"),
        "`kira` is not used until its milestone"
    );
}
