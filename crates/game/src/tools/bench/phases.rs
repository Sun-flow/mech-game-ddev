//! The frame's phases in the bench scene (SPECS.md section 9.3; Q293):
//! where a frame's time goes, reported with the scene's result and judged
//! by nothing.
//!
//! `game` reads its clock between its own calls ([`PhaseWatch`]); `session`,
//! `camera`, `ui` and `render` are not timed from inside (R5.3). Outside the
//! bench scene there is no watch and no frame is timed this way. Adding the
//! spans up and printing them are pure functions.

use std::time::Instant;

/// A phase of the frame of section 5.4, as the code runs them, in order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Phase {
    /// Step 1: the window's input and what the interface's last frame asked.
    Input,
    /// Steps 2 and 3: the update, with the battle ticks.
    Update,
    /// Step 4.
    Camera,
    /// Step 5: laying out the screen.
    Interface,
    /// Step 5: starting the frame's drawing and drawing the arena.
    World,
    /// Step 5: the interface's shapes turned into triangles and drawn.
    InterfaceDraw,
    /// Step 5: the frame is presented.
    Present,
}

impl Phase {
    /// Every phase, in the order a frame runs them.
    pub const ALL: [Phase; 7] = [
        Phase::Input,
        Phase::Update,
        Phase::Camera,
        Phase::Interface,
        Phase::World,
        Phase::InterfaceDraw,
        Phase::Present,
    ];

    /// The phase's name in the result.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Input => "input",
            Phase::Update => "update",
            Phase::Camera => "camera",
            Phase::Interface => "interface",
            Phase::World => "world",
            Phase::InterfaceDraw => "interface-draw",
            Phase::Present => "present",
        }
    }

    fn index(self) -> usize {
        Phase::ALL
            .iter()
            .position(|other| *other == self)
            .unwrap_or_default()
    }
}

/// The name of what of a frame's time is in no phase.
const OTHER: &str = "other";

/// What one frame's phases took.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FrameSpans {
    /// The time in each phase, in nanoseconds, in the order of
    /// [`Phase::ALL`].
    pub phases_ns: [u64; Phase::ALL.len()],
    /// The time of building the view that is shown once more, after the
    /// frame's time was taken.
    pub view_ns: u64,
}

impl FrameSpans {
    /// Adds `ns` to a phase: a frame may come back to one.
    pub fn add(&mut self, phase: Phase, ns: u64) {
        let span = &mut self.phases_ns[phase.index()];
        *span = span.saturating_add(ns);
    }
}

/// The stopwatch of one frame of the bench scene: each mark gives the time
/// since the mark before it to a phase.
#[derive(Clone, Copy, Debug)]
pub struct PhaseWatch {
    last: Instant,
    spans: FrameSpans,
}

impl PhaseWatch {
    /// Starts the watch: the frame's input step begins.
    pub fn start() -> PhaseWatch {
        PhaseWatch {
            last: Instant::now(),
            spans: FrameSpans::default(),
        }
    }

    /// The time since the last mark, or the start, was `phase`'s.
    pub fn mark(&mut self, phase: Phase) {
        let now = Instant::now();
        self.spans.add(phase, nanoseconds(now, self.last));
        self.last = now;
    }

    /// Times `build`, the view built once more; the frame is over, so no
    /// phase gets it.
    pub fn time_view<R>(&mut self, build: impl FnOnce() -> R) -> R {
        let started = Instant::now();
        let built = build();
        self.spans.view_ns = nanoseconds(Instant::now(), started);
        built
    }

    /// What the frame's phases took.
    pub fn spans(&self) -> FrameSpans {
        self.spans
    }
}

fn nanoseconds(later: Instant, earlier: Instant) -> u64 {
    u64::try_from(later.saturating_duration_since(earlier).as_nanos()).unwrap_or(u64::MAX)
}

/// The phases of every counted frame, added up.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PhaseSums {
    frames: u64,
    frame_ns: u64,
    spans: FrameSpans,
}

impl PhaseSums {
    /// A counted frame took `frame_us` from the start of its input step to
    /// the end of presenting it, in the phases `spans`.
    pub fn add(&mut self, frame_us: u32, spans: &FrameSpans) {
        self.frames += 1;
        self.frame_ns = self
            .frame_ns
            .saturating_add(u64::from(frame_us).saturating_mul(1_000));
        for (phase, ns) in Phase::ALL.into_iter().zip(spans.phases_ns) {
            self.spans.add(phase, ns);
        }
        self.spans.view_ns = self.spans.view_ns.saturating_add(spans.view_ns);
    }

