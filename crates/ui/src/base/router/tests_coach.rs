//! Package 61's tests of the tutorial's coach through the router (SPECS.md
//! section 10.17; UI26): the panel on the Build, Battle and Round result
//! screens, "Leave the tutorial?", what is open over the screen, and Game
//! over. The Build screen's own steps are tested beside that screen. The
//! module is a child of `tests.rs` and uses its driver and helpers.

use protocol::event::LpChange;
use protocol::message::BattleSpeed;
use session::view::{BuildStage, BuildView, Confirmation, ResultClock, ResultView};

use super::*;
use crate::base::access::harness::{shows, tab_cycle};
use crate::base::pieces::coach::{self as the_coach, Coach};
use crate::frame::AppRequest;

/// The match ID of the sample match's view.
const MATCH: protocol::MatchId = protocol::MatchId([7; 16]);

static NO_PLAN: sim::RoundPlan = sim::RoundPlan {
    packs: Vec::new(),
    techs: Vec::new(),
    levels: Vec::new(),
};

fn build_phase(round: u32, stage: BuildStage) -> PhaseView<'static> {
    PhaseView::Build(BuildView {
        round,
        timer_left_ms: None,
        stage,
        plan: &NO_PLAN,
        can_undo: false,
    })
}

/// Round 1's battle, at its first tick.
fn battle_phase(battle: &sim::BattleState) -> PhaseView<'_> {
    PhaseView::Battle(session::view::BattleView {
        round: 1,
        attempt: 0,
        battle,
        previous_positions: &[],
        tick_fraction: session::view::TickFraction {
            numerator: 0,
            denominator: 1,
        },
        speed_in_use: BattleSpeed::X1,
    })
}

/// The tutorial's match in `phase`, against the AI, with the coach at step
/// `step`, from 1.
fn tutored<'a>(
    sample: &'a SampleMatch,
    phase: PhaseView<'a>,
    step: usize,
) -> Harness<'a, Driver<'a>> {
    tutored_view(against_ai(sample, phase), step)
}

fn tutored_view(view: View<'_>, step: usize) -> Harness<'_, Driver<'_>> {
    let mut driver = Driver::new(view);
    driver.fixture.app.tutorial = true;
    driver.ui.coach = Coach::at_step(MATCH, step - 1);
    let mut harness = harness(driver);
    harness.run_ok();
    harness
}

fn against_ai<'a>(sample: &'a SampleMatch, phase: PhaseView<'a>) -> View<'a> {
    let mut view = sample.view(phase, OnlineView::default());
    set_mode(&mut view, PlayMode::AgainstAi);
    view
}

/// Every player of `view`'s match but the local one asks for a rematch.
fn ask_for_a_rematch(view: &mut View<'_>) {
    if let Place::Match(in_match) = &mut view.place {
        let local = in_match.local_slot;
        for player in &mut in_match.players {
            player.wants_rematch = player.slot != local;
        }
    }
}

/// The number of the step whose panel shows, from 1.
fn step_shown(harness: &Harness<'_, Driver<'_>>) -> Option<usize> {
    (1..=the_coach::STEPS).find(|step| shows(harness, &format!("Tutorial · step {step} of 12")))
}

