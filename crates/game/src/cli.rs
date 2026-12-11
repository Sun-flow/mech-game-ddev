//! The command line of `mech-game` (SPECS.md section 13.1).

use std::ffi::OsString;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// The exit status after the usage text.
pub const USAGE_STATUS: u8 = 2;

/// The usage text, written to standard output.
pub const USAGE: &str = "\
Usage: mech-game [OPTIONS]

  --instance NAME       Names this running copy: letters, digits and hyphens
                        (default: main)
  --log-dir DIR         Writes the log files in DIR
  --debug               Turns the debug tools on
  --debug-corrupt TICK  Fault injection at battle tick TICK; needs the debug
                        tools
  --bench-scene NAME    Runs a bench scene; the only scene is duel-2000
  --bench-camera        Moves the camera in the bench scene; needs
                        --bench-scene
  --replay FILE         Replays a match file
";

/// The instance name when `--instance` is not given.
const DEFAULT_INSTANCE: &str = "main";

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
    let mut options = Options {
        instance: DEFAULT_INSTANCE.to_string(),
        log_dir: None,
        debug_tools: debug_build,
        corrupt_tick: None,
        bench_scene: None,
        bench_camera: false,
        replay: None,
    };
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.to_str().ok_or(Usage::NotUnderstood)? {
            "--instance" => options.instance = instance_name(text_value(&mut arguments)?)?,
            "--log-dir" => options.log_dir = Some(path_value(&mut arguments)?),
            "--debug" => options.debug_tools = true,
            "--debug-corrupt" => {
                let tick = text_value(&mut arguments)?;
                options.corrupt_tick = Some(tick.parse().map_err(|_| Usage::NotUnderstood)?);
            }
            "--bench-scene" => {
                options.bench_scene = Some(bench_scene(&text_value(&mut arguments)?)?);
            }
            "--bench-camera" => options.bench_camera = true,
            "--replay" => options.replay = Some(path_value(&mut arguments)?),
            _ => return Err(Usage::NotUnderstood),
        }
    }
    if options.corrupt_tick.is_some() && !options.debug_tools {
        return Err(Usage::CorruptWithoutDebugTools);
    }
    if options.bench_camera && options.bench_scene.is_none() {
        return Err(Usage::CameraWithoutScene);
    }
    Ok(options)
}

/// The value of an option, which must be there.
fn value(arguments: &mut impl Iterator<Item = OsString>) -> Result<OsString, Usage> {
    arguments.next().ok_or(Usage::NotUnderstood)
}

/// The value of an option that takes text.
fn text_value(arguments: &mut impl Iterator<Item = OsString>) -> Result<String, Usage> {
    value(arguments)?
        .into_string()
        .map_err(|_| Usage::NotUnderstood)
}

/// The value of an option that takes a folder or a file: any name the
/// system accepts, but not an empty one.
fn path_value(arguments: &mut impl Iterator<Item = OsString>) -> Result<PathBuf, Usage> {
    let value = value(arguments)?;
    if value.is_empty() {
        return Err(Usage::NotUnderstood);
    }
    Ok(PathBuf::from(value))
}

/// An instance name: letters, digits and hyphens. It goes into file names.
fn instance_name(name: String) -> Result<String, Usage> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-';
    if name.is_empty() || !name.chars().all(allowed) {
        return Err(Usage::InstanceName);
    }
    Ok(name)
}

/// The scene of a name.
fn bench_scene(name: &str) -> Result<BenchScene, Usage> {
    match name {
        "duel-2000" => Ok(BenchScene::Duel2000),
        _ => Err(Usage::UnknownScene),
    }
}
