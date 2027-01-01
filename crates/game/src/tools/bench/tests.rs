//! SPECS.md section 9.3, the bench scene (budgets 5 and 6): the camera's
//! motion, the statistics, the report and the exit status.

use std::f32::consts::TAU;

use camera::{Scene, ViewRect, WorldPoint, WorldRect, arena_fit, start_rotation};
use session::view::{PhaseView, Place, PlayMode};
use sim::Scenario;
use sim::{TechLevels, UnitKind, WallLayoutId};
use ui::debug::{SandboxSetup, SandboxSide};

use super::phases::{FrameSpans, PhaseSums};
use super::{Bench, FRAMES_NOT_COUNTED, LIMIT_US, SCENE_MS, camera_at, report, statistics};
use crate::tools::sandbox::build_battle;

/// What the result holds between the limit and the verdict then.
const NO_PHASE_LINES: &str = "average -\nphase input -\nphase update -\nphase camera -\n\
    phase interface -\nphase world -\nphase interface-draw -\nphase present -\n\
    phase other -\nview-build -\n";

/// The duel arena (960 by 1,680) seen from seat 0, in a 1,920 by 1,080
/// arena view.
fn scene() -> Scene {
    crate::scene::camera_scene(sim::LayoutId::Duel, sim::Slot(0)).expect("seat 0")
}

const VIEW: ViewRect = ViewRect {
    x: 0.0,
    y: 0.0,
    width: 1920.0,
    height: 1080.0,
};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3 * a.abs().max(1.0)
}

fn centre(arena: WorldRect) -> WorldPoint {
    WorldPoint {
        x: (arena.min.x + arena.max.x) / 2.0,
        y: (arena.min.y + arena.max.y) / 2.0,
    }
}

/// "shows the Battle screen with the whole arena in view".
#[test]
fn section_9_3_without_motion_the_whole_arena_is_in_view() {
    let scene = scene();
    for seconds in [0.0, 7.5, 59.0] {
        let camera = camera_at(&scene, VIEW, false, seconds);
        assert_eq!(camera.focus.current, centre(scene.arena));
        assert_eq!(camera.view_height.current, arena_fit(&scene, VIEW));
        assert_eq!(camera.rotation.current, start_rotation(&scene));
        assert_eq!(camera.focus.current, camera.focus.target);
        assert_eq!(camera.view_height.current, camera.view_height.target);
        assert_eq!(camera.rotation.current, camera.rotation.target);
        assert_eq!(camera.tilt, 0.0);
    }
}

/// "the focus circles the arena's centre at a radius of 200 once every
/// 10 s, the rotation turns 36 degrees per second, and the view height
/// swings between the arena fit and half of it every 5 s".
#[test]
fn section_9_3_the_bench_camera_moves_as_scripted() {
    let scene = scene();
    let middle = centre(scene.arena);
    let fit = arena_fit(&scene, VIEW);
    let start = start_rotation(&scene);
    let at = |seconds| camera_at(&scene, VIEW, true, seconds);
    let turned = |degrees: f32| (start + degrees.to_radians()).rem_euclid(TAU);

    let zero = at(0.0);
    assert!(close(zero.focus.current.x, middle.x + 200.0));
    assert!(close(zero.focus.current.y, middle.y));
    assert!(close(zero.view_height.current, fit));
    assert!(close(zero.rotation.current, start.rem_euclid(TAU)));

    let quarter = at(2.5);
    assert!(close(quarter.focus.current.x, middle.x));
    assert!(close(quarter.focus.current.y, middle.y + 200.0));
    assert!(
        close(quarter.view_height.current, fit / 2.0),
        "half the fit"
    );
    assert!(close(quarter.rotation.current, turned(90.0)));

    let half = at(5.0);
    assert!(close(half.focus.current.x, middle.x - 200.0));
    assert!(
        close(half.view_height.current, fit),
        "back to the fit in 5 s"
    );
    assert!(close(half.rotation.current, turned(180.0)));

    let whole = at(10.0);
    assert!(close(whole.focus.current.x, middle.x + 200.0));
    assert!(close(whole.focus.current.y, middle.y));
    assert!(close(whole.rotation.current, turned(360.0)));

    // Every focus is 200 from the centre, every height between half the fit
    // and the fit.
    for step in 0..100 {
        let camera = at(step as f32 * 0.37);
        let dx = camera.focus.current.x - middle.x;
        let dy = camera.focus.current.y - middle.y;
        assert!(close((dx * dx + dy * dy).sqrt(), 200.0));
        let height = camera.view_height.current;
        assert!(height >= fit / 2.0 - 1e-3 && height <= fit + 1e-3);
        assert!(camera.rotation.current >= 0.0 && camera.rotation.current < TAU);
    }
}