fn stop_labels(harness: &mut Harness<'_, Driver<'_>>) -> Vec<String> {
    tab_cycle(harness)
        .expect("a sound Tab cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect()
}

fn requests(harness: &Harness<'_, Driver<'_>>) -> Vec<AppRequest> {
    harness
        .state()
        .outputs
        .iter()
        .flat_map(|out| out.requests.iter().cloned())
        .collect()
}

fn pass_ms(harness: &mut Harness<'_, Driver<'_>>, ms: u64) {
    harness.state_mut().fixture.now_ms += ms;
    harness.step();
}

fn leaves(harness: &Harness<'_, Driver<'_>>) -> usize {
    commands(harness)
        .iter()
        .filter(|command| **command == Command::Leave)
        .count()
}

// ---------------------------------------------------------------------------
// Whose match it is.
// ---------------------------------------------------------------------------

/// The coach shows in the match `game` started as the tutorial, and in no
/// other: not in a match against the AI that is not the tutorial, and not
/// in a replay of the tutorial's match file.
#[test]
fn section_10_17_the_coach_belongs_to_the_tutorials_match() {
    let sample = SampleMatch::new();
    let build = || build_phase(1, BuildStage::Planning);
    let harness = tutored(&sample, build(), 1);
    assert_eq!(top(&harness), Some(Screen::Build));
    assert_eq!(step_shown(&harness), Some(1));

    for mode in [PlayMode::AgainstAi, PlayMode::Replay] {
        let mut view = sample.view(build(), OnlineView::default());
        set_mode(&mut view, mode);
        let mut harness = self::harness(Driver::new(view));
        harness.run_ok();
        assert_eq!(step_shown(&harness), None, "{mode:?}");
        assert!(!shows(&harness, "Leave tutorial"), "{mode:?}");
    }
}

/// A new run of the tutorial starts at step 1: the coach's state is of
/// one run, and is dropped when the match is left.
#[test]
fn section_10_17_leaving_the_match_forgets_the_step() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, build_phase(3, BuildStage::Planning), 5);
    assert_eq!(step_shown(&harness), Some(5));
    harness.state_mut().view = menu_view();
    harness.state_mut().fixture.app.tutorial = false;
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::MainMenu));
    harness.state_mut().view = against_ai(&sample, build_phase(1, BuildStage::Planning));
    harness.state_mut().fixture.app.tutorial = true;
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(1));
}

/// "A step waits for its screen": a step of round 2 does not show in
/// round 1, and a Build step does not show on another screen.
#[test]
fn section_10_17_a_step_waits_for_its_round_and_its_screen() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, build_phase(1, BuildStage::Planning), 9);
    assert_eq!(step_shown(&harness), None, "step 9 is from round 2");
    assert!(the_coach::marks(&harness.ctx).is_empty());
    harness.state_mut().view = against_ai(&sample, build_phase(2, BuildStage::Planning));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(9));

    let mut harness = tutored(&sample, build_phase(2, BuildStage::Planning), 11);
    assert_eq!(step_shown(&harness), None, "step 11 is from round 3");
    harness.state_mut().view = against_ai(&sample, build_phase(3, BuildStage::Planning));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(11));
}

// ---------------------------------------------------------------------------
// "Leave tutorial".
// ---------------------------------------------------------------------------

/// ""Leave tutorial" asks "Leave the tutorial?" with Leave and "Keep
/// playing", and leads to the main menu": focus starts on "Keep playing",
/// which Escape answers without opening the escape menu; Leave sends the
/// command that leaves the match.
#[test]
fn section_10_17_leave_tutorial_asks_first() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, build_phase(1, BuildStage::Planning), 2);
    assert!(!the_coach::marks(&harness.ctx).is_empty());
    click(&mut harness, "Leave tutorial");
    assert!(shows(&harness, "Leave the tutorial?"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Keep playing"));
    assert!(last(&harness).menu_open, "no action reaches the game");
    assert!(
        the_coach::marks(&harness.ctx).is_empty(),
        "no highlight under a dialog"
    );
    assert_eq!(step_shown(&harness), Some(2), "the panel stays under it");

    key(&mut harness, Key::Escape);
    assert!(!shows(&harness, "Leave the tutorial?"));
    assert_eq!(top(&harness), Some(Screen::Build), "no escape menu");
    assert_eq!(leaves(&harness), 0);
    assert_eq!(step_shown(&harness), Some(2));

    click(&mut harness, "Leave tutorial");
    click(&mut harness, "Keep playing");
    assert!(!shows(&harness, "Leave the tutorial?"));
    assert_eq!(leaves(&harness), 0);

    click(&mut harness, "Leave tutorial");
    click(&mut harness, "Leave");
    assert_eq!(leaves(&harness), 1);
    assert!(!shows(&harness, "Leave the tutorial?"));
}

/// "While the question is asked the match is paused, as it is under the
/// escape menu against the AI; "Keep playing" resumes it" (P61.14): the
/// command the escape menu sends, one time as the question opens and one
/// time as it goes, by the button or by Escape; Leave leaves and resumes
/// nothing.
#[test]
fn section_10_17_leave_tutorial_pauses_while_it_asks() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let pauses = |harness: &Harness<'_, Driver<'_>>| -> Vec<bool> {
        commands(harness)
            .iter()
            .filter_map(|command| match command {
                Command::SetPaused(paused) => Some(*paused),
                _ => None,
            })
            .collect()
    };
    let mut harness = tutored(&sample, battle_phase(&battle), 7);
    assert!(pauses(&harness).is_empty());
    click(&mut harness, "Leave tutorial");
    assert!(shows(&harness, "Leave the tutorial?"));
    harness.run_ok();
    assert_eq!(pauses(&harness), [true]);
    // The step's ten seconds do not run under the question.
    pass_ms(&mut harness, 0);
    pass_ms(&mut harness, 20_000);
    assert_eq!(step_shown(&harness), Some(7));

    click(&mut harness, "Keep playing");
    harness.run_ok();
    assert_eq!(pauses(&harness), [true, false]);

    click(&mut harness, "Leave tutorial");
    key(&mut harness, Key::Escape);
    harness.run_ok();
    assert_eq!(pauses(&harness), [true, false, true, false]);

    click(&mut harness, "Leave tutorial");
    click(&mut harness, "Leave");
    harness.run_ok();
    assert_eq!(pauses(&harness), [true, false, true, false, true]);
    assert_eq!(leaves(&harness), 1);
}

