//! The clock (SPECS.md rule R5.3), the frame-rate cap (section 12.11) and
//! the times of the debug overlay (section 13.7).

use std::time::Instant;

#[cfg(test)]
mod tests;

/// The monotonic clock that drives timers and frames: the time since the
/// program started.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    started: Instant,
}

impl Clock {
    /// Starts the clock: now is zero.
    pub fn start() -> Clock {
        Clock {
            started: Instant::now(),
        }
    }

    /// Microseconds since the program started.
    pub fn now_us(&self) -> u64 {
        micros_since(self.started)
    }
}

/// The whole microseconds passed since `started`: the clock's time, and
/// what the core measures a simulation step with for the debug overlay
/// (section 13.7).
pub fn micros_since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX)
}

/// What a frame is told about time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FrameTime {
    /// The time since the program started, in milliseconds: what
    /// `session.update` and the interface are given.
    pub now_ms: u64,
    /// The real time since the last frame, in seconds: what the camera is
    /// given.
    pub dt_s: f32,
}

/// The time from one frame to the next.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameTimes {
    /// When the last frame started; `None` before the first.
    last_us: Option<u64>,
    /// The time between the starts of the last two frames.
    frame_us: u64,
}

impl FrameTimes {
    /// A frame starts at `now_us`. The first frame only sets the clock: no
    /// time has passed. Time never goes back: an earlier `now_us` counts as
    /// the last one.
    pub fn advance(&mut self, now_us: u64) -> FrameTime {
        let last_us = self.last_us.unwrap_or(now_us);
        let now_us = now_us.max(last_us);
        self.frame_us = now_us - last_us;
        self.last_us = Some(now_us);
        FrameTime {
            now_ms: now_us / 1_000,
            dt_s: self.frame_us as f32 / 1_000_000.0,
        }
    }

    /// The time the last frame took, in microseconds.
    pub fn frame_us(&self) -> u32 {
        u32::try_from(self.frame_us).unwrap_or(u32::MAX)
    }
}

/// The lowest and the highest frame-rate cap (section 12.11).
const FRAME_CAP_RANGE: (u32, u32) = (30, 360);

/// The time between frames at a frame-rate cap, in microseconds; `None`
/// with the cap off. A cap outside 30 to 360 is read as the nearest end.
pub fn frame_interval_us(frame_cap: u32) -> Option<u64> {
    if frame_cap == 0 {
        return None;
    }
    let (lowest, highest) = FRAME_CAP_RANGE;
    Some(1_000_000 / u64::from(frame_cap.clamp(lowest, highest)))
}

/// Keeps the frames on the beat of the frame-rate cap.
#[derive(Clone, Copy, Debug, Default)]
pub struct FramePacer {
    /// The beat the last frame was on; `None` before the first frame.
    beat_us: Option<u64>,
}

impl FramePacer {
    /// When the next frame may start, given the time now: now with the cap
    /// off or before the first frame, else one interval after the last
    /// frame's beat, or now if that has passed.
    pub fn due_us(&self, frame_cap: u32, now_us: u64) -> u64 {
        match (frame_interval_us(frame_cap), self.beat_us) {
            (Some(interval), Some(beat)) => (beat + interval).max(now_us),
            _ => now_us,
        }
    }

    /// A frame started at `now_us`. A frame that is less than one interval
    /// late stays on the beat, so the rate does not sag below the cap; a
    /// later one starts the beat again, so a slow frame is not followed by
    /// a burst.
    pub fn frame_started(&mut self, frame_cap: u32, now_us: u64) {
        let on_the_beat = match (frame_interval_us(frame_cap), self.beat_us) {
            (Some(interval), Some(beat)) => {
                let turn = beat + interval;
                (turn <= now_us && now_us < turn + interval).then_some(turn)
            }
            _ => None,
        };
        self.beat_us = Some(on_the_beat.unwrap_or(now_us));
    }
}

/// The tick times of the debug overlay.
#[derive(Clone, Debug, Default)]
pub struct TickTimes {
    /// The time of each of the latest ticks, in microseconds, oldest first.
    latest: std::collections::VecDeque<u32>,
}

impl TickTimes {
    /// How many ticks the average is over.
    pub const WINDOW: usize = 240;

    /// An update ran `ticks` ticks and took `update_us`: each tick is
    /// counted with its share, since the session reads no clock (section
    /// 13.7). An update without a tick is not a tick time.
    pub fn record(&mut self, ticks: u32, update_us: u64) {
        if ticks == 0 {
            return;
        }
        let share = u32::try_from(update_us / u64::from(ticks)).unwrap_or(u32::MAX);
        for _ in 0..ticks {
            if self.latest.len() == Self::WINDOW {
                self.latest.pop_front();
            }
            self.latest.push_back(share);
        }
    }

    /// The time the last tick took, in microseconds.
    pub fn last_us(&self) -> u32 {
        self.latest.back().copied().unwrap_or(0)
    }

    /// The average tick time over the latest ticks, in microseconds.
    pub fn average_us(&self) -> u32 {
        let Ok(count) = u64::try_from(self.latest.len()) else {
            return 0;
        };
        if count == 0 {
            return 0;
        }
        let total: u64 = self.latest.iter().map(|&us| u64::from(us)).sum();
        u32::try_from(total / count).unwrap_or(u32::MAX)
    }
}