/// "The first 120 frames are not counted"; the median and the 95th
/// percentile of the rest.
#[test]
fn section_9_3_the_statistics_skip_the_first_120_frames() {
    assert_eq!(statistics(&[]), None);
    assert_eq!(statistics(&[1_000; FRAMES_NOT_COUNTED]), None);

    // 120 slow frames that do not count, then 1 to 100 ms in a shuffled
    // order.
    let mut samples = vec![900_000; FRAMES_NOT_COUNTED];
    samples.extend((1..=100).rev().map(|ms| ms * 1_000));
    let measured = statistics(&samples).expect("100 frames");
    assert_eq!(measured.frames, 100);
    // The lower of the two middle ones, as mech-bench takes the median.
    assert_eq!(measured.median_us, 50_000);
    // Nearest rank: the 95th of 100.
    assert_eq!(measured.p95_us, 95_000);

    let mut one = vec![0; FRAMES_NOT_COUNTED];
    one.push(7_000);
    let single = statistics(&one).expect("one frame");
    assert_eq!((single.median_us, single.p95_us), (7_000, 7_000));
}

/// It prints the window's size in pixels, the number of frames, the median
/// and the 95th percentile and the limit; status 0 if the 95th percentile
/// is within the limit, 1 if not.
#[test]
fn section_9_3_the_report_and_the_exit_status() {
    let mut samples = vec![50_000; FRAMES_NOT_COUNTED];
    samples.extend(std::iter::repeat_n(LIMIT_US, 20));
    let (text, status) = report(1920, 1080, &samples, &PhaseSums::default());
    assert_eq!(status, 0, "16.7 ms is within the limit");
    assert_eq!(
        text,
        format!(
            "bench-scene duel-2000\nwindow 1920 x 1080 pixels\nframes 20\nmedian 16.700 ms\np95 16.700 ms\nlimit 16.700 ms\n{NO_PHASE_LINES}ok\n"
        )
    );

    samples.extend(std::iter::repeat_n(LIMIT_US + 1, 2));
    let (text, status) = report(1920, 1080, &samples, &PhaseSums::default());
    assert_eq!(status, 1);
    assert!(text.contains("frames 22\n"));
    assert!(text.contains("p95 16.701 ms\n"));
    assert!(text.ends_with("over\n"));

    let (text, status) = report(800, 600, &[], &PhaseSums::default());
    assert_eq!(status, 1, "no frame counted: no percentile");
    assert!(text.contains("window 800 x 600 pixels\nframes 0\nmedian -\np95 -\n"));
}

/// Section 13.1: "the bench scene's result is also written to the
/// diagnostics file as one line", and a diagnostics line is one line
/// (section 13.2).
#[test]
fn section_13_1_the_result_for_the_diagnostics_file_is_one_line() {
    let mut samples = vec![50_000; FRAMES_NOT_COUNTED];
    samples.extend(std::iter::repeat_n(LIMIT_US, 20));
    let (text, _) = report(1920, 1080, &samples, &PhaseSums::default());
    let line = Bench::diagnostics_line(&text, "Intel(R) UHD Graphics (IntegratedGpu, Vulkan)");
    assert_eq!(
        line,
        "bench-scene duel-2000; window 1920 x 1080 pixels; frames 20; median 16.700 ms; \
         p95 16.700 ms; limit 16.700 ms; average -; phase input -; phase update -; \
         phase camera -; phase interface -; phase world -; phase interface-draw -; \
         phase present -; phase other -; view-build -; ok; \
         adapter Intel(R) UHD Graphics (IntegratedGpu, Vulkan)"
    );
    assert!(!line.chars().any(char::is_control), "{line:?}");
}

