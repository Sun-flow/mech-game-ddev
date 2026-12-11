//! Keys and key bindings (SPECS.md section 12.10).

use crate::actions::{
    Action, InputContext, action_table, is_active, needs_debug_tools, share_a_state,
};

/// The number of key slots of an action.
const SLOTS_PER_ACTION: usize = 2;

const CTRL_PREFIX: &str = "Ctrl+";
const ALT_PREFIX: &str = "Alt+";

/// The keys that are only accepted together with Ctrl or Alt: Tab, Enter
/// and Escape operate the interface itself. Space and the arrow keys may be
/// bound alone (section 12.10, Q153 and Q156).
const FIXED_KEYS: [&str; 3] = ["Tab", "Enter", "Escape"];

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
        let mut rest = text;
        let mut ctrl = false;
        let mut alt = false;
        loop {
            if let Some(after) = rest.strip_prefix(CTRL_PREFIX) {
                if ctrl {
                    return None;
                }
                ctrl = true;
                rest = after;
            } else if let Some(after) = rest.strip_prefix(ALT_PREFIX) {
                if alt {
                    return None;
                }
                alt = true;
                rest = after;
            } else {
                break;
            }
        }
        let is_key_name = !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric());
        is_key_name.then(|| KeyChord {
            key: rest.to_string(),
            ctrl,
            alt,
        })
    }

    /// The binding as the settings file writes it: `Ctrl+KeyZ`.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        if self.ctrl {
            text.push_str(CTRL_PREFIX);
        }
        if self.alt {
            text.push_str(ALT_PREFIX);
        }
        text.push_str(&self.key);
        text
    }

    /// Whether the key is one of the fixed keys (Tab, Enter and Escape),
    /// which are accepted only together with Ctrl or Alt.
    pub fn is_fixed_alone(&self) -> bool {
        !self.ctrl && !self.alt && FIXED_KEYS.contains(&self.key.as_str())
    }
}

/// Why a key cannot be put in a slot.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BindError {
    /// Another action holds the same key with the same modifiers and shares
    /// a state with this one. The settings screen names it and offers Swap
    /// or Cancel. An action that is active only when debug tools are on
    /// conflicts with nothing while that setting is off (Q75).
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
        let mut slots: [[Option<KeyChord>; SLOTS_PER_ACTION]; Action::COUNT] = Default::default();
        for (slot, row) in slots.iter_mut().zip(action_table()) {
            slot.clone_from(&row.default_keys);
        }
        Bindings { slots }
    }

    /// The two slots of an action.
    pub fn of(&self, action: Action) -> &[Option<KeyChord>; 2] {
        &self.slots[action as usize]
    }

    /// Puts a key in a slot (0 or 1) of an action, or empties the slot with
    /// `None`. Refused, with nothing changed, on a conflict or a fixed key.
    ///
    /// `debug_tools` is the debug tools setting (section 13.7): while it is
    /// off, an action that is active only when debug tools are on takes part
    /// in no conflict, so its keys are free for other actions (Q75).
    pub fn set(
        &mut self,
        action: Action,
        slot: usize,
        chord: Option<KeyChord>,
        debug_tools: bool,
    ) -> Result<(), BindError> {
        if slot >= SLOTS_PER_ACTION {
            return Ok(());
        }
        if let Some(new_chord) = &chord {
            if new_chord.is_fixed_alone() {
                return Err(BindError::FixedKey);
            }
            let conflict = self.find_conflict(action, new_chord, debug_tools, |_| true);
            if let Some((with, other_slot)) = conflict {
                return Err(BindError::Conflict {
                    with,
                    slot: other_slot,
                });
            }
        }
        self.put(action, slot, chord);
        Ok(())
    }

    /// Swap, the answer to a conflict: the slot gets the key, and the other
    /// action's slot gets the key this slot held before. `debug_tools` is
    /// the debug tools setting, as in [`Bindings::set`]: the actions that
    /// conflict under it are the ones swapped with.
    pub fn set_swapping(
        &mut self,
        action: Action,
        slot: usize,
        chord: KeyChord,
        debug_tools: bool,
    ) {
        if chord.is_fixed_alone() {
            return;
        }
        let Some(previous) = self
            .slots
            .get(action as usize)
            .and_then(|pair| pair.get(slot))
        else {
            return;
        };
        let previous = previous.clone();
        let wanted = Some(chord);
        for other in Action::ALL {
            if other == action || !share_a_state(action, other, debug_tools) {
                continue;
            }
            for other_slot in 0..SLOTS_PER_ACTION {
                if self.of(other)[other_slot] == wanted {
                    self.put(other, other_slot, previous.clone());
                }
            }
        }
        self.put(action, slot, wanted);
    }

    /// The debug tools setting was switched on (section 12.10, Q75): every
    /// slot of an action that is active only when debug tools are on, whose
    /// key another action holds in a state the two share, is emptied; the
    /// other action keeps the key. Of two such debug actions that hold one
    /// key, the earlier in the table keeps it. Nothing else changes.
    /// Afterwards no debug action conflicts with any action.
    ///
    /// `game` calls this when the debug tools come on, which includes a
    /// start with them on after the settings file was loaded: the file does
    /// not hold that setting, so loading leaves these keys alone.
    pub fn debug_tools_switched_on(&mut self) {
        for action in Action::ALL.into_iter().filter(|&a| needs_debug_tools(a)) {
            for slot in 0..SLOTS_PER_ACTION {
                let Some(chord) = self.of(action)[slot].clone() else {
                    continue;
                };
                let keeps_the_key = |other: Action| !needs_debug_tools(other) || other < action;
                if self
                    .find_conflict(action, &chord, true, keeps_the_key)
                    .is_some()
                {
                    self.put(action, slot, None);
                }
            }
        }
    }

    /// "Reset this page": every action back to its default keys.
    pub fn reset(&mut self) {
        *self = Bindings::defaults();
    }

    /// The action a key press fires in a context, if any: a binding fires
    /// when its key goes down with exactly the Ctrl and Alt state it names,
    /// and its action is active.
    pub fn action_for(&self, chord: &KeyChord, context: InputContext) -> Option<Action> {
        Action::ALL.into_iter().find(|&action| {
            is_active(action, context) && self.of(action).iter().flatten().any(|held| held == chord)
        })
    }

    /// Writes a slot; a slot outside 0 and 1 is ignored.
    fn put(&mut self, action: Action, slot: usize, chord: Option<KeyChord>) {
        if let Some(target) = self
            .slots
            .get_mut(action as usize)
            .and_then(|pair| pair.get_mut(slot))
        {
            *target = chord;
        }
    }

    /// The first other action, in table order, and its lowest slot that holds
    /// this key and shares a state with `action` under the debug tools
    /// setting. Only the actions for which `counts` holds are looked at.
    pub(crate) fn find_conflict(
        &self,
        action: Action,
        chord: &KeyChord,
        debug_tools: bool,
        counts: impl Fn(Action) -> bool,
    ) -> Option<(Action, usize)> {
        Action::ALL
            .into_iter()
            .filter(|&other| other != action && counts(other))
            .filter(|&other| share_a_state(action, other, debug_tools))
            .find_map(|other| {
                self.of(other)
                    .iter()
                    .position(|held| held.as_ref() == Some(chord))
                    .map(|slot| (other, slot))
            })
    }
}