/// Under the escape menu the panel is drawn but is no stop, and no
/// highlight is drawn (P61.8).
#[test]
fn section_10_17_under_the_escape_menu_the_coach_is_quiet() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, build_phase(1, BuildStage::Planning), 2);
    ask(&mut harness, ScreenRequest::Open(Screen::EscapeMenu));
    assert_eq!(top(&harness), Some(Screen::EscapeMenu));
    assert_eq!(step_shown(&harness), Some(2));
    assert!(the_coach::marks(&harness.ctx).is_empty());
    let stops = stop_labels(&mut harness);
    assert!(
        !stops
            .iter()
            .any(|stop| stop == "Skip step" || stop == "Leave tutorial"),
        "{stops:?}"
    );
}

// ---------------------------------------------------------------------------
// Focus when the panel goes away (section 10.1, "Focus"; A155).
// ---------------------------------------------------------------------------

/// Presses Tab until focus is on the control named `label`.
fn tab_to(harness: &mut Harness<'_, Driver<'_>>, label: &str) {
    for _ in 0..60 {
        if focused_label(harness).as_deref() == Some(label) {
            return;
        }
        key(harness, Key::Tab);
    }
    panic!("Tab never reached `{label}`");
}

/// The Round result of round 1, a draw, with Continue to press.
fn result_phase<'a>(
    battle: &'a sim::BattleState,
    result: &'a sim::RoundResult,
    lp: &'a [LpChange],
) -> PhaseView<'a> {
    PhaseView::Result(ResultView {
        round: 1,
        attempt: 0,
        battle,
        result,
        lp,
        points: None,
        confirmation: Confirmation::Verified,
        damage: None,
        spent: &[],
        clock: ResultClock::Running { left_ms: 2_100 },
    })
}

static DRAW: sim::RoundResult = sim::RoundResult {
    outcome: sim::RoundOutcome::Draw,
    winner_team: None,
    lp_losses: Vec::new(),
};

static NO_CHANGE: [LpChange; 2] = [
    LpChange {
        player: Slot(0),
        before: 2602,
        after: 2602,
    },
    LpChange {
        player: Slot(1),
        before: 2868,
        after: 2868,
    },
];

/// "When the panel goes away while one of its buttons has focus ... focus
/// is not left on nothing: on the Build screen it goes to the field":
/// after "Next" on step 12, and after "Skip step" on step 6, after which
/// the coach waits for the battle. A "Skip step" that leads to a step of
/// the same screen leaves focus on the button.
#[test]
fn section_10_17_focus_goes_to_the_field_when_the_panel_goes() {
    let sample = SampleMatch::new();
    for (step, button) in [(12, "Next"), (6, "Skip step")] {
        let mut harness = tutored(&sample, build_phase(3, BuildStage::Planning), step);
        assert_eq!(step_shown(&harness), Some(step));
        tab_to(&mut harness, button);
        key(&mut harness, Key::Enter);
        harness.run_ok();
        assert_eq!(step_shown(&harness), None, "step {step}");
        assert_eq!(
            focused_label(&harness).as_deref(),
            Some("Field"),
            "step {step}"
        );
    }

    let mut harness = tutored(&sample, build_phase(3, BuildStage::Planning), 2);
    tab_to(&mut harness, "Skip step");
    key(&mut harness, Key::Enter);
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(3));
    assert_eq!(focused_label(&harness).as_deref(), Some("Skip step"));
}

