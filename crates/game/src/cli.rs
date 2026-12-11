//! The command line of `mech-game` (SPECS.md section 13.1).

use std::ffi::OsString;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// The exit status after the usage text.
pub const USAGE_STATUS: u8 = 2;

/// The usage text, written to standard output.
pub const USAGE: &str = "";

/// What the command line asked for.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Options {
    /// `--instance NAME`: the name of this running copy; `main` by default.
    pub instance: String,
    /// `--log-dir DIR`: where the log files go; it wins over the settings.
    pub log_dir: Option<PathBuf>,
    /// Whether the debug tools are on: with `--debug`, and always in a debug
    /// build (section 13.7).
    pub debug_tools: bool,
    /// `--debug-corrupt TICK`: fault injection (section 13.7).
    pub corrupt_tick: Option<u32>,
    /// `--bench-scene NAME` (section 9.3).
    pub bench_scene: Option<BenchScene>,
    /// `--bench-camera`: the bench scene with a moving camera.
    pub bench_camera: bool,
    /// `--replay FILE` (section 13.3).
    pub replay: Option<PathBuf>,
}

/// The scenes of `--bench-scene`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BenchScene {
    /// `duel-2000`, the only scene of the first milestone.
    Duel2000,
}

/// Why the usage text is printed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Usage {
    /// An option that is not understood, or one without its value.
    NotUnderstood,
    /// An instance name with other characters than letters, digits and
    /// hyphens.
    InstanceName,
    /// A scene name other than `duel-2000`.
    UnknownScene,
    /// `--debug-corrupt` in a release build without `--debug`.
    CorruptWithoutDebugTools,
    /// `--bench-camera` without `--bench-scene`.
    CameraWithoutScene,
}

/// Reads the arguments after the program's name. `debug_build` says whether
/// this is a debug build, in which the debug tools are always on.
pub fn parse(arguments: Vec<OsString>, debug_build: bool) -> Result<Options, Usage> {
    let _ = (arguments, debug_build);
    todo!()
}
