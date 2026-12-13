//! No camera call can reach `sim` (SPECS.md section 13.8; CA4): the crate's
//! manifest names no crate of the workspace, so nothing it calls can be the
//! simulation.

use std::fs;
use std::path::PathBuf;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The names of the workspace's crates: the folders beside this one.
fn workspace_crates() -> Vec<String> {
    let crates_folder = manifest_dir().join("..");
    let entries = fs::read_dir(&crates_folder).expect("the crates folder");
    entries
        .map(|entry| entry.expect("a folder entry"))
        .filter(|entry| entry.path().join("Cargo.toml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// The keys of every dependency table of the manifest: one `name = ...`
/// line each.
fn dependency_names(manifest: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line.ends_with("dependencies]");
        } else if inside && !line.is_empty() && !line.starts_with('#') {
            let name = line.split(['=', '.']).next().unwrap_or_default();
            names.push(name.trim().to_string());
        }
    }
    names
}

#[test]
fn the_camera_depends_on_no_crate_of_the_workspace() {
    let manifest = fs::read_to_string(manifest_dir().join("Cargo.toml")).expect("the manifest");
    let crates = workspace_crates();
    assert!(crates.iter().any(|name| name == "sim"), "found {crates:?}");
    // The camera declares only what it uses (Q291), which may be nothing, so
    // the reading is shown to work on a manifest that names the camera.
    let render = fs::read_to_string(manifest_dir().join("../render/Cargo.toml"))
        .expect("the manifest of render");
    let render_names = dependency_names(&render);
    assert!(
        render_names.iter().any(|name| name == "camera"),
        "found {render_names:?}"
    );
    let names = dependency_names(&manifest);
    for name in names {
        assert!(
            name == "camera" || !crates.contains(&name),
            "the camera depends on the workspace crate `{name}`"
        );
    }
}
