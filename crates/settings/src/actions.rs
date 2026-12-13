//! The input-action table (SPECS.md section 12.10).
//!
//! Every rebindable control is a named action in one table (ST6). The
//! interface asks for actions, never for keys.

use std::sync::OnceLock;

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
    /// `battle.next_board`: a round robin's next board tab (section 16.8).
    BattleNextBoard,
    /// `battle.previous_board`: a round robin's previous board tab (section
    /// 16.8).
    BattlePreviousBoard,
    /// `chat.open`.
    ChatOpen,
    /// `gameover.rematch`.
    GameoverRematch,
    /// `display.toggle_fullscreen`.
    DisplayToggleFullscreen,
    /// `feedback.open`.
    FeedbackOpen,
    /// `debug.overlay`.
    DebugOverlay,
    /// `debug.panel`.
    DebugPanel,
}

impl Action {
    /// The number of actions.
    pub const COUNT: usize = 29;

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
        Action::BattleNextBoard,
        Action::BattlePreviousBoard,
        Action::ChatOpen,
        Action::GameoverRematch,
        Action::DisplayToggleFullscreen,
        Action::FeedbackOpen,
        Action::DebugOverlay,
        Action::DebugPanel,
    ];

    /// The action's name, as the settings file writes it: `camera.pan_up`.
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// The action with this name, or `None` for an unknown name.
    pub fn from_name(name: &str) -> Option<Action> {
        action_table()
            .iter()
            .find(|row| row.name == name)
            .map(|row| row.action)
    }

    /// The action's row in the table.
    pub fn row(self) -> &'static ActionRow {
        &action_table()[self as usize]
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

/// The rows of section 12.10 as constants: the action, its name, its first
/// default key as the settings file writes it and when it is active. The
/// order is that of [`Action::ALL`]. The second default keys are in
/// [`SECOND_DEFAULTS`].
const ROWS: [(Action, &str, &str, ActiveWhen); Action::COUNT] = [
    (
        Action::CameraPanUp,
        "camera.pan_up",
        "KeyW",
        ActiveWhen::Field,
    ),
    (
        Action::CameraPanDown,
        "camera.pan_down",
        "KeyS",
        ActiveWhen::Field,
    ),
    (
        Action::CameraPanLeft,
        "camera.pan_left",
        "KeyA",
        ActiveWhen::Field,
    ),
    (
        Action::CameraPanRight,
        "camera.pan_right",
        "KeyD",
        ActiveWhen::Field,
    ),
    (
        Action::CameraRotateLeft,
        "camera.rotate_left",
        "KeyQ",
        ActiveWhen::Field,
    ),
    (
        Action::CameraRotateRight,
        "camera.rotate_right",
        "KeyE",
        ActiveWhen::Field,
    ),
    (
        Action::CameraZoomIn,
        "camera.zoom_in",
        "Equal",
        ActiveWhen::Field,
    ),
    (
        Action::CameraZoomOut,
        "camera.zoom_out",
        "Minus",
        ActiveWhen::Field,
    ),
    (
        Action::CameraRecentre,
        "camera.recentre",
        "Space",
        ActiveWhen::Field,
    ),
    (
        Action::CameraResetRotation,
        "camera.reset_rotation",
        "End",
        ActiveWhen::Field,
    ),
    (
        Action::BuildRotate,
        "build.rotate",
        "KeyR",
        ActiveWhen::Build,
    ),
    (Action::BuildSell, "build.sell", "KeyZ", ActiveWhen::Build),
    (
        Action::BuildUndo,
        "build.undo",
        "Ctrl+KeyZ",
        ActiveWhen::Build,
    ),
    (
        Action::BuildToggleGrid,
        "build.toggle_grid",
        "KeyG",
        ActiveWhen::Build,
    ),
    (
        Action::BuildNextPack,
        "build.next_pack",
        "Period",
        ActiveWhen::Build,
    ),
    (
        Action::BuildPreviousPack,
        "build.previous_pack",
        "Comma",
        ActiveWhen::Build,
    ),
    (
        Action::BuildLockIn,
        "build.lock_in",
        "Ctrl+Enter",
        ActiveWhen::Build,
    ),
    (
        Action::BattleSpeedUp,
        "battle.speed_up",
        "BracketRight",
        ActiveWhen::Battle,
    ),
    (
        Action::BattleSpeedDown,
        "battle.speed_down",
        "BracketLeft",
        ActiveWhen::Battle,
    ),
    (
        Action::BattleInspectNext,
        "battle.inspect_next",
        "Period",
        ActiveWhen::Battle,
    ),
    (
        Action::BattleInspectPrevious,
        "battle.inspect_previous",
        "Comma",
        ActiveWhen::Battle,
    ),
    (
        Action::BattleNextBoard,
        "battle.next_board",
        "PageDown",
        ActiveWhen::Battle,
    ),
    (
        Action::BattlePreviousBoard,
        "battle.previous_board",
        "PageUp",
        ActiveWhen::Battle,
    ),
    (Action::ChatOpen, "chat.open", "KeyT", ActiveWhen::Chat),
    (
        Action::GameoverRematch,
        "gameover.rematch",
        "KeyR",
        ActiveWhen::GameOver,
    ),
    (
        Action::DisplayToggleFullscreen,
        "display.toggle_fullscreen",
        "F11",
        ActiveWhen::Everywhere,
    ),
    (
        Action::FeedbackOpen,
        "feedback.open",
        "F8",
        ActiveWhen::Everywhere,
    ),
    (
        Action::DebugOverlay,
        "debug.overlay",
        "F3",
        ActiveWhen::Debug,
    ),
    (
        Action::DebugPanel,
        "debug.panel",
        "F4",
        ActiveWhen::DebugOffline,
    ),
];