/// On the Battle screen focus goes to the speed control, on the button of
/// the player's own choice, and on the Round result to Continue (P61.13).
#[test]
fn section_10_17_focus_goes_to_the_speed_control_and_to_continue() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);

    let mut harness = tutored(&sample, battle_phase(&battle), 7);
    assert_eq!(focused_label(&harness), None, "the Battle screen's start");
    tab_to(&mut harness, "Skip step");
    key(&mut harness, Key::Enter);
    harness.run_ok();
    assert_eq!(step_shown(&harness), None, "step 8 waits for the result");
    assert_eq!(focused_label(&harness).as_deref(), Some("1x"));

    let ended = result_phase(&battle, &DRAW, &NO_CHANGE);
    let mut harness = tutored(&sample, ended, 8);
    assert_eq!(step_shown(&harness), Some(8));
    tab_to(&mut harness, "Skip step");
    key(&mut harness, Key::Enter);
    harness.run_ok();
    assert_eq!(step_shown(&harness), None, "step 9 waits for round 2");
    assert_eq!(focused_label(&harness).as_deref(), Some("Continue"));
}

// ---------------------------------------------------------------------------
// The Battle and Round result screens.
// ---------------------------------------------------------------------------

/// Step 7 shows on the Battle screen, with no highlight, as its last
/// stop; it ends after it has shown for 10 seconds.
#[test]
fn section_10_17_step_7_shows_on_the_battle_for_ten_seconds() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let phase = battle_phase(&battle);
    // Reached at Lock in, on the Build screen: it waits there.
    let mut harness = tutored(&sample, build_phase(1, BuildStage::LockedIn), 7);
    assert_eq!(step_shown(&harness), None);
    harness.state_mut().view = against_ai(&sample, phase);
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Battle));
    assert_eq!(step_shown(&harness), Some(7));
    assert!(shows(
        &harness,
        "The battle runs by itself. Drag with the right button to pan, and use the wheel to zoom."
    ));
    assert!(the_coach::marks(&harness.ctx).is_empty(), "no highlight");
    let panel = the_coach::panel_rect(&harness.ctx).expect("the panel");
    let arena = last(&harness).arena_view;
    assert_eq!(
        (panel.left() - arena.x, panel.top() - arena.y),
        (10.0, 10.0)
    );
    let stops = stop_labels(&mut harness);
    assert_eq!(
        stops.last().map(String::as_str),
        Some("Skip step"),
        "{stops:?}"
    );

    pass_ms(&mut harness, 0);
    pass_ms(&mut harness, 9_900);
    assert_eq!(step_shown(&harness), Some(7), "9.9 seconds");
    pass_ms(&mut harness, 200);
    harness.run_ok();
    assert_eq!(step_shown(&harness), None, "step 8 waits for the result");
    assert_eq!(harness.state().ui.coach.step(), 7);
}

/// Step 7 ends with the battle, and step 8 shows on the Round result with
/// its highlight on the players' life point lines, as the last stop; it
/// ends when the Round result closes, and step 9 shows in round 2.
#[test]
fn section_10_17_steps_7_to_9_follow_the_screens() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let fighting = battle_phase(&battle);
    let ended = result_phase(&battle, &DRAW, &NO_CHANGE);

    let mut harness = tutored(&sample, fighting, 7);
    assert_eq!(step_shown(&harness), Some(7));
    harness.state_mut().view = against_ai(&sample, ended);
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::RoundResult));
    assert_eq!(step_shown(&harness), Some(8), "the battle ended");
    let marks = the_coach::marks(&harness.ctx);
    assert_eq!(marks.len(), 1, "{marks:?}");
    for name in ["Kestrel", "Halcyon"] {
        let named = harness
            .query_all_by_label(name)
            .any(|node| marks[0].contains_rect(node.rect()));
        assert!(named, "{name}'s line is in the highlight {marks:?}");
    }
    let stops = stop_labels(&mut harness);
    assert_eq!(
        stops.last().map(String::as_str),
        Some("Skip step"),
        "{stops:?}"
    );
    assert!(stops.contains(&"Continue".to_string()));

    // Continue leads to the next build phase.
    harness.state_mut().view = against_ai(&sample, build_phase(2, BuildStage::Planning));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Build));
    assert_eq!(step_shown(&harness), Some(9), "the Round result closed");
}

