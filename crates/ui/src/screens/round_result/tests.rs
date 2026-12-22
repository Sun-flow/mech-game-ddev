//! Tests of the Round result screen against SPECS.md section 10.7, with
//! 7.5 (R7.12, R7.13, R7.22), 10.1, 11 and 12.10.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use protocol::event::{LpChange, PointsChange};
use session::Command;
use session::view::{
    Confirmation, DamageRow, OnlineView, PackDamage, PhaseView, Place, ResultClock, ResultView,
    View,
};
use session::view::{PlayMode, SyncLine};
use sim::data::UnitKind;
use sim::{BattleState, Fx, LpLoss, PackId, RoundOutcome, RoundResult, Slot, TeamId};

use super::measure::Measure;
use super::*;
use crate::base::access::harness::{
    Fixture, LargerMatch, SampleMatch, arrow_walk_showing, check_screen, click, commands, press,
};
use crate::base::access::harness::{
    check_screen_with_debug_tools, driven_harness, focused_label, shows, shows_part, stops,
    with_debug_tools,
};
use crate::screens::battle::tests::{fixture, sample_battle};

mod statistics;
// Package 61's tests, of the tutorial's coach on this screen (section
// 10.17), are in a file of their own beside this one, a child of this
// module as the Build screen's are.
#[path = "tests_coach.rs"]
mod coach;

// ---------------------------------------------------------------------------
// A round to show: the mockup's round 3, Halcyon wins, Kestrel loses 730.
// ---------------------------------------------------------------------------

fn halcyon_wins() -> RoundResult {
    RoundResult {
        outcome: RoundOutcome::Win,
        winner_team: Some(TeamId(1)),
        lp_losses: vec![
            LpLoss {
                slot: Slot(0),
                loss: 730,
            },
            LpLoss {
                slot: Slot(1),
                loss: 0,
            },
        ],
    }
}

fn timeout() -> RoundResult {
    RoundResult {
        outcome: RoundOutcome::Timeout,
        winner_team: None,
        lp_losses: vec![
            LpLoss {
                slot: Slot(0),
                loss: 12,
            },
            LpLoss {
                slot: Slot(1),
                loss: 3,
            },
        ],
    }
}

const APPLIED: [LpChange; 2] = [
    LpChange {
        player: Slot(0),
        before: 2602,
        after: 1872,
    },
    LpChange {
        player: Slot(1),
        before: 2868,
        after: 2868,
    },
];

const UNCHANGED: [LpChange; 2] = [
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

fn raw(whole: i32) -> i64 {
    i64::from(Fx::from_int(whole).raw())
}

fn row(owner: u8, kind: UnitKind, packs: &[(u32, i32)]) -> DamageRow {
    DamageRow {
        owner: Slot(owner),
        kind,
        packs: packs
            .iter()
            .map(|(pack, damage)| PackDamage {
                pack: PackId(*pack),
                damage_dealt: raw(*damage),
                damage_soaked: 0,
                kills: 0,
            })
            .collect(),
    }
}

/// Ranked as the session gives them, highest first.
fn damage_rows() -> Vec<DamageRow> {
    vec![
        row(1, UnitKind::Artillery, &[(1, 5850)]),
        row(0, UnitKind::Striker, &[(1, 1200), (7, 1920)]),
        row(0, UnitKind::Chaff, &[(4, 2460)]),
    ]
}

fn result_phase<'a>(
    battle: &'a BattleState,
    result: &'a RoundResult,
    lp: &'a [LpChange],
    confirmation: Confirmation,
    damage: Option<&'a [DamageRow]>,
    clock: ResultClock,
    attempt: u8,
) -> PhaseView<'a> {
    PhaseView::Result(ResultView {
        round: 3,
        attempt,
        battle,
        result,
        lp,
        points: None,
        confirmation,
        damage,
        spent: &[],
        clock,
    })
}

const RUNNING: ResultClock = ResultClock::Running { left_ms: 2_100 };

// ---------------------------------------------------------------------------
// Words and numbers.
// ---------------------------------------------------------------------------

