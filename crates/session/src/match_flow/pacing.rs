//! Battle pacing: how many ticks a frame runs (SPECS.md section 5.4, step
//! 3, and rule R7.18).
//!
//! The game's replay and its sandbox pace their battles with the same type
//! (sections 13.3 and 13.7).

use sim::data::rule_constants;

use crate::view::TickFraction;

/// The highest speed a battle is paced at: the sandbox's 16x (section 13.7).
/// Real time is counted in a unit small enough that one tick is a whole
/// number of units at 1x, 2x, 4x, 8x and 16x.
const HIGHEST_SPEED: u64 = 16;

/// The quarters in a whole speed: the sandbox's slowest is 1/4x (section
/// 23.6).
const QUARTERS: u32 = 4;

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
        self.ticks_due_at_quarters(elapsed_ms, speed.saturating_mul(QUARTERS), most)
    }

    /// [`BattlePacer::ticks_due`] at a speed given in quarters: 1 for 1/4x,
    /// 2 for 1/2x, 4 for 1x and so on, as the sandbox's battle has them
    /// (section 23.6).
    pub fn ticks_due_at_quarters(&mut self, elapsed_ms: u64, quarters: u32, most: u32) -> u32 {
        // A speed of 0 runs nothing and, like a pause, adds no time.
        if quarters == 0 {
            return 0;
        }
        self.accumulated = self
            .accumulated
            .saturating_add(elapsed_ms.saturating_mul(units_per_ms()));
        let tick = tick_length(quarters);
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
        self.tick_fraction_at_quarters(speed.saturating_mul(QUARTERS))
    }

    /// [`BattlePacer::tick_fraction`] at a speed given in quarters.
    pub fn tick_fraction_at_quarters(&self, quarters: u32) -> TickFraction {
        let tick = tick_length(quarters.max(1));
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

/// The real time one tick takes at a speed of `quarters` quarters (above
/// zero), in units of the accumulator: a second's units divided by the
/// ticks a second has at that speed. It is exact for every speed the game
/// has, from 1/4x to 16x, and at least 1.
fn tick_length(quarters: u32) -> u64 {
    let units_per_second = units_per_ms() * MS_PER_SECOND * u64::from(QUARTERS);
    let ticks_per_second = u64::from(rule_constants().ticks_per_second) * u64::from(quarters);
    (units_per_second / ticks_per_second).max(1)
}