    /// The time in each phase and then in none of them, over all frames.
    fn parts(&self) -> [u64; Phase::ALL.len() + 1] {
        let mut parts = [0; Phase::ALL.len() + 1];
        let mut in_phases = 0u64;
        for (part, ns) in parts.iter_mut().zip(self.spans.phases_ns) {
            *part = ns;
            in_phases = in_phases.saturating_add(ns);
        }
        parts[Phase::ALL.len()] = self.frame_ns.saturating_sub(in_phases);
        parts
    }

    /// The lines of the result, each ending in a line break: `average`, the
    /// mean frame time; `phase NAME` for each phase and for `other`, with
    /// its average time per frame and its share of the frame time; and
    /// `view-build`. A dash stands for every value when no frame was timed.
    pub fn lines(&self) -> String {
        let names = Phase::ALL.iter().map(|phase| phase.name()).chain([OTHER]);
        let mut text = String::new();
        if self.frames == 0 {
            text.push_str("average -\n");
            for name in names {
                text.push_str(&format!("phase {name} -\n"));
            }
            text.push_str("view-build -\n");
            return text;
        }
        let parts = self.parts();
        let average = |ns: u64| ns / self.frames;
        let whole = parts.iter().fold(0u64, |sum, ns| sum.saturating_add(*ns));
        text.push_str(&format!("average {}\n", milliseconds(average(whole))));
        for ((name, ns), tenths) in names.zip(parts).zip(shares(&parts)) {
            text.push_str(&format!(
                "phase {name} {} {}.{}%\n",
                milliseconds(average(ns)),
                tenths / 10,
                tenths % 10
            ));
        }
        let view_ns = average(self.spans.view_ns);
        text.push_str(&format!(
            "view-build {}.{:06} ms\n",
            view_ns / 1_000_000,
            view_ns % 1_000_000
        ));
        text
    }
}

/// Nanoseconds as milliseconds with three decimals, e.g. `16.700 ms`.
fn milliseconds(ns: u64) -> String {
    let micros = ns / 1_000;
    format!("{}.{:03} ms", micros / 1_000, micros % 1_000)
}