/// Every state, to ask which contexts make an action active.
const ALL_STATES: [InputState; 8] = [
    InputState::Menu,
    InputState::Lobby,
    InputState::Ban,
    InputState::Build,
    InputState::BuildWait,
    InputState::Battle,
    InputState::Result,
    InputState::GameOver,
];

/// The second default keys of section 12.10: the arrow keys pan the camera
/// (Q153). Every other action's second slot is empty by default.
const SECOND_DEFAULTS: [(Action, &str); 4] = [
    (Action::CameraPanUp, "ArrowUp"),
    (Action::CameraPanDown, "ArrowDown"),
    (Action::CameraPanLeft, "ArrowLeft"),
    (Action::CameraPanRight, "ArrowRight"),
];

/// The whole table, in the order of section 12.10.
pub fn action_table() -> &'static [ActionRow] {
    static TABLE: OnceLock<Vec<ActionRow>> = OnceLock::new();
    TABLE.get_or_init(|| {
        ROWS.iter()
            .map(|&(action, name, default_key, active_when)| ActionRow {
                action,
                name,
                default_keys: [
                    KeyChord::parse(default_key),
                    SECOND_DEFAULTS
                        .iter()
                        .find(|(with, _)| *with == action)
                        .and_then(|(_, key)| KeyChord::parse(key)),
                ],
                active_when,
            })
            .collect()
    })
}

/// Whether the state is one of an online match's: ban to game over.
fn is_match_state(state: InputState) -> bool {
    !matches!(state, InputState::Menu | InputState::Lobby)
}

impl ActiveWhen {
    /// Whether an action with this entry is active in the context.
    fn holds_in(self, context: InputContext) -> bool {
        match self {
            ActiveWhen::Field => matches!(
                context.state,
                InputState::Build | InputState::BuildWait | InputState::Battle | InputState::Result
            ),
            ActiveWhen::Build => context.state == InputState::Build,
            ActiveWhen::Battle => context.state == InputState::Battle,
            ActiveWhen::Chat => context.online && context.state != InputState::Menu,
            ActiveWhen::GameOver => context.state == InputState::GameOver,
            ActiveWhen::Everywhere => true,
            ActiveWhen::Debug => context.debug_tools,
            ActiveWhen::DebugOffline => {
                context.debug_tools && !(context.online && is_match_state(context.state))
            }
        }
    }
}

/// Whether an action is active in a context: its "Active when" entry.
pub fn is_active(action: Action, context: InputContext) -> bool {
    action.row().active_when.holds_in(context)
}

/// Whether the "Active when" entries of two actions share a state while the
/// debug tools setting is as given: the second half of the conflict rule of
/// section 12.10.
///
/// An action that is active only when debug tools are on shares a state with
/// no action while the setting is off, so it takes part in no conflict then
/// and its keys are free for other actions (Q75). Between two actions that
/// do not need the debug tools the setting changes nothing.
pub fn share_a_state(a: Action, b: Action, debug_tools: bool) -> bool {
    ALL_STATES.into_iter().any(|state| {
        [false, true].into_iter().any(|online| {
            let context = InputContext {
                state,
                online,
                debug_tools,
            };
            is_active(a, context) && is_active(b, context)
        })
    })
}

/// Whether an action is active only when debug tools are on: with them off,
/// no state makes it active.
pub(crate) fn needs_debug_tools(action: Action) -> bool {
    !share_a_state(action, action, false)
}
