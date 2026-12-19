//! SPECS.md section 13.7, the Sandbox screen: what its controls ask of
//! `game`.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use session::view::{BattleView, OnlineView, PhaseView, Place, PlayMode, TickFraction, View};
use sim::state::tech_levels;
use sim::{Tech, TechLevels, UnitKind, WallLayoutId};

use super::{State, parse_seed, setup, show};
use crate::base::access::harness::{Driven, drive};
use crate::base::access::harness::{Fixture, SampleMatch, Shown, menu_view, press, screen_harness};
use crate::base::context::ScreenRequest;
use crate::debug::{DebugRequest, SandboxRequest, SandboxSetup, SandboxSide, SandboxSpeed};
use crate::frame::AppRequest;
use crate::screens::battle::tests::sample_battle;

type Sandbox<'a> = Harness<'a, Shown<Driven<State>>>;

/// The screen in a window of 1,600 by 900, keeping every request its
/// frames make.
fn harness_with<'a>(view: &'a View<'a>, state: State) -> Sandbox<'a> {
    let driven = Driven {
        state,
        ..Driven::default()
    };
    let mut harness = screen_harness(
        view,
        Fixture::default(),
        100,
        egui::vec2(1600.0, 900.0),
        driven,
        drive(show),
    );
    harness.run_ok();
    harness
}

fn click(harness: &mut Sandbox<'_>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_ok();
}

/// The sandbox's requests since the last call, in order.
fn asked(harness: &mut Sandbox<'_>) -> Vec<SandboxRequest> {
    std::mem::take(&mut harness.state_mut().state.requests)
        .into_iter()
        .map(|request| match request {
            AppRequest::Debug(DebugRequest::Sandbox(request)) => request,
            other => panic!("not a sandbox request: {other:?}"),
        })
        .collect()
}

/// The screen requests so far.
fn screens(harness: &Sandbox<'_>) -> Vec<ScreenRequest> {
    harness.state().state.screens.clone()
}

fn empty_side() -> SandboxSide {
    SandboxSide {
        packs: [0; UnitKind::COUNT],
        techs: [TechLevels::NONE; UnitKind::COUNT],
    }
}

#[test]
fn section_13_7_the_seed_field_takes_a_whole_number() {
    assert_eq!(parse_seed("1"), Some(1));
    assert_eq!(parse_seed(" 42 "), Some(42));
    assert_eq!(parse_seed("0"), Some(0));
    assert_eq!(parse_seed("18446744073709551615"), Some(u64::MAX));
    assert_eq!(parse_seed("18446744073709551616"), None);
    assert_eq!(parse_seed(""), None);
    assert_eq!(parse_seed("-1"), None);
    assert_eq!(parse_seed("seven"), None);
}

/// Run is given both sides, each count at most 10, the seed and the wall
/// layout.
#[test]
fn section_13_7_run_carries_the_setup() {
    let mut state = State::default();
    state.sides[0].packs[UnitKind::Striker as usize] = 3;
    state.sides[1].packs[UnitKind::Chaff as usize] = 25;
    state.sides[1].techs[UnitKind::Chaff as usize] =
        tech_levels(&[Tech::RangeBoost, Tech::SplashBoost]);
    state.seed = "77".to_string();
    state.wall_layout = 4;
    let view = menu_view();
    let mut harness = harness_with(&view, state);
    click(&mut harness, "Run");

    let mut side_0 = empty_side();
    side_0.packs[UnitKind::Striker as usize] = 3;
    let mut side_1 = empty_side();
    side_1.packs[UnitKind::Chaff as usize] = 10;
    side_1.techs[UnitKind::Chaff as usize] = tech_levels(&[Tech::RangeBoost, Tech::SplashBoost]);
    assert_eq!(
        asked(&mut harness),
        [SandboxRequest::Run(Box::new(SandboxSetup {
            sides: [side_0, side_1],
            seed: 77,
            wall_layout: WallLayoutId(4),
        }))]
    );
    assert_eq!(
        setup(&State::default(), 1),
        SandboxSetup {
            sides: [empty_side(), empty_side()],
            seed: 1,
            wall_layout: WallLayoutId::NONE,
        }
    );
}