/// Section 10.7, UI10: the longest bar belongs to the highest row and the
/// others are in proportion; a bar is divided into one segment per pack,
/// each as long as its pack's share, with 2 points between segments.
#[test]
fn ui10_bars_and_segments() {
    let rows = damage_rows();
    let fractions = bar_fractions(&rows, Measure::Dealt);
    assert_eq!(fractions[0], 1.0);
    assert!((fractions[1] - 3120.0 / 5850.0).abs() < 1e-6);
    assert!((fractions[2] - 2460.0 / 5850.0).abs() < 1e-6);
    // Two packs of 1,200 and 1,920 in a bar 102 points long: 100 points
    // shared, 2 for the gap.
    let parts = segments(&rows[1], 102.0, Measure::Dealt);
    assert_eq!(parts.len(), 2);
    assert!((parts[0].0 - 0.0).abs() < 1e-4);
    assert!((parts[0].1 - 100.0 * 1200.0 / 3120.0).abs() < 1e-3);
    assert!((parts[1].0 - (parts[0].1 + 2.0)).abs() < 1e-3);
    assert!((parts[1].1 - 100.0 * 1920.0 / 3120.0).abs() < 1e-3);
    // A row that dealt nothing has a bar of no length.
    let nothing = row(1, UnitKind::Shield, &[(3, 0)]);
    assert_eq!(
        bar_fractions(&[rows[0].clone(), nothing.clone()], Measure::Dealt)[1],
        0.0
    );
    assert_eq!(segments(&nothing, 0.0, Measure::Dealt), [(0.0, 0.0)]);
    assert_eq!(
        pack_words(&rows[1], 1, Measure::Dealt).as_deref(),
        Some("Pack 2: 1,920")
    );
    assert_eq!(pack_words(&rows[1], 2, Measure::Dealt), None);
}

/// Section 10.7: each player's line in every state of the status line,
/// with the debug tools on: the words first written for the screen.
#[test]
fn section_10_7_player_lines() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let lines = |lp: &[LpChange], confirmation| {
        let PhaseView::Result(view) =
            result_phase(&battle, &result, lp, confirmation, None, RUNNING, 0)
        else {
            unreachable!()
        };
        player_lines(&view, true)
            .into_iter()
            .map(|line| (line.before, line.change, line.after, line.under))
            .collect::<Vec<_>>()
    };
    let s = |text: &str| text.to_string();
    // Verified: the change applied; the loser's line names the survivors.
    assert_eq!(
        lines(&APPLIED, Confirmation::Verified),
        [
            (s("2,602"), s("-730"), s("1,872"), s("survivors worth 730")),
            (s("2,868"), s("-0"), s("2,868"), s("")),
        ]
    );
    assert_eq!(
        lines(&APPLIED, Confirmation::ComputedLocally),
        lines(&APPLIED, Confirmation::Verified)
    );
    // Checking: pending.
    assert_eq!(
        lines(&UNCHANGED, Confirmation::Checking),
        [
            (
                s("2,602"),
                s("-730 (pending)"),
                s("pending"),
                s("survivors worth 730")
            ),
            (s("2,868"), s("-0"), s("2,868"), s("")),
        ]
    );
    // Not verified: LP unchanged with "no change", nothing under.
    assert_eq!(
        lines(&UNCHANGED, Confirmation::NotVerified),
        [
            (s("2,602"), s("no change"), s("2,602"), s("")),
            (s("2,868"), s("no change"), s("2,868"), s("")),
        ]
    );
    // Not confirmed: the result this client computed, LP unchanged.
    assert_eq!(
        lines(&UNCHANGED, Confirmation::NotConfirmed),
        [
            (
                s("2,602"),
                s("no change"),
                s("2,602"),
                s("survivors worth 730")
            ),
            (s("2,868"), s("no change"), s("2,868"), s("")),
        ]
    );
    // A timeout: "N enemy units alive: -N" on each line.
    let timed_out = timeout();
    let PhaseView::Result(view) = result_phase(
        &battle,
        &timed_out,
        &UNCHANGED,
        Confirmation::Checking,
        None,
        RUNNING,
        0,
    ) else {
        unreachable!()
    };
    let under: Vec<String> = player_lines(&view, false)
        .into_iter()
        .map(|line| line.under)
        .collect();
    assert_eq!(
        under,
        ["12 enemy units alive: -12", "3 enemy units alive: -3"]
    );
}

/// Section 10.7, "Checking" (Q203): without the debug tools each player's
/// line shows the change and LP after as this client computed them, with
/// no mark; the other states read as with the debug tools.
#[test]
fn q203_player_lines_without_the_debug_tools() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let lines = |lp: &[LpChange], confirmation, debug_tools| {
        let PhaseView::Result(view) =
            result_phase(&battle, &result, lp, confirmation, None, RUNNING, 0)
        else {
            unreachable!()
        };
        player_lines(&view, debug_tools)
            .into_iter()
            .map(|line| (line.before, line.change, line.after, line.under))
            .collect::<Vec<_>>()
    };
    let s = |text: &str| text.to_string();
    assert_eq!(
        lines(&UNCHANGED, Confirmation::Checking, false),
        [
            (s("2,602"), s("-730"), s("1,872"), s("survivors worth 730")),
            (s("2,868"), s("-0"), s("2,868"), s("")),
        ]
    );
    for confirmation in [
        Confirmation::Verified,
        Confirmation::ComputedLocally,
        Confirmation::NotVerified,
        Confirmation::NotConfirmed,
    ] {
        let lp: &[LpChange] = if matches!(
            confirmation,
            Confirmation::Verified | Confirmation::ComputedLocally
        ) {
            &APPLIED
        } else {
            &UNCHANGED
        };
        assert_eq!(
            lines(lp, confirmation, false),
            lines(lp, confirmation, true),
            "{confirmation:?}"
        );
    }
}

