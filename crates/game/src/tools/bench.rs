//! The bench scene (SPECS.md section 9.3, budgets 5 and 6):
//! `mech-game --bench-scene duel-2000 [--bench-camera]`.
//!
//! It shows the Battle screen with the whole arena in view and runs the
//! scenario at 1x, starting it again whenever it ends; with `--bench-camera`
//! the camera moves all the time. A frame's time runs from the start of its
//! input step to the end of presenting it. The result is printed, decides
//! the exit status, and goes to the diagnostics file as one line (section
//! 13.1), with the graphics adapter it was measured on. The result also says
//! where a frame's time went, by phase ([`phases`]; Q293).
//!
//! What can be measured without a window is here, as pure functions: the
//! camera as a function of time, the statistics, the printed report and the
//! exit status. The window, the vertical sync and the timing of a frame are
//! the event loop's.

use std::f32::consts::TAU;

use camera::{Camera, Eased, Scene, ViewRect, WorldPoint, arena_fit, start_rotation};
use protocol::MatchId;
use session::match_flow::BattlePacer;
use session::view::View;
use sim::rules::{MatchState, new_match};
use sim::scenario::{self, Scenario};
use sim::{BattleState, LayoutId, WallLayoutId};

use super::runner::{Advanced, Runner};
use super::sandbox::battle_view;

pub mod phases;
#[cfg(test)]
mod tests;

use phases::{FrameSpans, PhaseSums};

/// The scenario's name in `sim`'s scenario module.
pub const SCENARIO: &str = "duel-2000";

/// "at 1x for 60 s", in milliseconds.
pub const SCENE_MS: u64 = 60_000;

/// "the scenario's first 900 ticks": a run of the scene, shorter than
/// `mech-bench`'s, keeps the armies in the fight (A268).
const RUN_TICKS: u32 = 900;

/// "The first 120 frames are not counted."
pub const FRAMES_NOT_COUNTED: usize = 120;

/// Budgets 5 and 6: 16.7 ms, in microseconds.
pub const LIMIT_US: u32 = 16_700;

/// The focus circles the centre at this radius, in world units...
const CIRCLE_RADIUS: f32 = 200.0;
/// ...once every 10 s.
const CIRCLE_PERIOD_S: f32 = 10.0;
/// The rotation turns this many degrees per second.
const ROTATION_DEGREES_PER_S: f32 = 36.0;
/// The view height goes from the arena fit to half of it and back in 5 s.
const SWING_PERIOD_S: f32 = 5.0;

/// The bench scene's battle: `duel-2000` on the `duel` layout with wall
/// layout 2 (section 9.3).
const BENCH_WALLS: WallLayoutId = WallLayoutId(2);

/// The match ID of the bench scene's view: never sent, never written.
const BENCH_MATCH_ID: MatchId = MatchId(*b"bench-duel-2000\0");

/// Section 9.3: the camera of the bench scene `seconds` after it started,
/// over the arena of `scene` in the arena view `view`. Without motion the
/// whole arena is in view: the focus on the arena's centre, the view height
/// at the arena fit, the rotation at the seat's starting direction. With
/// motion the three move as section 9.3 says, from those values at time 0.
/// Current values equal their targets: nothing eases.
pub fn camera_at(scene: &Scene, view: ViewRect, moving: bool, seconds: f32) -> Camera {
    let centre = WorldPoint {
        x: (scene.arena.min.x + scene.arena.max.x) / 2.0,
        y: (scene.arena.min.y + scene.arena.max.y) / 2.0,
    };
    let fit = arena_fit(scene, view);
    let start = start_rotation(scene);
    let (focus, view_height, rotation) = if moving {
        let angle = TAU * seconds / CIRCLE_PERIOD_S;
        let focus = WorldPoint {
            x: centre.x + CIRCLE_RADIUS * angle.cos(),
            y: centre.y + CIRCLE_RADIUS * angle.sin(),
        };
        let swing = (TAU * seconds / SWING_PERIOD_S).cos();
        let view_height = fit * (0.75 + 0.25 * swing);
        let rotation = (start + (ROTATION_DEGREES_PER_S * seconds).to_radians()).rem_euclid(TAU);
        (focus, view_height, rotation)
    } else {
        (centre, fit, start)
    };
    Camera {
        focus: settled(focus),
        view_height: settled(view_height),
        rotation: settled(rotation),
        ..Camera::default()
    }
}