/// Against the AI Lock in leads straight to the battle: the Build screen
/// never shows a locked plan. Steps 6 and 11, which end at Lock in, then
/// end with their build phase, as the Battle screen takes its place.
#[test]
fn section_10_17_lock_in_against_the_ai_ends_steps_6_and_11() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);

    let mut harness = tutored(&sample, build_phase(1, BuildStage::Planning), 6);
    assert_eq!(step_shown(&harness), Some(6));
    harness.state_mut().view = against_ai(&sample, battle_phase(&battle));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Battle));
    assert_eq!(step_shown(&harness), Some(7), "step 6 ended with Lock in");
    assert_eq!(requests(&harness), []);

    let mut harness = tutored(&sample, build_phase(3, BuildStage::Planning), 11);
    assert_eq!(step_shown(&harness), Some(11));
    harness.state_mut().view = against_ai(&sample, battle_phase(&battle));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Battle));
    assert_eq!(step_shown(&harness), None, "step 12 is the Build screen's");
    assert_eq!(harness.state().ui.coach.step(), 11);
}

/// Step 3 ends with the build phase it showed in (P61.12): packs of
/// earlier rounds cannot be moved, so in the next round it could have
/// nothing to drag. The next build phase starts at step 4; a step 3 that
/// has not shown yet still waits.
#[test]
fn section_10_17_step_3_ends_with_its_build_phase() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let mut harness = tutored(&sample, build_phase(1, BuildStage::Planning), 3);
    assert_eq!(step_shown(&harness), Some(3));
    harness.state_mut().view = against_ai(&sample, battle_phase(&battle));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Battle));
    assert_eq!(step_shown(&harness), None, "step 4 waits for its screen");
    assert_eq!(harness.state().ui.coach.step(), 3);
    harness.state_mut().view = against_ai(&sample, build_phase(2, BuildStage::Planning));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(4));

    // Step 4 does not end so: it shows again in the next build phase.
    harness.state_mut().view = against_ai(&sample, battle_phase(&battle));
    harness.run_ok();
    assert_eq!(harness.state().ui.coach.step(), 3);
    harness.state_mut().view = against_ai(&sample, build_phase(3, BuildStage::Planning));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(4));

    // Reached on the Battle screen, step 3 has not shown: it waits.
    let mut harness = tutored(&sample, battle_phase(&battle), 3);
    assert_eq!(step_shown(&harness), None);
    harness.state_mut().view = against_ai(&sample, build_phase(2, BuildStage::Planning));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(3));
}

/// "The setting": `tutorial_seen` is set "when step 12 is reached",
/// whatever screen shows. Step 11 ends with Lock in, so step 12 is reached
/// as the battle starts: `game` is told then, one time, and a match that
/// ends in that battle says "Tutorial complete" with the setting set.
#[test]
fn section_10_17_step_12_reached_in_a_battle_sets_the_setting() {
    let sample = SampleMatch::new();
    let battle = sim::state::create_battle(&sample.state, 7);
    let mut harness = tutored(&sample, build_phase(3, BuildStage::Planning), 11);
    assert_eq!(requests(&harness), []);
    harness.state_mut().view = against_ai(&sample, battle_phase(&battle));
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::Battle));
    assert_eq!(requests(&harness), [AppRequest::TutorialSeen]);
    assert!(the_coach::complete(&harness.ctx));

    harness.state_mut().view = against_ai(&sample, game_over_phase());
    harness.run_ok();
    assert_eq!(top(&harness), Some(Screen::GameOver));
    assert!(shows(&harness, "Tutorial complete"));
    assert_eq!(requests(&harness), [AppRequest::TutorialSeen], "told once");
}

/// Step 9 ends when the Units guide is opened while it shows.
#[test]
fn section_10_17_step_9_ends_when_the_guide_is_opened() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, build_phase(2, BuildStage::Planning), 9);
    assert_eq!(step_shown(&harness), Some(9));
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(top(&harness), Some(Screen::Units));
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::Build));
    assert_eq!(step_shown(&harness), Some(10));
}