/// Section 10.7 (Q203): the status line's sentences and warning icon, with
/// and without the debug tools.
#[test]
fn q203_status_sentences() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let sentences = |confirmation, attempt, debug_tools| {
        let PhaseView::Result(view) = result_phase(
            &battle,
            &result,
            &UNCHANGED,
            confirmation,
            None,
            RUNNING,
            attempt,
        ) else {
            unreachable!()
        };
        status_sentences(&view, debug_tools)
    };
    // Without the debug tools: nothing while checking, plain words for a
    // round that does not count.
    assert_eq!(sentences(Confirmation::Checking, 0, false), (vec![], false));
    assert_eq!(sentences(Confirmation::Verified, 0, false), (vec![], false));
    assert_eq!(
        sentences(Confirmation::ComputedLocally, 0, false),
        (vec![], false)
    );
    assert_eq!(
        sentences(Confirmation::NotVerified, 0, false),
        (
            vec!["This round does not count and will be replayed."],
            true
        )
    );
    assert_eq!(
        sentences(Confirmation::NotVerified, 1, false),
        (
            vec!["The replay does not count either. The match cannot be completed."],
            true
        )
    );
    assert_eq!(
        sentences(Confirmation::NotConfirmed, 0, false),
        (
            vec!["The other player disconnected. This round does not count."],
            true
        )
    );
    // With the debug tools: the sentences first written for R7.12 and
    // R7.13, and the report line.
    assert_eq!(
        sentences(Confirmation::Checking, 0, true),
        (vec!["Checking with the other player..."], false)
    );
    assert_eq!(sentences(Confirmation::Verified, 0, true), (vec![], false));
    assert_eq!(
        sentences(Confirmation::NotVerified, 0, true),
        (
            vec![
                "The two games computed different results. This round does not count and will be replayed.",
                "A report was saved in the reports folder.",
            ],
            true
        )
    );
    assert_eq!(
        sentences(Confirmation::NotVerified, 1, true),
        (
            vec![
                "The two games computed different results again. This match cannot be completed.",
                "A report was saved in the reports folder.",
            ],
            true
        )
    );
    assert_eq!(
        sentences(Confirmation::NotConfirmed, 0, true),
        (
            vec!["The other player disconnected before confirming."],
            true
        )
    );
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// R11.8: the screen passes the checks in every state of its status line and
/// clock, with a chart longer than the rows it shows.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let mut many = Vec::new();
    for index in 0..10u8 {
        many.push(row(
            index % 2,
            UnitKind::ALL[usize::from(index)],
            &[(1, 1000 - i32::from(index) * 50), (9, 40)],
        ));
    }
    let cases = [
        (Confirmation::Verified, Some(rows.as_slice()), RUNNING, 0),
        (Confirmation::Verified, Some(many.as_slice()), RUNNING, 0),
        (
            Confirmation::Checking,
            Some(rows.as_slice()),
            ResultClock::NotStarted,
            0,
        ),
        (Confirmation::NotVerified, None, RUNNING, 0),
        (Confirmation::NotVerified, None, RUNNING, 1),
        (Confirmation::NotConfirmed, None, RUNNING, 0),
        (
            Confirmation::Verified,
            Some(rows.as_slice()),
            ResultClock::WaitingForHost,
            0,
        ),
        (
            Confirmation::ComputedLocally,
            Some(rows.as_slice()),
            RUNNING,
            0,
        ),
    ];
    for (confirmation, damage, clock, attempt) in cases {
        let view = sample.view(
            result_phase(
                &battle,
                &result,
                &APPLIED,
                confirmation,
                damage,
                clock,
                attempt,
            ),
            OnlineView::default(),
        );
        check_screen(&view, State::default, show);
        check_screen_with_debug_tools(&view, State::default, show);
    }
}