/// A value that is where it is heading.
fn settled<T: Copy>(value: T) -> Eased<T> {
    Eased {
        current: value,
        target: value,
    }
}

/// The frame times that count, and what they give.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FrameStatistics {
    /// The number of frames counted.
    pub frames: usize,
    /// The median: the middle one, or the lower of the two middle ones for
    /// an even count, as `mech-bench` takes it.
    pub median_us: u32,
    /// The 95th percentile, by nearest rank: the smallest time that at
    /// least 95% of the counted frames do not exceed.
    pub p95_us: u32,
}

/// The statistics of the frame times `samples`, in microseconds, in the
/// order the frames ran, after the first 120; `None` when no frame counts.
pub fn statistics(samples: &[u32]) -> Option<FrameStatistics> {
    let mut counted: Vec<u32> = samples.iter().skip(FRAMES_NOT_COUNTED).copied().collect();
    if counted.is_empty() {
        return None;
    }
    counted.sort_unstable();
    let frames = counted.len();
    let median_us = *counted.get((frames - 1) / 2)?;
    // Nearest rank: ceil(0.95 x n), counted from 1.
    let rank = (frames * 95).div_ceil(100).max(1);
    let p95_us = *counted.get(rank - 1)?;
    Some(FrameStatistics {
        frames,
        median_us,
        p95_us,
    })
}

/// What the bench scene prints at the end, and its exit status: 0 if the
/// 95th percentile is within the limit, 1 if not. With no frame counted
/// there is no percentile, and the run fails. Between the limit and the
/// verdict stand the frame's phases, which decide nothing.
pub fn report(width: u32, height: u32, samples: &[u32], phases: &PhaseSums) -> (String, u8) {
    let measured = statistics(samples);
    let frames = measured.map_or(0, |measured| measured.frames);
    let value = |pick: fn(&FrameStatistics) -> u32| {
        measured
            .as_ref()
            .map_or_else(|| "-".to_string(), |measured| milliseconds(pick(measured)))
    };
    let within = measured.is_some_and(|measured| measured.p95_us <= LIMIT_US);
    let text = format!(
        "bench-scene {SCENARIO}\nwindow {width} x {height} pixels\nframes {frames}\nmedian {}\np95 {}\nlimit {}\n{}{}\n",
        value(|measured| measured.median_us),
        value(|measured| measured.p95_us),
        milliseconds(LIMIT_US),
        phases.lines(),
        if within { "ok" } else { "over" },
    );
    (text, if within { 0 } else { 1 })
}

/// Microseconds as milliseconds with three decimals, e.g. `16.700 ms`, as
/// `mech-bench` prints them.
fn milliseconds(micros: u32) -> String {
    format!("{}.{:03} ms", micros / 1_000, micros % 1_000)
}

/// The bench scene while it runs.
#[derive(Debug)]
pub struct Bench {
    moving: bool,
    /// The scenario's state at tick 0, for each start again.
    initial: BattleState,
    /// How many ticks a run of the scenario lasts, unless it ends first.
    ticks: u32,
    corrupt_tick: Option<u32>,
    state: MatchState,
    runner: Runner,
    /// When the first frame ran, on the game's clock.
    started_ms: Option<u64>,
    /// Every frame's time, in microseconds, in order.
    samples: Vec<u32>,
    /// The phases of the frames that count, added up.
    phases: PhaseSums,
    /// The window's size in pixels, as the last frame had it.
    window: (u32, u32),
    finished: bool,
}

impl Bench {
    /// The bench scene, or `None` if `sim` has no scenario of that name.
    pub fn new(moving: bool, corrupt_tick: Option<u32>) -> Option<Bench> {
        let scenario = Scenario {
            ticks: RUN_TICKS,
            ..scenario::build(SCENARIO)?
        };
        Some(Bench::of(scenario, moving, corrupt_tick))
    }

