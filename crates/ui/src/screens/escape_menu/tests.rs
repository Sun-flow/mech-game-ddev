//! Tests of the Escape menu against SPECS.md section 10.10 (with 10.1, 11
//! and R7.21).

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use session::view::{
    BanStage, BanView, BattleView, BuildStage, BuildView, Confirmation, OnlineView, PhaseView,
    Place, PlayMode, ResultClock, ResultView, TickFraction, View,
};
use session::{Command, SurrenderBlocked};
use sim::{BattleState, RoundOutcome, RoundPlan, RoundResult};

use super::*;
use crate::Screen;
use crate::base::access::harness::{Fixture, SampleMatch, ban_phase, check_screen, press};
use crate::base::access::harness::{
    driven_harness, focused_label, shows, shows_part, stops, with_debug_tools,
};
use crate::base::context::ScreenRequest;

static NO_PLAN: RoundPlan = RoundPlan {
    packs: Vec::new(),
    techs: Vec::new(),
    levels: Vec::new(),
};

fn build_phase(stage: BuildStage, timer_left_ms: Option<u32>) -> PhaseView<'static> {
    PhaseView::Build(BuildView {
        round: 3,
        timer_left_ms,
        stage,
        plan: &NO_PLAN,
        can_undo: false,
    })
}

fn empty_battle(sample: &SampleMatch) -> BattleState {
    sim::state::create_battle(&sample.state, 1)
}

fn result_phase<'a>(
    battle: &'a BattleState,
    result: &'a RoundResult,
    clock: ResultClock,
) -> PhaseView<'a> {
    PhaseView::Result(ResultView {
        round: 3,
        attempt: 0,
        battle,
        result,
        lp: &[],
        points: None,
        confirmation: Confirmation::Verified,
        damage: None,
        clock,
    })
}

fn draw() -> RoundResult {
    RoundResult {
        outcome: RoundOutcome::Draw,
        winner_team: None,
        lp_losses: Vec::new(),
    }
}

fn with_escape(
    mut view: View<'_>,
    surrender: Result<(), SurrenderBlocked>,
    leaving_forfeits: bool,
) -> View<'_> {
    if let Place::Match(in_match) = &mut view.place {
        in_match.escape.surrender = surrender;
        in_match.escape.leaving_forfeits = leaving_forfeits;
    }
    view
}