/// The shares of `parts` in their sum, in tenths of a percent, rounded so
/// that they add up to 1,000 (100.0%): each is rounded down, and the tenths
/// left over go to the parts that lost the largest fractions, the earlier
/// one first among equals. All zero when the sum is zero. `mech-bench steps`
/// rounds the same way with a copy of this function: the two crates share
/// no crate this would belong in (section 5.1).
pub fn shares(parts: &[u64]) -> Vec<u32> {
    let sum: u128 = parts.iter().map(|part| u128::from(*part)).sum();
    if sum == 0 {
        return vec![0; parts.len()];
    }
    let mut shares = Vec::with_capacity(parts.len());
    let mut lost = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        let scaled = u128::from(*part) * 1_000;
        shares.push(u32::try_from(scaled / sum).unwrap_or(u32::MAX));
        lost.push((scaled % sum, index));
    }
    let given: u32 = shares.iter().sum();
    lost.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, index) in lost.iter().take(1_000usize.saturating_sub(given as usize)) {
        shares[*index] += 1;
    }
    shares
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spans(phases_us: [u64; 7], view_ns: u64) -> FrameSpans {
        FrameSpans {
            phases_ns: phases_us.map(|us| us * 1_000),
            view_ns,
        }
    }

    #[test]
    fn section_9_3_the_phases_are_those_of_the_frame_in_its_order() {
        let names: Vec<&str> = Phase::ALL.iter().map(|phase| phase.name()).collect();
        assert_eq!(
            names,
            [
                "input",
                "update",
                "camera",
                "interface",
                "world",
                "interface-draw",
                "present"
            ]
        );
        for (index, phase) in Phase::ALL.into_iter().enumerate() {
            assert_eq!(phase.index(), index);
        }
    }

    #[test]
    fn section_9_3_a_frames_spans_add_up_by_phase() {
        let mut frame = FrameSpans::default();
        frame.add(Phase::Interface, 300);
        frame.add(Phase::Input, 20);
        // The frame of a match's first pass lays the interface out twice.
        frame.add(Phase::Interface, 50);
        assert_eq!(frame.phases_ns, [20, 0, 0, 350, 0, 0, 0]);
        frame.add(Phase::Present, u64::MAX);
        frame.add(Phase::Present, 1);
        assert_eq!(frame.phases_ns[6], u64::MAX);
    }

    #[test]
    fn section_9_3_the_watch_gives_each_mark_the_time_since_the_last() {
        let mut watch = PhaseWatch::start();
        assert_eq!(watch.spans(), FrameSpans::default());
        watch.mark(Phase::Update);
        let first = watch.spans().phases_ns[1];
        watch.mark(Phase::Update);
        assert!(watch.spans().phases_ns[1] >= first);
        assert_eq!(watch.time_view(|| 7), 7);
        // Only the phase marked got time.
        let after = watch.spans().phases_ns;
        assert_eq!(
            (after[0], after[2], after[3], after[4], after[5], after[6]),
            (0, 0, 0, 0, 0, 0)
        );
    }

    #[test]
    fn section_9_3_the_result_has_the_average_a_line_per_phase_and_the_view() {
        let mut sums = PhaseSums::default();
        // Two frames of 10 ms and 6 ms: 16 ms, of which 15.2 ms in phases.
        sums.add(
            10_000,
            &spans([100, 4_000, 50, 2_000, 1_500, 500, 1_350], 300),
        );
        sums.add(6_000, &spans([100, 2_000, 50, 1_000, 1_500, 500, 550], 100));
        assert_eq!(
            sums.lines(),
            "average 8.000 ms\n\
             phase input 0.100 ms 1.3%\n\
             phase update 3.000 ms 37.5%\n\
             phase camera 0.050 ms 0.6%\n\
             phase interface 1.500 ms 18.8%\n\
             phase world 1.500 ms 18.7%\n\
             phase interface-draw 0.500 ms 6.2%\n\
             phase present 0.950 ms 11.9%\n\
             phase other 0.400 ms 5.0%\n\
             view-build 0.000200 ms\n"
        );
    }

    #[test]
    fn section_9_3_the_phases_shares_add_up_to_100() {
        let mut sums = PhaseSums::default();
        sums.add(1_000, &spans([143, 143, 143, 143, 143, 143, 142], 0));
        sums.add(3, &spans([1, 0, 0, 0, 0, 0, 1], 0));
        let total: u32 = sums
            .lines()
            .lines()
            .filter(|line| line.starts_with("phase "))
            .map(|line| {
                let percent = line.rsplit(' ').next().unwrap().trim_end_matches('%');
                let (whole, tenth) = percent.split_once('.').unwrap();
                whole.parse::<u32>().unwrap() * 10 + tenth.parse::<u32>().unwrap()
            })
            .sum();
        assert_eq!(total, 1_000);
        assert_eq!(shares(&[1, 1, 1]), [334, 333, 333]);
        assert_eq!(shares(&[0, 0]), [0, 0]);
        assert_eq!(shares(&[u64::MAX, u64::MAX, 1]).iter().sum::<u32>(), 1_000);
    }

    #[test]
    fn section_9_3_phases_longer_than_the_frame_leave_nothing_for_other() {
        // The frame's time is read on the event loop's clock in whole
        // microseconds, the phases on the watch: they can differ by one.
        let mut sums = PhaseSums::default();
        sums.add(9, &spans([0, 10, 0, 0, 0, 0, 0], 0));
        let lines = sums.lines();
        assert!(lines.contains("phase update 0.010 ms 100.0%\n"), "{lines}");
        assert!(lines.contains("phase other 0.000 ms 0.0%\n"), "{lines}");
        assert!(lines.starts_with("average 0.010 ms\n"), "{lines}");
    }

    #[test]
    fn section_9_3_with_no_frame_timed_a_dash_stands_for_every_value() {
        let lines = PhaseSums::default().lines();
        assert_eq!(lines.lines().count(), 10);
        for line in lines.lines() {
            assert!(line.ends_with(" -"), "{line}");
        }
        assert!(lines.starts_with("average -\nphase input -\n"));
        assert!(lines.ends_with("phase other -\nview-build -\n"));
    }
}
