//! The game program `mech-game` (SPECS.md section 5).

#![forbid(unsafe_code)]
// Section 13.1: `mech-game` is a window program on Windows, in every build.
// Other systems ignore the attribute.
#![windows_subsystem = "windows"]

mod browser;
mod cannot_start;
mod cli;
mod clock;
mod core;
mod crash;
mod display;
mod feedback;
mod input;
mod keys;
mod logsink;
mod name;
mod random;
mod replays;
mod scene;
mod share;
mod shell;
mod startup;
mod tools;
mod transport;
mod tutorial;
mod upload;
mod worker;

use std::process::ExitCode;
use std::sync::Arc;

use crate::core::{Core, CoreConfig};
use crate::logsink::{FileLog, LogSink, NoLog, levels_of, log_dir_of};
use crate::random::OsRandom;

/// The game's version, as Cargo knows it (section 13.2, `app_started`).
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    // The clock of the whole program (R5.3): time is counted from here.
    let clock = clock::Clock::start();

    // Section 13.1: a command line that is not understood gets the usage
    // text on standard output and exit status 2.
    let arguments = std::env::args_os().skip(1).collect();
    let options = match cli::parse(arguments, cfg!(debug_assertions)) {
        Ok(options) => options,
        Err(_) => {
            print!("{}", cli::USAGE);
            return ExitCode::from(cli::USAGE_STATUS);
        }
    };

    // The settings come first, because they say where the log goes and at
    // which levels.
    let settings_path = settings::file::default_path();
    let start =
        startup::load_settings(settings_path.as_deref(), options.debug_tools, &mut OsRandom);

    // The log starts once, and nothing else takes the diagnostics output.
    let log_dir = log_dir_of(options.log_dir.as_ref(), &start.settings.logging);
    let log_dir_custom = log_dir.is_some();
    let log: Arc<dyn LogSink> = match gamelog::GameLog::start(gamelog::LogConfig {
        instance: options.instance.clone(),
        log_dir,
        levels: levels_of(&start.settings.logging),
    }) {
        Ok(log) => Arc::new(FileLog::new(log)),
        Err(error) => {
            // The message may hold a path: only the kind is printed.
            eprintln!("mech-game: no log is written ({:?})", error.kind());
            Arc::new(NoLog)
        }
    };
    // Section 13.1 (Q296): what the player is shown should the window or
    // the graphics not open. It names the log's folder, which is never
    // written to the log.
    let log_folder = log.folders().map(|folders| folders.logs);
    let notice = cannot_start::Notice::new(
        &options,
        log_folder.as_deref(),
        std::env::home_dir().as_deref(),
    );
    // Section 13.2 (Q295): from here on a panic leaves its cause in the
    // diagnostics file.
    crash::install(Arc::clone(&log));
    for event in startup::start_events(GAME_VERSION, start.reset) {
        log.event(event);
    }
    // What the start could only say once the log runs.
    start.report();
    // Section 13.1 (Q230): once the log holds its lock, `INSTANCE.running`
    // marks this run; one left by a run that did not close cleanly is
    // `unclean_exit` and the main menu's offer of a report. A replay and the
    // bench scene write no such file.
    let writes_marker = options.replay.is_none() && options.bench_scene.is_none();
    let (unclean_exit, events) = startup::mark_running(log.as_ref(), writes_marker);
    for event in events {
        log.event(event);
    }

    let mut core = Core::new(
        CoreConfig {
            game_version: GAME_VERSION.to_string(),
            debug_tools: options.debug_tools,
            corrupt_tick: options.corrupt_tick,
            settings: start.settings,
            file_bindings: start.file_bindings,
            settings_path,
            log_dir_custom,
            transports: transport::TransportFactory::network(),
            unclean_exit,
            running_marker: writes_marker,
        },
        Box::new(OsRandom),
        log,
    );
    // `--replay` and `--bench-scene` start once the game exists.
    tools::start(&options, &mut core);
    shell::run(core, clock, &notice)
}
