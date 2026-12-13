//! Tests of the Round result screen against SPECS.md section 10.7, with
//! 7.5 (R7.12, R7.13, R7.22), 10.1, 11 and 12.10.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use protocol::event::LpChange;
use session::Command;
use session::view::{
    Confirmation, DamageRow, OnlineView, PackDamage, PhaseView, Place, ResultClock, ResultView,
    View,
};
use session::view::{PlayMode, SyncLine};
use sim::data::UnitKind;
use sim::{BattleState, Fx, LpLoss, PackId, RoundOutcome, RoundResult, Slot, TeamId};

use super::*;
use crate::base::access::harness::{Fixture, SampleMatch, arrow_walk_showing, check_screen, press};
use crate::base::access::harness::{
    check_screen_with_debug_tools, driven_harness, focused_label, shows, shows_part, stops,
    with_debug_tools,
};
use crate::screens::battle::tests::{fixture, sample_battle};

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
    let fractions = bar_fractions(&rows);
    assert_eq!(fractions[0], 1.0);
    assert!((fractions[1] - 3120.0 / 5850.0).abs() < 1e-6);
    assert!((fractions[2] - 2460.0 / 5850.0).abs() < 1e-6);
    // Two packs of 1,200 and 1,920 in a bar 102 points long: 100 points
    // shared, 2 for the gap.
    let parts = segments(&rows[1], 102.0);
    assert_eq!(parts.len(), 2);
    assert!((parts[0].0 - 0.0).abs() < 1e-4);
    assert!((parts[0].1 - 100.0 * 1200.0 / 3120.0).abs() < 1e-3);
    assert!((parts[1].0 - (parts[0].1 + 2.0)).abs() < 1e-3);
    assert!((parts[1].1 - 100.0 * 1920.0 / 3120.0).abs() < 1e-3);
    // A row that dealt nothing has a bar of no length.
    let nothing = row(1, UnitKind::Shield, &[(3, 0)]);
    assert_eq!(bar_fractions(&[rows[0].clone(), nothing.clone()])[1], 0.0);
    assert_eq!(segments(&nothing, 0.0), [(0.0, 0.0)]);
    assert_eq!(pack_words(&rows[1], 1).as_deref(), Some("Pack 2: 1,920"));
    assert_eq!(pack_words(&rows[1], 2), None);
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
            (s("2,868"), s("no change"), s("2,868"), s("")),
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
            (s("2,868"), s("no change"), s("2,868"), s("")),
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
            (s("2,868"), s("no change"), s("2,868"), s("")),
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
        "no change",
        "Damage this round",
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
    assert_eq!(stops(&mut harness), ["Continue", "Damage this round"]);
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
        ["Damage this round"],
        "Continue is disabled"
    );
    harness.get_by_label("Continue").click();
    harness.run_ok();
    assert!(harness.state().state.commands.is_empty());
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
    for label in ["-730", "1,872", "survivors worth 730", "Damage this round"] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert!(!shows_part(&harness, "Next round in"));
    assert_eq!(
        stops(&mut harness),
        ["Damage this round"],
        "Continue is disabled"
    );
    harness.get_by_label("Continue").click();
    harness.run_ok();
    assert!(harness.state().state.commands.is_empty());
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
        assert!(!shows(&harness, "Damage this round"));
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
        assert!(!shows(&harness, "Damage this round"));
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
    assert!(!shows(&harness, "Damage this round"));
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
    harness.get_by_label("Continue").click();
    harness.run_ok();
    assert_eq!(harness.state().state.commands, [Command::Continue]);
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
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage this round")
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
        Some("Damage this round"),
        "the keys stay inside"
    );
    assert!(harness.state().state.commands.is_empty());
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
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage this round")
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
        Some("Damage this round")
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