/// Section 10.7: the verified round of the mockup: the title, the headline
/// with the winner's swatch, each player's line, no status line, the chart,
/// Continue with the countdown and focus on it (section 12.10); the top bar
/// and the arena view of the Battle screen around the panel.
#[test]
fn section_10_7_a_verified_round() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &APPLIED,
            Confirmation::Verified,
            Some(&rows),
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    for label in [
        "Round 3 result",
        "Halcyon wins the round",
        "Before",
        "Change",
        "After",
        "2,602",
        "-730",
        "1,872",
        "survivors worth 730",
        "-0",
        "Damage dealt this round",
        "Continue",
        "Next round in 0:03",
        "Round 3",
        "Battle clock",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    for absent in ["Checking with the other player...", "Verified"] {
        assert!(!shows(&harness, absent), "`{absent}` is shown");
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Continue"));
    let arena = harness.state().state.arena_view;
    assert_eq!((arena.y, arena.height), (48.0, 664.0), "below the top bar");
    assert_eq!(
        stops(&mut harness),
        ["Continue", "Dealt", "Damage dealt this round"]
    );
}

/// Section 10.7 and R7.22, "Checking", with the debug tools on: the LP
/// changes pending, Continue disabled, no countdown.
#[test]
fn r7_22_checking() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &UNCHANGED,
            Confirmation::Checking,
            Some(&rows),
            ResultClock::NotStarted,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, with_debug_tools(fixture()), show);
    assert!(shows(&harness, "Checking with the other player..."));
    assert!(shows(&harness, "-730 (pending)"));
    assert!(shows(&harness, "pending"));
    assert!(!crate::base::access::harness::shows_part(
        &harness,
        "Next round in"
    ));
    assert_eq!(
        stops(&mut harness),
        ["Dealt", "Damage dealt this round"],
        "Continue is disabled"
    );
    click(&mut harness, "Continue");
    assert!(commands(&harness).is_empty());
}

/// Sections 10.7, 10.1 and R7.22 (Q203), "Checking" without the debug
/// tools: no "Checking with the other player...", no pending marks; the
/// round's numbers at once, the chart, and Continue still disabled with no
/// countdown.
#[test]
fn q203_checking_without_the_debug_tools() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &UNCHANGED,
            Confirmation::Checking,
            Some(&rows),
            ResultClock::NotStarted,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    assert!(!shows(&harness, "Checking with the other player..."));
    assert!(!shows_part(&harness, "pending"));
    for label in [
        "-730",
        "1,872",
        "survivors worth 730",
        "Damage dealt this round",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert!(!shows_part(&harness, "Next round in"));
    assert_eq!(
        stops(&mut harness),
        ["Dealt", "Damage dealt this round"],
        "Continue is disabled"
    );
    click(&mut harness, "Continue");
    assert!(commands(&harness).is_empty());
}

/// Section 10.7, "Not verified" (R7.12), with the debug tools on: the
/// warning, the sentence for attempt 0 or attempt 1, the report line,
/// "Round not counted", every LP unchanged, and no chart.
#[test]
fn r7_12_not_verified() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    for (attempt, sentence) in [
        (
            0,
            "The two games computed different results. This round does not count and will be replayed.",
        ),
        (
            1,
            "The two games computed different results again. This match cannot be completed.",
        ),
    ] {
        let view = sample.view(
            result_phase(
                &battle,
                &result,
                &UNCHANGED,
                Confirmation::NotVerified,
                None,
                RUNNING,
                attempt,
            ),
            OnlineView::default(),
        );
        let harness = driven_harness(&view, with_debug_tools(fixture()), show);
        assert!(shows(&harness, sentence), "attempt {attempt}");
        assert!(shows(&harness, "A report was saved in the reports folder."));
        assert!(shows(&harness, "Round not counted"));
        assert!(!shows(&harness, "Halcyon wins the round"));
        assert_eq!(harness.query_all_by_label("no change").count(), 2);
        assert!(!shows(&harness, "Damage dealt this round"));
    }
}

/// Sections 10.7 and 10.1 (Q203), "Not verified" without the debug tools:
/// one plain sentence, no word of two games computing different results,
/// no report line; "Round not counted", every LP unchanged, no chart.
#[test]
fn q203_not_verified_without_the_debug_tools() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    for (attempt, sentence) in [
        (0, "This round does not count and will be replayed."),
        (
            1,
            "The replay does not count either. The match cannot be completed.",
        ),
    ] {
        let view = sample.view(
            result_phase(
                &battle,
                &result,
                &UNCHANGED,
                Confirmation::NotVerified,
                None,
                RUNNING,
                attempt,
            ),
            OnlineView::default(),
        );
        let harness = driven_harness(&view, fixture(), show);
        assert!(shows(&harness, sentence), "attempt {attempt}");
        assert!(!shows_part(&harness, "computed different results"));
        assert!(!shows_part(&harness, "report"));
        assert!(shows(&harness, "Round not counted"));
        assert_eq!(harness.query_all_by_label("no change").count(), 2);
        assert!(!shows(&harness, "Damage dealt this round"));
    }
}

