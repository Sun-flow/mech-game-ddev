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
        u64::try_from(self.started.elapsed().as_micros()).unwrap_or(u64::MAX)
    }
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
pub struct FrameTimes {}

impl FrameTimes {
    /// A frame starts at `now_us`.
    pub fn advance(&mut self, now_us: u64) -> FrameTime {
        let _ = now_us;
        todo!()
    }

    /// The time the last frame took, in microseconds.
    pub fn frame_us(&self) -> u32 {
        todo!()
    }
}

/// The time between frames at a frame-rate cap, in microseconds; `None`
/// with the cap off.
pub fn frame_interval_us(frame_cap: u32) -> Option<u64> {
    let _ = frame_cap;
    todo!()
}

/// Keeps the frames on the beat of the frame-rate cap.
#[derive(Clone, Copy, Debug, Default)]
pub struct FramePacer {}

impl FramePacer {
    /// When the next frame may start, given the time now.
    pub fn due_us(&self, frame_cap: u32, now_us: u64) -> u64 {
        let _ = (frame_cap, now_us);
        todo!()
    }

    /// A frame started at `now_us`.
    pub fn frame_started(&mut self, frame_cap: u32, now_us: u64) {
        let _ = (frame_cap, now_us);
        todo!()
    }
}

/// The tick times of the debug overlay.
#[derive(Clone, Debug, Default)]
pub struct TickTimes {}

impl TickTimes {
    /// How many ticks the average is over.
    pub const WINDOW: usize = 240;

    /// An update ran `ticks` ticks and took `update_us`.
    pub fn record(&mut self, ticks: u32, update_us: u64) {
        let _ = (ticks, update_us);
        todo!()
    }

    /// The time the last tick took, in microseconds.
    pub fn last_us(&self) -> u32 {
        todo!()
    }

    /// The average tick time, in microseconds.
    pub fn average_us(&self) -> u32 {
        todo!()
    }
}