/// Pause, Step and Reset ask for themselves; Back asks for Back and closes
/// the screen, as Escape does.
#[test]
fn section_13_7_pause_step_reset_and_back() {
    let view = menu_view();
    let mut harness = harness_with(&view, State::default());
    click(&mut harness, "Pause");
    assert_eq!(asked(&mut harness), [SandboxRequest::Pause]);
    click(&mut harness, "Step");
    assert_eq!(asked(&mut harness), [SandboxRequest::Step]);
    click(&mut harness, "Reset");
    assert_eq!(asked(&mut harness), [SandboxRequest::Reset]);
    assert!(screens(&harness).is_empty());
    click(&mut harness, "Back");
    assert_eq!(asked(&mut harness), [SandboxRequest::Back]);
    assert_eq!(screens(&harness), [ScreenRequest::Close]);

    let mut harness = harness_with(&view, State::default());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(asked(&mut harness), [SandboxRequest::Back]);
    assert_eq!(screens(&harness), [ScreenRequest::Close]);
}

/// The speed choice of 1x, 2x, 4x, 8x and 16x acts at once.
#[test]
fn section_13_7_the_speed_choice() {
    let view = menu_view();
    let mut harness = harness_with(&view, State::default());
    for (label, speed) in [
        ("16x", SandboxSpeed::X16),
        ("2x", SandboxSpeed::X2),
        ("8x", SandboxSpeed::X8),
        ("4x", SandboxSpeed::X4),
        ("1x", SandboxSpeed::X1),
    ] {
        harness.get_by_label(label).click();
        harness.run_ok();
        assert_eq!(asked(&mut harness), [SandboxRequest::SetSpeed(speed)]);
    }
}

/// Run needs a seed that is a whole number.
#[test]
fn section_13_7_run_needs_a_whole_number_as_seed() {
    let state = State {
        seed: "abc".to_string(),
        ..State::default()
    };
    let view = menu_view();
    let harness = harness_with(&view, state);
    let run = harness.get_by_role_and_label(Role::Button, "Run");
    assert!(run.accesskit_node().is_disabled());
    assert!(
        harness
            .query_by_label("The seed is a whole number from 0 to 18446744073709551615.")
            .is_some()
    );
}

/// Every control is reached by Tab (section 13.7: "work by keyboard"), and
/// the first is Run.
#[test]
fn section_13_7_the_controls_work_by_keyboard() {
    let view = menu_view();
    let mut harness = harness_with(&view, State::default());
    assert_eq!(
        crate::base::access::harness::focused_stop(&harness).map(|stop| stop.label),
        Some("Run".to_string())
    );
    let mut seen = Vec::new();
    for _ in 0..12 {
        press(&mut harness, Modifiers::NONE, Key::Tab);
        if let Some(stop) = crate::base::access::harness::focused_stop(&harness) {
            seen.push(stop.label);
        }
    }
    for label in ["Pause", "Step", "Reset", "Back", "16x", "Seed:"] {
        assert!(seen.iter().any(|stop| stop == label), "{label} in {seen:?}");
    }
    // Enter on a focused button presses it.
    let mut harness = harness_with(&view, State::default());
    for _ in 0..12 {
        if crate::base::access::harness::focused_stop(&harness)
            .is_some_and(|stop| stop.label == "Step")
        {
            break;
        }
        press(&mut harness, Modifiers::NONE, Key::Tab);
    }
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(asked(&mut harness), [SandboxRequest::Step]);
}

/// Once Run has made a battle, the rest of the screen is the Battle
/// screen's view of it, without the speed control of a match.
#[test]
fn section_13_7_the_battle_is_shown_on_the_battle_screens_view() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut view = sample.view(
        PhaseView::Battle(BattleView {
            round: 1,
            attempt: 0,
            battle: &battle,
            previous_positions: &[],
            tick_fraction: TickFraction {
                numerator: 0,
                denominator: 1,
            },
            speed_in_use: protocol::message::BattleSpeed::X1,
        }),
        OnlineView::default(),
    );
    if let Place::Match(in_match) = &mut view.place {
        in_match.mode = PlayMode::Sandbox;
    }
    let harness = harness_with(&view, State::default());
    let arena = harness.state().state.arena_view;
    assert!(arena.width > 0.0 && arena.height > 0.0, "{arena:?}");
    assert!(arena.x >= 300.0, "beside the docked controls: {arena:?}");
    assert!(
        harness
            .query_by_label("Set up both sides and press Run.")
            .is_none()
    );

    let menu = menu_view();
    let harness = harness_with(&menu, State::default());
    assert!(
        harness
            .query_by_label("Set up both sides and press Run.")
            .is_some()
    );
}