/// Section 10.7, "Not confirmed" (R7.13), with the debug tools on: the
/// warning and its sentence, the result this client computed, LP unchanged.
#[test]
fn r7_13_not_confirmed() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &UNCHANGED,
            Confirmation::NotConfirmed,
            None,
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, with_debug_tools(fixture()), show);
    assert!(shows(
        &harness,
        "The other player disconnected before confirming."
    ));
    assert!(shows(&harness, "Halcyon wins the round"));
    assert_eq!(harness.query_all_by_label("no change").count(), 2);
    assert!(!shows(&harness, "Damage dealt this round"));
}

/// Sections 10.7 and 10.1 (Q203), "Not confirmed" without the debug tools:
/// "The other player disconnected. This round does not count.", nothing
/// about confirming; the result this client computed, LP unchanged.
#[test]
fn q203_not_confirmed_without_the_debug_tools() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &UNCHANGED,
            Confirmation::NotConfirmed,
            None,
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(shows(
        &harness,
        "The other player disconnected. This round does not count."
    ));
    assert!(!shows_part(&harness, "confirming"));
    assert!(shows(&harness, "Halcyon wins the round"));
    assert_eq!(harness.query_all_by_label("no change").count(), 2);
}

/// Section 7.5 (Q180, Q203): with the debug tools on the sync line shows on
/// the Result screen too, online; without them, against the AI and in a
/// replay it does not.
#[test]
fn section_7_5_the_sync_line_on_the_result_screen() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let online = OnlineView {
        sync: Some(SyncLine::InSync { tick: 1_560 }),
        ..OnlineView::default()
    };
    let make = |mode| {
        let mut view = sample.view(
            result_phase(
                &battle,
                &result,
                &UNCHANGED,
                Confirmation::Checking,
                None,
                ResultClock::NotStarted,
                0,
            ),
            online.clone(),
        );
        if let Place::Match(in_match) = &mut view.place {
            in_match.mode = mode;
        }
        view
    };
    let view = make(PlayMode::Online);
    let harness = driven_harness(&view, with_debug_tools(fixture()), show);
    assert!(shows(&harness, "In sync (tick 1,560)"));
    let harness = driven_harness(&view, fixture(), show);
    assert!(!shows_part(&harness, "In sync"));
    for mode in [PlayMode::AgainstAi, PlayMode::Replay] {
        let view = make(mode);
        let harness = driven_harness(&view, with_debug_tools(fixture()), show);
        assert!(!shows_part(&harness, "In sync"), "{mode:?}");
    }
}

/// Section 10.7: the headlines of a draw and of a timeout.
#[test]
fn section_10_7_draw_and_timeout_headlines() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let draw = RoundResult {
        outcome: RoundOutcome::Draw,
        winner_team: None,
        lp_losses: Vec::new(),
    };
    let timed_out = timeout();
    for (result, words) in [(&draw, "Draw"), (&timed_out, "Time ran out: draw")] {
        let view = sample.view(
            result_phase(
                &battle,
                result,
                &UNCHANGED,
                Confirmation::Verified,
                None,
                RUNNING,
                0,
            ),
            OnlineView::default(),
        );
        let Place::Match(in_match) = &view.place else {
            unreachable!()
        };
        let PhaseView::Result(shown) = &in_match.phase else {
            unreachable!()
        };
        assert_eq!(headline(in_match, shown), (words.to_string(), None));
    }
}

/// Section 10.7, Controls (R7.22): Continue sends `Continue` once, however
/// often it is pressed: by Enter, by a click, and by Space, which reaches
/// this screen only with the setting "Arrow keys move packs" on: otherwise
/// the router takes it before the screen is drawn (section 12.10; Q216).
#[test]
fn r7_22_continue_is_sent_once() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &APPLIED,
            Confirmation::Verified,
            None,
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Continue"));
    press(&mut harness, Modifiers::NONE, Key::Space);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    click(&mut harness, "Continue");
    assert_eq!(commands(&harness), [Command::Continue]);
}

/// Section 10.7, "Done" (R7.22): "Waiting for the host..." in place of the
/// countdown.
#[test]
fn r7_22_waiting_for_the_host() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &APPLIED,
            Confirmation::Verified,
            None,
            ResultClock::WaitingForHost,
            0,
        ),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(shows(&harness, "Waiting for the host..."));
    assert!(!crate::base::access::harness::shows_part(
        &harness,
        "Next round in"
    ));
}