fn status_of(view: &View<'_>) -> Option<String> {
    match &view.place {
        Place::Match(in_match) => status_line(in_match),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The status line.
// ---------------------------------------------------------------------------

/// Section 10.10: the status line online in each state the menu opens over,
/// and "Paused" against the AI and in a replay.
#[test]
fn section_10_10_the_status_line() {
    let sample = SampleMatch::new();
    let online = OnlineView::default;
    let ban_choosing = PhaseView::Ban(BanView {
        timer_left_ms: Some(12_000),
        picks: &[],
        stage: BanStage::Choosing,
    });
    assert_eq!(
        status_of(&sample.view(ban_choosing, online())).as_deref(),
        Some("Ban timer still running: 0:12")
    );
    let ban_confirmed = PhaseView::Ban(BanView {
        timer_left_ms: Some(12_000),
        picks: &[],
        stage: BanStage::Confirmed,
    });
    assert_eq!(
        status_of(&sample.view(ban_confirmed, online())).as_deref(),
        Some("Waiting for the other player")
    );
    assert_eq!(
        status_of(&sample.view(build_phase(BuildStage::Planning, Some(31_000)), online()))
            .as_deref(),
        Some("Build timer still running: 0:31")
    );
    for stage in [BuildStage::LockedIn, BuildStage::WaitingForPlans] {
        assert_eq!(
            status_of(&sample.view(build_phase(stage, Some(20_000)), online())).as_deref(),
            Some("Waiting for the other player"),
            "{stage:?}"
        );
    }
    let battle = empty_battle(&sample);
    let fighting = PhaseView::Battle(BattleView {
        round: 3,
        attempt: 0,
        battle: &battle,
        previous_positions: &[],
        tick_fraction: TickFraction {
            numerator: 0,
            denominator: 1,
        },
        speed_in_use: protocol::message::BattleSpeed::X1,
    });
    assert_eq!(
        status_of(&sample.view(fighting, online())).as_deref(),
        Some("The battle continues")
    );
    let result = draw();
    let counting = result_phase(&battle, &result, ResultClock::Running { left_ms: 2_100 });
    assert_eq!(
        status_of(&sample.view(counting, online())).as_deref(),
        Some("Next round in 0:03")
    );
    let checking = result_phase(&battle, &result, ResultClock::NotStarted);
    assert_eq!(
        status_of(&sample.view(checking, online())).as_deref(),
        Some("Waiting for the other player")
    );
    for mode in [PlayMode::AgainstAi, PlayMode::Replay] {
        let mut view = sample.view(build_phase(BuildStage::Planning, Some(31_000)), online());
        if let Place::Match(in_match) = &mut view.place {
            in_match.mode = mode;
        }
        assert_eq!(status_of(&view).as_deref(), Some("Paused"), "{mode:?}");
    }
}

// ---------------------------------------------------------------------------
// The menu.
// ---------------------------------------------------------------------------

/// R11.8: the menu passes the checks, as it opens and with each
/// confirmation open, with Surrender available and disabled.
#[test]
fn r11_8_the_menu_passes_the_checks() {
    let sample = SampleMatch::new();
    let open = sample.view(
        build_phase(BuildStage::Planning, Some(31_000)),
        OnlineView::default(),
    );
    check_screen(&open, State::default, show);
    let blocked = with_escape(
        sample.view(ban_phase(), OnlineView::default()),
        Err(SurrenderBlocked::OtherPlayerLeft),
        false,
    );
    check_screen(&blocked, State::default, show);
    for confirming in [Confirming::Surrender, Confirming::Leave] {
        check_screen(
            &open,
            || State {
                confirming: Some(confirming),
            },
            show,
        );
    }
}

/// A view of a replay (section 13.3) on its Result screen, with the escape
/// options `game` gives a replay: leaving costs nothing.
fn replay_view(sample: &SampleMatch) -> (BattleState, RoundResult) {
    (empty_battle(sample), draw())
}

fn as_replay(mut view: View<'_>) -> View<'_> {
    if let Place::Match(in_match) = &mut view.place {
        in_match.mode = PlayMode::Replay;
    }
    with_escape(view, Ok(()), false)
}

/// R11.8: the menu over a replay passes the checks.
#[test]
fn r11_8_the_menu_over_a_replay_passes_the_checks() {
    let sample = SampleMatch::new();
    let (battle, result) = replay_view(&sample);
    let view = as_replay(sample.view(
        result_phase(&battle, &result, ResultClock::Running { left_ms: 4_000 }),
        OnlineView::default(),
    ));
    check_screen(&view, State::default, show);
}

/// Section 13.3: "The escape menu offers Resume, Settings and "Leave
/// replay"", with no Surrender, and its status line reads "Paused" (section
/// 10.10). Leaving a replay costs nothing, so "Leave replay" asks no
/// question (R32-a): it sends the leave at once, which `game` takes as the
/// end of the replay and the way back to the main menu.
#[test]
fn section_13_3_the_menu_in_a_replay() {
    let sample = SampleMatch::new();
    let (battle, result) = replay_view(&sample);
    let view = as_replay(sample.view(
        result_phase(&battle, &result, ResultClock::Running { left_ms: 4_000 }),
        OnlineView::default(),
    ));
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Resume"));
    assert!(shows(&harness, "Paused"));
    assert!(!shows(&harness, "Surrender"));
    assert!(!shows(&harness, "Leave match"));
    assert_eq!(
        stops(&mut harness),
        [
            "Resume",
            "Settings",
            "Send feedback",
            "Leave replay",
            "Units"
        ]
    );
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Leave replay"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().state.commands, [Command::Leave]);
    assert_eq!(harness.state().state.state.confirming, None);
    assert!(!shows(&harness, "Leave the match?"));
    assert!(!shows(&harness, "Cancel"));
}

/// Section 10.10: Resume, Settings, Surrender, Leave match and the status
/// line, with focus on Resume (the first control, section 10.1); it is a
/// menu (W6).
#[test]
fn section_10_10_the_contents() {
    let sample = SampleMatch::new();
    let view = sample.view(
        build_phase(BuildStage::Planning, Some(31_000)),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Resume"));
    assert!(shows(&harness, "Menu"));
    assert!(shows(&harness, "Build timer still running: 0:31"));
    assert!(harness.state().state.menu_open);
    assert_eq!(
        stops(&mut harness),
        [
            "Resume",
            "Settings",
            "Send feedback",
            "Surrender",
            "Leave match",
            "Units",
        ]
    );
}

/// Section 10.10: Resume returns to the screen underneath; Settings opens
/// Settings.
#[test]
fn section_10_10_resume_settings_and_send_feedback() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        harness.state().state.screens,
        [
            ScreenRequest::Close,
            ScreenRequest::Open(Screen::Settings),
            ScreenRequest::Open(Screen::Feedback),
        ]
    );
    assert!(harness.state().state.commands.is_empty());

    // Section 13.3: also over a replay.
    let (battle, result) = replay_view(&sample);
    let view = as_replay(sample.view(
        result_phase(&battle, &result, ResultClock::Running { left_ms: 4_000 }),
        OnlineView::default(),
    ));
    let mut harness = driven_harness(&view, Fixture::default(), show);
    harness.get_by_label("Send feedback").click();
    harness.run_ok();
    assert_eq!(
        harness.state().state.screens,
        [ScreenRequest::Open(Screen::Feedback)]
    );
}

/// Section 10.10, Confirming: Surrender asks "Surrender? You will lose this
/// match." with focus on Cancel; Cancel sends nothing; the action sends the
/// surrender (UN13).
#[test]
fn section_10_10_surrender_after_confirming() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    // By mouse: the question opens with focus on Cancel.
    harness.get_by_label("Surrender").click();
    harness.run_ok();
    assert!(shows(&harness, "Surrender? You will lose this match."));
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(!shows(&harness, "Surrender? You will lose this match."));
    assert!(harness.state().state.commands.is_empty());

    // By keyboard: Cancel gives focus back to Surrender (R11.6).
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Surrender"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(harness.state().state.commands.is_empty());
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Surrender"),
        "back on the opener"
    );

    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Surrender"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().state.commands, [Command::Surrender]);
    assert_eq!(harness.state().state.state.confirming, None);
}