/// Step 4 ends on a stat card of the Build screen's info box, not on one
/// of the Units guide: a card shown in the guide while step 4 waits under
/// it leaves the step as it is.
#[test]
fn section_10_17_a_stat_card_of_the_guide_does_not_end_step_4() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, build_phase(1, BuildStage::Planning), 4);
    assert_eq!(step_shown(&harness), Some(4));
    ask(&mut harness, ScreenRequest::Open(Screen::Units));
    assert_eq!(top(&harness), Some(Screen::Units));
    // Pointing at a stat's line in the guide shows the stat's card, whose
    // heading is the stat's name again.
    let names = harness.query_all_by_label("HP").count();
    assert!(names > 0, "the guide's stats");
    let line = harness
        .query_all_by_label("HP")
        .next()
        .expect("the HP line")
        .rect()
        .center();
    harness.hover_at(line);
    harness.run_ok();
    assert!(
        harness.query_all_by_label("HP").count() > names,
        "the stat's card shows"
    );
    harness.run_ok();
    ask(&mut harness, ScreenRequest::Close);
    assert_eq!(top(&harness), Some(Screen::Build));
    harness.run_ok();
    assert_eq!(step_shown(&harness), Some(4));
}

// ---------------------------------------------------------------------------
// Game over (section 10.8).
// ---------------------------------------------------------------------------

/// "On Game over the line "Tutorial complete" stands above the headline
/// when step 12 was reached or passed, and Rematch is replaced by "Play
/// against the AI", which opens the lobby against the AI." Game over shows
/// no coach.
#[test]
fn section_10_8_game_over_of_the_tutorial() {
    let sample = SampleMatch::new();
    for (step, complete) in [(5, false), (12, true), (13, true)] {
        let mut view = against_ai(&sample, game_over_phase());
        // The AI asks for a rematch at once, as after any match; the
        // tutorial's match has none to offer, so nothing says so.
        ask_for_a_rematch(&mut view);
        let mut harness = tutored_view(view, step);
        assert_eq!(top(&harness), Some(Screen::GameOver));
        assert!(
            harness.query_by_label_contains("wants a rematch").is_none(),
            "{step}"
        );
        assert_eq!(step_shown(&harness), None, "no coach");
        assert!(!shows(&harness, "Leave tutorial"));
        assert_eq!(shows(&harness, "Tutorial complete"), complete, "{step}");
        if complete {
            let line = harness.get_by_label("Tutorial complete").rect();
            let heading = harness.get_by_label("Match over").rect();
            let headline = harness.get_by_label("Halcyon wins the match").rect();
            assert!(heading.bottom() <= line.top() && line.bottom() <= headline.top());
        }
        assert!(!shows(&harness, "Rematch"), "{step}");
        let stops = stop_labels(&mut harness);
        assert_eq!(
            stops,
            [
                "Play against the AI",
                "Save match file",
                "Send feedback",
                "Settings",
                "Main menu"
            ]
        );
        click(&mut harness, "Play against the AI");
        let name = harness
            .state()
            .fixture
            .settings
            .network
            .display_name
            .clone();
        let sent = commands(&harness);
        assert_eq!(sent.len(), 3, "{sent:?}");
        assert_eq!(sent[0], Command::Leave);
        assert!(matches!(sent[1], Command::Remember(_)), "{sent:?}");
        assert_eq!(sent[2], Command::PlayAgainstAi { name });
        // The button asks nothing of `game`; a coach that comes to step 12
        // here, with no frame before, tells `game` so now.
        let told = if complete {
            vec![AppRequest::TutorialSeen]
        } else {
            Vec::new()
        };
        assert_eq!(requests(&harness), told, "{step}");
    }
}

/// The key of `gameover.rematch` asks for no rematch in the tutorial's
/// match (P61.5), and a match that is not the tutorial keeps Rematch.
#[test]
fn section_10_8_no_rematch_in_the_tutorial() {
    let sample = SampleMatch::new();
    let mut harness = tutored(&sample, game_over_phase(), 12);
    harness.state_mut().fixture.actions = vec![Action::GameoverRematch];
    harness.step();
    harness.state_mut().fixture.actions.clear();
    harness.run_ok();
    assert_eq!(commands(&harness), []);

    let mut plain = self::harness(Driver::new(against_ai(&sample, game_over_phase())));
    plain.run_ok();
    assert!(shows(&plain, "Rematch"));
    assert!(!shows(&plain, "Play against the AI"));
    assert!(!shows(&plain, "Tutorial complete"));
}