/// Nothing the report prints is left out of the line, whatever the result.
#[test]
fn section_13_1_the_line_holds_every_line_of_the_report() {
    let mut over = vec![0; FRAMES_NOT_COUNTED];
    over.extend(std::iter::repeat_n(LIMIT_US + 1, 3));
    for (width, height, samples) in [(2560, 1440, over.as_slice()), (800, 600, &[][..])] {
        let (text, _) = report(width, height, samples, &PhaseSums::default());
        let line = Bench::diagnostics_line(&text, "Some Card (DiscreteGpu, Dx12)");
        let mut rest = line.as_str();
        let mut lines = 0;
        for printed in text.lines() {
            let at = rest
                .find(printed)
                .unwrap_or_else(|| panic!("{printed:?} in {line:?}"));
            rest = &rest[at + printed.len()..];
            lines += 1;
        }
        // Seven lines of the frame times and ten of the phases.
        assert_eq!(lines, 17, "{text:?}");
        assert!(
            rest.ends_with("adapter Some Card (DiscreteGpu, Dx12)"),
            "{line:?}"
        );
        assert_eq!(line.lines().count(), 1, "{line:?}");
    }
}

/// The adapter's name comes from the graphics driver: whatever it holds,
/// the line stays one line. With no adapter to name, a dash stands for it,
/// as for a value the report does not have.
#[test]
fn section_13_1_the_adapter_cannot_break_the_line() {
    let (text, _) = report(1920, 1080, &[], &PhaseSums::default());
    let line = Bench::diagnostics_line(&text, "Odd\r\nCard\t(Other,\u{1b}[0m Gl)\n\u{85}\u{2028}");
    assert!(
        line.ends_with("; over; adapter Odd Card (Other, [0m Gl)"),
        "{line:?}"
    );
    assert!(!line.chars().any(char::is_control), "{line:?}");
    assert_eq!(line.lines().count(), 1, "{line:?}");
    assert!(!line.contains('\u{2028}'), "{line:?}");

    for none in ["", " \n\t"] {
        let line = Bench::diagnostics_line(&text, none);
        assert!(line.ends_with("; over; adapter -"), "{line:?}");
    }
}

fn small_scenario(ticks: u32) -> Scenario {
    let mut sides = [SandboxSide {
        packs: [0; UnitKind::COUNT],
        techs: [TechLevels::NONE; UnitKind::COUNT],
    }; 2];
    sides[0].packs[UnitKind::Striker as usize] = 1;
    sides[1].packs[UnitKind::Sentinel as usize] = 1;
    let setup = SandboxSetup {
        sides,
        seed: 4,
        wall_layout: WallLayoutId::NONE,
    };
    Scenario {
        name: "small",
        ticks,
        state: build_battle(&setup).1,
    }
}

fn tick_of(bench: &Bench) -> u32 {
    let view = bench.view();
    let Place::Match(in_match) = &view.place else {
        panic!("a match place");
    };
    assert_eq!(in_match.mode, PlayMode::Sandbox, "no speed control");
    let PhaseView::Battle(battle) = &in_match.phase else {
        panic!("the Battle screen");
    };
    battle.battle.tick
}

/// "at 1x for 60 s, starting it again whenever they or the battle end".
#[test]
fn section_9_3_the_scenario_runs_at_1x_and_starts_again_when_it_ends() {
    let mut bench = Bench::of(small_scenario(5), false, None);
    assert_eq!(bench.advance(0, 0).ticks, 0);
    assert_eq!(bench.advance(100, 100).ticks, 3, "1x");
    assert_eq!(tick_of(&bench), 3);
    // Two more ticks end the run of 5, and it starts again.
    assert_eq!(bench.advance(1_100, 1_000).ticks, 2);
    assert_eq!(tick_of(&bench), 0);
}