/// Section 10.10: Leave match asks "Leave? You will lose this match." where
/// leaving costs the match, else "Leave the match?" (R7.21); confirmed, it
/// leaves.
#[test]
fn section_10_10_leave_after_confirming() {
    let sample = SampleMatch::new();
    for (forfeits, question) in [
        (true, "Leave? You will lose this match."),
        (false, "Leave the match?"),
    ] {
        let view = with_escape(
            sample.view(ban_phase(), OnlineView::default()),
            Ok(()),
            forfeits,
        );
        let mut harness = driven_harness(&view, Fixture::default(), show);
        harness.get_by_label("Leave match").click();
        harness.run_ok();
        assert!(shows(&harness, question), "{question}");
        press(&mut harness, Modifiers::NONE, Key::Tab);
        press(&mut harness, Modifiers::NONE, Key::Enter);
        assert_eq!(harness.state().state.commands, [Command::Leave]);
    }
}

/// Section 10.10 and R7.21 (Q203, Q204): on the Result screen Surrender is
/// disabled with the note "Not available on the Result screen", or, with
/// the debug tools on, "The round is being confirmed"; once the other
/// player of a duel has gone, with "The other player has left".
#[test]
fn r7_21_surrender_disabled_with_its_note() {
    let sample = SampleMatch::new();
    for (blocked, debug_tools, note) in [
        (
            SurrenderBlocked::RoundBeingConfirmed,
            false,
            "Not available on the Result screen",
        ),
        (
            SurrenderBlocked::RoundBeingConfirmed,
            true,
            "The round is being confirmed",
        ),
        (
            SurrenderBlocked::OtherPlayerLeft,
            false,
            "The other player has left",
        ),
        (
            SurrenderBlocked::OtherPlayerLeft,
            true,
            "The other player has left",
        ),
    ] {
        let view = with_escape(
            sample.view(ban_phase(), OnlineView::default()),
            Err(blocked),
            false,
        );
        let fixture = if debug_tools {
            with_debug_tools(Fixture::default())
        } else {
            Fixture::default()
        };
        let mut harness = driven_harness(&view, fixture, show);
        assert!(shows(&harness, note), "{note}");
        if !debug_tools {
            assert!(!shows_part(&harness, "confirmed"), "Q203");
        }
        assert_eq!(
            stops(&mut harness),
            [
                "Resume",
                "Settings",
                "Send feedback",
                "Leave match",
                "Units"
            ]
        );
        harness.get_by_label("Surrender").click();
        harness.run_ok();
        assert!(!shows(&harness, "Surrender? You will lose this match."));
    }
}

/// Section 10.10 and W6: Escape in a confirmation cancels it and is taken
/// there; it does not also close the menu.
#[test]
fn section_10_10_escape_cancels_the_confirmation_only() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = crate::base::access::harness::screen_harness(
        &view,
        Fixture::default(),
        100,
        crate::base::scale::SMALLEST_WINDOW,
        (
            State {
                confirming: Some(Confirming::Leave),
            },
            false,
        ),
        |context: &mut crate::base::context::ScreenContext<'_, '_>,
         (state, free): &mut (State, bool)| {
            show(context, state);
            *free |= crate::base::focus::escape_pressed(context.egui);
        },
    );
    harness.run_ok();
    assert!(shows(&harness, "Leave? You will lose this match."));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(harness.state().state.0.confirming, None);
    assert!(
        !harness.state().state.1,
        "the press was taken by the dialog"
    );
    assert!(harness.state().requests.is_empty());
}

/// Through the router: Escape on the Ban screen opens the menu with focus on
/// Resume, and Escape again closes it (sections 10.1 and 10.10).
#[test]
fn section_10_10_through_the_router() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let fixture = Fixture::default();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(crate::base::scale::window_in_points(
            crate::base::scale::SMALLEST_WINDOW,
            100,
        ))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, interface: &mut crate::Ui| {
                let input = crate::frame::UiInput {
                    view: &view,
                    settings: &fixture.settings,
                    camera: &fixture.camera,
                    actions: &[],
                    events: &[],
                    now_ms: 0,
                    app: &fixture.app,
                };
                let _ = interface.frame_in(ui, &input);
            },
            crate::Ui::new(),
        );
    harness.run_ok();
    assert!(!shows(&harness, "Resume"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.run_ok();
    assert!(shows(&harness, "Resume"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Resume"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.run_ok();
    assert!(!shows(&harness, "Resume"));
}
