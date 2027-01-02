//! Package 61's tests of the tutorial's coach on the Round result screen
//! (SPECS.md section 10.17; UI26): the accessibility checks with the panel
//! shown. The module is a child of `tests.rs` and uses its results and
//! helpers; the coach is begun before the screen's frame and finished
//! after it, as the router does.

use super::*;
use crate::Screen;
use crate::base::access::harness::{Checks, check_screen_with};
use crate::base::context::ScreenContext;
use crate::base::pieces::coach::{self as the_coach, Coach};

/// The match ID of the sample match's view.
const MATCH: protocol::MatchId = protocol::MatchId([7; 16]);

/// The screen's state with the coach's.
type Tutored = (State, Coach);

/// The screen with the coach around it.
fn tutored_show(context: &mut ScreenContext<'_, '_>, (state, coach): &mut Tutored) {
    the_coach::around(context, coach, Screen::RoundResult, |context| {
        show(context, state);
    });
}

/// R11.8: the Round result with the coach panel beside its own, with a
/// chart and without, and with "Leave the tutorial?" asked, passes the
/// checks at every scale. At 1,280 points wide the screen's panel lies
/// over the coach's edge (P61.6).
#[test]
fn r11_8_the_round_result_with_the_coach_passes_the_checks() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let rows = damage_rows();
    let mut fixture = Fixture::default();
    fixture.app.tutorial = true;
    for damage in [Some(rows.as_slice()), None] {
        let mut view = sample.view(
            result_phase(
                &battle,
                &result,
                &APPLIED,
                Confirmation::ComputedLocally,
                damage,
                RUNNING,
                0,
            ),
            OnlineView::default(),
        );
        if let Place::Match(in_match) = &mut view.place {
            in_match.mode = PlayMode::AgainstAi;
        }
        let at_step_10 = || (State::default(), Coach::at_step(MATCH, 9));
        check_screen_with(&view, &fixture, Checks::STANDARD, at_step_10, tutored_show);
        let asking = || (State::default(), Coach::asking_at(MATCH, 9));
        check_screen_with(&view, &fixture, Checks::STANDARD, asking, tutored_show);
    }
}