/// "runs the scenario's first 900 ticks" (A268), not `mech-bench`'s 1,800.
#[test]
fn section_9_3_the_scene_runs_the_first_900_ticks_of_its_scenario() {
    let bench = Bench::new(false, None).expect("sim builds the scene's scenario");
    assert_eq!(bench.ticks, 900);
}

/// After 60 s of frames the report comes, once.
#[test]
fn section_9_3_the_scene_ends_after_60_seconds() {
    let mut bench = Bench::of(small_scenario(900), true, None);
    bench.advance(1_000, 0);
    for frame in 0..200_u64 {
        let now_ms = 1_000 + frame * 10;
        assert_eq!(
            bench.frame_presented(now_ms, 5_000, (1920, 1080), None),
            None
        );
    }
    let (text, status) = bench
        .frame_presented(1_000 + SCENE_MS, 5_000, (1920, 1080), None)
        .expect("60 s are over");
    assert_eq!(status, 0);
    assert!(text.contains("frames 81\n"), "{text}");
    assert_eq!(
        bench.frame_presented(1_000 + SCENE_MS + 10, 5_000, (1920, 1080), None),
        None
    );
}

/// Section 9.3 (Q293): the phases stand between the limit and the verdict,
/// decide nothing, and count the frames the frame times count.
#[test]
fn section_9_3_the_result_holds_the_phases_of_the_counted_frames() {
    let spans = FrameSpans {
        phases_ns: [
            100_000, 2_000_000, 0, 1_000_000, 1_000_000, 500_000, 400_000,
        ],
        view_ns: 250,
    };
    let slow = FrameSpans {
        phases_ns: [0, 90_000_000, 0, 0, 0, 0, 0],
        view_ns: 9_000_000,
    };
    let mut bench = Bench::of(small_scenario(900), false, None);
    bench.advance(1_000, 0);
    // The first 120 frames are not counted, for the phases as well.
    for _ in 0..FRAMES_NOT_COUNTED {
        assert_eq!(
            bench.frame_presented(1_000, 90_000, (1920, 1080), Some(&slow)),
            None
        );
    }
    for _ in 0..9 {
        bench.frame_presented(1_001, 5_000, (1920, 1080), Some(&spans));
    }
    let (text, status) = bench
        .frame_presented(1_000 + SCENE_MS, 5_000, (1920, 1080), Some(&spans))
        .expect("60 s are over");
    assert_eq!(status, 0, "the phases do not judge");
    assert_eq!(
        text,
        "bench-scene duel-2000\nwindow 1920 x 1080 pixels\nframes 10\nmedian 5.000 ms\n\
         p95 5.000 ms\nlimit 16.700 ms\naverage 5.000 ms\nphase input 0.100 ms 2.0%\n\
         phase update 2.000 ms 40.0%\nphase camera 0.000 ms 0.0%\n\
         phase interface 1.000 ms 20.0%\nphase world 1.000 ms 20.0%\n\
         phase interface-draw 0.500 ms 10.0%\nphase present 0.400 ms 8.0%\n\
         phase other 0.000 ms 0.0%\nview-build 0.000250 ms\nok\n"
    );

    // The phase lines do not change the status: with no frame counted it is
    // 1 whatever the phases say, and they are printed all the same. A run
    // with no phases timed prints dashes for them.
    let (text, status) = report(1920, 1080, &[], &bench.phases);
    assert_eq!(status, 1, "no frame counted");
    assert!(text.contains("phase update 2.000 ms 40.0%\n"), "{text}");
    let mut plain = Bench::of(small_scenario(900), false, None);
    plain.advance(1_000, 0);
    let (text, _) = plain
        .frame_presented(1_000 + SCENE_MS, 5_000, (1920, 1080), None)
        .expect("60 s are over");
    assert!(
        text.contains(&format!("limit 16.700 ms\n{NO_PHASE_LINES}over\n")),
        "{text}"
    );
}

/// The real scenario exists in `sim`.
#[test]
fn section_9_3_the_bench_scene_is_duel_2000() {
    assert!(Bench::new(false, None).is_some());
}
