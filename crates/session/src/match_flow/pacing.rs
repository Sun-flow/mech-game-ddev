//! Battle pacing: how many ticks a frame runs (SPECS.md section 5.4, step
//! 3, and rule R7.18).
//!
//! Owned by package 21, which fills in every body in this file and chooses
//! the private fields of its type. The game's replay and its sandbox pace
//! their battles with the same type (sections 13.3 and 13.7).

use sim::data::rule_constants;

use crate::view::TickFraction;

/// The highest speed a battle is paced at: the sandbox's 16x (section 13.7).
/// Real time is counted in a unit small enough that one tick is a whole
/// number of units at 1x, 2x, 4x, 8x and 16x.
const HIGHEST_SPEED: u64 = 16;

/// Milliseconds in a second.
const MS_PER_SECOND: u64 = 1_000;

/// The accumulator of real time of one battle. A new battle starts with a
/// new one.
#[derive(Clone, Debug, Default)]
pub struct BattlePacer {
    /// Real time that has not been turned into ticks yet, in units of
    /// 1 / (ticks per second x 16) of a millisecond: 1/480 ms. At 1x one
    /// tick is 16,000 of them, which is 1/30 s.
    accumulated: u64,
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
        // A speed of 0 runs nothing and, like a pause, adds no time.
        if speed == 0 {
            return 0;
        }
        self.accumulated = self
            .accumulated
            .saturating_add(elapsed_ms.saturating_mul(units_per_ms()));
        let tick = tick_length(speed);
        let due = self.accumulated / tick;
        match u32::try_from(due) {
            Ok(due) if due <= most => {
                self.accumulated %= tick;
                due
            }
            // "Time beyond that is dropped": read literally, all of it, the
            // fraction of a tick included, so the next frame starts from
            // nothing.
            _ => {
                self.accumulated = 0;
                most
            }
        }
    }

    /// Section 6.8: the fraction of a tick that has passed in real time
    /// since the latest tick, at `speed`.
    pub fn tick_fraction(&self, speed: u32) -> TickFraction {
        let tick = tick_length(speed.max(1));
        // After a change to a higher speed the time accumulated can be a
        // tick or more until the next frame runs it; the fraction stays
        // below 1.
        let since_tick = self.accumulated.min(tick - 1);
        TickFraction {
            numerator: u32::try_from(since_tick).unwrap_or(u32::MAX),
            denominator: u32::try_from(tick).unwrap_or(u32::MAX),
        }
    }
}

/// How many units of the accumulator one millisecond is: 30 x 16 = 480.
fn units_per_ms() -> u64 {
    u64::from(rule_constants().ticks_per_second) * HIGHEST_SPEED
}

/// The real time one tick takes at `speed` (above zero), in units of the
/// accumulator: a second's units divided by the ticks a second has at that
/// speed. It is exact for every speed the game has, and at least 1.
fn tick_length(speed: u32) -> u64 {
    let units_per_second = units_per_ms() * MS_PER_SECOND;
    let ticks_per_second = u64::from(rule_constants().ticks_per_second) * u64::from(speed);
    (units_per_second / ticks_per_second).max(1)
}
