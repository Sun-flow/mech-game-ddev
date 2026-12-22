//! The input-action table (SPECS.md section 12.10).
//!
//! Every rebindable control is a named action in one table (ST6). The
//! interface asks for actions, never for keys.

use std::sync::OnceLock;

use crate::bindings::KeyChord;

/// Declares the actions from the rows of the table of section 12.10, in its
/// order: the variant, the action's name, its first default key as the
/// settings file writes it, and when it is active. [`Action`], its `COUNT`
/// and `ALL`, and the rows of [`action_table`] all come from this one list.
macro_rules! actions {
    ($($(#[$note:meta])* $variant:ident = $name:literal, $key:literal, $when:ident;)+) => {
        /// A rebindable control. The variants are in the order of the table
        /// of section 12.10; a variant's name is the action's name in upper
        /// camel case (`CameraPanUp` is `camera.pan_up`).
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub enum Action {
            $(
                #[doc = concat!("`", $name, "`.")]
                $(#[$note])*
                $variant,
            )+
        }

        impl Action {
            /// The number of actions.
            pub const COUNT: usize = [$($name),+].len();

            /// Every action in the order of the table of section 12.10.
            pub const ALL: [Action; Action::COUNT] = [$(Action::$variant),+];
        }

        /// The rows of section 12.10 as constants: the action, its name,
        /// its first default key and when it is active, in the order of
        /// [`Action::ALL`]. The second default keys are in
        /// [`SECOND_DEFAULTS`].
        const ROWS: [(Action, &str, &str, ActiveWhen); Action::COUNT] =
            [$((Action::$variant, $name, $key, ActiveWhen::$when)),+];
    };
}

actions! {
    CameraPanUp = "camera.pan_up", "KeyW", Field;
    CameraPanDown = "camera.pan_down", "KeyS", Field;
    CameraPanLeft = "camera.pan_left", "KeyA", Field;
    CameraPanRight = "camera.pan_right", "KeyD", Field;
    CameraRotateLeft = "camera.rotate_left", "KeyQ", Field;
    CameraRotateRight = "camera.rotate_right", "KeyE", Field;
    CameraZoomIn = "camera.zoom_in", "Equal", Field;
    CameraZoomOut = "camera.zoom_out", "Minus", Field;
    CameraRecentre = "camera.recentre", "Space", Field;
    CameraResetRotation = "camera.reset_rotation", "End", Field;
    BuildRotate = "build.rotate", "KeyR", Build;
    /// Gives back what was bought this round (R20.24): the selected packs,
    /// or what the focused tile or Level up of the info box holds.
    BuildRefund = "build.refund", "KeyZ", Build;
    /// Sells the selected pack, or presses the Sell button over the field
    /// (section 20.10).
    BuildSellPack = "build.sell_pack", "KeyX", Build;
    BuildUndo = "build.undo", "Ctrl+KeyZ", Build;
    BuildToggleGrid = "build.toggle_grid", "KeyG", BuildAndWait;
    BuildNextPack = "build.next_pack", "Period", BuildAndWait;
    BuildPreviousPack = "build.previous_pack", "Comma", BuildAndWait;
    BuildLockIn = "build.lock_in", "Ctrl+Enter", Build;
    /// Folds and opens the offer of reinforcement cards (section 20.10).
    BuildCards = "build.cards", "KeyC", BuildAndWait;
    BattleSpeedUp = "battle.speed_up", "BracketRight", Battle;
    BattleSpeedDown = "battle.speed_down", "BracketLeft", Battle;
    BattleInspectNext = "battle.inspect_next", "Period", Battle;
    BattleInspectPrevious = "battle.inspect_previous", "Comma", Battle;
    /// A round robin's next board tab (section 16.8).
    BattleNextBoard = "battle.next_board", "PageDown", Battle;
    /// A round robin's previous board tab (section 16.8).
    BattlePreviousBoard = "battle.previous_board", "PageUp", Battle;
    ChatOpen = "chat.open", "KeyT", Chat;
    GameoverRematch = "gameover.rematch", "KeyR", GameOver;
    DisplayToggleFullscreen = "display.toggle_fullscreen", "F11", Everywhere;
    FeedbackOpen = "feedback.open", "F8", Everywhere;
    DebugOverlay = "debug.overlay", "F3", Debug;
    DebugPanel = "debug.panel", "F4", DebugOffline;
}

impl Action {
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
    /// The time after locking in, the wait for plans included. The table
    /// counts it as "Build" for the camera actions; of the build actions
    /// only those marked "also after Lock in" are active in it.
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
    /// "Build, also after Lock in": the build phase until the battle
    /// starts, the wait for plans included (A192).
    BuildAndWait,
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
            ActiveWhen::BuildAndWait => {
                matches!(context.state, InputState::Build | InputState::BuildWait)
            }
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
