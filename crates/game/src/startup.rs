//! What happens once at start (SPECS.md sections 10.2, 12.11, 13.1 and
//! 13.2): the settings are read, the display name is made where one is
//! needed, and the events of a start are written.

use std::path::Path;

use protocol::envelope::PROTOCOL_VERSION;
use protocol::event::{Os, SettingsResetReason};
use protocol::{EventContext, EventKind, GameEvent};
use session::RandomSource;
use settings::{Loaded, ResetReason, Settings};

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
///   not written.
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
    if loaded.first_start || loaded.display_name_replaced || loaded.reset.is_some() {
        settings.network.display_name = generated_name(random);
        save_settings(&settings, path);
    }
    if debug_tools {
        settings.controls.bindings.debug_tools_switched_on();
    }
    StartSettings {
        settings,
        reset: loaded.reset,
    }
}

/// Writes the settings file, where there is a place for it. A failure is a
/// diagnostics line, which names no path (HR7), and nothing else: the game
/// runs with the settings it has.
pub fn save_settings(settings: &Settings, path: Option<&Path>) {
    let Some(path) = path else {
        return;
    };
    if settings::file::save(settings, path).is_err() {
        tracing::warn!("the settings file could not be written");
    }
}

/// The game events of a start (section 13.2): `app_started`, then
/// `settings_reset` when the settings file could not be used.
pub fn start_events(game_version: &str, reset: Option<ResetReason>) -> Vec<GameEvent> {
    let event = |kind| GameEvent {
        context: EventContext::default(),
        kind,
    };
    let started = event(EventKind::AppStarted {
        version: game_version.to_string(),
        protocol: PROTOCOL_VERSION,
        os: if cfg!(windows) {
            Os::Windows
        } else {
            Os::Linux
        },
    });
    let reset = reset.map(|reason| {
        event(EventKind::SettingsReset {
            reason: match reason {
                ResetReason::Unreadable => SettingsResetReason::Unreadable,
                ResetReason::NewerVersion => SettingsResetReason::NewerVersion,
            },
        })
    });
    std::iter::once(started).chain(reset).collect()
}
