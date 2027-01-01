//! Tests of the Game over screen against SPECS.md section 22 (R22.2, R22.7
//! and 22.6, UI31): the question asked once about sharing finished
//! matches, and the line that says how the sharing of this match went.

use super::*;
use crate::base::access::harness::{Checks, check_screen_with};
use crate::frame::MatchShare;

const QUESTION: &str = "Share your finished matches with the game's developers? It helps the AI learn from real armies.";
const NOTE: &str =
    "A match is sent without names or chat. You can change this in Settings, under Network.";
const LINES: [(MatchShare, &str); 3] = [
    (MatchShare::Sending, "Sharing this match..."),
    (
        MatchShare::Sent,
        "This match was shared with the developers.",
    ),
    (MatchShare::NotSent, "This match could not be shared."),
];

fn sharing(share: MatchShare) -> Fixture {
    let mut fixture = Fixture::default();
    fixture.app.match_share = share;
    fixture
}

/// R22.2: the question with its two buttons and its note, word for word;
/// focus starts where it starts without it, and the two buttons come after
/// every other stop of the screen.
#[test]
fn r22_2_the_question_its_buttons_and_the_tab_order() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, sharing(MatchShare::Ask), show);
    assert!(shows(&harness, QUESTION));
    assert!(shows(&harness, NOTE));
    assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
    assert_eq!(
        stops(&mut harness),
        vec![
            "Army value",
            "Spending",
            "Kestrel",
            "Dealt",
            "Damage dealt by unit kind",
            "Rematch",
            "Save match file",
            "Send feedback",
            "Settings",
            "Main menu",
            "Share matches",
            "No thanks",
        ]
    );

    // With no charts focus starts on Rematch, not on the question.
    let view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    let harness = driven_harness(&view, sharing(MatchShare::Ask), show);
    assert!(shows(&harness, QUESTION));
    assert_eq!(focused_label(&harness).as_deref(), Some("Rematch"));
}

/// R22.2: each button asks `game` once with its answer, and nothing else;
/// after either answer focus goes to where the screen starts it, its first
/// control.
#[test]
fn r22_2_the_answers() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let no_charts = sample.view(over(kestrel_wins(), &[], &[], false), OnlineView::default());
    for (label, share) in [("Share matches", true), ("No thanks", false)] {
        let mut harness = driven_harness(&view, sharing(MatchShare::Ask), show);
        tab_to(&mut harness, label);
        click(&mut harness, label);
        assert_eq!(
            requests(&harness),
            vec![AppRequest::AnswerShareMatches { share }]
        );
        assert!(commands(&harness).is_empty());
        assert!(harness.state().state.screens.is_empty());
        harness.run_ok();
        assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
        assert_eq!(requests(&harness).len(), 1, "asked once");

        // With no charts and no rematch to be had: the first button that
        // can be pressed.
        let mut harness = driven_harness(&no_charts, sharing(MatchShare::Ask), show);
        tab_to(&mut harness, label);
        click(&mut harness, label);
        harness.run_ok();
        assert_eq!(focused_label(&harness).as_deref(), Some("Save match file"));
    }
}

/// R22.7: one line says how the sharing of this match stands, with no
/// question and no button of it; nothing when the player shares nothing.
#[test]
fn r22_7_the_line_of_a_shared_match() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    for (share, words) in LINES {
        let mut harness = driven_harness(&view, sharing(share), show);
        assert!(shows(&harness, words), "{words}");
        assert!(!shows(&harness, QUESTION));
        for (_, other) in LINES.iter().filter(|(_, other)| *other != words) {
            assert!(!shows(&harness, other), "{words}: {other}");
        }
        assert!(harness.query_by_label("Share matches").is_none());
        assert_eq!(
            stops(&mut harness).last().map(String::as_str),
            Some("Main menu")
        );
        assert!(requests(&harness).is_empty());
    }
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, QUESTION));
    assert!(!shows_part(&harness, "shared"));
    assert!(!shows_part(&harness, "Sharing"));
}

/// Section 22.6: the question and the line stand above the row of buttons
/// and under the "Saved as" line, in the smallest window too.
#[test]
fn section_22_6_the_question_stands_above_the_buttons() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let mut fixture = sharing(MatchShare::Ask);
    fixture.app.kept_match_file = Some("Kestrel_duel-vs-ai_2026-12-10_v0.7.0.mgm");
    let mut harness = driven_harness(&view, fixture, show);
    harness.set_size(egui::vec2(640.0, 480.0));
    harness.run_steps(3);
    let saved = harness
        .get_by_label("Saved as Kestrel_duel-vs-ai_2026-12-10_v0.7.0.mgm")
        .rect();
    let question = harness.get_by_label(QUESTION).rect();
    let yes = harness.get_by_label("Share matches").rect();
    let no = harness.get_by_label("No thanks").rect();
    let note = harness.get_by_label(NOTE).rect();
    let button = harness.get_by_label("Save match file").rect();
    assert!(saved.bottom() <= question.top(), "{saved:?} {question:?}");
    assert!(question.bottom() <= yes.top(), "{question:?} {yes:?}");
    assert!(yes.right() <= no.left(), "{yes:?} {no:?}");
    assert!(yes.bottom() <= note.top(), "{yes:?} {note:?}");
    assert!(note.bottom() <= button.top(), "{note:?} {button:?}");
    assert!(question.right() <= 640.0 && note.right() <= 640.0);
}

/// Section 22.6: neither the question nor the line in a replay or in the
/// tutorial's match, whatever `game` reports.
#[test]
fn section_22_6_nothing_in_a_replay_or_the_tutorial() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    for share in [MatchShare::Ask, MatchShare::Sent] {
        let mut view = sample.view(
            over(kestrel_wins(), &all_rounds, &all_statistics, true),
            OnlineView::default(),
        );
        in_match(&mut view).mode = PlayMode::Replay;
        let harness = driven_harness(&view, sharing(share), show);
        assert!(!shows(&harness, QUESTION));
        assert!(!shows_part(&harness, "shared"));
        assert!(harness.query_by_label("Share matches").is_none());

        let view = sample.view(
            over(kestrel_wins(), &all_rounds, &all_statistics, true),
            OnlineView::default(),
        );
        let mut fixture = sharing(share);
        fixture.app.tutorial = true;
        let harness = driven_harness(&view, fixture, show);
        assert!(!shows(&harness, QUESTION));
        assert!(!shows_part(&harness, "shared"));
        assert!(harness.query_by_label("Share matches").is_none());
    }
}

/// R11.8 and section 10.13: the screen passes the checks at every scale
/// with the question and with each line.
#[test]
fn r11_8_game_over_with_the_question_passes_the_checks() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let show_it = |context: &mut ScreenContext<'_, '_>, state: &mut State| show(context, state);
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    for share in [
        MatchShare::Ask,
        MatchShare::Sending,
        MatchShare::Sent,
        MatchShare::NotSent,
    ] {
        let mut fixture = sharing(share);
        fixture.app.kept_match_file = Some("Kestrel_duel-vs-ai_2026-12-10_v0.7.0.mgm");
        check_screen_with(&view, &fixture, Checks::STANDARD, State::default, show_it);
    }
}
