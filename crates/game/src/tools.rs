//! The debug tools, the replay and the bench scene (SPECS.md sections 9.3,
//! 13.3 and 13.7): the battles `game` runs and shows through a view it
//! builds itself, with `PlayMode::Replay` or `PlayMode::Sandbox`, in place
//! of the session's.
//!
//! At most one of them has the screen: a replay (from `--replay` or the
//! Replays screen), the bench scene (from `--bench-scene`), or the sandbox's battle (from the
//! Sandbox screen's Run). Without any, the session's view is shown.

mod bench;
mod replay;
mod runner;
mod sandbox;
mod views;

use camera::{Camera, Scene, ViewRect};
use protocol::MatchFile;
use session::Command;
use session::view::View;
use sim::BattleEvent;
use ui::debug::{DebugRequest, SandboxRequest};

use crate::cli::Options;
use crate::core::Core;

pub use bench::Bench;
pub use bench::phases::Phase;
pub use bench::phases::PhaseWatch;
pub use replay::Replay;
pub use replay::load;
pub use replay::read_match_file;
pub use sandbox::Sandbox;

/// What the command line asked the tools for at start: `--replay`,
/// `--bench-scene` and `--bench-camera`. The bench scene comes first: with
/// both, the replay is not started.
pub fn start(options: &Options, core: &mut Core) {
    if options.bench_scene.is_some() {
        core.start_bench(options.bench_camera);
    } else if let Some(path) = &options.replay {
        let file = replay::load(path, core.game_version());
        core.set_replay_path(path.clone());
        core.start_replay(file);
    }
}

/// Something the tools did that the rest of `game` must answer.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ToolEvent {
    /// The replay was left: back to where it was started, the Replays
    /// screen or the main menu.
    ReplayLeft {
        /// Whether it was started from the Replays screen.
        from_list: bool,
    },
    /// The match file could not be replayed: back to where the replay was
    /// started, with "That match file could not be read." (section 13.3).
    ReplayUnreadable {
        /// Whether it was started from the Replays screen.
        from_list: bool,
    },
    /// The bench scene is over: print the report, exit with the status.
    BenchFinished {
        /// What is printed.
        report: String,
        /// The exit status: 0 within the limit, 1 not.
        status: u8,
    },
}

/// What one frame of the tools gave.
#[derive(Debug, Default)]
pub struct ToolFrame {
    /// How many ticks ran, for the debug overlay's tick times.
    pub ticks: u32,
    /// The presentation events of those ticks.
    pub events: Vec<BattleEvent>,
    /// What the rest of `game` must answer.
    pub event: Option<ToolEvent>,
}

/// The tools between frames.
#[derive(Debug)]
pub struct Tools {
    replay: Option<Replay>,
    /// Whether the replay was started from the Replays screen, to which it
    /// returns (section 13.3), rather than with `--replay`.
    replay_from_list: bool,
    bench: Option<Bench>,
    sandbox: Sandbox,
    corrupt_tick: Option<u32>,
    /// The time of the last frame, on the game's clock.
    last_ms: Option<u64>,
    /// The events of a Step, for the next frame.
    stepped: Vec<BattleEvent>,
}

impl Tools {
    /// No tool has the screen. `corrupt_tick` is `--debug-corrupt`, which
    /// applies to every battle on this client (section 13.7).
    pub fn new(corrupt_tick: Option<u32>) -> Tools {
        Tools {
            replay: None,
            replay_from_list: false,
            bench: None,
            sandbox: Sandbox::new(corrupt_tick),
            corrupt_tick,
            last_ms: None,
            stepped: Vec::new(),
        }
    }

    /// Starts the replay of `file`, from the Replays screen when
    /// `from_list`; false when it cannot even start.
    pub fn start_replay(&mut self, file: MatchFile, from_list: bool) -> bool {
        let replay = Replay::start(file, self.corrupt_tick);
        if replay.is_broken() {
            return false;
        }
        self.replay = Some(replay);
        self.replay_from_list = from_list;
        true
    }

    /// Whether a replay started from the Replays screen runs.
    pub fn replay_from_list(&self) -> bool {
        self.replay.is_some() && self.replay_from_list
    }

    /// Starts the bench scene; false when `sim` has no such scenario.
    pub fn start_bench(&mut self, moving: bool) -> bool {
        self.bench = Bench::new(moving, self.corrupt_tick);
        self.bench.is_some()
    }