/// Section 10.7, UI10: the chart is one stop; Up and Down move between
/// rows, Left and Right between a row's segments; the focused segment reads
/// "Pack k: N".
#[test]
fn ui10_the_chart_by_keyboard() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &APPLIED,
            Confirmation::Verified,
            Some(&rows),
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    // Past the measure switch, which stands before the chart (R18.14).
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage dealt this round")
    );
    assert!(shows(&harness, "Pack 1: 5,850"));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, "Pack 1: 1,200"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert!(shows(&harness, "Pack 2: 1,920"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert!(shows(&harness, "Pack 2: 1,920"), "the last segment holds");
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, "Pack 1: 2,460"));
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert!(shows(&harness, "Pack 1: 5,850"));
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage dealt this round"),
        "the keys stay inside"
    );
    assert!(commands(&harness).is_empty());
}

/// R11.8 (b) with section 10.1 and UI10: inside the chart Up and Down reach
/// every row and Left and Right every segment of a row, each stopping at
/// both ends.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_row_and_segment() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &APPLIED,
            Confirmation::Verified,
            Some(&rows),
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    // Past the measure switch, which stands before the chart (R18.14).
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage dealt this round")
    );
    let is_caption = |label: &str| label.starts_with("Pack ");
    assert_eq!(
        arrow_walk_showing(&mut harness, Key::ArrowUp, Key::ArrowDown, is_caption)
            .expect("every row"),
        ["Pack 1: 5,850", "Pack 1: 1,200", "Pack 1: 2,460"]
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(
        arrow_walk_showing(&mut harness, Key::ArrowLeft, Key::ArrowRight, is_caption)
            .expect("every segment"),
        ["Pack 1: 1,200", "Pack 2: 1,920"]
    );
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage dealt this round")
    );
}

/// Section 10.7, UI10: up to 8 rows show and the list scrolls with the
/// keys.
#[test]
fn ui10_eight_rows_show_and_the_list_scrolls() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let many: Vec<DamageRow> = (0..10u8)
        .map(|index| {
            row(
                index % 2,
                UnitKind::ALL[usize::from(index)],
                &[(1, 1000 - i32::from(index) * 50)],
            )
        })
        .collect();
    let view = sample.view(
        result_phase(
            &battle,
            &result,
            &APPLIED,
            Confirmation::Verified,
            Some(&many),
            RUNNING,
            0,
        ),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    // Past the measure switch, which stands before the chart (R18.14).
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    for _ in 0..9 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    let cursor = harness.state().state.state.chart;
    assert_eq!(cursor.row, 9);
    assert_eq!(cursor.first_row, 2, "rows 3 to 10 of 10 show");
    assert!(shows(&harness, "Pack 1: 550"));
}

/// The screen draws nothing outside the Result phase.
#[test]
fn nothing_outside_the_result_phase() {
    let view = View {
        place: Place::Menu,
        online: OnlineView::default(),
    };
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "Continue"));
}

// ---------------------------------------------------------------------------
// Section 16.8: the larger battles.
// ---------------------------------------------------------------------------

/// The free-for-all's round 5 of the mockup: time ran out, and the points
/// before and after it.
const FFA_POINTS: [PointsChange; 4] = [
    PointsChange {
        player: Slot(0),
        before: 1240,
        after: 1850,
    },
    PointsChange {
        player: Slot(1),
        before: 1580,
        after: 1580,
    },
    PointsChange {
        player: Slot(2),
        before: 980,
        after: 1910,
    },
    PointsChange {
        player: Slot(3),
        before: 1460,
        after: 1880,
    },
];

fn free_for_all_timeout() -> RoundResult {
    RoundResult {
        outcome: RoundOutcome::Timeout,
        winner_team: None,
        lp_losses: Vec::new(),
    }
}

fn free_for_all_phase<'a>(
    battle: &'a BattleState,
    result: &'a RoundResult,
    points: &'a [PointsChange],
    confirmation: Confirmation,
) -> PhaseView<'a> {
    PhaseView::Result(ResultView {
        round: 5,
        attempt: 0,
        battle,
        result,
        lp: &[],
        points: Some(points),
        confirmation,
        damage: None,
        spent: &[],
        clock: RUNNING,
    })
}

/// The labels shown right of `left`, top to bottom, among `labels`.
fn top_to_bottom<S>(
    harness: &egui_kittest::Harness<'_, S>,
    left: f32,
    labels: &[&str],
) -> Vec<String> {
    let mut found: Vec<(f32, String)> = labels
        .iter()
        .flat_map(|label| {
            harness
                .query_all_by_label(label)
                .filter(|node| node.rect().left() > left)
                .map(|node| (node.rect().top(), (*label).to_string()))
                .collect::<Vec<_>>()
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, label)| label).collect()
}