    /// The bench scene of a scenario.
    fn of(scenario: Scenario, moving: bool, corrupt_tick: Option<u32>) -> Bench {
        Bench {
            moving,
            runner: Runner::new(scenario.state.clone(), corrupt_tick),
            initial: scenario.state,
            ticks: scenario.ticks,
            corrupt_tick,
            state: new_match(LayoutId::Duel, BENCH_WALLS),
            started_ms: None,
            samples: Vec::new(),
            phases: PhaseSums::default(),
            window: (0, 0),
            finished: false,
        }
    }

    /// One frame at `now_ms` on the game's clock: the ticks due at 1x, at
    /// most 8; the scenario starts again whenever it ends.
    pub fn advance(&mut self, now_ms: u64, elapsed_ms: u64) -> Advanced {
        self.started_ms.get_or_insert(now_ms);
        let stop_at = Some(self.ticks);
        let advanced =
            self.runner
                .advance(elapsed_ms, 1, BattlePacer::MAX_TICKS_PER_FRAME, stop_at);
        if self.runner.is_done(stop_at) {
            self.runner = Runner::new(self.initial.clone(), self.corrupt_tick);
        }
        advanced
    }

    /// The camera at `now_ms`, over `scene` in the arena view `view`.
    pub fn camera(&self, now_ms: u64, scene: &Scene, view: ViewRect) -> Camera {
        let since_ms = now_ms.saturating_sub(self.started_ms.unwrap_or(now_ms));
        camera_at(scene, view, self.moving, since_ms as f32 / 1_000.0)
    }

    /// A frame took `frame_us`, in a window of `window` pixels, in the
    /// phases `spans` when they were timed. Returns the report and the exit
    /// status once the 60 s are over, once.
    pub fn frame_presented(
        &mut self,
        now_ms: u64,
        frame_us: u32,
        window: (u32, u32),
        spans: Option<&FrameSpans>,
    ) -> Option<(String, u8)> {
        if self.finished {
            return None;
        }
        self.samples.push(frame_us);
        // "The first 120 frames are not counted", for the phases as well.
        if let Some(spans) = spans.filter(|_| self.samples.len() > FRAMES_NOT_COUNTED) {
            self.phases.add(frame_us, spans);
        }
        self.window = window;
        let started = *self.started_ms.get_or_insert(now_ms);
        if now_ms.saturating_sub(started) < SCENE_MS {
            return None;
        }
        Some(self.finish())
    }

    /// Ends the scene now: the report of the frames so far.
    pub fn finish(&mut self) -> (String, u8) {
        self.finished = true;
        report(self.window.0, self.window.1, &self.samples, &self.phases)
    }

    /// The bench scene's result as one line for the diagnostics file (section
    /// 13.1): every line of the printed `report`, in order, joined by "; ", then
    /// the graphics adapter the frames were drawn on, so a result names the
    /// hardware it was measured on. `adapter` comes from the graphics driver:
    /// line breaks and control characters in it become spaces, runs of spaces
    /// become one, and an empty one is written as a dash.
    pub fn diagnostics_line(report: &str, adapter: &str) -> String {
        let mut line = String::new();
        for printed in report.lines().map(str::trim).filter(|l| !l.is_empty()) {
            line.push_str(printed);
            line.push_str("; ");
        }
        line.push_str("adapter ");
        let before = line.len();
        // White space includes the line and paragraph separators.
        let breaks = |c: char| c.is_control() || c.is_whitespace();
        for word in adapter.split(breaks).filter(|word| !word.is_empty()) {
            if line.len() > before {
                line.push(' ');
            }
            line.push_str(word);
        }
        if line.len() == before {
            line.push('-');
        }
        line
    }

    /// The view: the Battle screen, as in the sandbox.
    pub fn view(&self) -> View<'_> {
        battle_view(BENCH_MATCH_ID, &self.state, &self.runner, 1, false)
    }
}