    /// Whether a replay runs.
    pub fn replay_runs(&self) -> bool {
        self.replay.is_some()
    }

    /// Whether the bench scene runs.
    pub fn bench_runs(&self) -> bool {
        self.bench.is_some()
    }

    /// The view a tool shows, or `None` when the session's is shown.
    pub fn view(&self) -> Option<View<'_>> {
        if let Some(replay) = &self.replay {
            return replay.view();
        }
        if let Some(bench) = &self.bench {
            return Some(bench.view());
        }
        self.sandbox.view()
    }

    /// Whether a tool's view is shown.
    pub fn is_showing(&self) -> bool {
        self.replay.is_some() || self.bench.is_some() || self.sandbox.has_battle()
    }

    /// One frame at `now_ms` on the game's clock.
    pub fn advance(&mut self, now_ms: u64) -> ToolFrame {
        let elapsed_ms = now_ms.saturating_sub(self.last_ms.unwrap_or(now_ms));
        self.last_ms = Some(now_ms);
        let mut frame = ToolFrame {
            events: std::mem::take(&mut self.stepped),
            ..ToolFrame::default()
        };
        let advanced = if let Some(replay) = &mut self.replay {
            let advanced = replay.advance(elapsed_ms);
            if replay.is_broken() {
                self.replay = None;
                frame.event = Some(ToolEvent::ReplayUnreadable {
                    from_list: self.replay_from_list,
                });
            }
            advanced
        } else if let Some(bench) = &mut self.bench {
            bench.advance(now_ms, elapsed_ms)
        } else {
            self.sandbox.advance(elapsed_ms)
        };
        frame.ticks = advanced.ticks;
        frame.events.extend(advanced.events);
        frame
    }

    /// A command of the interface while a tool's view is shown.
    pub fn command(&mut self, command: &Command) -> Option<ToolEvent> {
        if let Some(replay) = &mut self.replay {
            if replay.command(command) == replay::Answer::Leaves {
                self.replay = None;
                return Some(ToolEvent::ReplayLeft {
                    from_list: self.replay_from_list,
                });
            }
            return None;
        }
        if let Some(bench) = &mut self.bench {
            // The escape menu's Leave ends the bench scene early.
            if *command == Command::Leave {
                let (report, status) = bench.finish();
                return Some(ToolEvent::BenchFinished { report, status });
            }
            return None;
        }
        tracing::debug!("a command that does nothing in the sandbox");
        None
    }

    /// A request of the Sandbox screen (section 13.7).
    pub fn request(&mut self, request: &DebugRequest) {
        let DebugRequest::Sandbox(request) = request;
        if self.replay.is_some() || self.bench.is_some() {
            tracing::debug!("the sandbox is not open during a replay or the bench scene");
            return;
        }
        match request {
            SandboxRequest::Run(setup) => self.sandbox.run(setup),
            SandboxRequest::Pause => self.sandbox.toggle_pause(),
            SandboxRequest::Step => {
                let events = self.sandbox.step();
                self.stepped.extend(events);
            }
            SandboxRequest::Reset | SandboxRequest::Back => self.sandbox.reset(),
            SandboxRequest::SetSpeed(speed) => self.sandbox.set_speed(*speed),
        }
    }

    /// The camera of the bench scene at `now_ms`, when it runs.
    pub fn bench_camera(&self, now_ms: u64, scene: &Scene, view: ViewRect) -> Option<Camera> {
        self.bench
            .as_ref()
            .map(|bench| bench.camera(now_ms, scene, view))
    }

    /// A frame of the bench scene was presented.
    pub fn frame_presented(
        &mut self,
        now_ms: u64,
        frame_us: u32,
        window: (u32, u32),
        spans: Option<&bench::phases::FrameSpans>,
    ) -> Option<ToolEvent> {
        let bench = self.bench.as_mut()?;
        let (report, status) = bench.frame_presented(now_ms, frame_us, window, spans)?;
        Some(ToolEvent::BenchFinished { report, status })
    }
}

/// The view shown this frame: a tool's, else the session's.
pub fn current_view<'a>(tools: &'a Tools, session: &'a session::Session) -> View<'a> {
    tools.view().unwrap_or_else(|| session.view())
}
