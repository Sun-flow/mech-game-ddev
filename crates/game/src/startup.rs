//! What happens once at start (SPECS.md sections 10.2, 12.11, 13.1 and
//! 13.2): the settings are read, the display name is made where one is
//! needed, and the events of a start are written.

use std::path::Path;

use protocol::envelope::PROTOCOL_VERSION;
use protocol::event::{Os, SettingsResetReason};
use protocol::{EventContext, EventKind, GameEvent};
use session::RandomSource;
use settings::{Bindings, Loaded, ResetReason, Settings};

use crate::name::generated_name;

#[cfg(test)]
mod tests;

/// The settings a start works with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StartSettings {
    /// The settings in effect.
    pub settings: Settings,
    /// Why the settings file was set aside, if it was.
    pub reset: Option<ResetReason>,
    /// The key bindings as the file holds them, where the start changed
    /// those in effect (Q75): the file keeps these until the player applies
    /// settings.
    pub file_bindings: Option<Bindings>,
    /// Whether the settings file was to be written and could not be. The
    /// log is not running yet when that happens: the caller reports it once
    /// it is ([`StartSettings::report`]).
    pub file_not_written: bool,
}

impl StartSettings {
    /// Writes the diagnostics lines of the start, once the log is running.
    pub fn report(&self) {
        if self.file_not_written {
            warn_not_written();
        }
    }
}

/// Reads the settings file at `path`, or uses the defaults where the system
/// gives no settings folder. The settings crate sets a file that cannot be
/// used aside and says why; what is left to `game` is done here:
///
/// - A display name is made, "Player" and four digits, and the file is
///   written, at a first start, in place of a name of more than 24
///   characters (Q74), and after a file was set aside: the defaults are
///   used then, and the default name is a generated one.
/// - With the debug tools on, a debug action whose key another action holds
///   loses that key (Q75). The file does not hold that setting, so this is
///   not written: the bindings as they were loaded are handed back beside
///   those in effect, for the file.
pub fn load_settings(
    path: Option<&Path>,
    debug_tools: bool,
    random: &mut dyn RandomSource,
) -> StartSettings {
    let loaded = match path {
        Some(path) => settings::file::load(path),
        None => Loaded {
            settings: Settings::default(),
            first_start: true,
            reset: None,
            display_name_replaced: false,
        },
    };
    let mut settings = loaded.settings;
    let mut file_not_written = false;
    if loaded.first_start || loaded.display_name_replaced || loaded.reset.is_some() {
        settings.network.display_name = generated_name(random);
        file_not_written = !written(&settings, path);
    }
    let mut file_bindings = None;
    if debug_tools {
        let loaded_bindings = settings.controls.bindings.clone();
        settings.controls.bindings.debug_tools_switched_on();
        if settings.controls.bindings != loaded_bindings {
            file_bindings = Some(loaded_bindings);
        }
    }
    StartSettings {
        settings,
        reset: loaded.reset,
        file_bindings,
        file_not_written,
    }
}

/// Writes the settings file, where there is a place for it. A failure is a
/// diagnostics line, which names no path (HR7), and nothing else: the game
/// runs with the settings it has.
pub fn save_settings(settings: &Settings, path: Option<&Path>) {
    if !written(settings, path) {
        warn_not_written();
    }
}

/// Writes the settings file and returns whether it is written now. With no
/// place for it there is nothing to write, and nothing failed.
fn written(settings: &Settings, path: Option<&Path>) -> bool {
    path.is_none_or(|path| settings::file::save(settings, path).is_ok())
}

fn warn_not_written() {
    tracing::warn!("the settings file could not be written");
}

/// A game event of the program itself, outside any match: `kind` with an
/// empty context. The events of a start and the core's `display_changed`
/// are made with it.
pub fn app_event(kind: EventKind) -> GameEvent {
    GameEvent {
        context: EventContext::default(),
        kind,
    }
}

/// The system this build runs on, as `app_started` and the feedback file
/// name it.
pub fn this_os() -> Os {
    if cfg!(windows) {
        Os::Windows
    } else {
        Os::Linux
    }
}

/// The game events of a start (section 13.2): `app_started`, then
/// `settings_reset` when the settings file could not be used.
pub fn start_events(game_version: &str, reset: Option<ResetReason>) -> Vec<GameEvent> {
    let started = app_event(EventKind::AppStarted {
        version: game_version.to_string(),
        protocol: PROTOCOL_VERSION,
        os: this_os(),
    });
    let reset = reset.map(|reason| {
        app_event(EventKind::SettingsReset {
            reason: match reason {
                ResetReason::Unreadable => SettingsResetReason::Unreadable,
                ResetReason::NewerVersion => SettingsResetReason::NewerVersion,
            },
        })
    });
    std::iter::once(started).chain(reset).collect()
}

/// Section 13.1, "Did the last run close cleanly": once the log holds its
/// lock, `INSTANCE.running` is written, except for a replay and the bench
/// scene (`writes_marker` false). Gives what a marker left by a run that
/// did not close cleanly held, and the `unclean_exit` event for it.
pub fn mark_running(
    log: &dyn crate::logsink::LogSink,
    writes_marker: bool,
) -> (Option<Option<String>>, Vec<GameEvent>) {
    if !writes_marker {
        return (None, Vec::new());
    }
    let leftover = log.mark_running();
    let events = leftover
        .clone()
        .map(|started| app_event(EventKind::UncleanExit { started }))
        .into_iter()
        .collect();
    (leftover, events)
}