/// Section 16.8: a free-for-all's Result has a line per player with points
/// before, "+N" and points after, highest after first (the mockup).
#[test]
fn section_16_8_free_for_all_lines() {
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let result = free_for_all_timeout();
    let view = sample.view(
        free_for_all_phase(&battle, &result, &FFA_POINTS, Confirmation::Verified),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    for label in [
        "Round 5 result",
        "Before",
        "Gained",
        "After",
        "+930",
        "+610",
        "+420",
        "+0",
        "1,910",
        "980",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert!(!shows(&harness, "Change"), "points are gained, not changed");
    // In the panel each player is named once more than in the top bar, the
    // standings and the units-alive list; their lines are in order of the
    // points after.
    let lines: Vec<f32> = ["+930", "+420", "+610", "+0"]
        .iter()
        .map(|label| harness.get_by_label(label).rect().top() as f32)
        .collect();
    assert!(lines.windows(2).all(|pair| pair[0] < pair[1]), "{lines:?}");
    assert!(!shows_part(&harness, "reached"));
}

/// Section 16.8 (Q318): a free-for-all that ran out of time is headed
/// "Time ran out", with "Survivors give points to their owner" under it
/// (the mockup), not "Time ran out: draw"; a round that is not counted
/// keeps "Round not counted" and has no such line.
#[test]
fn section_16_8_free_for_all_timeout_headline() {
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let result = free_for_all_timeout();
    let view = sample.view(
        free_for_all_phase(&battle, &result, &FFA_POINTS, Confirmation::Verified),
        OnlineView::default(),
    );
    let Place::Match(in_match) = &view.place else {
        unreachable!()
    };
    let PhaseView::Result(shown) = &in_match.phase else {
        unreachable!()
    };
    assert_eq!(
        headline(in_match, shown),
        ("Time ran out".to_string(), None)
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(shows(&harness, "Time ran out"));
    assert!(shows(&harness, "Survivors give points to their owner"));
    assert!(!shows(&harness, "Time ran out: draw"));
    let view = sample.view(
        free_for_all_phase(&battle, &result, &FFA_POINTS, Confirmation::NotVerified),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(shows(&harness, "Round not counted"));
    assert!(!shows(&harness, "Survivors give points to their owner"));
}

/// Section 16.8: "NAME reached 3,000 points" when the round decides the
/// match.
#[test]
fn section_16_8_free_for_all_reached_3000() {
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let result = free_for_all_timeout();
    let mut points = FFA_POINTS;
    points[2].after = 3010;
    let view = sample.view(
        free_for_all_phase(&battle, &result, &points, Confirmation::Verified),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(shows(&harness, "Marlin reached 3,000 points"));
}

/// Section 16.8 with Q203: while the round is checked, without the debug
/// tools the points are shown as this client works them out (R16.3); with
/// them, pending; a round that does not count gains nothing.
#[test]
fn section_16_8_free_for_all_while_checking() {
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let result = free_for_all_timeout();
    let unchanged: Vec<PointsChange> = FFA_POINTS
        .iter()
        .map(|change| PointsChange {
            after: change.before,
            ..*change
        })
        .collect();
    let kestrel = session::match_flow::points_gained(&battle)
        .iter()
        .find(|gain| gain.player == Slot(0))
        .map_or(0, |gain| gain.points);
    assert!(kestrel > 0);
    let view = sample.view(
        free_for_all_phase(&battle, &result, &unchanged, Confirmation::Checking),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(shows(
        &harness,
        &format!("+{}", thousands(i64::from(kestrel)))
    ));
    assert!(shows(&harness, &thousands(i64::from(1240 + kestrel))));
    let harness = driven_harness(&view, with_debug_tools(fixture()), show);
    assert!(shows(&harness, "pending"));
    let view = sample.view(
        free_for_all_phase(&battle, &result, &unchanged, Confirmation::NotVerified),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert_eq!(harness.query_all_by_label("no change").count(), 4);
}

/// The mockups' round robin with every board over: board 2 Halcyon wins
/// (Kestrel -730), board 1 Osprey wins (Bastion -410), board 3 time ran
/// out, board 4 the copy of Osprey wins (Anvil -520).
fn round_robin_over() -> (LargerMatch, Vec<LpChange>) {
    let mut sample = LargerMatch::round_robin();
    let win = |team: u8, losses: &[(u8, i32)]| RoundResult {
        outcome: RoundOutcome::Win,
        winner_team: Some(TeamId(team)),
        lp_losses: losses
            .iter()
            .map(|(slot, loss)| LpLoss {
                slot: Slot(*slot),
                loss: *loss,
            })
            .collect(),
    };
    sample.boards[0].result = Some(win(4, &[(4, 0), (7, 410)]));
    sample.boards[0].damage = Some(vec![row(4, UnitKind::Striker, &[(1, 2400)])]);
    sample.boards[1].result = Some(win(1, &[(0, 730), (1, 0)]));
    sample.boards[1].damage = Some(damage_rows());
    sample.boards[2].result = Some(RoundResult {
        outcome: RoundOutcome::Timeout,
        winner_team: None,
        lp_losses: vec![
            LpLoss {
                slot: Slot(2),
                loss: 0,
            },
            LpLoss {
                slot: Slot(5),
                loss: 0,
            },
        ],
    });
    sample.boards[2].damage = Some(Vec::new());
    sample.boards[3].result = Some(win(4, &[(6, 520)]));
    sample.boards[3].damage = Some(Vec::new());
    let lp = sample
        .state
        .players
        .iter()
        .map(|player| {
            let loss = match player.slot.0 {
                0 => 730,
                7 => 410,
                6 => 520,
                _ => 0,
            };
            LpChange {
                player: player.slot,
                before: player.lp,
                after: player.lp - loss,
            }
        })
        .collect();
    (sample, lp)
}

fn round_robin_phase<'a>(
    sample: &'a LargerMatch,
    lp: &'a [LpChange],
    confirmation: Confirmation,
) -> PhaseView<'a> {
    let own = &sample.boards[1];
    PhaseView::Result(ResultView {
        round: 5,
        attempt: 0,
        battle: &own.battle,
        result: own.result.as_ref().expect("a result"),
        lp,
        points: None,
        confirmation,
        damage: own.damage.as_deref(),
        spent: &[],
        clock: RUNNING,
    })
}

/// Section 16.8 (Q278): a round robin's Result has one block per board in a
/// column, the local player's first, each with its headline and its two
/// players' lines; the copy is "Copy of NAME" with no LP line; beside the
/// column the damage chart of the board in view; the tabs stay.
#[test]
fn section_16_8_round_robin_blocks() {
    let (sample, lp) = round_robin_over();
    let view = sample.view(
        round_robin_phase(&sample, &lp, Confirmation::Verified),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    for label in [
        "Round 5 result",
        "Halcyon wins the board",
        "Osprey wins the board",
        "Time ran out: draw",
        "Copy of Osprey wins the board",
        "Copy of Osprey",
        "no LP",
        "-730",
        "1,872",
        "-410",
        "2,365",
        "-520",
        "805",
        "Damage dealt this round",
        "Board 2, the board in view",
        "2 Kestrel v Halcyon",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert_eq!(
        // Right of the standings list, which names boards too.
        top_to_bottom(
            &harness,
            330.0,
            &["Board 2 · yours", "Board 1", "Board 3", "Board 4"]
        ),
        ["Board 2 · yours", "Board 1", "Board 3", "Board 4"]
    );
    let column = harness.get_by_label("Board 2 · yours").rect();
    let chart = harness
        .query_all_by_label("Damage dealt this round")
        .map(|node| node.rect().left())
        .fold(f32::MAX, f32::min);
    assert!(chart > column.right(), "the chart beside the column");
    assert!(
        harness.get_by_label("Round 5 result").rect().left() > 330.0,
        "right of the standings"
    );
    // The tabs still show another board, and the chart follows it.
    click(&mut harness, "1 Osprey v Bastion");
    assert!(shows(&harness, "Board 1, the board in view"));
    assert_eq!(harness.state().state.board_in_view, Some(1));
    let stops = stops(&mut harness);
    for stop in [
        "Continue",
        "Dealt",
        "Damage dealt this round",
        "1 Osprey v Bastion",
        "Standings",
    ] {
        assert!(stops.contains(&stop.to_string()), "{stops:?}");
    }
}

/// R11.8: the larger battles' Result screens pass the checks.
#[test]
fn r11_8_the_larger_results_pass_the_checks() {
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let result = free_for_all_timeout();
    let view = sample.view(
        free_for_all_phase(&battle, &result, &FFA_POINTS, Confirmation::Verified),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
    let (sample, lp) = round_robin_over();
    for confirmation in [Confirmation::Verified, Confirmation::NotVerified] {
        let view = sample.view(
            round_robin_phase(&sample, &lp, confirmation),
            OnlineView::default(),
        );
        check_screen(&view, State::default, show);
        check_screen_with_debug_tools(&view, State::default, show);
    }
}
