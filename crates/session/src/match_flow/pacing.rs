//! Battle pacing: how many ticks a frame runs (SPECS.md section 5.4, step
//! 3, and rule R7.18).
//!
//! Owned by package 21, which fills in every body in this file and chooses
//! the private fields of its type. The game's replay and its sandbox pace
//! their battles with the same type (sections 13.3 and 13.7).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 21 fills them"
)]

use crate::view::TickFraction;

/// The accumulator of real time of one battle. A new battle starts with a
/// new one.
#[derive(Clone, Debug, Default)]
pub struct BattlePacer {
    _private: (),
}

impl BattlePacer {
    /// Section 5.4, step 3: at most 8 ticks per frame in a match. (The
    /// sandbox allows 32, section 13.7.)
    pub const MAX_TICKS_PER_FRAME: u32 = 8;

    /// Adds `elapsed_ms` of real time and returns how many ticks to run now:
    /// one for every 1/30 s accumulated, times `speed` (1, 2 or 4 in a
    /// match), and at most `most`. Time beyond that is dropped, so a slow
    /// frame never causes a burst. While a battle is paused no time is
    /// added.
    pub fn ticks_due(&mut self, elapsed_ms: u64, speed: u32, most: u32) -> u32 {
        todo!()
    }

    /// Section 6.8: the fraction of a tick that has passed in real time
    /// since the latest tick, at `speed`.
    pub fn tick_fraction(&self, speed: u32) -> TickFraction {
        todo!()
    }
}
