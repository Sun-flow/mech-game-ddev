//! The input-action table (SPECS.md section 12.10).
//!
//! Every rebindable control is a named action in one table (ST6). The
//! interface asks for actions, never for keys.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 6 fills them"
)]

use crate::bindings::KeyChord;

/// A rebindable control. The variants are in the order of the table of
/// section 12.10; a variant's name is the action's name in upper camel case
/// (`CameraPanUp` is `camera.pan_up`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Action {
    /// `camera.pan_up`.
    CameraPanUp,
    /// `camera.pan_down`.
    CameraPanDown,
    /// `camera.pan_left`.
    CameraPanLeft,
    /// `camera.pan_right`.
    CameraPanRight,
    /// `camera.rotate_left`.
    CameraRotateLeft,
    /// `camera.rotate_right`.
    CameraRotateRight,
    /// `camera.zoom_in`.
    CameraZoomIn,
    /// `camera.zoom_out`.
    CameraZoomOut,
    /// `camera.recentre`.
    CameraRecentre,
    /// `camera.reset_rotation`.
    CameraResetRotation,
    /// `build.rotate`.
    BuildRotate,
    /// `build.sell`.
    BuildSell,
    /// `build.undo`.
    BuildUndo,
    /// `build.toggle_grid`.
    BuildToggleGrid,
    /// `build.next_pack`.
    BuildNextPack,
    /// `build.previous_pack`.
    BuildPreviousPack,
    /// `build.lock_in`.
    BuildLockIn,
    /// `battle.speed_up`.
    BattleSpeedUp,
    /// `battle.speed_down`.
    BattleSpeedDown,
    /// `battle.inspect_next`.
    BattleInspectNext,
    /// `battle.inspect_previous`.
    BattleInspectPrevious,
    /// `chat.open`.
    ChatOpen,
    /// `gameover.rematch`.
    GameoverRematch,
    /// `display.toggle_fullscreen`.
    DisplayToggleFullscreen,
    /// `debug.overlay`.
    DebugOverlay,
    /// `debug.panel`.
    DebugPanel,
}

impl Action {
    /// The number of actions.
    pub const COUNT: usize = 26;

    /// Every action in the order of the table of section 12.10.
    pub const ALL: [Action; Action::COUNT] = [
        Action::CameraPanUp,
        Action::CameraPanDown,
        Action::CameraPanLeft,
        Action::CameraPanRight,
        Action::CameraRotateLeft,
        Action::CameraRotateRight,
        Action::CameraZoomIn,
        Action::CameraZoomOut,
        Action::CameraRecentre,
        Action::CameraResetRotation,
        Action::BuildRotate,
        Action::BuildSell,
        Action::BuildUndo,
        Action::BuildToggleGrid,
        Action::BuildNextPack,
        Action::BuildPreviousPack,
        Action::BuildLockIn,
        Action::BattleSpeedUp,
        Action::BattleSpeedDown,
        Action::BattleInspectNext,
        Action::BattleInspectPrevious,
        Action::ChatOpen,
        Action::GameoverRematch,
        Action::DisplayToggleFullscreen,
        Action::DebugOverlay,
        Action::DebugPanel,
    ];

    /// The action's name, as the settings file writes it: `camera.pan_up`.
    pub fn name(self) -> &'static str {
        todo!()
    }

    /// The action with this name, or `None` for an unknown name.
    pub fn from_name(name: &str) -> Option<Action> {
        todo!()
    }

    /// The action's row in the table.
    pub fn row(self) -> &'static ActionRow {
        todo!()
    }
}

/// A state of the game as the "Active when" column of section 12.10 tells
/// them apart.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum InputState {
    /// A screen outside a match and outside the lobby.
    Menu,
    /// The lobby.
    Lobby,
    /// The ban phase.
    Ban,
    /// The build phase, until the local player has locked in.
    Build,
    /// The wait for plans after locking in. The table counts it as "Build"
    /// for the camera actions; the build actions are not active in it.
    BuildWait,
    /// The battle.
    Battle,
    /// The round result.
    Result,
    /// Game over.
    GameOver,
}

/// What decides whether an action is active.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputContext {
    /// The state of the game.
    pub state: InputState,
    /// Whether the lobby or match is an online one.
    pub online: bool,
    /// Whether the debug tools are on (section 13.7).
    pub debug_tools: bool,
}

/// The "Active when" column of section 12.10.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ActiveWhen {
    /// Build (the wait for plans included), Battle, Result.
    Field,
    /// Build, before locking in.
    Build,
    /// Battle.
    Battle,
    /// The lobby and every state of an online match.
    Chat,
    /// Game over.
    GameOver,
    /// Everywhere.
    Everywhere,
    /// Everywhere, when debug tools are on.
    Debug,
    /// Everywhere but in an online match, when debug tools are on.
    DebugOffline,
}

/// One row of the table of section 12.10.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ActionRow {
    /// The action.
    pub action: Action,
    /// Its name: `camera.pan_up`.
    pub name: &'static str,
    /// Its default keys: the first slot and the second; either can be empty.
    pub default_keys: [Option<KeyChord>; 2],
    /// When it is active.
    pub active_when: ActiveWhen,
}

/// The whole table, in the order of section 12.10.
pub fn action_table() -> &'static [ActionRow] {
    todo!()
}

/// Whether an action is active in a context: its "Active when" entry.
pub fn is_active(action: Action, context: InputContext) -> bool {
    todo!()
}

/// Whether the "Active when" entries of two actions share a state: the
/// second half of the conflict rule of section 12.10.
pub fn share_a_state(a: Action, b: Action) -> bool {
    todo!()
}
