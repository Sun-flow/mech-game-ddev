//! The seams of the debug tools, the replay and the bench scene (SPECS.md
//! sections 9.3, 13.3 and 13.7). Package 31 fills them: it builds the view
//! of a replay and of the sandbox here and runs the bench scene.
//!
//! Until then each of them is a diagnostics line, and the game is at the
//! main menu.

use ui::debug::DebugRequest;

use crate::cli::Options;

/// What the command line asked the tools for at start: `--replay`,
/// `--bench-scene` and `--bench-camera`. Package 31 starts them here.
pub fn start(options: &Options) {
    if options.replay.is_some() {
        tracing::warn!("--replay is not built yet: the game starts at the main menu");
    }
    if options.bench_scene.is_some() {
        tracing::warn!(
            camera = options.bench_camera,
            "--bench-scene is not built yet: the game starts at the main menu"
        );
    }
}

/// A request of the debug tools' screens (the sandbox). Package 31 carries
/// it out here.
pub fn request(request: &DebugRequest) {
    let DebugRequest::Sandbox(_) = request;
    tracing::warn!("the sandbox is not built yet: a request was dropped");
}
