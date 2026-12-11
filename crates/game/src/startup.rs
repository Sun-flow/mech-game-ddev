//! What happens once at start (SPECS.md sections 10.2, 12.11, 13.1 and
//! 13.2): the settings are read, the display name is made where one is
//! needed, and the events of a start are written.

use std::path::Path;

use protocol::GameEvent;
use session::RandomSource;
use settings::{ResetReason, Settings};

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
/// gives no settings folder.
pub fn load_settings(
    path: Option<&Path>,
    debug_tools: bool,
    random: &mut dyn RandomSource,
) -> StartSettings {
    let _ = (path, debug_tools, random);
    todo!()
}

/// The game events of a start.
pub fn start_events(game_version: &str, reset: Option<ResetReason>) -> Vec<GameEvent> {
    let _ = (game_version, reset);
    todo!()
}
