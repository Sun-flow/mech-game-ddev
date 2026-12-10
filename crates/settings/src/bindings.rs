//! Keys and key bindings (SPECS.md section 12.10).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 6 fills them"
)]

use crate::actions::{Action, InputContext};

/// What one key slot holds: one key, alone or with Ctrl, Alt or both. Shift
/// is never part of a binding.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct KeyChord {
    /// The key's physical name, as the window library names it: `KeyR`,
    /// `Equal`, `Home`, `F11`.
    pub key: String,
    /// Whether Ctrl is held.
    pub ctrl: bool,
    /// Whether Alt is held.
    pub alt: bool,
}

impl KeyChord {
    /// Reads a binding as the settings file writes it: the key's physical
    /// name with `Ctrl+` and `Alt+` in front where they apply. `None` for
    /// text that is not such a binding.
    pub fn parse(text: &str) -> Option<KeyChord> {
        todo!()
    }

    /// The binding as the settings file writes it: `Ctrl+KeyZ`.
    pub fn to_text(&self) -> String {
        todo!()
    }

    /// Whether the key is one of the fixed keys (Tab, Enter, Space, Escape
    /// and the arrow keys), which are accepted only together with Ctrl or
    /// Alt.
    pub fn is_fixed_alone(&self) -> bool {
        todo!()
    }
}

/// Why a key cannot be put in a slot.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BindError {
    /// Another action holds the same key with the same modifiers and shares
    /// a state with this one. The settings screen names it and offers Swap
    /// or Cancel.
    Conflict {
        /// The other action.
        with: Action,
        /// Which of its slots holds the key: 0 or 1.
        slot: usize,
    },
    /// A fixed key without Ctrl or Alt.
    FixedKey,
}

/// The keys of every action: two slots each, a first and a second; either
/// can be empty.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Bindings {
    /// The two slots of each action, in the order of [`Action::ALL`].
    pub slots: [[Option<KeyChord>; 2]; Action::COUNT],
}

impl Bindings {
    /// The default keys of section 12.10.
    pub fn defaults() -> Bindings {
        todo!()
    }

    /// The two slots of an action.
    pub fn of(&self, action: Action) -> &[Option<KeyChord>; 2] {
        todo!()
    }

    /// Puts a key in a slot (0 or 1) of an action, or empties the slot with
    /// `None`. Refused, with nothing changed, on a conflict or a fixed key.
    pub fn set(
        &mut self,
        action: Action,
        slot: usize,
        chord: Option<KeyChord>,
    ) -> Result<(), BindError> {
        todo!()
    }

    /// Swap, the answer to a conflict: the slot gets the key, and the other
    /// action's slot gets the key this slot held before.
    pub fn set_swapping(&mut self, action: Action, slot: usize, chord: KeyChord) {
        todo!()
    }

    /// "Reset this page": every action back to its default keys.
    pub fn reset(&mut self) {
        todo!()
    }

    /// The action a key press fires in a context, if any: a binding fires
    /// when its key goes down with exactly the Ctrl and Alt state it names,
    /// and its action is active.
    pub fn action_for(&self, chord: &KeyChord, context: InputContext) -> Option<Action> {
        todo!()
    }
}
